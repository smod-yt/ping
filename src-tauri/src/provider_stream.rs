use std::{
    collections::HashSet,
    ops::{Deref, DerefMut},
    time::Duration,
};

use base64::Engine as _;
use futures_util::StreamExt;
use reqwest::Url;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

use super::documents::{self, ExtractError};
use super::providers::{
    GenerationPlan, ModelCapabilities, PresetFlavor, Protocol, ReasoningLevel,
};
use super::search::{self, ResolvedEngine, SearchResult};
use super::secrets::redact_text;
use super::{current_gen, tr, HINT_DELAY, IDLE_TIMEOUT};

fn redacted(plan: &GenerationPlan, text: &str) -> String {
    redact_text(
        text,
        &[
            plan.provider_key.as_str(),
            plan.search_key.as_str(),
        ],
    )
}

fn provider_error(app: &AppHandle, plan: &GenerationPlan, err: &str) -> String {
    let err = redacted(plan, err);
    tr(
        app,
        "error.provider",
        &[("provider", plan.provider_name.as_str()), ("err", &err)],
    )
}

fn error_message(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            let message = value["error"]["message"]
                .as_str()
                .or_else(|| value["message"].as_str())?;
            let raw = value["error"]["metadata"]["raw"]
                .as_str()
                .or_else(|| value["error"]["metadata"]["provider_name"].as_str());
            if let Some(raw) = raw {
                let detail: String = raw.chars().take(300).collect();
                if !detail.trim().is_empty() && !message.contains(detail.trim()) {
                    return Some(format!("{message} — {}", detail.trim()));
                }
            }
            Some(message.to_string())
        })
        .unwrap_or_else(|| body.chars().take(400).collect())
}

const MAX_SOURCES: usize = 20;
const BODY_TIMEOUT: Duration = Duration::from_secs(180);

#[derive(Clone, Serialize)]
struct SearchSource {
    url: String,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    snippet: Option<String>,
}

#[derive(Default)]
struct SearchState {
    active: bool,
    items: Vec<SearchSource>,
    seen: HashSet<String>,
    logged_count: usize,
}

impl SearchState {
    fn start(&mut self, app: &AppHandle) {
        if !self.active {
            self.active = true;
            let _ = app.emit("ping:search", json!({ "active": true }));
        }
    }

    fn stop(&mut self, app: &AppHandle) {
        if self.active {
            self.active = false;
            let _ = app.emit("ping:search", json!({ "active": false }));
        }
    }

    /// Streams a search-log line in small chunks at the same cadence as reasoning deltas.
    fn log(&mut self, app: &AppHandle, text: &str) {
        let chars: Vec<char> = text.chars().collect();
        for chunk in chars.chunks(24) {
            let piece: String = chunk.iter().collect();
            let _ = app.emit("ping:search_log", piece);
        }
    }

    fn log_line(&mut self, app: &AppHandle, text: &str) {
        let line = format!("\n{text}");
        self.log(app, &line);
    }

    fn log_found(&mut self, app: &AppHandle) {
        if self.items.is_empty() || self.items.len() == self.logged_count {
            return;
        }
        self.logged_count = self.items.len();
        let line = tr(
            app,
            "search.log_found",
            &[("count", &self.items.len().to_string())],
        );
        self.log_line(app, &line);
    }

    fn add(&mut self, url: &str, title: Option<&str>, snippet: Option<&str>) -> bool {
        if self.items.len() >= MAX_SOURCES {
            return false;
        }
        let url = url.trim();
        if url.is_empty() || self.seen.contains(url) {
            return false;
        }
        let Ok(parsed) = Url::parse(url) else {
            return false;
        };
        if !matches!(parsed.scheme(), "http" | "https") {
            return false;
        }
        let domain = parsed.host_str().unwrap_or("").trim_start_matches("www.");
        let title = title
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(domain)
            .chars()
            .take(200)
            .collect::<String>();
        let snippet = snippet
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.chars().take(400).collect::<String>());
        self.seen.insert(url.to_string());
        self.items.push(SearchSource {
            url: url.to_string(),
            title,
            snippet,
        });
        true
    }

    fn add_all(&mut self, app: &AppHandle, items: &[(String, String)]) {
        let mut changed = false;
        for (url, title) in items {
            changed |= self.add(url, Some(title), None);
        }
        if changed {
            let _ = app.emit("ping:sources", &self.items);
            self.log_found(app);
        }
    }

    fn add_results(&mut self, app: &AppHandle, results: &[crate::search::SearchResult]) {
        let mut changed = false;
        for result in results {
            changed |= self.add(&result.url, Some(&result.title), Some(&result.snippet));
        }
        if changed {
            let _ = app.emit("ping:sources", &self.items);
            self.log_found(app);
        }
    }
}

// Stops the search indicator on every exit path (including `?`), but only for the
// generation that still owns the UI so a cancelled request cannot clear a newer search.
struct SearchGuard {
    app: AppHandle,
    generation: u64,
    state: SearchState,
}

impl SearchGuard {
    fn new(app: &AppHandle, generation: u64) -> Self {
        Self {
            app: app.clone(),
            generation,
            state: SearchState::default(),
        }
    }
}

impl Deref for SearchGuard {
    type Target = SearchState;
    fn deref(&self) -> &SearchState {
        &self.state
    }
}

impl DerefMut for SearchGuard {
    fn deref_mut(&mut self) -> &mut SearchState {
        &mut self.state
    }
}

impl Drop for SearchGuard {
    fn drop(&mut self) {
        if current_gen(&self.app) == self.generation {
            self.state.stop(&self.app);
        }
    }
}

fn native_search(plan: &GenerationPlan) -> bool {
    plan.effective_web_search && plan.search_engine == ResolvedEngine::Native
}

fn last_user_text(messages: &[Value]) -> String {
    messages
        .iter()
        .rev()
        .find(|message| message_role(message) == "user")
        .and_then(|message| content_text(&message["content"]))
        .map(|text| text.trim().to_string())
        .unwrap_or_default()
}

fn build_search_context(query: &str, results: &[SearchResult]) -> String {
    let mut out = format!(
        "Web search results for the query: \"{query}\".\nUse these numbered sources to answer the user's question and cite them as [n] where relevant.\n"
    );
    for (index, result) in results.iter().take(MAX_SOURCES).enumerate() {
        let title = if result.title.trim().is_empty() {
            result.url.as_str()
        } else {
            result.title.trim()
        };
        out.push_str(&format!("\n[{}] {}\nURL: {}\n", index + 1, title, result.url));
        if !result.snippet.trim().is_empty() {
            out.push_str(&format!("Snippet: {}\n", result.snippet.trim()));
        }
    }
    out
}

fn apply_search_context(messages: &mut Vec<Value>, query: &str, results: &[SearchResult]) {
    if results.is_empty() {
        return;
    }
    messages.insert(
        0,
        json!({ "role": "system", "content": build_search_context(query, results) }),
    );
}

fn citation_object_source(citation: &Value) -> Option<(String, String)> {
    let inner = citation.get("url_citation").unwrap_or(citation);
    let url = inner["url"]
        .as_str()
        .or_else(|| inner["uri"].as_str())
        .or_else(|| citation["url"].as_str())?;
    let title = inner["title"]
        .as_str()
        .or_else(|| citation["title"].as_str())
        .unwrap_or("")
        .to_string();
    Some((url.to_string(), title))
}

/// Extracts `annotations` / `citations` links that OpenAI-compatible providers attach to a message.
fn annotation_sources(object: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(annotations) = object["annotations"].as_array() {
        for annotation in annotations {
            if let Some(source) = citation_object_source(annotation) {
                out.push(source);
            }
        }
    }
    if let Some(citations) = object["citations"].as_array() {
        for citation in citations {
            if let Some(url) = citation.as_str() {
                if url.starts_with("http://") || url.starts_with("https://") {
                    out.push((url.to_string(), String::new()));
                }
            } else if let Some(source) = citation_object_source(citation) {
                out.push(source);
            }
        }
    }
    if let Some(results) = object["search_results"].as_array() {
        for result in results {
            if let Some(url) = result["url"].as_str() {
                out.push((
                    url.to_string(),
                    result["title"].as_str().unwrap_or("").to_string(),
                ));
            }
        }
    }
    out
}

fn responses_sources(output: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(items) = output.as_array() else {
        return out;
    };
    for item in items {
        match item["type"].as_str().unwrap_or("") {
            "message" => {
                if let Some(parts) = item["content"].as_array() {
                    for part in parts {
                        out.extend(annotation_sources(part));
                    }
                }
            }
            "search_results" => {
                if let Some(results) = item["results"].as_array() {
                    for result in results {
                        if let Some(url) = result["url"].as_str() {
                            out.push((
                                url.to_string(),
                                result["title"].as_str().unwrap_or("").to_string(),
                            ));
                        }
                    }
                }
            }
            "web_search_call" => {
                if let Some(sources) = item["action"]["sources"].as_array() {
                    for source in sources {
                        if let Some(url) = source["url"].as_str() {
                            out.push((
                                url.to_string(),
                                source["title"].as_str().unwrap_or("").to_string(),
                            ));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn anthropic_sources(value: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(blocks) = value["content"].as_array() {
        for block in blocks {
            if block["type"].as_str() == Some("web_search_tool_result") {
                if let Some(results) = block["content"].as_array() {
                    for result in results {
                        if let Some(url) = result["url"].as_str() {
                            out.push((
                                url.to_string(),
                                result["title"].as_str().unwrap_or("").to_string(),
                            ));
                        }
                    }
                }
            }
            out.extend(annotation_sources(block));
        }
    } else {
        out.extend(annotation_sources(value));
    }
    out
}

fn gemini_sources(value: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(candidates) = value["candidates"].as_array() {
        for candidate in candidates {
            if let Some(chunks) = candidate["groundingMetadata"]["groundingChunks"].as_array() {
                for chunk in chunks {
                    if let Some(url) = chunk["web"]["uri"].as_str() {
                        out.push((
                            url.to_string(),
                            chunk["web"]["title"].as_str().unwrap_or("").to_string(),
                        ));
                    }
                }
            }
        }
    }
    out
}

fn content_text(value: &Value) -> Option<String> {
    if let Some(text) = value.as_str() {
        return Some(text.to_string());
    }
    let parts = value.as_array()?;
    let mut out = String::new();
    for part in parts {
        if let Some(text) = part.as_str() {
            out.push_str(text);
        } else if let Some(text) = part.get("text").and_then(|v| v.as_str()) {
            out.push_str(text);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn message_role(message: &Value) -> &str {
    message["role"].as_str().unwrap_or("user")
}

// ---------- Attachments ----------

const MAX_ATTACHMENT_PARTS: usize = 16;
const MAX_ATTACHMENT_DATA_CHARS: usize = 18 * 1024 * 1024;
const MAX_ATTACHMENT_TOTAL_CHARS: usize = 36 * 1024 * 1024;
const MAX_EXTRACTED_FILE_CHARS: usize = 120_000;
const MAX_EXTRACTED_TOTAL_CHARS: usize = 300_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AttachmentKind {
    Image,
    File,
    Audio,
    Video,
}

impl AttachmentKind {
    fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "image" => Some(Self::Image),
            "file" => Some(Self::File),
            "audio" => Some(Self::Audio),
            "video" => Some(Self::Video),
            _ => None,
        }
    }

    fn supported_by(self, caps: &ModelCapabilities) -> bool {
        match self {
            Self::Image => caps.supports_images,
            Self::File => caps.supports_files,
            Self::Audio => caps.supports_audio,
            Self::Video => caps.supports_video,
        }
    }

    fn label_key(self) -> &'static str {
        match self {
            Self::Image => "attachment.kind_image",
            Self::File => "attachment.kind_file",
            Self::Audio => "attachment.kind_audio",
            Self::Video => "attachment.kind_video",
        }
    }
}

fn part_attachment_kind(part: &Value) -> Option<AttachmentKind> {
    part.get("type")
        .and_then(|value| value.as_str())
        .and_then(AttachmentKind::parse)
}

fn valid_mime(mime: &str) -> bool {
    let Some((kind, subtype)) = mime.split_once('/') else {
        return false;
    };
    !kind.is_empty()
        && !subtype.is_empty()
        && mime.len() <= 100
        && mime
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '+' | '-' | '.' | '_'))
}

fn is_base64_text(text: &str) -> bool {
    !text.is_empty()
        && text.len() % 4 != 1
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'-' | b'_'))
}

struct AttachmentData<'a> {
    mime: String,
    base64: &'a str,
    data_url: String,
}

fn parse_attachment(part: &Value) -> Option<AttachmentData<'_>> {
    let data = part.get("data")?.as_str()?;
    let declared = part
        .get("mime")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|mime| valid_mime(mime));
    let (mime, base64) = if let Some(rest) = data.strip_prefix("data:") {
        let (meta, b64) = rest.split_once(',')?;
        if !meta.split(';').any(|p| p.eq_ignore_ascii_case("base64")) || !is_base64_text(b64) {
            return None;
        }
        let url_mime = meta.split(';').next().unwrap_or("").trim();
        let mime = declared
            .or_else(|| valid_mime(url_mime).then_some(url_mime))
            .unwrap_or("application/octet-stream");
        (mime.to_string(), b64)
    } else {
        if !is_base64_text(data) {
            return None;
        }
        (
            declared.unwrap_or("application/octet-stream").to_string(),
            data,
        )
    };
    let data_url = if data.starts_with("data:") {
        data.to_string()
    } else {
        format!("data:{mime};base64,{base64}")
    };
    Some(AttachmentData {
        mime,
        base64,
        data_url,
    })
}

fn protocol_supports(plan: &GenerationPlan, kind: AttachmentKind, mime: &str) -> bool {
    match plan.protocol {
        Protocol::OpenaiCompat | Protocol::GeminiNative => true,
        Protocol::OpenaiResponses => match kind {
            // OpenRouter's Responses API accepts video_url; OpenAI's own does not.
            AttachmentKind::Video => plan.flavor == PresetFlavor::OpenRouter,
            _ => true,
        },
        Protocol::AnthropicNative => match kind {
            AttachmentKind::Image => true,
            AttachmentKind::File => mime.eq_ignore_ascii_case("application/pdf"),
            _ => false,
        },
        Protocol::CohereNative => kind == AttachmentKind::Image,
    }
}

fn native_pdf(plan: &GenerationPlan, mime: &str) -> bool {
    mime.eq_ignore_ascii_case("application/pdf")
        && plan.capabilities.supports_files
        && protocol_supports(plan, AttachmentKind::File, mime)
}

fn validate_attachments(
    app: &AppHandle,
    plan: &GenerationPlan,
    messages: &[Value],
) -> Result<(), String> {
    let mut count = 0usize;
    let mut total = 0usize;
    let max_parts = MAX_ATTACHMENT_PARTS.to_string();
    for message in messages {
        let Some(parts) = message["content"].as_array() else {
            continue;
        };
        for part in parts {
            let Some(kind) = part_attachment_kind(part) else {
                continue;
            };
            count += 1;
            if count > MAX_ATTACHMENT_PARTS {
                return Err(tr(
                    app,
                    "error.attachment_too_many",
                    &[("max", max_parts.as_str())],
                ));
            }
            let name = part["name"]
                .as_str()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| part["mime"].as_str().unwrap_or("attachment"));
            let over_limit = || tr(app, "error.attachment_too_large", &[("name", name)]);
            let declared_len = part["data"].as_str().map(str::len).unwrap_or(0);
            if declared_len > MAX_ATTACHMENT_DATA_CHARS {
                return Err(over_limit());
            }
            total += declared_len;
            if total > MAX_ATTACHMENT_TOTAL_CHARS {
                return Err(over_limit());
            }
            let Some(parsed) = parse_attachment(part) else {
                return Err(tr(app, "error.attachment_invalid", &[("name", name)]));
            };
            // Non-PDF files are extracted to text locally, so any model can read them.
            if kind == AttachmentKind::File && !native_pdf(plan, &parsed.mime) {
                continue;
            }
            if !kind.supported_by(&plan.capabilities) {
                let kind_label = tr(app, kind.label_key(), &[]);
                return Err(tr(
                    app,
                    "error.attachment_unsupported",
                    &[
                        ("provider", plan.provider_name.as_str()),
                        ("model", plan.model.as_str()),
                        ("kind", kind_label.as_str()),
                    ],
                ));
            }
            if !protocol_supports(plan, kind, &parsed.mime) {
                let kind_label = tr(app, kind.label_key(), &[]);
                return Err(tr(
                    app,
                    "error.attachment_protocol",
                    &[
                        ("protocol", plan.protocol.as_str()),
                        ("kind", kind_label.as_str()),
                    ],
                ));
            }
        }
    }
    Ok(())
}

fn decode_attachment_bytes(base64: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(base64)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(base64))
        .ok()
}

fn map_extract_error(app: &AppHandle, name: &str, err: ExtractError) -> String {
    match err {
        ExtractError::Unsupported => {
            tr(app, "error.attachment_extract_unsupported", &[("name", name)])
        }
        ExtractError::Encrypted => {
            tr(app, "error.attachment_extract_encrypted", &[("name", name)])
        }
        ExtractError::NeedsOcr => tr(app, "error.attachment_extract_ocr", &[("name", name)]),
        ExtractError::Empty => tr(app, "error.attachment_extract_empty", &[("name", name)]),
        ExtractError::ResourceLimit => tr(app, "error.attachment_too_large", &[("name", name)]),
        ExtractError::Failed(detail) => tr(
            app,
            "error.attachment_extract_failed",
            &[("name", name), ("err", detail.as_str())],
        ),
    }
}

fn extract_file_attachments(
    app: &AppHandle,
    plan: &GenerationPlan,
    messages: &mut [Value],
) -> Result<(), String> {
    let mut remaining = MAX_EXTRACTED_TOTAL_CHARS;
    for message in messages.iter_mut() {
        let content = std::mem::replace(&mut message["content"], Value::Null);
        let Value::Array(parts) = content else {
            message["content"] = content;
            continue;
        };
        let mut changed = false;
        let mut next_parts = Vec::with_capacity(parts.len());
        for part in parts {
            if part_attachment_kind(&part) != Some(AttachmentKind::File) {
                next_parts.push(part);
                continue;
            }
            let name = part["name"]
                .as_str()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("attachment")
                .to_string();
            let Some(att) = parse_attachment(&part) else {
                return Err(tr(
                    app,
                    "error.attachment_invalid",
                    &[("name", name.as_str())],
                ));
            };
            if native_pdf(plan, &att.mime) {
                next_parts.push(part);
                continue;
            }
            let Some(bytes) = decode_attachment_bytes(att.base64) else {
                return Err(tr(
                    app,
                    "error.attachment_invalid",
                    &[("name", name.as_str())],
                ));
            };
            let extracted = documents::extract(&name, &att.mime, &bytes)
                .map_err(|err| map_extract_error(app, &name, err))?;
            let body = if remaining == 0 {
                tr(app, "attachment.file_omitted", &[("name", name.as_str())])
            } else {
                let allowed = MAX_EXTRACTED_FILE_CHARS.min(remaining);
                let (clipped, truncated) = documents::clip_chars(&extracted, allowed);
                remaining -= clipped.chars().count();
                let mut body = clipped.to_string();
                if truncated {
                    body.push_str("\n\n");
                    body.push_str(&tr(
                        app,
                        "attachment.file_truncated",
                        &[("name", name.as_str())],
                    ));
                }
                format!("[File: {name}]\n{body}\n[End of file: {name}]")
            };
            next_parts.push(json!({ "type": "text", "text": body }));
            changed = true;
        }
        let all_text = next_parts
            .iter()
            .all(|part| part.get("type").and_then(Value::as_str) == Some("text"));
        if changed && all_text {
            let joined = next_parts
                .iter()
                .filter_map(|part| part["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n\n");
            message["content"] = Value::String(joined);
        } else {
            message["content"] = Value::Array(next_parts);
        }
    }
    Ok(())
}

fn text_part_value(part: &Value) -> Option<String> {
    part.get("text")
        .and_then(|value| value.as_str())
        .map(String::from)
        .or_else(|| part.as_str().map(String::from))
}

fn audio_format(mime: &str) -> &'static str {
    let lower = mime.to_ascii_lowercase();
    if lower.contains("mpeg") || lower.contains("mp3") {
        "mp3"
    } else if lower.contains("ogg") {
        "ogg"
    } else if lower.contains("webm") {
        "webm"
    } else if lower.contains("flac") {
        "flac"
    } else {
        "wav"
    }
}

fn compat_part(part: &Value) -> Value {
    let Some(kind) = part_attachment_kind(part) else {
        if let Some(text) = text_part_value(part) {
            return json!({ "type": "text", "text": text });
        }
        return part.clone();
    };
    let name = part["name"].as_str().unwrap_or("");
    let Some(att) = parse_attachment(part) else {
        return json!({ "type": "text", "text": "[invalid attachment]" });
    };
    match kind {
        AttachmentKind::Image => json!({ "type": "image_url", "image_url": { "url": att.data_url } }),
        AttachmentKind::Audio => json!({
            "type": "input_audio",
            "input_audio": { "data": att.base64, "format": audio_format(&att.mime) }
        }),
        AttachmentKind::File => json!({
            "type": "file",
            "file": { "filename": name, "file_data": att.data_url }
        }),
        AttachmentKind::Video => json!({ "type": "video_url", "video_url": { "url": att.data_url } }),
    }
}

fn compat_content(content: &Value) -> Value {
    match content {
        Value::Array(parts) => Value::Array(parts.iter().map(compat_part).collect()),
        _ => json!(content_text(content).unwrap_or_default()),
    }
}

fn responses_part(part: &Value) -> Value {
    let Some(kind) = part_attachment_kind(part) else {
        if let Some(text) = text_part_value(part) {
            return json!({ "type": "input_text", "text": text });
        }
        return part.clone();
    };
    let name = part["name"].as_str().unwrap_or("");
    let Some(att) = parse_attachment(part) else {
        return json!({ "type": "input_text", "text": "[invalid attachment]" });
    };
    match kind {
        AttachmentKind::Image => json!({ "type": "input_image", "image_url": att.data_url }),
        AttachmentKind::File => json!({
            "type": "input_file",
            "filename": name,
            "file_data": att.data_url
        }),
        AttachmentKind::Audio => json!({
            "type": "input_audio",
            "input_audio": { "data": att.base64, "format": audio_format(&att.mime) }
        }),
        AttachmentKind::Video => json!({ "type": "input_video", "video_url": att.data_url }),
    }
}

fn responses_content(content: &Value) -> Value {
    match content {
        Value::Array(parts) => Value::Array(parts.iter().map(responses_part).collect()),
        _ => json!(content_text(content).unwrap_or_default()),
    }
}

fn anthropic_part(part: &Value) -> Value {
    let Some(kind) = part_attachment_kind(part) else {
        if let Some(text) = text_part_value(part) {
            return json!({ "type": "text", "text": text });
        }
        return part.clone();
    };
    let Some(att) = parse_attachment(part) else {
        return json!({ "type": "text", "text": "[invalid attachment]" });
    };
    match kind {
        AttachmentKind::Image => json!({
            "type": "image",
            "source": { "type": "base64", "media_type": att.mime, "data": att.base64 }
        }),
        AttachmentKind::File => json!({
            "type": "document",
            "source": { "type": "base64", "media_type": att.mime, "data": att.base64 }
        }),
        _ => json!({ "type": "text", "text": "[unsupported attachment]" }),
    }
}

fn anthropic_content(content: &Value) -> Value {
    match content {
        Value::String(_) => content.clone(),
        Value::Array(parts) => Value::Array(parts.iter().map(anthropic_part).collect()),
        _ => json!(content_text(content).unwrap_or_default()),
    }
}

fn gemini_part(part: &Value) -> Option<Value> {
    if part_attachment_kind(part).is_none() {
        return text_part_value(part).map(|text| json!({ "text": text }));
    }
    let Some(att) = parse_attachment(part) else {
        return Some(json!({ "text": "[invalid attachment]" }));
    };
    Some(json!({
        "inline_data": { "mime_type": att.mime, "data": att.base64 }
    }))
}

fn cohere_part(part: &Value) -> Value {
    let Some(kind) = part_attachment_kind(part) else {
        if let Some(text) = text_part_value(part) {
            return json!({ "type": "text", "text": text });
        }
        return part.clone();
    };
    let Some(att) = parse_attachment(part) else {
        return json!({ "type": "text", "text": "[invalid attachment]" });
    };
    match kind {
        AttachmentKind::Image => {
            json!({ "type": "image_url", "image_url": { "url": att.data_url } })
        }
        _ => json!({ "type": "text", "text": "[unsupported attachment]" }),
    }
}

fn cohere_content(content: &Value) -> Value {
    match content {
        Value::String(_) => content.clone(),
        Value::Array(parts) => Value::Array(parts.iter().map(cohere_part).collect()),
        _ => json!(content_text(content).unwrap_or_default()),
    }
}

fn map_messages(messages: &[Value], content_fn: fn(&Value) -> Value) -> Vec<Value> {
    messages
        .iter()
        .map(|message| {
            if message["content"].is_string() {
                return message.clone();
            }
            let mut out = message.clone();
            out["content"] = content_fn(&message["content"]);
            out
        })
        .collect()
}

// ---------- Reasoning / web-search request shaping ----------

fn reasoning_budget(level: ReasoningLevel) -> u64 {
    match level {
        ReasoningLevel::Off | ReasoningLevel::Disabled => 0,
        ReasoningLevel::Low => 1024,
        ReasoningLevel::Medium => 4096,
        ReasoningLevel::High => 8192,
    }
}

fn apply_compat_reasoning(plan: &GenerationPlan, body: &mut Value) {
    if !plan.supports_reasoning || plan.reasoning_level == ReasoningLevel::Off {
        return;
    }
    // Local/custom OpenAI-compatible servers often reject reasoning_effort; only send it with catalog support.
    if plan.suppress_unverified_reasoning && plan.capabilities.reasoning_levels.is_empty() {
        return;
    }
    if plan.reasoning_level == ReasoningLevel::Disabled {
        if plan.flavor == PresetFlavor::OpenRouter {
            body["reasoning"] = json!({ "effort": "none" });
        } else {
            body["reasoning_effort"] = json!("none");
        }
        return;
    }
    let effort = plan.reasoning_level.as_str();
    match plan.flavor {
        PresetFlavor::OpenRouter => body["reasoning"] = json!({ "effort": effort }),
        PresetFlavor::DeepSeek | PresetFlavor::Generic => body["reasoning_effort"] = json!(effort),
        _ => body["reasoning_effort"] = json!(effort),
    }
}

fn apply_compat_web_search(plan: &GenerationPlan, body: &mut Value) {
    if !native_search(plan) {
        return;
    }
    match plan.flavor {
        PresetFlavor::OpenRouter => body["plugins"] = json!([{ "id": "web" }]),
        PresetFlavor::DeepSeek => body["tools"] = json!([{ "type": "deepseek_web_search" }]),
        _ => body["web_search_options"] = json!({}),
    }
}

fn openai_compat_body(plan: &GenerationPlan, messages: &[Value]) -> Value {
    let mut all = Vec::with_capacity(messages.len() + 1);
    if !plan.system_prompt.trim().is_empty() {
        all.push(json!({ "role": "system", "content": plan.system_prompt }));
    }
    all.extend(map_messages(messages, compat_content));
    let mut body = json!({
        "model": plan.model,
        "messages": all,
        "stream": plan.supports_streaming,
    });
    if let Some(limit) = plan.max_output_tokens {
        body["max_tokens"] = json!(limit);
    }
    apply_compat_reasoning(plan, &mut body);
    apply_compat_web_search(plan, &mut body);
    body
}

fn responses_body(plan: &GenerationPlan, messages: &[Value]) -> Value {
    let mut input = Vec::with_capacity(messages.len() + 1);
    if !plan.system_prompt.trim().is_empty() {
        input.push(json!({ "role": "system", "content": plan.system_prompt }));
    }
    input.extend(map_messages(messages, responses_content));
    let mut body = json!({
        "model": plan.model,
        "input": input,
        "stream": plan.supports_streaming,
    });
    if let Some(limit) = plan.max_output_tokens {
        body["max_output_tokens"] = json!(limit);
    }
    if plan.supports_reasoning && plan.reasoning_level != ReasoningLevel::Off {
        let effort = if plan.reasoning_level == ReasoningLevel::Disabled {
            "none"
        } else {
            plan.reasoning_level.as_str()
        };
        if plan.flavor == PresetFlavor::Perplexity {
            body["effort"] = json!(effort);
        } else if plan.flavor == PresetFlavor::OpenAi && plan.reasoning_level != ReasoningLevel::Disabled {
            // Ask OpenAI for a readable reasoning summary alongside the answer.
            body["reasoning"] = json!({ "effort": effort, "summary": "auto" });
        } else {
            body["reasoning"] = json!({ "effort": effort });
        }
    }
    if native_search(plan) {
        if plan.flavor == PresetFlavor::OpenRouter {
            body["tools"] = json!([{ "type": "openrouter:web_search" }]);
        } else {
            body["tools"] = json!([{ "type": "web_search" }]);
        }
    }
    body
}

// ---------- Anthropic ----------

fn split_anthropic_messages(system_prompt: &str, messages: &[Value]) -> (String, Vec<Value>) {
    let mut system: Vec<String> = Vec::new();
    if !system_prompt.trim().is_empty() {
        system.push(system_prompt.to_string());
    }
    let mut out = Vec::new();
    for message in messages {
        let role = message_role(message);
        if role == "system" {
            if let Some(text) = content_text(&message["content"]) {
                if !text.trim().is_empty() {
                    system.push(text);
                }
            }
            continue;
        }
        let role = if role == "assistant" { "assistant" } else { "user" };
        out.push(json!({ "role": role, "content": anthropic_content(&message["content"]) }));
    }
    (system.join("\n\n"), out)
}

fn anthropic_adaptive(lower: &str) -> bool {
    if [
        "claude-3-7",
        "claude-3.7",
        "claude-3-5",
        "claude-3.5",
        "-4-0",
        "-4-1",
        "-4-5",
        "4.0",
        "4.1",
        "4.5",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
    {
        return false;
    }
    if [
        "-4-6",
        "-4-7",
        "-4-8",
        "-4-9",
        "4.6",
        "4.7",
        "4.8",
        "4.9",
        "claude-5",
        "claude-opus-5",
        "claude-sonnet-5",
        "claude-haiku-5",
        "opus-5",
        "sonnet-5",
        "haiku-5",
        "fable-5",
        "mythos",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
    {
        return true;
    }
    if lower.contains("claude-sonnet-4")
        || lower.contains("claude-opus-4")
        || lower.contains("claude-haiku-4")
    {
        return false;
    }
    false
}

fn anthropic_body(plan: &GenerationPlan, messages: &[Value]) -> Value {
    let (system, msgs) = split_anthropic_messages(&plan.system_prompt, messages);
    let mut max_tokens = plan.max_output_tokens.unwrap_or(4096).max(1);
    let mut body = json!({
        "model": plan.model,
        "messages": msgs,
        "max_tokens": max_tokens,
        "stream": plan.supports_streaming,
    });
    if !system.is_empty() {
        body["system"] = json!(system);
    }
    if plan.supports_reasoning
        && plan.reasoning_level != ReasoningLevel::Off
        && plan.reasoning_level != ReasoningLevel::Disabled
    {
        let lower = plan.model.to_ascii_lowercase();
        if anthropic_adaptive(&lower) {
            body["thinking"] = json!({ "type": "adaptive" });
            body["output_config"] = json!({ "effort": plan.reasoning_level.as_str() });
        } else {
            let target = reasoning_budget(plan.reasoning_level);
            if plan.max_output_tokens.is_none() {
                max_tokens = max_tokens.max(target + 2048);
            }
            let budget = target.min(max_tokens.saturating_sub(1024));
            if budget >= 1024 {
                body["thinking"] = json!({ "type": "enabled", "budget_tokens": budget });
            }
            body["max_tokens"] = json!(max_tokens.max(1));
        }
    }
    if native_search(plan) {
        body["tools"] = json!([{ "type": "web_search_20250305", "name": "web_search" }]);
    }
    body
}

// ---------- Gemini ----------

fn split_gemini_messages(system_prompt: &str, messages: &[Value]) -> (String, Vec<Value>) {
    let mut system: Vec<String> = Vec::new();
    if !system_prompt.trim().is_empty() {
        system.push(system_prompt.to_string());
    }
    let mut contents = Vec::new();
    for message in messages {
        let role = message_role(message);
        if role == "system" {
            if let Some(text) = content_text(&message["content"]) {
                if !text.trim().is_empty() {
                    system.push(text);
                }
            }
            continue;
        }
        let gemini_role = if role == "assistant" { "model" } else { "user" };
        let parts = match &message["content"] {
            Value::Array(items) => items.iter().filter_map(gemini_part).collect::<Vec<_>>(),
            _ => vec![json!({ "text": content_text(&message["content"]).unwrap_or_default() })],
        };
        contents.push(json!({ "role": gemini_role, "parts": parts }));
    }
    (system.join("\n\n"), contents)
}

fn gemini_body(plan: &GenerationPlan, messages: &[Value]) -> Value {
    let (system, contents) = split_gemini_messages(&plan.system_prompt, messages);
    let mut body = json!({ "contents": contents });
    if !system.is_empty() {
        body["systemInstruction"] = json!({ "parts": [{ "text": system }] });
    }
    let mut generation = serde_json::Map::new();
    if let Some(limit) = plan.max_output_tokens {
        generation.insert("maxOutputTokens".into(), json!(limit));
    }
    if plan.supports_reasoning && plan.reasoning_level == ReasoningLevel::Disabled {
        let lower = plan.model.to_ascii_lowercase();
        // Gemini 2.5 Flash/Flash-Lite can turn thinking off with a zero budget; Pro cannot.
        if lower.contains("gemini-2.5") && !lower.contains("pro") {
            generation.insert(
                "thinkingConfig".into(),
                json!({ "thinkingBudget": 0, "includeThoughts": false }),
            );
        }
    } else if plan.supports_reasoning && plan.reasoning_level != ReasoningLevel::Off {
        let lower = plan.model.to_ascii_lowercase();
        if lower.contains("gemini-2.5") {
            let mut budget = match plan.reasoning_level {
                ReasoningLevel::Low => 1024,
                ReasoningLevel::Medium => 4096,
                ReasoningLevel::High => 8192,
                ReasoningLevel::Off | ReasoningLevel::Disabled => 0,
            };
            if let Some(limit) = plan.max_output_tokens {
                if budget + 256 > limit {
                    budget = limit.saturating_sub(256).min(budget);
                }
            }
            if budget >= 128 {
                generation.insert(
                    "thinkingConfig".into(),
                    json!({ "thinkingBudget": budget, "includeThoughts": true }),
                );
            }
        } else {
            let level = match plan.reasoning_level {
                ReasoningLevel::Low => "low",
                _ => "high",
            };
            generation.insert(
                "thinkingConfig".into(),
                json!({ "thinkingLevel": level, "includeThoughts": true }),
            );
        }
    }
    if !generation.is_empty() {
        body["generationConfig"] = Value::Object(generation);
    }
    if native_search(plan) {
        body["tools"] = json!([{ "google_search": {} }]);
    }
    body
}

// ---------- Cohere ----------

fn cohere_body(plan: &GenerationPlan, messages: &[Value]) -> Value {
    let mut all = Vec::with_capacity(messages.len() + 1);
    if !plan.system_prompt.trim().is_empty() {
        all.push(json!({ "role": "system", "content": plan.system_prompt }));
    }
    for message in messages {
        let role = match message_role(message) {
            "assistant" => "assistant",
            "system" => "system",
            _ => "user",
        };
        all.push(json!({ "role": role, "content": cohere_content(&message["content"]) }));
    }
    let mut body = json!({
        "model": plan.model,
        "messages": all,
        "stream": plan.supports_streaming,
    });
    if let Some(limit) = plan.max_output_tokens {
        body["max_tokens"] = json!(limit);
    }
    if plan.supports_reasoning && plan.reasoning_level != ReasoningLevel::Off {
        if plan.reasoning_level == ReasoningLevel::Disabled {
            body["thinking"] = json!({ "type": "disabled" });
        } else {
            let mut budget = match plan.reasoning_level {
                ReasoningLevel::Low => 512,
                ReasoningLevel::Medium => 2048,
                ReasoningLevel::High => 8192,
                ReasoningLevel::Off | ReasoningLevel::Disabled => 0,
            };
            if let Some(limit) = plan.max_output_tokens {
                budget = budget.min(limit.saturating_sub(1024));
            }
            if budget >= 256 {
                body["thinking"] = json!({ "type": "enabled", "token_budget": budget });
            } else {
                body["thinking"] = json!({ "type": "disabled" });
            }
        }
    }
    if native_search(plan) {
        body["tools"] = json!([{ "type": "web_search" }]);
    }
    body
}

fn build_request<'a>(plan: &GenerationPlan, messages: &'a [Value]) -> (String, Value) {
    let url = if plan.supports_streaming {
        plan.url.clone()
    } else {
        plan.url_non_stream.clone()
    };
    let body = match plan.protocol {
        Protocol::OpenaiCompat => openai_compat_body(plan, messages),
        Protocol::OpenaiResponses => responses_body(plan, messages),
        Protocol::AnthropicNative => anthropic_body(plan, messages),
        Protocol::GeminiNative => gemini_body(plan, messages),
        Protocol::CohereNative => cohere_body(plan, messages),
    };
    (url, body)
}

#[derive(Serialize)]
pub(crate) struct ConnectionTest {
    pub provider: String,
    pub model: String,
    pub latency_ms: u64,
}

// Sends a tiny non-streaming request to verify the saved provider, key and model.
pub(crate) async fn test_connection(
    app: &AppHandle,
    mut plan: GenerationPlan,
) -> Result<ConnectionTest, String> {
    let started = std::time::Instant::now();
    plan.supports_streaming = false;
    plan.effective_web_search = false;
    plan.reasoning_level = ReasoningLevel::Off;
    plan.system_prompt.clear();
    let messages = vec![json!({ "role": "user", "content": "Reply with OK." })];
    let (url, body) = build_request(&plan, &messages);
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| redacted(&plan, &e.to_string()))?;
    let response = client
        .post(&url)
        .headers(plan.headers.clone())
        .json(&body)
        .send()
        .await
        .map_err(|e| {
            let err = redacted(&plan, &e.to_string());
            tr(app, "error.network", &[("err", &err)])
        })?;
    if !response.status().is_success() {
        let status = response.status().to_string();
        let text = response.text().await.unwrap_or_default();
        let err = redacted(&plan, &error_message(&text));
        return Err(tr(
            app,
            "error.provider_status",
            &[
                ("provider", plan.provider_name.as_str()),
                ("status", &status),
                ("err", &err),
            ],
        ));
    }
    let text = response.text().await.map_err(|e| {
        let err = redacted(&plan, &e.to_string());
        tr(app, "error.network", &[("err", &err)])
    })?;
    let value: Value = serde_json::from_str(&text).map_err(|_| {
        let err: String = text.chars().take(400).collect();
        provider_error(app, &plan, &err)
    })?;
    let (content, reasoning) = parse_non_stream(&plan, &value)
        .map_err(|err| provider_error(app, &plan, &err))?;
    if content.trim().is_empty() && reasoning.trim().is_empty() {
        return Err(tr(app, "error.empty", &[]));
    }
    Ok(ConnectionTest {
        provider: plan.provider_name.clone(),
        model: plan.model.clone(),
        latency_ms: started.elapsed().as_millis() as u64,
    })
}

// ---------- Streaming parsers ----------

#[derive(Default, Debug, PartialEq)]
struct ParsedChunk {
    content: String,
    reasoning: String,
    sources: Vec<(String, String)>,
    done: bool,
    error: Option<String>,
}

impl ParsedChunk {
    fn error(message: impl Into<String>) -> Self {
        Self {
            error: Some(message.into()),
            ..Self::default()
        }
    }
}

// Splits raw bytes on '\n' first so a multi-byte UTF-8 character split across
// network chunks is never decoded early. Groups `data:` lines per SSE event.
#[derive(Default)]
struct SseDecoder {
    buffer: Vec<u8>,
    data: Vec<String>,
}

impl SseDecoder {
    fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.buffer.extend_from_slice(bytes);
        let mut events = Vec::new();
        while let Some(pos) = self.buffer.iter().position(|&b| b == b'\n') {
            let line_bytes: Vec<u8> = self.buffer.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&line_bytes);
            let line = line.trim_end_matches(['\r', '\n']);
            self.process_line(line, &mut events);
        }
        events
    }

    fn finish(&mut self) -> Vec<String> {
        let mut events = Vec::new();
        if !self.buffer.is_empty() {
            let line_bytes = std::mem::take(&mut self.buffer);
            let line = String::from_utf8_lossy(&line_bytes);
            self.process_line(line.trim_end_matches(['\r', '\n']), &mut events);
        }
        self.flush(&mut events);
        events
    }

    fn process_line(&mut self, line: &str, events: &mut Vec<String>) {
        if line.is_empty() {
            self.flush(events);
            return;
        }
        let Some(rest) = line.strip_prefix("data:") else {
            return;
        };
        let data = rest.trim();
        if data.is_empty() {
            return;
        }
        // Servers that omit blank separators still send complete JSON per data line.
        if !self.data.is_empty() && self.pending_is_complete() {
            self.flush(events);
        }
        self.data.push(data.to_string());
        if data == "[DONE]" || self.pending_is_complete() && self.buffer.is_empty() {
            // A complete single-line JSON event can be dispatched immediately.
            self.flush(events);
        }
    }

    fn pending_is_complete(&self) -> bool {
        let joined = self.data.join("\n");
        joined == "[DONE]" || serde_json::from_str::<Value>(&joined).is_ok()
    }

    fn flush(&mut self, events: &mut Vec<String>) {
        if self.data.is_empty() {
            return;
        }
        let joined = self.data.join("\n");
        self.data.clear();
        if !joined.trim().is_empty() {
            events.push(joined);
        }
    }
}

fn parse_sse_data(
    protocol: Protocol,
    data: &str,
    got_content: bool,
    got_reasoning: bool,
) -> Option<ParsedChunk> {
    if data == "[DONE]" {
        return Some(ParsedChunk {
            done: true,
            ..ParsedChunk::default()
        });
    }
    let value: Value = match serde_json::from_str(data) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("Ping: ignoring malformed SSE event: {err}");
            return None;
        }
    };
    let chunk = match protocol {
        Protocol::OpenaiCompat => {
            if let Some(message) = value["error"]["message"].as_str() {
                return Some(ParsedChunk::error(message));
            }
            if let Some(message) = value["error"].as_str() {
                return Some(ParsedChunk::error(message));
            }
            let choice = &value["choices"][0];
            let delta = &choice["delta"];
            let mut chunk = ParsedChunk::default();
            chunk.sources.extend(annotation_sources(delta));
            chunk.sources.extend(annotation_sources(&choice["message"]));
            chunk.sources.extend(annotation_sources(&value));
            chunk.reasoning = reasoning_from_compat(delta).unwrap_or_default();
            chunk.content = content_text(&delta["content"])
                .filter(|text| !text.is_empty())
                .unwrap_or_default();
            chunk
        }
        Protocol::OpenaiResponses => {
            let kind = value["type"].as_str().unwrap_or("");
            let delta = value["delta"].as_str().filter(|text| !text.is_empty());
            match kind {
                "response.output_text.delta" => ParsedChunk {
                    content: delta.unwrap_or("").to_string(),
                    ..ParsedChunk::default()
                },
                "response.output_text.annotation.added" | "response.annotation.added" => {
                    let annotation = value.get("annotation").unwrap_or(&value);
                    ParsedChunk {
                        sources: annotation_sources(annotation),
                        ..ParsedChunk::default()
                    }
                }
                "response.reasoning_summary_text.delta"
                | "response.reasoning_text.delta"
                | "response.reasoning.delta" => ParsedChunk {
                    reasoning: delta.unwrap_or("").to_string(),
                    ..ParsedChunk::default()
                },
                "response.output_text.done" => ParsedChunk {
                    content: if got_content {
                        String::new()
                    } else {
                        value["text"].as_str().unwrap_or("").to_string()
                    },
                    ..ParsedChunk::default()
                },
                "response.reasoning_summary_text.done" | "response.reasoning_text.done" => {
                    ParsedChunk {
                        reasoning: if got_reasoning {
                            String::new()
                        } else {
                            value["text"].as_str().unwrap_or("").to_string()
                        },
                        ..ParsedChunk::default()
                    }
                }
                "response.completed" | "response.incomplete" => {
                    let response = &value["response"];
                    if let Some(err) = responses_error(response) {
                        let mut chunk = ParsedChunk::error(err);
                        chunk.done = true;
                        return Some(chunk);
                    }
                    let mut chunk = ParsedChunk {
                        done: true,
                        ..ParsedChunk::default()
                    };
                    chunk.sources.extend(responses_sources(&response["output"]));
                    chunk.sources.extend(annotation_sources(response));
                    let (content, reasoning) = responses_output(&response["output"]);
                    if !got_reasoning {
                        chunk.reasoning = reasoning;
                    }
                    if !got_content {
                        chunk.content = content;
                    }
                    chunk
                }
                "response.failed" => {
                    let response = &value["response"];
                    let err = responses_error(response).unwrap_or_else(|| response.to_string());
                    let mut chunk = ParsedChunk::error(err);
                    chunk.done = true;
                    chunk
                }
                "error" | "response.error" => {
                    let err = value["error"]["message"]
                        .as_str()
                        .or_else(|| value["message"].as_str())
                        .or_else(|| value["error"].as_str())
                        .map(String::from)
                        .unwrap_or_else(|| value.to_string());
                    ParsedChunk::error(err)
                }
                _ => ParsedChunk::default(),
            }
        }
        Protocol::AnthropicNative => {
            let mut chunk = ParsedChunk::default();
            match value["type"].as_str().unwrap_or("") {
                "content_block_delta" => {
                    let delta = &value["delta"];
                    match delta["type"].as_str().unwrap_or("") {
                        "text_delta" => {
                            chunk.content = delta["text"].as_str().unwrap_or("").to_string();
                        }
                        "thinking_delta" => {
                            chunk.reasoning = delta["thinking"].as_str().unwrap_or("").to_string();
                        }
                        "citations_delta" => {
                            if let Some(source) = citation_object_source(&delta["citation"]) {
                                chunk.sources.push(source);
                            }
                        }
                        _ => {}
                    }
                }
                "content_block_start" => {
                    let block = &value["content_block"];
                    match block["type"].as_str().unwrap_or("") {
                        "text" => {
                            chunk.content = block["text"].as_str().unwrap_or("").to_string();
                        }
                        "thinking" => {
                            chunk.reasoning = block["thinking"].as_str().unwrap_or("").to_string();
                        }
                        "web_search_tool_result" => {
                            if let Some(results) = block["content"].as_array() {
                                for result in results {
                                    if let Some(url) = result["url"].as_str() {
                                        chunk.sources.push((
                                            url.to_string(),
                                            result["title"].as_str().unwrap_or("").to_string(),
                                        ));
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                "message_stop" => chunk.done = true,
                "error" => {
                    let err = value["error"]["message"]
                        .as_str()
                        .or_else(|| value["message"].as_str())
                        .map(String::from)
                        .unwrap_or_else(|| value.to_string());
                    chunk.error = Some(err);
                }
                _ => {}
            }
            chunk
        }
        Protocol::GeminiNative => {
            let mut chunk = ParsedChunk {
                sources: gemini_sources(&value),
                ..ParsedChunk::default()
            };
            match gemini_chunk(&value) {
                Ok((content, reasoning)) => {
                    chunk.content = content;
                    chunk.reasoning = reasoning;
                }
                Err(err) => chunk.error = Some(err),
            }
            chunk
        }
        Protocol::CohereNative => {
            let mut chunk = ParsedChunk::default();
            match value["type"].as_str().unwrap_or("") {
                "content-delta" => {
                    let content = &value["delta"]["message"]["content"];
                    chunk.sources.extend(annotation_sources(content));
                    chunk.sources.extend(annotation_sources(&value["delta"]["message"]));
                    chunk.reasoning = content["thinking"].as_str().unwrap_or("").to_string();
                    chunk.content = content["text"].as_str().unwrap_or("").to_string();
                }
                "message-end" => chunk.done = true,
                "error" => {
                    let err = value["error"]["message"]
                        .as_str()
                        .or_else(|| value["message"].as_str())
                        .map(String::from)
                        .unwrap_or_else(|| value.to_string());
                    chunk.error = Some(err);
                }
                _ => {}
            }
            chunk
        }
    };
    Some(chunk)
}

fn reasoning_from_compat(message: &Value) -> Option<String> {
    if let Some(text) = message["reasoning"].as_str().filter(|t| !t.is_empty()) {
        return Some(text.to_string());
    }
    if let Some(text) = message["reasoning_content"]
        .as_str()
        .filter(|t| !t.is_empty())
    {
        return Some(text.to_string());
    }
    if let Some(text) = message["thinking"].as_str().filter(|t| !t.is_empty()) {
        return Some(text.to_string());
    }
    if let Some(items) = message["reasoning_details"].as_array() {
        let mut out = String::new();
        for item in items {
            if let Some(text) = item["text"].as_str() {
                out.push_str(text);
            } else if let Some(text) = item["summary"].as_str() {
                out.push_str(text);
            }
        }
        if !out.is_empty() {
            return Some(out);
        }
    }
    None
}

fn responses_output(output: &Value) -> (String, String) {
    let mut content = String::new();
    let mut reasoning_parts: Vec<String> = Vec::new();
    let Some(items) = output.as_array() else {
        return (content, String::new());
    };
    for item in items {
        match item["type"].as_str().unwrap_or("") {
            "message" => {
                if let Some(parts) = item["content"].as_array() {
                    for part in parts {
                        let kind = part["type"].as_str().unwrap_or("output_text");
                        if (kind == "output_text" || kind == "text") && part["text"].is_string() {
                            content.push_str(part["text"].as_str().unwrap_or(""));
                        }
                    }
                } else if let Some(text) = item["content"].as_str() {
                    content.push_str(text);
                }
            }
            "reasoning" => {
                let mut text = String::new();
                for key in ["content", "summary"] {
                    if let Some(parts) = item[key].as_array() {
                        for part in parts {
                            if let Some(t) = part["text"].as_str() {
                                text.push_str(t);
                            } else if let Some(t) = part.as_str() {
                                text.push_str(t);
                            }
                        }
                    }
                    if !text.is_empty() {
                        break;
                    }
                }
                if !text.is_empty() {
                    reasoning_parts.push(text);
                }
            }
            _ => {}
        }
    }
    (content, reasoning_parts.join("\n\n"))
}

fn responses_error(response: &Value) -> Option<String> {
    match response.get("error") {
        Some(Value::Null) | None => {
            if response["status"].as_str() == Some("failed") {
                Some(response["incomplete_details"]["reason"].as_str().unwrap_or("failed").to_string())
            } else {
                None
            }
        }
        Some(Value::String(text)) => Some(text.clone()),
        Some(error) => Some(
            error["message"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| error.to_string()),
        ),
    }
}

fn gemini_chunk(value: &Value) -> Result<(String, String), String> {
    if let Some(error) = value.get("error").filter(|v| !v.is_null()) {
        let msg = error["message"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| error.to_string());
        return Err(msg);
    }
    let mut content = String::new();
    let mut reasoning = String::new();
    if let Some(candidates) = value["candidates"].as_array() {
        for candidate in candidates {
            if let Some(parts) = candidate["content"]["parts"].as_array() {
                for part in parts {
                    let Some(text) = part["text"].as_str() else {
                        continue;
                    };
                    if part["thought"].as_bool() == Some(true) {
                        reasoning.push_str(text);
                    } else {
                        content.push_str(text);
                    }
                }
            }
        }
    }
    if content.is_empty() && reasoning.is_empty() {
        if let Some(reason) = value["promptFeedback"]["blockReason"].as_str() {
            return Err(reason.to_string());
        }
    }
    Ok((content, reasoning))
}

fn process_sse_data(
    app: &AppHandle,
    plan: &GenerationPlan,
    data: &str,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<bool, String> {
    let Some(chunk) = parse_sse_data(plan.protocol, data, *got_content, *got_reasoning) else {
        return Ok(false);
    };
    search.add_all(app, &chunk.sources);
    if let Some(err) = chunk.error {
        return Err(provider_error(app, plan, &err));
    }
    if !chunk.reasoning.is_empty() {
        *got_reasoning = true;
        let _ = app.emit("ping:reasoning", &chunk.reasoning);
    }
    if !chunk.content.is_empty() {
        *got_content = true;
        search.stop(app);
        let _ = app.emit("ping:chunk", &chunk.content);
    }
    Ok(chunk.done)
}

// ---------- Non-streaming responses ----------

fn parse_non_stream(plan: &GenerationPlan, value: &Value) -> Result<(String, String), String> {
    match plan.protocol {
        Protocol::OpenaiCompat => {
            if let Some(message) = value["error"]["message"].as_str() {
                return Err(message.to_string());
            }
            if let Some(message) = value["error"].as_str() {
                return Err(message.to_string());
            }
            let message = &value["choices"][0]["message"];
            Ok((
                content_text(&message["content"]).unwrap_or_default(),
                reasoning_from_compat(message).unwrap_or_default(),
            ))
        }
        Protocol::OpenaiResponses => {
            if let Some(err) = responses_error(value) {
                return Err(err);
            }
            Ok(responses_output(&value["output"]))
        }
        Protocol::AnthropicNative => {
            if value["type"].as_str() == Some("error") {
                return Err(value["error"]["message"]
                    .as_str()
                    .map(String::from)
                    .unwrap_or_else(|| value["error"].to_string()));
            }
            let mut content = String::new();
            let mut reasoning = String::new();
            if let Some(blocks) = value["content"].as_array() {
                for block in blocks {
                    match block["type"].as_str().unwrap_or("") {
                        "text" => content.push_str(block["text"].as_str().unwrap_or("")),
                        "thinking" => reasoning.push_str(block["thinking"].as_str().unwrap_or("")),
                        _ => {}
                    }
                }
            }
            Ok((content, reasoning))
        }
        Protocol::GeminiNative => gemini_chunk(value),
        Protocol::CohereNative => {
            if value["type"].as_str() == Some("error") {
                return Err(value["error"]["message"]
                    .as_str()
                    .or_else(|| value["message"].as_str())
                    .map(String::from)
                    .unwrap_or_else(|| value.to_string()));
            }
            let mut content = String::new();
            let mut reasoning = String::new();
            if let Some(blocks) = value["message"]["content"].as_array() {
                for block in blocks {
                    match block["type"].as_str().unwrap_or("") {
                        "text" => content.push_str(block["text"].as_str().unwrap_or("")),
                        "thinking" => reasoning.push_str(block["thinking"].as_str().unwrap_or("")),
                        _ => {}
                    }
                }
            }
            Ok((content, reasoning))
        }
    }
}

fn non_stream_sources(plan: &GenerationPlan, value: &Value) -> Vec<(String, String)> {
    match plan.protocol {
        Protocol::OpenaiCompat => {
            let mut out = annotation_sources(&value["choices"][0]["message"]);
            out.extend(annotation_sources(value));
            out
        }
        Protocol::OpenaiResponses => {
            let mut out = responses_sources(&value["output"]);
            out.extend(annotation_sources(value));
            out
        }
        Protocol::AnthropicNative => anthropic_sources(value),
        Protocol::GeminiNative => gemini_sources(value),
        Protocol::CohereNative => {
            let mut out = annotation_sources(&value["message"]);
            out.extend(anthropic_sources(value));
            out
        }
    }
}

fn finish(
    app: &AppHandle,
    got_content: bool,
    got_reasoning: bool,
    search: &mut SearchState,
) -> Result<(), String> {
    search.stop(app);
    if got_content || got_reasoning {
        Ok(())
    } else {
        Err(tr(app, "error.empty", &[]))
    }
}

fn emit_non_stream(
    app: &AppHandle,
    plan: &GenerationPlan,
    value: &Value,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<(), String> {
    let (content, reasoning) =
        parse_non_stream(plan, value).map_err(|err| provider_error(app, plan, &err))?;
    search.add_all(app, &non_stream_sources(plan, value));
    if !reasoning.is_empty() {
        *got_reasoning = true;
        let _ = app.emit("ping:reasoning", reasoning);
    }
    if !content.is_empty() {
        *got_content = true;
        search.stop(app);
        let _ = app.emit("ping:chunk", content);
    }
    Ok(())
}

// ---------- Public entry point ----------

#[derive(Debug)]
enum SendError {
    Timeout,
    Network(reqwest::Error),
}

async fn send_with_timeout(
    request: reqwest::RequestBuilder,
    timeout: Duration,
) -> Result<reqwest::Response, SendError> {
    match tokio::time::timeout(timeout, request.send()).await {
        Ok(Ok(response)) => Ok(response),
        Ok(Err(err)) => Err(SendError::Network(err)),
        Err(_) => Err(SendError::Timeout),
    }
}

async fn read_text_with_timeout(
    response: reqwest::Response,
    timeout: Duration,
) -> Result<String, SendError> {
    match tokio::time::timeout(timeout, response.text()).await {
        Ok(Ok(text)) => Ok(text),
        Ok(Err(err)) => Err(SendError::Network(err)),
        Err(_) => Err(SendError::Timeout),
    }
}

async fn run_external_search(
    app: &AppHandle,
    client: &reqwest::Client,
    plan: &GenerationPlan,
    messages: &mut Vec<Value>,
    search: &mut SearchState,
    generation: u64,
) -> Result<bool, String> {
    let query = last_user_text(messages);
    if query.is_empty() {
        return Ok(true);
    }
    let engine = plan.search_engine.label();
    let query_line = tr(app, "search.log_query", &[("query", &query)]);
    search.log_line(app, &query_line);
    let engine_line = tr(app, "search.log_engine", &[("engine", engine)]);
    search.log_line(app, &engine_line);
    if plan.search_key.trim().is_empty() {
        return Err(tr(app, "error.search_key_missing", &[("engine", engine)]));
    }
    let results = match search::external_search(client, plan.search_engine, &plan.search_key, &query)
        .await
    {
        Ok(results) => results,
        Err(err) => {
            let err = redacted(plan, &err.to_string());
            if current_gen(app) != generation {
                return Ok(false);
            }
            let line = tr(app, "search.log_error", &[("err", &err)]);
            search.log_line(app, &line);
            return Err(tr(
                app,
                "error.search_failed",
                &[("engine", engine), ("err", &err)],
            ));
        }
    };
    if current_gen(app) != generation {
        return Ok(false);
    }
    search.add_results(app, &results);
    for (index, result) in results.iter().take(MAX_SOURCES).enumerate() {
        let title = if result.title.trim().is_empty() {
            result.url.as_str()
        } else {
            result.title.trim()
        };
        let line = tr(
            app,
            "search.log_source",
            &[
                ("index", &(index + 1).to_string()),
                ("title", title),
                ("url", &result.url),
            ],
        );
        search.log_line(app, &line);
    }
    apply_search_context(messages, &query, &results);
    Ok(true)
}

// OpenRouter serves multimodal content through its Responses API; /chat/completions
// fails upstream for many vision models (provider error 503).
fn apply_openrouter_multimodal_override(plan: &mut GenerationPlan, messages: &[Value]) {
    let has_attachments = messages.iter().any(|message| message["content"].is_array());
    if has_attachments
        && plan.flavor == PresetFlavor::OpenRouter
        && plan.protocol == Protocol::OpenaiCompat
    {
        let base = plan
            .url
            .trim_end_matches("/chat/completions")
            .to_string();
        plan.protocol = Protocol::OpenaiResponses;
        plan.url = format!("{base}/responses");
        plan.url_non_stream = plan.url.clone();
    }
}

pub(crate) async fn stream_chat(
    app: &AppHandle,
    mut plan: GenerationPlan,
    mut messages: Vec<Value>,
    generation: u64,
) -> Result<(), String> {
    validate_attachments(app, &plan, &messages)?;
    extract_file_attachments(app, &plan, &mut messages)?;
    apply_openrouter_multimodal_override(&mut plan, &messages);
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let mut search = SearchGuard::new(app, generation);
    if plan.effective_web_search {
        search.start(app);
        let line = tr(app, "search.log_searching", &[]);
        search.log(app, &line);
        if plan.search_engine.is_external() {
            let proceed = match run_external_search(
                app,
                &client,
                &plan,
                &mut messages,
                &mut search,
                generation,
            )
            .await
            {
                Ok(proceed) => proceed,
                Err(err) => {
                    search.stop(app);
                    return Err(err);
                }
            };
            if !proceed {
                search.stop(app);
                return Ok(());
            }
        }
    }
    let (url, body) = build_request(&plan, &messages);

    let request = client
        .post(&url)
        .headers(plan.headers.clone())
        .json(&body);
    let response = match send_with_timeout(request, IDLE_TIMEOUT).await {
        Ok(response) => response,
        Err(SendError::Timeout) => return Err(tr(app, "error.timeout", &[])),
        Err(SendError::Network(err)) => {
            let err = redacted(&plan, &err.to_string());
            return Err(tr(app, "error.network", &[("err", &err)]));
        }
    };

    if !response.status().is_success() {
        let status = response.status().to_string();
        let text = response.text().await.unwrap_or_default();
        let err = redacted(&plan, &error_message(&text));
        return Err(tr(
            app,
            "error.provider_status",
            &[
                ("provider", plan.provider_name.as_str()),
                ("status", &status),
                ("err", &err),
            ],
        ));
    }

    let is_sse = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("event-stream"));
    let mut got_content = false;
    let mut got_reasoning = false;

    if !plan.supports_streaming || !is_sse {
        let text = match read_text_with_timeout(response, BODY_TIMEOUT).await {
            Ok(text) => text,
            Err(SendError::Timeout) => return Err(tr(app, "error.timeout", &[])),
            Err(SendError::Network(err)) => {
                let err = redacted(&plan, &err.to_string());
                return Err(tr(app, "error.network", &[("err", &err)]));
            }
        };
        if current_gen(app) != generation {
            return Ok(());
        }
        let value: Value = serde_json::from_str(&text).map_err(|_| {
            let err: String = text.chars().take(400).collect();
            provider_error(app, &plan, &err)
        })?;
        emit_non_stream(
            app,
            &plan,
            &value,
            &mut got_content,
            &mut got_reasoning,
            &mut search,
        )?;
        return finish(app, got_content, got_reasoning, &mut search);
    }

    let mut stream = response.bytes_stream();
    // Keep raw bytes: a network chunk may split a multi-byte UTF-8 character, while '\n' never does.
    let mut decoder = SseDecoder::default();
    let mut hint_at = Some(tokio::time::Instant::now() + HINT_DELAY);
    let mut idle_at = tokio::time::Instant::now() + IDLE_TIMEOUT;

    loop {
        tokio::select! {
            chunk = stream.next() => {
                let Some(chunk) = chunk else { break };
                if current_gen(app) != generation {
                    return Ok(());
                }
                idle_at = tokio::time::Instant::now() + IDLE_TIMEOUT;
                let bytes = chunk.map_err(|e| {
                    let err = redacted(&plan, &e.to_string());
                    tr(app, "error.network", &[("err", &err)])
                })?;

                for data in decoder.push(&bytes) {
                    if current_gen(app) != generation {
                        return Ok(());
                    }
                    if process_sse_data(
                        app,
                        &plan,
                        &data,
                        &mut got_content,
                        &mut got_reasoning,
                        &mut search,
                    )? {
                        return finish(app, got_content, got_reasoning, &mut search);
                    }
                }
            }
            _ = tokio::time::sleep_until(idle_at) => {
                return Err(tr(app, "error.timeout", &[]));
            }
            _ = tokio::time::sleep_until(hint_at.unwrap_or(idle_at)),
                if hint_at.is_some() && !got_content && !got_reasoning && !search.active =>
            {
                hint_at = None;
                let _ = app.emit("ping:status", tr(app, "status.thinking", &[]));
            }
        }
    }
    for data in decoder.finish() {
        if current_gen(app) != generation {
            return Ok(());
        }
        if process_sse_data(
            app,
            &plan,
            &data,
            &mut got_content,
            &mut got_reasoning,
            &mut search,
        )? {
            return finish(app, got_content, got_reasoning, &mut search);
        }
    }
    finish(app, got_content, got_reasoning, &mut search)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderMap;

    fn plan(
        protocol: Protocol,
        flavor: PresetFlavor,
        model: &str,
        reasoning_level: ReasoningLevel,
        effective_web_search: bool,
        max_output_tokens: Option<u64>,
    ) -> GenerationPlan {
        GenerationPlan {
            provider_name: "Test".into(),
            flavor,
            protocol,
            url: "https://example.test/stream".into(),
            url_non_stream: "https://example.test/stream".into(),
            headers: HeaderMap::new(),
            model: model.into(),
            system_prompt: "Be brief.".into(),
            max_output_tokens,
            supports_streaming: true,
            supports_reasoning: true,
            reasoning_level,
            suppress_unverified_reasoning: false,
            effective_web_search,
            search_engine: ResolvedEngine::Native,
            provider_key: String::new(),
            search_key: String::new(),
            capabilities: Default::default(),
        }
    }

    #[test]
    fn openrouter_attachments_use_responses_api() {
        let mut openrouter = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::OpenRouter,
            "qwen/qwen3-vl",
            ReasoningLevel::Off,
            false,
            None,
        );
        openrouter.url = "https://openrouter.ai/api/v1/chat/completions".into();
        openrouter.url_non_stream = openrouter.url.clone();
        let messages = vec![json!({
            "role": "user",
            "content": [
                { "type": "text", "text": "Look" },
                { "type": "image", "mime": "image/png", "name": "a.png", "data": "data:image/png;base64,AAAA" },
                { "type": "video", "mime": "video/mp4", "name": "v.mp4", "data": "data:video/mp4;base64,BBBB" },
                { "type": "audio", "mime": "audio/wav", "name": "a.wav", "data": "data:audio/wav;base64,CCCC" },
                { "type": "file", "mime": "application/pdf", "name": "d.pdf", "data": "data:application/pdf;base64,DDDD" }
            ]
        })];
        apply_openrouter_multimodal_override(&mut openrouter, &messages);
        assert_eq!(openrouter.protocol, Protocol::OpenaiResponses);
        let (url, body) = build_request(&openrouter, &messages);
        assert_eq!(url, "https://openrouter.ai/api/v1/responses");
        assert_eq!(body["stream"], true);
        let parts = body["input"][1]["content"].as_array().unwrap();
        assert_eq!(parts[0]["type"], "input_text");
        assert_eq!(parts[1]["type"], "input_image");
        assert_eq!(parts[1]["image_url"], "data:image/png;base64,AAAA");
        assert_eq!(parts[2]["type"], "input_video");
        assert_eq!(parts[2]["video_url"], "data:video/mp4;base64,BBBB");
        assert_eq!(parts[3]["type"], "input_audio");
        assert_eq!(parts[4]["type"], "input_file");
        assert_eq!(parts[4]["filename"], "d.pdf");
        assert_eq!(parts[4]["file_data"], "data:application/pdf;base64,DDDD");
        assert!(body.get("tools").is_none());

        let mut text_only = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::OpenRouter,
            "qwen/qwen3-vl",
            ReasoningLevel::Off,
            false,
            None,
        );
        text_only.url = "https://openrouter.ai/api/v1/chat/completions".into();
        text_only.url_non_stream = text_only.url.clone();
        let text_messages = vec![json!({ "role": "user", "content": "Hi" })];
        apply_openrouter_multimodal_override(&mut text_only, &text_messages);
        assert_eq!(text_only.protocol, Protocol::OpenaiCompat);
        assert_eq!(text_only.url, "https://openrouter.ai/api/v1/chat/completions");
    }

    #[test]
    fn external_engine_injects_context_without_native_search_params() {
        let mut plan = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::OpenRouter,
            "openai/gpt-4o-mini",
            ReasoningLevel::Off,
            true,
            None,
        );
        plan.search_engine = ResolvedEngine::Parallel;
        plan.search_key = "key".into();
        let results = vec![SearchResult {
            url: "https://a.example/x".into(),
            title: "Example A".into(),
            snippet: "Useful fact".into(),
        }];
        let mut messages = vec![json!({ "role": "user", "content": "What is new?" })];
        apply_search_context(&mut messages, "What is new?", &results);
        let body = openai_compat_body(&plan, &messages);
        assert!(body.get("plugins").is_none());
        assert!(body.get("tools").is_none());
        assert!(body.get("web_search_options").is_none());
        let context = body["messages"][1]["content"].as_str().unwrap();
        assert!(context.contains("[1] Example A"));
        assert!(context.contains("https://a.example/x"));
        assert!(context.contains("Useful fact"));
        assert_eq!(body["messages"][2]["role"], "user");
    }

    #[test]
    fn external_engine_omits_native_tools_in_every_protocol() {
        let cases = [
            (Protocol::OpenaiResponses, PresetFlavor::OpenAi, "gpt-5"),
            (Protocol::AnthropicNative, PresetFlavor::Anthropic, "claude-sonnet-4-5"),
            (Protocol::GeminiNative, PresetFlavor::Gemini, "gemini-2.5-flash"),
            (Protocol::CohereNative, PresetFlavor::Cohere, "command-a"),
        ];
        let results = vec![SearchResult {
            url: "https://a.example/x".into(),
            title: "Example A".into(),
            snippet: "Useful fact".into(),
        }];
        for (protocol, flavor, model) in cases {
            let mut plan = plan(protocol, flavor, model, ReasoningLevel::Off, true, None);
            plan.search_engine = ResolvedEngine::Exa;
            let mut messages = vec![json!({ "role": "user", "content": "Hi" })];
            apply_search_context(&mut messages, "Hi", &results);
            let body = match protocol {
                Protocol::OpenaiResponses => responses_body(&plan, &messages),
                Protocol::AnthropicNative => anthropic_body(&plan, &messages),
                Protocol::GeminiNative => gemini_body(&plan, &messages),
                Protocol::CohereNative => cohere_body(&plan, &messages),
                Protocol::OpenaiCompat => unreachable!(),
            };
            assert!(body.get("tools").is_none(), "{protocol:?} must not send native search");
            let text = body.to_string();
            assert!(text.contains("https://a.example/x"), "{protocol:?} lost search context");
        }
    }

    #[test]
    fn openrouter_compat_body_carries_search_plugin_and_effort() {
        let plan = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::OpenRouter,
            "openai/gpt-5",
            ReasoningLevel::High,
            true,
            Some(1000),
        );
        let body = openai_compat_body(&plan, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["model"], "openai/gpt-5");
        assert_eq!(body["max_tokens"], 1000);
        assert_eq!(body["plugins"][0]["id"], "web");
        assert_eq!(body["reasoning"]["effort"], "high");
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][1]["role"], "user");
    }

    #[test]
    fn deepseek_default_sends_no_effort_and_disabled_sends_none() {
        let default_plan = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::DeepSeek,
            "deepseek-flash",
            ReasoningLevel::Off,
            true,
            None,
        );
        let body = openai_compat_body(&default_plan, &[json!({ "role": "user", "content": "Hi" })]);
        assert!(body.get("reasoning_effort").is_none());
        assert_eq!(body["tools"][0]["type"], "deepseek_web_search");
        assert!(body.get("web_search_options").is_none());

        let disabled = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::DeepSeek,
            "deepseek-flash",
            ReasoningLevel::Disabled,
            false,
            None,
        );
        let body = openai_compat_body(&disabled, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["reasoning_effort"], "none");
    }

    #[test]
    fn local_generic_model_omits_unverified_reasoning_effort() {
        let mut local = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::Generic,
            "qwen3:8b",
            ReasoningLevel::Low,
            false,
            None,
        );
        local.suppress_unverified_reasoning = true;
        let messages = [json!({ "role": "user", "content": "Hi" })];
        let body = openai_compat_body(&local, &messages);
        assert!(body.get("reasoning_effort").is_none());
        assert!(body.get("reasoning").is_none());

        local.capabilities.reasoning_levels = vec!["low".into(), "high".into()];
        let body = openai_compat_body(&local, &messages);
        assert_eq!(body["reasoning_effort"], "low");
    }

    #[test]
    fn disabled_level_maps_per_protocol() {
        let openrouter = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::OpenRouter,
            "qwen/qwen3-vl",
            ReasoningLevel::Disabled,
            false,
            None,
        );
        let body = openai_compat_body(&openrouter, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["reasoning"]["effort"], "none");

        let responses = plan(
            Protocol::OpenaiResponses,
            PresetFlavor::OpenAi,
            "gpt-5",
            ReasoningLevel::Disabled,
            false,
            None,
        );
        let body = responses_body(&responses, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["reasoning"]["effort"], "none");

        let gemini = plan(
            Protocol::GeminiNative,
            PresetFlavor::Gemini,
            "gemini-2.5-flash",
            ReasoningLevel::Disabled,
            false,
            None,
        );
        let body = gemini_body(&gemini, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["generationConfig"]["thinkingConfig"]["thinkingBudget"], 0);

        let anthropic = plan(
            Protocol::AnthropicNative,
            PresetFlavor::Anthropic,
            "claude-sonnet-4-5",
            ReasoningLevel::Disabled,
            false,
            None,
        );
        let body = anthropic_body(&anthropic, &[json!({ "role": "user", "content": "Hi" })]);
        assert!(body.get("thinking").is_none());
    }

    #[test]
    fn responses_body_uses_protocol_specific_effort_and_tool() {
        let openai = plan(
            Protocol::OpenaiResponses,
            PresetFlavor::OpenAi,
            "gpt-5",
            ReasoningLevel::Medium,
            true,
            Some(1200),
        );
        let body = responses_body(&openai, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["reasoning"]["effort"], "medium");
        assert_eq!(body["tools"][0]["type"], "web_search");
        assert_eq!(body["max_output_tokens"], 1200);
        assert_eq!(body["input"][0]["role"], "system");

        let perplexity = plan(
            Protocol::OpenaiResponses,
            PresetFlavor::Perplexity,
            "sonar",
            ReasoningLevel::Low,
            true,
            None,
        );
        let body = responses_body(&perplexity, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["effort"], "low");
        assert!(body.get("reasoning").is_none());
        assert_eq!(body["tools"][0]["type"], "web_search");
    }

    #[test]
    fn anthropic_switches_between_manual_budget_and_adaptive_thinking() {
        let manual = plan(
            Protocol::AnthropicNative,
            PresetFlavor::Anthropic,
            "claude-sonnet-4-5-20250929",
            ReasoningLevel::High,
            true,
            None,
        );
        let body = anthropic_body(&manual, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["thinking"]["type"], "enabled");
        assert_eq!(body["thinking"]["budget_tokens"], 8192);
        assert!(body["max_tokens"].as_u64().unwrap() > 8192);
        assert_eq!(body["tools"][0]["type"], "web_search_20250305");
        assert_eq!(body["system"], "Be brief.");

        let adaptive = plan(
            Protocol::AnthropicNative,
            PresetFlavor::Anthropic,
            "claude-sonnet-4-6",
            ReasoningLevel::High,
            false,
            None,
        );
        let body = anthropic_body(&adaptive, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["thinking"]["type"], "adaptive");
        assert_eq!(body["output_config"]["effort"], "high");
        assert!(body.get("tools").is_none());
    }

    #[test]
    fn gemini_uses_budget_for_25_and_level_for_newer_models() {
        let older = plan(
            Protocol::GeminiNative,
            PresetFlavor::Gemini,
            "gemini-2.5-flash",
            ReasoningLevel::Medium,
            true,
            None,
        );
        let body = gemini_body(&older, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["generationConfig"]["thinkingConfig"]["thinkingBudget"], 4096);
        assert_eq!(body["generationConfig"]["thinkingConfig"]["includeThoughts"], true);
        assert_eq!(body["tools"][0]["google_search"], json!({}));

        let newer = plan(
            Protocol::GeminiNative,
            PresetFlavor::Gemini,
            "gemini-3-pro",
            ReasoningLevel::Medium,
            false,
            None,
        );
        let body = gemini_body(&newer, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["generationConfig"]["thinkingConfig"]["thinkingLevel"], "high");
        assert!(body.get("tools").is_none());
    }

    #[test]
    fn cohere_thinking_can_be_disabled_or_budgeted() {
        let default_plan = plan(
            Protocol::CohereNative,
            PresetFlavor::Cohere,
            "command-a-reasoning",
            ReasoningLevel::Off,
            false,
            None,
        );
        let body = cohere_body(&default_plan, &[json!({ "role": "user", "content": "Hi" })]);
        assert!(body.get("thinking").is_none());

        let disabled = plan(
            Protocol::CohereNative,
            PresetFlavor::Cohere,
            "command-a-reasoning",
            ReasoningLevel::Disabled,
            false,
            None,
        );
        let body = cohere_body(&disabled, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["thinking"]["type"], "disabled");

        let high = plan(
            Protocol::CohereNative,
            PresetFlavor::Cohere,
            "command-a-reasoning",
            ReasoningLevel::High,
            false,
            Some(16384),
        );
        let body = cohere_body(&high, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["thinking"]["type"], "enabled");
        assert_eq!(body["thinking"]["token_budget"], 8192);
        assert_eq!(body["max_tokens"], 16384);
    }

    #[test]
    fn attachment_parts_convert_per_protocol() {
        let messages = vec![json!({
            "role": "user",
            "content": [
                { "type": "text", "text": "Look" },
                { "type": "image", "mime": "image/png", "name": "a.png", "data": "data:image/png;base64,AAAA" },
                { "type": "file", "mime": "application/pdf", "name": "doc.pdf", "data": "data:application/pdf;base64,BBBB" },
                { "type": "audio", "mime": "audio/mpeg", "name": "v.mp3", "data": "data:audio/mpeg;base64,CCCC" }
            ]
        })];

        let compat = plan(Protocol::OpenaiCompat, PresetFlavor::OpenAi, "gpt-4o", ReasoningLevel::Off, false, None);
        let body = openai_compat_body(&compat, &messages);
        let parts = body["messages"][1]["content"].as_array().unwrap();
        assert_eq!(parts[0]["type"], "text");
        assert_eq!(parts[1]["type"], "image_url");
        assert_eq!(parts[1]["image_url"]["url"], "data:image/png;base64,AAAA");
        assert_eq!(parts[2]["type"], "file");
        assert_eq!(parts[2]["file"]["filename"], "doc.pdf");
        assert_eq!(parts[3]["type"], "input_audio");
        assert_eq!(parts[3]["input_audio"]["format"], "mp3");

        let responses = plan(Protocol::OpenaiResponses, PresetFlavor::OpenAi, "gpt-5", ReasoningLevel::Off, false, None);
        let body = responses_body(&responses, &messages);
        let parts = body["input"][1]["content"].as_array().unwrap();
        assert_eq!(parts[0]["type"], "input_text");
        assert_eq!(parts[1]["type"], "input_image");
        assert_eq!(parts[1]["image_url"], "data:image/png;base64,AAAA");
        assert_eq!(parts[2]["type"], "input_file");
        assert_eq!(parts[2]["file_data"], "data:application/pdf;base64,BBBB");
        assert_eq!(parts[3]["type"], "input_audio");

        let anthropic = plan(Protocol::AnthropicNative, PresetFlavor::Anthropic, "claude-sonnet-4-5", ReasoningLevel::Off, false, None);
        let body = anthropic_body(&anthropic, &messages);
        let parts = body["messages"][0]["content"].as_array().unwrap();
        assert_eq!(parts[1]["type"], "image");
        assert_eq!(parts[1]["source"]["media_type"], "image/png");
        assert_eq!(parts[1]["source"]["data"], "AAAA");
        assert_eq!(parts[2]["type"], "document");
        assert_eq!(parts[2]["source"]["media_type"], "application/pdf");

        let gemini = plan(Protocol::GeminiNative, PresetFlavor::Gemini, "gemini-2.5-flash", ReasoningLevel::Off, false, None);
        let body = gemini_body(&gemini, &messages);
        let parts = body["contents"][0]["parts"].as_array().unwrap();
        assert_eq!(parts[0]["text"], "Look");
        assert_eq!(parts[1]["inline_data"]["mime_type"], "image/png");
        assert_eq!(parts[1]["inline_data"]["data"], "AAAA");
        assert_eq!(parts[3]["inline_data"]["mime_type"], "audio/mpeg");

        let cohere = plan(Protocol::CohereNative, PresetFlavor::Cohere, "command-a", ReasoningLevel::Off, false, None);
        let body = cohere_body(&cohere, &messages);
        let parts = body["messages"][1]["content"].as_array().unwrap();
        assert_eq!(parts[1]["type"], "image_url");
        assert_eq!(parts[1]["image_url"]["url"], "data:image/png;base64,AAAA");
    }

    #[test]
    fn attachment_validation_rejects_bad_data_and_overrides() {
        assert!(parse_attachment(&json!({ "type": "image", "data": "not base64!!" })).is_none());
        assert!(parse_attachment(&json!({ "type": "image", "data": "data:image/png;base64,AAAA" })).is_some());
        let bare = json!({ "type": "image", "data": "AAAA" });
        let parsed = parse_attachment(&bare).unwrap();
        assert_eq!(parsed.mime, "application/octet-stream");
        assert_eq!(parsed.data_url, "data:application/octet-stream;base64,AAAA");
        let anthropic = plan(Protocol::AnthropicNative, PresetFlavor::Anthropic, "claude-sonnet-4-5", ReasoningLevel::Off, false, None);
        assert!(protocol_supports(&anthropic, AttachmentKind::File, "application/pdf"));
        assert!(!protocol_supports(&anthropic, AttachmentKind::File, "text/plain"));
        let cohere = plan(Protocol::CohereNative, PresetFlavor::Cohere, "command-a", ReasoningLevel::Off, false, None);
        assert!(!protocol_supports(&cohere, AttachmentKind::Audio, "audio/wav"));
        let responses = plan(Protocol::OpenaiResponses, PresetFlavor::OpenAi, "gpt-5", ReasoningLevel::Off, false, None);
        assert!(!protocol_supports(&responses, AttachmentKind::Video, "video/mp4"));
        let openrouter = plan(Protocol::OpenaiResponses, PresetFlavor::OpenRouter, "qwen/qwen3-vl", ReasoningLevel::Off, false, None);
        assert!(protocol_supports(&openrouter, AttachmentKind::Video, "video/mp4"));
        let caps = ModelCapabilities { supports_images: false, ..Default::default() };
        assert!(!AttachmentKind::Image.supported_by(&caps));
    }

    #[test]
    fn native_pdf_requires_model_and_protocol_file_support() {
        let mut anthropic = plan(Protocol::AnthropicNative, PresetFlavor::Anthropic, "claude-sonnet-4-5", ReasoningLevel::Off, false, None);
        anthropic.capabilities.supports_files = true;
        assert!(native_pdf(&anthropic, "application/pdf"));
        assert!(!native_pdf(&anthropic, "text/plain"));
        let mut cohere = plan(Protocol::CohereNative, PresetFlavor::Cohere, "command-a", ReasoningLevel::Off, false, None);
        cohere.capabilities.supports_files = true;
        assert!(!native_pdf(&cohere, "application/pdf"));
        let mut compat = plan(Protocol::OpenaiCompat, PresetFlavor::Generic, "model", ReasoningLevel::Off, false, None);
        assert!(!native_pdf(&compat, "application/pdf"));
        compat.capabilities.supports_files = true;
        assert!(native_pdf(&compat, "application/pdf"));
    }

    #[test]
    fn extracts_sources_from_protocol_payloads() {
        let compat = json!({
            "annotations": [{ "type": "url_citation", "url_citation": { "url": "https://a.example/x", "title": "A" } }],
            "citations": ["https://b.example/"],
            "search_results": [{ "url": "https://c.example/", "title": "C" }]
        });
        let sources = annotation_sources(&compat);
        assert_eq!(sources[0], ("https://a.example/x".into(), "A".into()));
        assert_eq!(sources[1], ("https://b.example/".into(), String::new()));
        assert_eq!(sources[2], ("https://c.example/".into(), "C".into()));

        let responses = json!([
            { "type": "search_results", "results": [{ "url": "https://d.example/", "title": "D" }] },
            { "type": "message", "content": [{ "type": "output_text", "annotations": [{ "type": "url_citation", "url": "https://e.example/", "title": "E" }] }] }
        ]);
        let sources = responses_sources(&responses);
        assert_eq!(sources, vec![
            ("https://d.example/".to_string(), "D".to_string()),
            ("https://e.example/".to_string(), "E".to_string()),
        ]);

        let anthropic = json!({
            "content": [
                { "type": "web_search_tool_result", "content": [{ "type": "web_search_result", "url": "https://f.example/", "title": "F" }] },
                { "type": "text", "citations": [{ "type": "web_search_result_location", "url": "https://g.example/", "title": "G" }] }
            ]
        });
        assert_eq!(anthropic_sources(&anthropic).len(), 2);

        let gemini = json!({
            "candidates": [{ "groundingMetadata": { "groundingChunks": [{ "web": { "uri": "https://h.example/", "title": "H" } }] } }]
        });
        assert_eq!(gemini_sources(&gemini), vec![("https://h.example/".to_string(), "H".to_string())]);
    }

    #[test]
    fn responses_output_collects_text_and_reasoning() {
        let output = json!([
            { "type": "reasoning", "summary": [{ "type": "summary_text", "text": "Plan" }] },
            { "type": "message", "role": "assistant", "content": [{ "type": "output_text", "text": "Answer" }] }
        ]);
        let (content, reasoning) = responses_output(&output);
        assert_eq!(content, "Answer");
        assert_eq!(reasoning, "Plan");
    }

    #[test]
    fn sse_decoder_handles_utf8_splits_multiline_and_missing_separators() {
        let raw = "data: {\"text\":\"привет\"}\r\n\r\n: keepalive\n\ndata: {\"a\":\ndata: 1}\n\n";
        let mut decoder = SseDecoder::default();
        let mut events = Vec::new();
        for chunk in raw.as_bytes().chunks(2) {
            events.extend(decoder.push(chunk));
        }
        events.extend(decoder.finish());
        assert_eq!(events, vec!["{\"text\":\"привет\"}", "{\"a\":\n1}"]);

        let mut decoder = SseDecoder::default();
        let mut events = decoder.push(b"data: {\"n\":1}\ndata: {\"n\":2}\n");
        events.extend(decoder.finish());
        assert_eq!(events, vec!["{\"n\":1}", "{\"n\":2}"]);

        let mut decoder = SseDecoder::default();
        let mut events = decoder.push(b"data: [DONE]");
        events.extend(decoder.finish());
        assert_eq!(events, vec!["[DONE]"]);
    }

    #[test]
    fn parse_sse_data_covers_protocol_events_and_errors() {
        let compat = parse_sse_data(
            Protocol::OpenaiCompat,
            r#"{"choices":[{"delta":{"content":"Hi","reasoning":"why","annotations":[{"url_citation":{"url":"https://a.example/","title":"A"}}]}}]}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(compat.content, "Hi");
        assert_eq!(compat.reasoning, "why");
        assert_eq!(compat.sources, vec![("https://a.example/".into(), "A".into())]);
        assert!(!compat.done);
        assert!(compat.error.is_none());
        let compat_err =
            parse_sse_data(Protocol::OpenaiCompat, r#"{"error":{"message":"bad key"}}"#, false, false)
                .unwrap();
        assert_eq!(compat_err.error.as_deref(), Some("bad key"));
        let plain_err =
            parse_sse_data(Protocol::OpenaiCompat, r#"{"error":"plain"}"#, false, false).unwrap();
        assert_eq!(plain_err.error.as_deref(), Some("plain"));

        let done_text = parse_sse_data(
            Protocol::OpenaiResponses,
            r#"{"type":"response.output_text.done","text":"final"}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(done_text.content, "final");
        let dup_text = parse_sse_data(
            Protocol::OpenaiResponses,
            r#"{"type":"response.output_text.done","text":"final"}"#,
            true,
            false,
        )
        .unwrap();
        assert_eq!(dup_text.content, "");
        let completed = parse_sse_data(
            Protocol::OpenaiResponses,
            r#"{"type":"response.completed","response":{"output":[{"type":"message","content":[{"type":"output_text","text":"fallback"}]},{"type":"search_results","results":[{"url":"https://r.example/","title":"R"}]}]}}"#,
            false,
            false,
        )
        .unwrap();
        assert!(completed.done);
        assert_eq!(completed.content, "fallback");
        assert_eq!(completed.sources, vec![("https://r.example/".into(), "R".into())]);
        let failed = parse_sse_data(
            Protocol::OpenaiResponses,
            r#"{"type":"response.failed","response":{"status":"failed","incomplete_details":{"reason":"server_error"}}}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(failed.error.as_deref(), Some("server_error"));
        assert!(failed.done);
        let responses_error = parse_sse_data(
            Protocol::OpenaiResponses,
            r#"{"type":"error","message":"boom"}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(responses_error.error.as_deref(), Some("boom"));

        let anthropic = parse_sse_data(
            Protocol::AnthropicNative,
            r#"{"type":"content_block_delta","delta":{"type":"text_delta","text":"Hello"}}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(anthropic.content, "Hello");
        let thinking = parse_sse_data(
            Protocol::AnthropicNative,
            r#"{"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"hmm"}}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(thinking.reasoning, "hmm");
        let citation = parse_sse_data(
            Protocol::AnthropicNative,
            r#"{"type":"content_block_delta","delta":{"type":"citations_delta","citation":{"url":"https://c.example/","title":"C"}}}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(citation.sources, vec![("https://c.example/".into(), "C".into())]);
        let stop =
            parse_sse_data(Protocol::AnthropicNative, r#"{"type":"message_stop"}"#, false, false)
                .unwrap();
        assert!(stop.done);
        let anthropic_err = parse_sse_data(
            Protocol::AnthropicNative,
            r#"{"type":"error","error":{"message":"overloaded"}}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(anthropic_err.error.as_deref(), Some("overloaded"));

        let gemini = parse_sse_data(
            Protocol::GeminiNative,
            r#"{"candidates":[{"content":{"parts":[{"text":"Hi"},{"text":"plan","thought":true}]},"groundingMetadata":{"groundingChunks":[{"web":{"uri":"https://g.example/","title":"G"}}]}}]}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(gemini.content, "Hi");
        assert_eq!(gemini.reasoning, "plan");
        assert_eq!(gemini.sources, vec![("https://g.example/".into(), "G".into())]);
        let gemini_err =
            parse_sse_data(Protocol::GeminiNative, r#"{"error":{"message":"quota"}}"#, false, false)
                .unwrap();
        assert_eq!(gemini_err.error.as_deref(), Some("quota"));

        let cohere = parse_sse_data(
            Protocol::CohereNative,
            r#"{"type":"content-delta","delta":{"message":{"content":{"text":"Hey","thinking":"reason"}}}}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(cohere.content, "Hey");
        assert_eq!(cohere.reasoning, "reason");
        let cohere_done =
            parse_sse_data(Protocol::CohereNative, r#"{"type":"message-end"}"#, false, false)
                .unwrap();
        assert!(cohere_done.done);
        let cohere_err = parse_sse_data(
            Protocol::CohereNative,
            r#"{"type":"error","message":"nope"}"#,
            false,
            false,
        )
        .unwrap();
        assert_eq!(cohere_err.error.as_deref(), Some("nope"));

        let ping = parse_sse_data(Protocol::OpenaiCompat, r#"{"type":"ping"}"#, false, false)
            .unwrap();
        assert!(ping.content.is_empty() && ping.reasoning.is_empty());
        assert!(parse_sse_data(Protocol::OpenaiCompat, "{not json", false, false).is_none());
        let done = parse_sse_data(Protocol::OpenaiCompat, "[DONE]", false, false).unwrap();
        assert!(done.done);
    }

    #[tokio::test]
    async fn header_and_body_timeouts_fail_fast() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let hold = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            std::thread::sleep(Duration::from_millis(400));
            drop(stream);
        });
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        let result = send_with_timeout(
            client.get(format!("http://{addr}/hang")),
            Duration::from_millis(80),
        )
        .await;
        assert!(matches!(result, Err(SendError::Timeout)));
        hold.join().unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let hold = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 50\r\n\r\npartial");
            let _ = stream.flush();
            std::thread::sleep(Duration::from_millis(400));
        });
        let response =
            send_with_timeout(client.get(format!("http://{addr}/slow")), Duration::from_secs(2))
                .await
                .unwrap();
        let result = read_text_with_timeout(response, Duration::from_millis(80)).await;
        assert!(matches!(result, Err(SendError::Timeout)));
        hold.join().unwrap();
    }

    #[tokio::test]
    async fn connection_failure_maps_to_network_error() {
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(1))
            .build()
            .unwrap();
        let result = send_with_timeout(
            client.get(format!("http://{addr}/")),
            Duration::from_secs(1),
        )
        .await;
        assert!(matches!(result, Err(SendError::Network(_))));
    }
}

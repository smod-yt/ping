use std::{collections::HashSet, time::Duration};

use futures_util::StreamExt;
use reqwest::Url;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

use super::providers::{GenerationPlan, PresetFlavor, Protocol, ReasoningLevel};
use super::{current_gen, tr, HINT_DELAY, IDLE_TIMEOUT};

fn provider_error(app: &AppHandle, plan: &GenerationPlan, err: &str) -> String {
    tr(
        app,
        "error.provider",
        &[("provider", plan.provider_name.as_str()), ("err", err)],
    )
}

fn error_message(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value["error"]["message"]
                .as_str()
                .or_else(|| value["message"].as_str())
                .map(String::from)
        })
        .unwrap_or_else(|| body.chars().take(400).collect())
}

const MAX_SOURCES: usize = 20;

#[derive(Clone, Serialize)]
struct SearchSource {
    url: String,
    title: String,
}

#[derive(Default)]
struct SearchState {
    active: bool,
    items: Vec<SearchSource>,
    seen: HashSet<String>,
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

    fn add(&mut self, url: &str, title: Option<&str>) -> bool {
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
        self.seen.insert(url.to_string());
        self.items.push(SearchSource {
            url: url.to_string(),
            title,
        });
        true
    }

    fn add_all(&mut self, app: &AppHandle, items: &[(String, String)]) {
        let mut changed = false;
        for (url, title) in items {
            changed |= self.add(url, Some(title));
        }
        if changed {
            let _ = app.emit("ping:sources", &self.items);
        }
    }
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

fn message_content(message: &Value) -> Value {
    match &message["content"] {
        Value::String(text) => json!(text),
        Value::Array(_) => message["content"].clone(),
        _ => json!(content_text(&message["content"]).unwrap_or_default()),
    }
}

// ---------- Reasoning / web-search request shaping ----------

fn reasoning_budget(level: ReasoningLevel) -> u64 {
    match level {
        ReasoningLevel::Off => 0,
        ReasoningLevel::Low => 1024,
        ReasoningLevel::Medium => 4096,
        ReasoningLevel::High => 8192,
    }
}

fn apply_compat_reasoning(plan: &GenerationPlan, body: &mut Value) {
    if !plan.supports_reasoning || plan.reasoning_level == ReasoningLevel::Off {
        // DeepSeek exposes an explicit "none" switch, so an explicit off really disables thinking.
        if plan.supports_reasoning && plan.flavor == PresetFlavor::DeepSeek {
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
    if !plan.effective_web_search {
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
    all.extend(messages.iter().cloned());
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
    input.extend(messages.iter().cloned());
    let mut body = json!({
        "model": plan.model,
        "input": input,
        "stream": plan.supports_streaming,
    });
    if let Some(limit) = plan.max_output_tokens {
        body["max_output_tokens"] = json!(limit);
    }
    if plan.supports_reasoning && plan.reasoning_level != ReasoningLevel::Off {
        let effort = plan.reasoning_level.as_str();
        if plan.flavor == PresetFlavor::Perplexity {
            body["effort"] = json!(effort);
        } else if plan.flavor == PresetFlavor::OpenAi {
            // Ask OpenAI for a readable reasoning summary alongside the answer.
            body["reasoning"] = json!({ "effort": effort, "summary": "auto" });
        } else {
            body["reasoning"] = json!({ "effort": effort });
        }
    }
    if plan.effective_web_search {
        body["tools"] = json!([{ "type": "web_search" }]);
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
        out.push(json!({ "role": role, "content": message_content(message) }));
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
    if plan.supports_reasoning && plan.reasoning_level != ReasoningLevel::Off {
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
    if plan.effective_web_search {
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
            Value::Array(items) => items
                .iter()
                .filter_map(|item| {
                    item.get("text")
                        .and_then(|v| v.as_str())
                        .or_else(|| item.as_str())
                        .map(|text| json!({ "text": text }))
                })
                .collect::<Vec<_>>(),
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
    if plan.supports_reasoning && plan.reasoning_level != ReasoningLevel::Off {
        let lower = plan.model.to_ascii_lowercase();
        if lower.contains("gemini-2.5") {
            let mut budget = match plan.reasoning_level {
                ReasoningLevel::Low => 1024,
                ReasoningLevel::Medium => 4096,
                ReasoningLevel::High => 8192,
                ReasoningLevel::Off => 0,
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
    if plan.effective_web_search {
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
        all.push(json!({ "role": role, "content": message_content(message) }));
    }
    let mut body = json!({
        "model": plan.model,
        "messages": all,
        "stream": plan.supports_streaming,
    });
    if let Some(limit) = plan.max_output_tokens {
        body["max_tokens"] = json!(limit);
    }
    if plan.supports_reasoning {
        if plan.reasoning_level == ReasoningLevel::Off {
            body["thinking"] = json!({ "type": "disabled" });
        } else {
            let mut budget = match plan.reasoning_level {
                ReasoningLevel::Low => 512,
                ReasoningLevel::Medium => 2048,
                ReasoningLevel::High => 8192,
                ReasoningLevel::Off => 0,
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
    if plan.effective_web_search {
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

// ---------- Streaming parsers ----------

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

fn handle_compat_event(
    app: &AppHandle,
    plan: &GenerationPlan,
    value: &Value,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<bool, String> {
    if let Some(message) = value["error"]["message"].as_str() {
        return Err(provider_error(app, plan, message));
    }
    if let Some(message) = value["error"].as_str() {
        return Err(provider_error(app, plan, message));
    }
    let choice = &value["choices"][0];
    let delta = &choice["delta"];
    search.add_all(app, &annotation_sources(delta));
    search.add_all(app, &annotation_sources(&choice["message"]));
    search.add_all(app, &annotation_sources(value));
    if let Some(reasoning) = reasoning_from_compat(delta) {
        *got_reasoning = true;
        let _ = app.emit("ping:reasoning", reasoning);
    }
    if let Some(text) = content_text(&delta["content"]).filter(|t| !t.is_empty()) {
        *got_content = true;
        search.stop(app);
        let _ = app.emit("ping:chunk", text);
    }
    Ok(false)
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

fn handle_responses_event(
    app: &AppHandle,
    plan: &GenerationPlan,
    value: &Value,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<bool, String> {
    let kind = value["type"].as_str().unwrap_or("");
    let delta = value["delta"].as_str();
    match kind {
        "response.output_text.delta" => {
            if let Some(text) = delta.filter(|t| !t.is_empty()) {
                *got_content = true;
                search.stop(app);
                let _ = app.emit("ping:chunk", text);
            }
        }
        "response.output_text.annotation.added" | "response.annotation.added" => {
            let annotation = value.get("annotation").unwrap_or(value);
            search.add_all(app, &annotation_sources(annotation));
        }
        "response.reasoning_summary_text.delta"
        | "response.reasoning_text.delta"
        | "response.reasoning.delta" => {
            if let Some(text) = delta.filter(|t| !t.is_empty()) {
                *got_reasoning = true;
                let _ = app.emit("ping:reasoning", text);
            }
        }
        "response.output_text.done" => {
            if !*got_content {
                if let Some(text) = value["text"].as_str().filter(|t| !t.is_empty()) {
                    *got_content = true;
                    search.stop(app);
                    let _ = app.emit("ping:chunk", text);
                }
            }
        }
        "response.reasoning_summary_text.done" | "response.reasoning_text.done" => {
            if !*got_reasoning {
                if let Some(text) = value["text"].as_str().filter(|t| !t.is_empty()) {
                    *got_reasoning = true;
                    let _ = app.emit("ping:reasoning", text);
                }
            }
        }
        "response.completed" | "response.incomplete" => {
            let response = &value["response"];
            if let Some(err) = responses_error(response) {
                return Err(provider_error(app, plan, &err));
            }
            search.add_all(app, &responses_sources(&response["output"]));
            search.add_all(app, &annotation_sources(response));
            let (content, reasoning) = responses_output(&response["output"]);
            if !*got_reasoning && !reasoning.is_empty() {
                *got_reasoning = true;
                let _ = app.emit("ping:reasoning", reasoning);
            }
            if !*got_content && !content.is_empty() {
                *got_content = true;
                search.stop(app);
                let _ = app.emit("ping:chunk", content);
            }
            return Ok(true);
        }
        "response.failed" => {
            let response = &value["response"];
            let err = responses_error(response).unwrap_or_else(|| response.to_string());
            return Err(provider_error(app, plan, &err));
        }
        "error" | "response.error" => {
            let err = value["error"]["message"]
                .as_str()
                .or_else(|| value["message"].as_str())
                .or_else(|| value["error"].as_str())
                .map(String::from)
                .unwrap_or_else(|| value.to_string());
            return Err(provider_error(app, plan, &err));
        }
        _ => {}
    }
    Ok(false)
}

fn handle_anthropic_event(
    app: &AppHandle,
    plan: &GenerationPlan,
    value: &Value,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<bool, String> {
    match value["type"].as_str().unwrap_or("") {
        "content_block_delta" => {
            let delta = &value["delta"];
            match delta["type"].as_str().unwrap_or("") {
                "text_delta" => {
                    if let Some(text) = delta["text"].as_str().filter(|t| !t.is_empty()) {
                        *got_content = true;
                        search.stop(app);
                        let _ = app.emit("ping:chunk", text);
                    }
                }
                "thinking_delta" => {
                    if let Some(text) = delta["thinking"].as_str().filter(|t| !t.is_empty()) {
                        *got_reasoning = true;
                        let _ = app.emit("ping:reasoning", text);
                    }
                }
                "citations_delta" => {
                    if let Some((url, title)) = citation_object_source(&delta["citation"]) {
                        search.add_all(app, &[(url, title)]);
                    }
                }
                _ => {}
            }
        }
        "content_block_start" => {
            let block = &value["content_block"];
            match block["type"].as_str().unwrap_or("") {
                "text" => {
                    if let Some(text) = block["text"].as_str().filter(|t| !t.is_empty()) {
                        *got_content = true;
                        search.stop(app);
                        let _ = app.emit("ping:chunk", text);
                    }
                }
                "thinking" => {
                    if let Some(text) = block["thinking"].as_str().filter(|t| !t.is_empty()) {
                        *got_reasoning = true;
                        let _ = app.emit("ping:reasoning", text);
                    }
                }
                "web_search_tool_result" => {
                    let mut items = Vec::new();
                    if let Some(results) = block["content"].as_array() {
                        for result in results {
                            if let Some(url) = result["url"].as_str() {
                                items.push((
                                    url.to_string(),
                                    result["title"].as_str().unwrap_or("").to_string(),
                                ));
                            }
                        }
                    }
                    search.add_all(app, &items);
                }
                _ => {}
            }
        }
        "message_stop" => return Ok(true),
        "error" => {
            let err = value["error"]["message"]
                .as_str()
                .or_else(|| value["message"].as_str())
                .map(String::from)
                .unwrap_or_else(|| value.to_string());
            return Err(provider_error(app, plan, &err));
        }
        _ => {}
    }
    Ok(false)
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

fn handle_cohere_event(
    app: &AppHandle,
    plan: &GenerationPlan,
    value: &Value,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<bool, String> {
    match value["type"].as_str().unwrap_or("") {
        "content-delta" => {
            let content = &value["delta"]["message"]["content"];
            search.add_all(app, &annotation_sources(content));
            search.add_all(app, &annotation_sources(&value["delta"]["message"]));
            if let Some(text) = content["thinking"].as_str().filter(|t| !t.is_empty()) {
                *got_reasoning = true;
                let _ = app.emit("ping:reasoning", text);
            }
            if let Some(text) = content["text"].as_str().filter(|t| !t.is_empty()) {
                *got_content = true;
                search.stop(app);
                let _ = app.emit("ping:chunk", text);
            }
        }
        "message-end" => return Ok(true),
        "error" => {
            let err = value["error"]["message"]
                .as_str()
                .or_else(|| value["message"].as_str())
                .map(String::from)
                .unwrap_or_else(|| value.to_string());
            return Err(provider_error(app, plan, &err));
        }
        _ => {}
    }
    Ok(false)
}

fn handle_sse_data(
    app: &AppHandle,
    plan: &GenerationPlan,
    data: &str,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<bool, String> {
    let Ok(value) = serde_json::from_str::<Value>(data) else {
        return Ok(false);
    };
    match plan.protocol {
        Protocol::OpenaiCompat => {
            handle_compat_event(app, plan, &value, got_content, got_reasoning, search)
        }
        Protocol::OpenaiResponses => {
            handle_responses_event(app, plan, &value, got_content, got_reasoning, search)
        }
        Protocol::AnthropicNative => {
            handle_anthropic_event(app, plan, &value, got_content, got_reasoning, search)
        }
        Protocol::GeminiNative => {
            search.add_all(app, &gemini_sources(&value));
            let (content, reasoning) =
                gemini_chunk(&value).map_err(|err| provider_error(app, plan, &err))?;
            if !reasoning.is_empty() {
                *got_reasoning = true;
                let _ = app.emit("ping:reasoning", reasoning);
            }
            if !content.is_empty() {
                *got_content = true;
                search.stop(app);
                let _ = app.emit("ping:chunk", content);
            }
            Ok(false)
        }
        Protocol::CohereNative => {
            handle_cohere_event(app, plan, &value, got_content, got_reasoning, search)
        }
    }
}

fn process_sse_line(
    app: &AppHandle,
    plan: &GenerationPlan,
    line: &str,
    got_content: &mut bool,
    got_reasoning: &mut bool,
    search: &mut SearchState,
) -> Result<bool, String> {
    let Some(rest) = line.strip_prefix("data:") else {
        return Ok(false);
    };
    let data = rest.trim();
    if data.is_empty() {
        return Ok(false);
    }
    if data == "[DONE]" {
        return Ok(true);
    }
    handle_sse_data(app, plan, data, got_content, got_reasoning, search)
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

pub(crate) async fn stream_chat(
    app: &AppHandle,
    plan: GenerationPlan,
    messages: Vec<Value>,
    generation: u64,
) -> Result<(), String> {
    let (url, body) = build_request(&plan, &messages);
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let mut search = SearchState::default();
    if plan.effective_web_search {
        search.start(app);
    }

    let response = match client
        .post(&url)
        .headers(plan.headers.clone())
        .json(&body)
        .send()
        .await
    {
        Ok(response) => response,
        Err(err) => {
            search.stop(app);
            return Err(tr(app, "error.network", &[("err", &err.to_string())]));
        }
    };

    if !response.status().is_success() {
        let status = response.status().to_string();
        let text = response.text().await.unwrap_or_default();
        let err = error_message(&text);
        search.stop(app);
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
        let text = response
            .text()
            .await
            .map_err(|e| tr(app, "error.network", &[("err", &e.to_string())]))?;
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
    let mut buffer: Vec<u8> = Vec::new();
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
                let bytes = chunk.map_err(|e| tr(app, "error.network", &[("err", &e.to_string())]))?;
                buffer.extend_from_slice(&bytes);

                while let Some(pos) = buffer.iter().position(|&b| b == b'\n') {
                    let line_bytes: Vec<u8> = buffer.drain(..=pos).collect();
                    let line = String::from_utf8_lossy(&line_bytes);
                    if process_sse_line(
                        app,
                        &plan,
                        line.trim(),
                        &mut got_content,
                        &mut got_reasoning,
                        &mut search,
                    )? {
                        return finish(app, got_content, got_reasoning, &mut search);
                    }
                }
            }
            _ = tokio::time::sleep_until(idle_at) => {
                search.stop(app);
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
    let tail = String::from_utf8_lossy(&buffer);
    if !tail.trim().is_empty()
        && process_sse_line(
            app,
            &plan,
            tail.trim(),
            &mut got_content,
            &mut got_reasoning,
            &mut search,
        )?
    {
        return finish(app, got_content, got_reasoning, &mut search);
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
            effective_web_search,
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
    fn deepseek_disables_thinking_with_none_and_uses_web_tool() {
        let plan = plan(
            Protocol::OpenaiCompat,
            PresetFlavor::DeepSeek,
            "deepseek-flash",
            ReasoningLevel::Off,
            true,
            None,
        );
        let body = openai_compat_body(&plan, &[json!({ "role": "user", "content": "Hi" })]);
        assert_eq!(body["reasoning_effort"], "none");
        assert_eq!(body["tools"][0]["type"], "deepseek_web_search");
        assert!(body.get("web_search_options").is_none());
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
        let off = plan(
            Protocol::CohereNative,
            PresetFlavor::Cohere,
            "command-a-reasoning",
            ReasoningLevel::Off,
            false,
            None,
        );
        let body = cohere_body(&off, &[json!({ "role": "user", "content": "Hi" })]);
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
}

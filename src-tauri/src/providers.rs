use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue},
    Url,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter};

use super::search::{resolve_engine, ResolvedEngine, SearchEngine};
use super::secrets::{
    self, is_valid_secret_key, provider_secret_key, redact_text, SEARCH_EXA, SEARCH_PARALLEL,
};
use super::{
    config_path, load_config, lock_config, read_config_file, save_config_file, secret_error_text,
    secret_store, tr, write_atomic, Config,
};

const CUSTOM_ID: &str = "custom";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Protocol {
    OpenaiCompat,
    OpenaiResponses,
    AnthropicNative,
    GeminiNative,
    CohereNative,
}

impl Protocol {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "openai_compat" => Some(Self::OpenaiCompat),
            "openai_responses" => Some(Self::OpenaiResponses),
            "anthropic_native" => Some(Self::AnthropicNative),
            "gemini_native" => Some(Self::GeminiNative),
            "cohere_native" => Some(Self::CohereNative),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::OpenaiCompat => "openai_compat",
            Self::OpenaiResponses => "openai_responses",
            Self::AnthropicNative => "anthropic_native",
            Self::GeminiNative => "gemini_native",
            Self::CohereNative => "cohere_native",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PresetFlavor {
    OpenRouter,
    OpenAi,
    Xai,
    Perplexity,
    DeepSeek,
    Anthropic,
    Gemini,
    Cohere,
    Generic,
}

struct ProviderPreset {
    id: &'static str,
    name: &'static str,
    category: &'static str,
    protocol: Protocol,
    base_url: &'static str,
    auth: &'static str,
    auth_header: &'static str,
    default_headers: &'static [(&'static str, &'static str)],
    requires_key: bool,
    supports_catalog: bool,
    flavor: PresetFlavor,
}

const PRESETS: &[ProviderPreset] = &[
    ProviderPreset {
        id: "openai",
        name: "OpenAI",
        category: "main",
        protocol: Protocol::OpenaiResponses,
        base_url: "https://api.openai.com/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::OpenAi,
    },
    ProviderPreset {
        id: "anthropic",
        name: "Anthropic",
        category: "main",
        protocol: Protocol::AnthropicNative,
        base_url: "https://api.anthropic.com/v1",
        auth: "x-api-key",
        auth_header: "",
        default_headers: &[("anthropic-version", "2026-10-21")],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Anthropic,
    },
    ProviderPreset {
        id: "google",
        name: "Google",
        category: "main",
        protocol: Protocol::GeminiNative,
        base_url: "https://generativelanguage.googleapis.com/v1beta",
        auth: "custom",
        auth_header: "x-goog-api-key",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Gemini,
    },
    ProviderPreset {
        id: "deepseek",
        name: "DeepSeek",
        category: "main",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://api.deepseek.com",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::DeepSeek,
    },
    ProviderPreset {
        id: "openrouter",
        name: "OpenRouter",
        category: "main",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://openrouter.ai/api/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[("X-Title", "Ping")],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::OpenRouter,
    },
    ProviderPreset {
        id: "groq",
        name: "Groq",
        category: "gateway",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://api.groq.com/openai/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "together",
        name: "Together AI",
        category: "gateway",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://api.together.xyz/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "fireworks",
        name: "Fireworks AI",
        category: "gateway",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://api.fireworks.ai/inference/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "huggingface",
        name: "Hugging Face",
        category: "gateway",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://router.huggingface.co/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "cerebras",
        name: "Cerebras",
        category: "gateway",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://api.cerebras.ai/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "perplexity",
        name: "Perplexity",
        category: "gateway",
        protocol: Protocol::OpenaiResponses,
        base_url: "https://api.perplexity.ai/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Perplexity,
    },
    ProviderPreset {
        id: "xai",
        name: "xAI (Grok)",
        category: "direct",
        protocol: Protocol::OpenaiResponses,
        base_url: "https://api.grok.com/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Xai,
    },
    ProviderPreset {
        id: "mistral",
        name: "Mistral",
        category: "direct",
        protocol: Protocol::OpenaiCompat,
        base_url: "https://api.mistral.ai/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "cohere",
        name: "Cohere",
        category: "direct",
        protocol: Protocol::CohereNative,
        base_url: "https://api.cohere.com",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: true,
        supports_catalog: true,
        flavor: PresetFlavor::Cohere,
    },
    ProviderPreset {
        id: "ollama",
        name: "Ollama",
        category: "local",
        protocol: Protocol::OpenaiCompat,
        base_url: "http://localhost:11434/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: false,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "lmstudio",
        name: "LM Studio",
        category: "local",
        protocol: Protocol::OpenaiCompat,
        base_url: "http://localhost:1234/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: false,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: "vllm",
        name: "vLLM",
        category: "local",
        protocol: Protocol::OpenaiCompat,
        base_url: "http://localhost:8000/v1",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: false,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
    ProviderPreset {
        id: CUSTOM_ID,
        name: "",
        category: "custom",
        protocol: Protocol::OpenaiCompat,
        base_url: "",
        auth: "bearer",
        auth_header: "",
        default_headers: &[],
        requires_key: false,
        supports_catalog: true,
        flavor: PresetFlavor::Generic,
    },
];

fn preset_by_id(id: &str) -> Option<&'static ProviderPreset> {
    PRESETS.iter().find(|preset| preset.id == id)
}

fn provider_display_name(app: &AppHandle, preset: &'static ProviderPreset) -> String {
    if preset.id == CUSTOM_ID {
        tr(app, "settings.providers.custom_name", &[])
    } else {
        preset.name.to_string()
    }
}

fn valid_header_name(name: &str) -> bool {
    HeaderName::from_bytes(name.as_bytes()).is_ok()
}

fn valid_auth_kind(value: &str) -> bool {
    matches!(value, "bearer" | "x-api-key" | "custom")
}

/// Normalizes a user-supplied API root; returns None when it cannot be a base URL.
pub(crate) fn normalize_base_url(raw: &str) -> Option<String> {
    let text = raw.trim().trim_end_matches('/');
    if text.is_empty() {
        return None;
    }
    let url = Url::parse(text).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    Some(text.to_string())
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub(crate) struct ProviderConfig {
    // Legacy plaintext field: read only for migration into the OS secret store.
    #[serde(default, skip_serializing)]
    pub api_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_ref: Option<String>,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub protocol: String,
    #[serde(default)]
    pub auth: String,
    #[serde(default)]
    pub auth_header: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub models: BTreeMap<String, ModelProfile>,
}

fn default_enabled() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct ModelProfile {
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub visible: bool,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub is_custom: bool,
    #[serde(default)]
    pub reasoning_level: String,
    #[serde(default)]
    pub overrides: CapabilityOverrides,
}

impl Default for ModelProfile {
    fn default() -> Self {
        Self {
            enabled: true,
            visible: false,
            alias: String::new(),
            is_custom: false,
            reasoning_level: "off".into(),
            overrides: CapabilityOverrides::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub(crate) struct CapabilityOverrides {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_images: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_files: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_video: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_audio: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_reasoning: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_web_search: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u64>,
}

impl CapabilityOverrides {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    fn apply_to(&self, caps: &mut ModelCapabilities) {
        if let Some(v) = self.supports_images {
            caps.supports_images = v;
        }
        if let Some(v) = self.supports_files {
            caps.supports_files = v;
        }
        if let Some(v) = self.supports_video {
            caps.supports_video = v;
        }
        if let Some(v) = self.supports_audio {
            caps.supports_audio = v;
        }
        if let Some(v) = self.supports_reasoning {
            caps.supports_reasoning = v;
        }
        if let Some(v) = self.supports_web_search {
            caps.supports_web_search = v;
        }
        if let Some(v) = self.supports_streaming {
            caps.supports_streaming = v;
        }
        if let Some(v) = self.context_window {
            caps.context_window = Some(v);
        }
        if let Some(v) = self.max_output_tokens {
            caps.max_output_tokens = Some(v);
        }
    }

    fn clear_key(&mut self, key: &str) {
        match key {
            "supports_images" => self.supports_images = None,
            "supports_files" => self.supports_files = None,
            "supports_video" => self.supports_video = None,
            "supports_audio" => self.supports_audio = None,
            "supports_reasoning" => self.supports_reasoning = None,
            "supports_web_search" => self.supports_web_search = None,
            "supports_streaming" => self.supports_streaming = None,
            "context_window" => self.context_window = None,
            "max_output_tokens" => self.max_output_tokens = None,
            _ => {}
        }
    }
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub(crate) struct ModelCapabilities {
    pub supports_images: bool,
    pub supports_files: bool,
    pub supports_video: bool,
    pub supports_audio: bool,
    pub supports_reasoning: bool,
    pub supports_web_search: bool,
    pub supports_streaming: bool,
    pub context_window: Option<u64>,
    pub max_output_tokens: Option<u64>,
    // Canonical Ping reasoning levels advertised by catalog metadata; empty means unknown.
    pub reasoning_levels: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct CatalogModel {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    capabilities: Option<CapabilityOverrides>,
    #[serde(default)]
    reasoning_mandatory: Option<bool>,
    #[serde(default)]
    reasoning_efforts: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct CatalogEntry {
    #[serde(default)]
    updated_at: u64,
    #[serde(default)]
    models: Vec<CatalogModel>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct CatalogCache {
    #[serde(default)]
    providers: BTreeMap<String, CatalogEntry>,
}

#[derive(Clone)]
pub(crate) struct ResolvedProvider {
    pub protocol: Protocol,
    pub base_url: String,
    pub auth: String,
    pub auth_header: String,
    pub api_key: String,
    pub headers: Vec<(String, String)>,
    pub requires_key: bool,
    pub supports_catalog: bool,
}

fn resolve_provider(
    app: &AppHandle,
    preset: &'static ProviderPreset,
    cfg: &Config,
) -> Result<ResolvedProvider, String> {
    let saved = cfg.providers.get(preset.id);
    let protocol = saved
        .and_then(|p| Protocol::parse(&p.protocol))
        .unwrap_or(preset.protocol);
    let base_url = saved
        .map(|p| p.base_url.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| preset.base_url.to_string());
    let auth = saved
        .map(|p| p.auth.trim().to_string())
        .filter(|s| valid_auth_kind(s))
        .unwrap_or_else(|| preset.auth.to_string());
    let auth_header = saved
        .map(|p| p.auth_header.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| preset.auth_header.to_string());
    let mut api_key = saved
        .map(|p| p.api_key.trim().to_string())
        .unwrap_or_default();
    if api_key.is_empty() {
        let store = secret_store(app)?;
        let canonical = provider_secret_key(preset.id);
        let mut candidates = vec![canonical.clone()];
        if let Some(saved_ref) = saved
            .and_then(|p| p.secret_ref.clone())
            .filter(|value| is_valid_secret_key(value))
        {
            if saved_ref != canonical {
                candidates.insert(0, saved_ref);
            }
        }
        for key in candidates {
            match store.get(&key) {
                Ok(Some(value)) if !value.trim().is_empty() => {
                    api_key = value;
                    break;
                }
                Ok(_) => {}
                Err(err) => return Err(secret_error_text(app, err)),
            }
        }
    }
    if preset.id == "openrouter" && api_key.is_empty() {
        api_key = cfg.api_key.trim().to_string();
    }
    let mut headers: Vec<(String, String)> = preset
        .default_headers
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if let Some(p) = saved {
        for (k, v) in &p.headers {
            headers.push((k.clone(), v.clone()));
        }
    }
    Ok(ResolvedProvider {
        protocol,
        base_url,
        auth,
        auth_header,
        api_key,
        headers,
        requires_key: preset.requires_key,
        supports_catalog: preset.supports_catalog,
    })
}

/// Builds request headers (preset defaults, extra headers and authorization).
pub(crate) fn build_header_map(
    app: &AppHandle,
    provider: &ResolvedProvider,
) -> Result<HeaderMap, String> {
    let mut headers = HeaderMap::new();
    for (name, value) in &provider.headers {
        let header_name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| {
            tr(
                app,
                "error.provider_headers",
                &[("header", name.as_str())],
            )
        })?;
        let header_value = HeaderValue::from_str(value).map_err(|_| {
            tr(
                app,
                "error.provider_headers",
                &[("header", name.as_str())],
            )
        })?;
        headers.insert(header_name, header_value);
    }
    let key = provider.api_key.trim();
    if !key.is_empty() {
        let header_name = match provider.auth.as_str() {
            "x-api-key" => "x-api-key".to_string(),
            "custom" => {
                let name = provider.auth_header.trim();
                if !name.is_empty() {
                    name.to_string()
                } else if provider.protocol == Protocol::GeminiNative {
                    "x-goog-api-key".into()
                } else {
                    "X-API-Key".into()
                }
            }
            _ => "authorization".into(),
        };
        let value = if provider.auth == "bearer" {
            format!("Bearer {key}")
        } else {
            key.to_string()
        };
        let name = HeaderName::from_bytes(header_name.as_bytes())
            .map_err(|_| tr(app, "error.provider_auth_header", &[]))?;
        let value =
            HeaderValue::from_str(&value).map_err(|_| tr(app, "error.provider_auth_header", &[]))?;
        headers.insert(name, value);
    }
    Ok(headers)
}

pub(crate) fn models_url(protocol: Protocol, base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    match protocol {
        Protocol::OpenaiCompat | Protocol::OpenaiResponses => format!("{base}/models"),
        Protocol::AnthropicNative => format!("{base}/models?limit=1000"),
        Protocol::GeminiNative => format!("{base}/models?pageSize=1000"),
        Protocol::CohereNative => format!("{base}/v1/models?page_size=1000"),
    }
}

fn encode_path_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub(crate) fn chat_url(protocol: Protocol, base_url: &str, model: &str) -> String {
    let base = base_url.trim_end_matches('/');
    match protocol {
        Protocol::OpenaiCompat => format!("{base}/chat/completions"),
        Protocol::OpenaiResponses => format!("{base}/responses"),
        Protocol::AnthropicNative => format!("{base}/messages"),
        Protocol::GeminiNative => {
            let model = model.trim().trim_start_matches("models/");
            format!(
                "{base}/models/{}:streamGenerateContent?alt=sse",
                encode_path_component(model)
            )
        }
        Protocol::CohereNative => format!("{base}/v2/chat"),
    }
}

pub(crate) fn non_stream_url(protocol: Protocol, base_url: &str, model: &str) -> String {
    if protocol == Protocol::GeminiNative {
        let base = base_url.trim_end_matches('/');
        let model = model.trim().trim_start_matches("models/");
        format!(
            "{base}/models/{}:generateContent",
            encode_path_component(model)
        )
    } else {
        chat_url(protocol, base_url, model)
    }
}

// ---------- Capability resolution ----------

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn has_prefixed_token(lower: &str, tokens: &[&str]) -> bool {
    let mut parts = lower.split(|c: char| matches!(c, '/' | ':' | ','));
    parts.any(|part| tokens.iter().any(|token| part.starts_with(token)))
}

fn is_reasoning_model(lower: &str) -> bool {
    if contains_any(lower, &["non-reasoning", "-chat", "instruct"]) {
        return false;
    }
    if contains_any(
        lower,
        &[
            "deepseek-r1",
            "deepseek-reasoner",
            "deepseek-v3.1",
            "deepseek-v3-1",
            "deepseek-v3.2",
            "deepseek-v3-2",
            "deepseek-v4",
            "deepseek-flash",
            "claude-3-7",
            "claude-3.7",
            "claude-4",
            "claude-sonnet-4",
            "claude-opus-4",
            "claude-haiku-4",
            "claude-5",
            "claude-sonnet-5",
            "claude-opus-5",
            "claude-haiku-5",
            "claude-fable",
            "fable-5",
            "claude-mythos",
            "gemini-2.5",
            "gemini-3",
            "gemini-4",
            "gemini-thinking",
            "grok-4",
            "grok-3-mini",
            "grok-code",
            "grok-5",
            "qwq",
            "qvq",
            "magistral",
            "kimi-k2-thinking",
            "kimi-thinking",
            "kimi-k3",
            "glm-4.5",
            "glm-4.6",
            "glm-5",
            "minimax-m2",
            "sonar-reasoning",
            "command-a-reasoning",
            "gpt-5",
            "gpt-6",
            "reasoning",
            "thinking",
        ],
    ) {
        return true;
    }
    has_prefixed_token(lower, &["o1", "o3", "o4"])
}

fn is_vision_model(lower: &str) -> bool {
    if contains_any(lower, &["gpt-image", "dall-e", "imagen", "flux", "stable-diffusion", "sdxl"]) {
        return false;
    }
    if contains_any(
        lower,
        &[
            "gpt-4o",
            "gpt-4.1",
            "gpt-4-turbo",
            "gpt-4-vision",
            "gpt-5",
            "gpt-6",
            "chatgpt-4o",
            "claude-3",
            "claude-4",
            "claude-5",
            "claude-sonnet",
            "claude-opus",
            "claude-haiku",
            "claude-fable",
            "fable-5",
            "claude-mythos",
            "gemini-1.5",
            "gemini-2",
            "gemini-3",
            "gemini-4",
            "llava",
            "bakllava",
            "pixtral",
            "vision",
            "internvl",
            "qwen2-vl",
            "qwen2.5-vl",
            "qwen3-vl",
            "minicpm-v",
            "moondream",
            "llama-4",
            "grok-2-vision",
            "grok-4",
            "phi-3.5-vision",
            "phi-4-multimodal",
            "phi-4-reasoning-vision",
            "glm-4v",
            "glm-4.5v",
            "glm-4.6v",
            "kimi-vl",
            "ernie-4.5-vl",
            "seed-1.6",
            "doubao-vision",
            "step-1v",
            "command-a-vision",
            "aya-vision",
            "mistral-small-3.1",
            "mistral-small-3.2",
            "mistral-medium-3",
            "gemma-3",
            "cogvlm",
            "idefics",
            "smolvlm",
            "paligemma",
        ],
    ) {
        if lower.contains("gemma-3-1b") || lower.contains("gemma-3-1b-it") {
            return false;
        }
        return true;
    }
    if has_prefixed_token(lower, &["o1", "o3", "o4"]) {
        return true;
    }
    let mentions_vl = contains_any(lower, &["-vl", "vl-"]);
    mentions_vl && !contains_any(lower, &["embed"])
}

fn is_file_input_model(lower: &str) -> bool {
    contains_any(
        lower,
        &[
            "claude-3-5",
            "claude-3.5",
            "claude-3-7",
            "claude-3.7",
            "claude-4",
            "claude-sonnet-4",
            "claude-opus-4",
            "claude-haiku-4",
            "claude-5",
            "claude-sonnet-5",
            "claude-opus-5",
            "claude-haiku-5",
            "claude-fable",
            "fable-5",
            "claude-mythos",
            "gemini-1.5",
            "gemini-2",
            "gemini-3",
            "gemini-4",
            "gpt-4o",
            "gpt-4.1",
            "gpt-5",
            "gpt-6",
        ],
    )
}

fn is_video_input_model(lower: &str) -> bool {
    contains_any(
        lower,
        &[
            "gemini-1.5",
            "gemini-2",
            "gemini-3",
            "gemini-4",
            "qwen2-vl",
            "qwen2.5-vl",
            "qwen3-vl",
            "llava-next-video",
            "video-llava",
            "kimi-vl",
            "minicpm-v",
        ],
    )
}

fn is_audio_input_model(lower: &str) -> bool {
    if contains_any(lower, &["tts", "transcribe", "speech-to-text", "embed", "realtime"]) {
        return lower.contains("audio");
    }
    contains_any(
        lower,
        &[
            "-audio",
            "gpt-audio",
            "gemini-2",
            "gemini-3",
            "gemini-4",
            "qwen2-audio",
            "qwen2.5-omni",
            "qwen3-omni",
            "phi-4-multimodal",
            "voxtral",
            "ultravox",
            "glm-4-voice",
            "step-audio",
            "audio",
        ],
    )
}

fn heuristic_web_search(flavor: PresetFlavor, lower: &str) -> bool {
    match flavor {
        PresetFlavor::OpenRouter | PresetFlavor::Perplexity => true,
        PresetFlavor::OpenAi => {
            contains_any(lower, &["gpt-4o", "gpt-4.1", "gpt-5", "gpt-6", "search"])
                || has_prefixed_token(lower, &["o3", "o4"])
        }
        PresetFlavor::Xai => contains_any(lower, &["grok-3", "grok-4", "grok-5", "grok-code"]),
        PresetFlavor::DeepSeek => contains_any(lower, &["deepseek-flash", "deepseek-v4"]),
        PresetFlavor::Anthropic => contains_any(
            lower,
            &[
                "claude-3-5",
                "claude-3.5",
                "claude-3-7",
                "claude-3.7",
                "claude-4",
                "claude-sonnet-4",
                "claude-opus-4",
                "claude-haiku-4",
                "claude-5",
                "claude-sonnet-5",
                "claude-opus-5",
                "claude-haiku-5",
                "claude-fable",
                "fable-5",
                "claude-mythos",
            ],
        ),
        PresetFlavor::Gemini => contains_any(lower, &["gemini-2", "gemini-3", "gemini-4"]),
        PresetFlavor::Cohere | PresetFlavor::Generic => false,
    }
}

pub(crate) fn web_search_enabled(global: bool, model_supports: bool, request: bool) -> bool {
    global && model_supports && request
}

pub(crate) fn heuristic_caps(flavor: PresetFlavor, model_id: &str) -> ModelCapabilities {
    let lower = model_id.to_ascii_lowercase();
    ModelCapabilities {
        supports_images: is_vision_model(&lower),
        supports_files: is_file_input_model(&lower),
        supports_video: is_video_input_model(&lower),
        supports_audio: is_audio_input_model(&lower),
        supports_reasoning: is_reasoning_model(&lower),
        supports_web_search: heuristic_web_search(flavor, &lower),
        supports_streaming: true,
        context_window: None,
        max_output_tokens: None,
        reasoning_levels: Vec::new(),
    }
}

fn canonical_reasoning_levels(efforts: &[String]) -> Vec<String> {
    let mut has = [false; 4];
    for effort in efforts {
        match effort.trim().to_ascii_lowercase().as_str() {
            "none" | "off" | "disabled" => has[0] = true,
            "minimal" | "low" => has[1] = true,
            "medium" => has[2] = true,
            "high" | "xhigh" | "max" => has[3] = true,
            _ => {}
        }
    }
    ["disabled", "low", "medium", "high"]
        .into_iter()
        .zip(has)
        .filter_map(|(level, on)| on.then_some(level.to_string()))
        .collect()
}

pub(crate) fn resolve_capabilities(
    auto_detect: bool,
    overrides: &CapabilityOverrides,
    catalog: Option<&CapabilityOverrides>,
    heuristic: &ModelCapabilities,
) -> ModelCapabilities {
    let mut caps = if auto_detect {
        let mut base = heuristic.clone();
        if let Some(meta) = catalog {
            meta.apply_to(&mut base);
        }
        base
    } else {
        ModelCapabilities {
            supports_streaming: true,
            ..Default::default()
        }
    };
    overrides.apply_to(&mut caps);
    caps
}

// ---------- Views ----------

#[derive(Serialize)]
pub(crate) struct ModelView {
    id: String,
    alias: String,
    catalog_name: String,
    enabled: bool,
    visible: bool,
    is_custom: bool,
    in_catalog: bool,
    reasoning_level: String,
    overrides: CapabilityOverrides,
    capabilities: ModelCapabilities,
}

#[derive(Serialize)]
pub(crate) struct ProviderView {
    id: String,
    name: String,
    category: String,
    builtin: bool,
    protocol: String,
    base_url: String,
    default_base_url: String,
    auth: String,
    auth_header: String,
    headers: BTreeMap<String, String>,
    has_key: bool,
    key_mask: String,
    secret_ref: String,
    requires_key: bool,
    catalog_updated_at: Option<u64>,
    models: Vec<ModelView>,
}

#[derive(Serialize)]
pub(crate) struct SearchKeyView {
    has_key: bool,
    mask: String,
}

#[derive(Serialize)]
pub(crate) struct SearchKeysView {
    parallel: SearchKeyView,
    exa: SearchKeyView,
}

#[derive(Serialize)]
pub(crate) struct ProviderState {
    active_provider: String,
    active_model: String,
    global_web_search: bool,
    auto_detect: bool,
    effective_web_search: bool,
    web_search_engine: String,
    search_keys: SearchKeysView,
    secret_status: secrets::SecretStatus,
    providers: Vec<ProviderView>,
}

fn active_provider_id(cfg: &Config) -> String {
    let raw = cfg.active_provider.trim();
    if preset_by_id(raw).is_some() {
        raw.to_string()
    } else {
        "openrouter".into()
    }
}

fn active_model_id(cfg: &Config, provider_id: &str) -> String {
    let raw = cfg.active_model.trim();
    if !raw.is_empty() {
        raw.to_string()
    } else if provider_id == "openrouter" {
        cfg.model.trim().to_string()
    } else {
        String::new()
    }
}

fn build_model_view(
    id: &str,
    catalog: Option<&CatalogModel>,
    profile: Option<&ModelProfile>,
    auto_detect: bool,
    flavor: PresetFlavor,
) -> ModelView {
    let default_profile = ModelProfile::default();
    let profile = profile.unwrap_or(&default_profile);
    let heuristic = heuristic_caps(flavor, id);
    let mut capabilities = resolve_capabilities(
        auto_detect,
        &profile.overrides,
        catalog.and_then(|c| c.capabilities.as_ref()),
        &heuristic,
    );
    if auto_detect {
        if let Some(efforts) = catalog.and_then(|c| c.reasoning_efforts.as_ref()) {
            capabilities.reasoning_levels = canonical_reasoning_levels(efforts);
        }
    }
    let stored_level = ReasoningLevel::parse(&profile.reasoning_level).unwrap_or(ReasoningLevel::Off);
    let reasoning_level = if !capabilities.reasoning_levels.is_empty()
        && stored_level != ReasoningLevel::Off
        && !capabilities
            .reasoning_levels
            .iter()
            .any(|level| level == stored_level.as_str())
    {
        ReasoningLevel::Off
    } else {
        stored_level
    };
    ModelView {
        id: id.to_string(),
        alias: profile.alias.clone(),
        catalog_name: catalog.map(|c| c.name.clone()).unwrap_or_default(),
        enabled: profile.enabled,
        visible: profile.visible,
        is_custom: profile.is_custom,
        in_catalog: catalog.is_some(),
        reasoning_level: reasoning_level.as_str().to_string(),
        overrides: profile.overrides.clone(),
        capabilities,
    }
}

fn build_provider_view(
    preset: &'static ProviderPreset,
    cfg: &Config,
    cached: Option<&CatalogEntry>,
    auto_detect: bool,
    app: &AppHandle,
) -> Result<ProviderView, String> {
    let resolved = resolve_provider(app, preset, cfg)?;
    let saved = cfg.providers.get(preset.id);
    let active_provider = active_provider_id(cfg);
    let active_model = if preset.id == active_provider {
        active_model_id(cfg, &active_provider)
    } else {
        String::new()
    };
    let mut models = Vec::new();
    let mut seen = BTreeSet::new();
    if let Some(entry) = cached {
        for model in &entry.models {
            if !seen.insert(model.id.clone()) {
                continue;
            }
            let profile = saved.and_then(|p| p.models.get(&model.id));
            let mut view = build_model_view(
                &model.id,
                Some(model),
                profile,
                auto_detect,
                preset.flavor,
            );
            // The active model is always part of the visible selection, even for older profiles.
            if view.id == active_model {
                view.visible = true;
            }
            models.push(view);
        }
    }
    if let Some(p) = saved {
        for (id, profile) in &p.models {
            if !seen.insert(id.clone()) {
                continue;
            }
            let mut view = build_model_view(
                id, None, Some(profile), auto_detect, preset.flavor,
            );
            if view.id == active_model {
                view.visible = true;
            }
            models.push(view);
        }
    }
    // Legacy configs only have top-level model/model; keep the active model visible in the profile UI.
    if !active_model.is_empty() && !seen.contains(&active_model) {
        let profile = ModelProfile {
            visible: true,
            ..ModelProfile::default()
        };
        models.push(build_model_view(
            &active_model,
            None,
            Some(&profile),
            auto_detect,
            preset.flavor,
        ));
    }
    let has_key = !resolved.api_key.trim().is_empty();
    let key_mask = if has_key {
        secrets::mask_secret(&resolved.api_key)
    } else {
        String::new()
    };
    let secret_ref = saved
        .and_then(|p| p.secret_ref.clone())
        .unwrap_or_default();
    Ok(ProviderView {
        id: preset.id.to_string(),
        name: provider_display_name(app, preset),
        category: preset.category.to_string(),
        builtin: preset.id != CUSTOM_ID,
        protocol: resolved.protocol.as_str().to_string(),
        base_url: resolved.base_url.clone(),
        default_base_url: preset.base_url.to_string(),
        auth: resolved.auth.clone(),
        auth_header: resolved.auth_header.clone(),
        headers: saved.map(|p| p.headers.clone()).unwrap_or_default(),
        has_key,
        key_mask,
        secret_ref,
        requires_key: resolved.requires_key,
        catalog_updated_at: cached.map(|c| c.updated_at).filter(|t| *t > 0),
        models,
    })
}

fn search_key_view(
    app: &AppHandle,
    store: &secrets::SecretStore,
    key: &str,
) -> Result<SearchKeyView, String> {
    let value = store
        .get(key)
        .map_err(|err| secret_error_text(app, err))?;
    Ok(match value {
        Some(value) if !value.trim().is_empty() => SearchKeyView {
            has_key: true,
            mask: secrets::mask_secret(&value),
        },
        _ => SearchKeyView {
            has_key: false,
            mask: String::new(),
        },
    })
}

fn active_model_supports_web_search(cfg: &Config, cache: &CatalogCache) -> bool {
    let provider_id = active_provider_id(cfg);
    let Some(preset) = preset_by_id(&provider_id) else {
        return false;
    };
    let model = active_model_id(cfg, &provider_id);
    if model.is_empty() {
        return false;
    }
    let saved = cfg.providers.get(&provider_id);
    let profile = saved.and_then(|p| p.models.get(&model));
    let default_profile = ModelProfile::default();
    let profile_ref = profile.unwrap_or(&default_profile);
    let catalog_model = cache
        .providers
        .get(&provider_id)
        .and_then(|entry| entry.models.iter().find(|m| m.id == model));
    let heuristic = heuristic_caps(preset.flavor, &model);
    resolve_capabilities(
        cfg.auto_detect_capabilities,
        &profile_ref.overrides,
        catalog_model.and_then(|m| m.capabilities.as_ref()),
        &heuristic,
    )
    .supports_web_search
}

fn normalize_web_search_for_active_model(cfg: &mut Config, cache: &CatalogCache) {
    if cfg.global_web_search && !active_model_supports_web_search(cfg, cache) {
        cfg.global_web_search = false;
    }
}

fn build_state(app: &AppHandle, cfg: &Config, cache: &CatalogCache) -> Result<ProviderState, String> {
    let auto_detect = cfg.auto_detect_capabilities;
    let active_provider = active_provider_id(cfg);
    let active_model = active_model_id(cfg, &active_provider);
    let providers: Vec<ProviderView> = PRESETS
        .iter()
        .map(|preset| {
            build_provider_view(
                preset,
                cfg,
                cache.providers.get(preset.id),
                auto_detect,
                app,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let model_supports_search = providers
        .iter()
        .find(|p| p.id == active_provider)
        .and_then(|p| p.models.iter().find(|m| m.id == active_model))
        .is_some_and(|m| m.capabilities.supports_web_search);
    let global_web_search = cfg.global_web_search && model_supports_search;
    let effective_web_search = web_search_enabled(global_web_search, model_supports_search, true);
    let web_search_engine = SearchEngine::parse(&cfg.web_search_engine)
        .unwrap_or(SearchEngine::Auto)
        .as_str()
        .to_string();
    let store = secret_store(app)?;
    let search_keys = SearchKeysView {
        parallel: search_key_view(app, &store, SEARCH_PARALLEL)?,
        exa: search_key_view(app, &store, SEARCH_EXA)?,
    };
    let secret_status = store.status();
    Ok(ProviderState {
        active_provider,
        active_model,
        global_web_search,
        auto_detect,
        effective_web_search,
        web_search_engine,
        search_keys,
        secret_status,
        providers,
    })
}

// ---------- Catalog file ----------

fn catalog_path(app: &AppHandle) -> Result<PathBuf, String> {
    let config = config_path(app)?;
    let dir = config
        .parent()
        .ok_or_else(|| "no config directory".to_string())?;
    Ok(dir.join("models-cache.json"))
}

fn read_catalog_cache(app: &AppHandle) -> CatalogCache {
    let Ok(path) = catalog_path(app) else {
        return CatalogCache::default();
    };
    if !path.exists() {
        return CatalogCache::default();
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<CatalogCache>(&raw).ok())
        .unwrap_or_default()
}

fn write_catalog_cache(app: &AppHandle, cache: &CatalogCache) -> Result<(), String> {
    let path = catalog_path(app)?;
    let dir = path
        .parent()
        .ok_or_else(|| "no config directory".to_string())?;
    write_atomic(
        dir,
        &path,
        &serde_json::to_string_pretty(cache).unwrap_or_else(|_| "{}".into()),
    )
    .map_err(|e| e.to_string())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

// ---------- Model catalog parsing ----------

fn value_u64(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_i64().and_then(|v| u64::try_from(v).ok()))
        .or_else(|| value.as_f64().filter(|v| *v >= 0.0).map(|v| v as u64))
        .or_else(|| value.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
}

fn string_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(|s| s.to_ascii_lowercase()))
                .collect()
        })
        .unwrap_or_default()
}

fn parse_modalities(architecture: &Value) -> (Option<Vec<String>>, Option<Vec<String>>) {
    let input = architecture
        .get("input_modalities")
        .and_then(|v| v.as_array())
        .map(|_| string_list(&architecture["input_modalities"]));
    let output = architecture
        .get("output_modalities")
        .and_then(|v| v.as_array())
        .map(|_| string_list(&architecture["output_modalities"]));
    if input.is_some() || output.is_some() {
        return (input, output);
    }
    if let Some(modality) = architecture.get("modality").and_then(|v| v.as_str()) {
        if let Some((left, right)) = modality.split_once("->") {
            let parse = |part: &str| -> Vec<String> {
                part.split('+')
                    .map(|s| s.trim().to_ascii_lowercase())
                    .filter(|s| !s.is_empty())
                    .collect()
            };
            return (Some(parse(left)), Some(parse(right)));
        }
    }
    (None, None)
}

fn capability_from_capabilities_object(caps: &Value) -> CapabilityOverrides {
    let mut out = CapabilityOverrides::default();
    let flag = |value: &Value, keys: &[&str]| -> Option<bool> {
        keys.iter()
            .find_map(|key| value.get(*key).and_then(|v| v.as_bool()))
    };
    out.supports_images = flag(caps, &["vision", "image_input", "images", "image", "supports_vision"]);
    out.supports_files = flag(caps, &["files", "file_input", "file", "pdf", "documents"]);
    out.supports_video = flag(caps, &["video", "video_input"]);
    out.supports_audio = flag(caps, &["audio", "audio_input"]);
    out.supports_reasoning = flag(caps, &["reasoning", "thinking"]);
    out.supports_web_search = flag(caps, &["web_search", "search", "web"]);
    out.supports_streaming = flag(caps, &["streaming", "stream"]);
    if let Some(ctx) = caps.get("context_window").or_else(|| caps.get("context_length")).and_then(value_u64) {
        out.context_window = Some(ctx);
    }
    if let Some(max) = caps.get("max_output_tokens").and_then(value_u64) {
        out.max_output_tokens = Some(max);
    }
    out
}

fn parse_common_model_caps(item: &Value, flavor: PresetFlavor) -> CapabilityOverrides {
    let mut caps = CapabilityOverrides::default();
    let top_provider = &item["top_provider"];
    caps.context_window = [
        &item["context_length"],
        &item["context_window"],
        &item["max_context_length"],
        &item["input_token_limit"],
        &top_provider["context_length"],
    ]
    .into_iter()
    .find_map(value_u64);
    caps.max_output_tokens = [
        &item["max_output_tokens"],
        &item["max_completion_tokens"],
        &item["output_token_limit"],
        &top_provider["max_completion_tokens"],
    ]
    .into_iter()
    .find_map(value_u64);

    if let Some(cap_obj) = item.get("capabilities").filter(|v| v.is_object()) {
        let parsed = capability_from_capabilities_object(cap_obj);
        merge_overrides(&mut caps, parsed);
    }

    if flavor == PresetFlavor::OpenRouter || item.get("architecture").is_some_and(|v| v.is_object() && v.get("input_modalities").is_some()) {
        let (input, _output) = parse_modalities(&item["architecture"]);
        if let Some(input) = input {
            caps.supports_images = Some(input.iter().any(|m| m == "image"));
            caps.supports_files = Some(input.iter().any(|m| m == "file"));
            caps.supports_video = Some(input.iter().any(|m| m == "video"));
            caps.supports_audio = Some(input.iter().any(|m| m == "audio"));
        }
        if caps.supports_images.is_none() {
            if let Some(modality) = item["architecture"]["modality"].as_str() {
                let input_part = modality.split("->").next().unwrap_or("");
                caps.supports_images = Some(input_part.contains("image"));
            }
        }
        if let Some(params) = item.get("supported_parameters").and_then(|v| v.as_array()) {
            let has = |needle: &str| params.iter().any(|p| p.as_str() == Some(needle));
            if has("reasoning") || has("include_reasoning") || item.get("reasoning").is_some_and(|v| !v.is_null()) {
                caps.supports_reasoning = Some(true);
            }
            if has("web_search_options") || has("web_search") {
                caps.supports_web_search = Some(true);
            }
            if has("stream") {
                caps.supports_streaming = Some(true);
            }
        }
    }

    // Some catalogs expose flat flags.
    let flat_flag = |keys: &[&str]| -> Option<bool> {
        keys.iter()
            .find_map(|key| item.get(*key).and_then(|v| v.as_bool()))
    };
    if caps.supports_images.is_none() {
        caps.supports_images = flat_flag(&["supports_vision", "vision", "supports_image_input"]);
    }
    if caps.supports_reasoning.is_none() {
        caps.supports_reasoning = flat_flag(&["supports_reasoning", "reasoning"]);
    }
    if caps.supports_web_search.is_none() {
        caps.supports_web_search = flat_flag(&["supports_web_search", "web_search"]);
    }
    caps
}

fn merge_overrides(base: &mut CapabilityOverrides, extra: CapabilityOverrides) {
    if extra.supports_images.is_some() {
        base.supports_images = extra.supports_images;
    }
    if extra.supports_files.is_some() {
        base.supports_files = extra.supports_files;
    }
    if extra.supports_video.is_some() {
        base.supports_video = extra.supports_video;
    }
    if extra.supports_audio.is_some() {
        base.supports_audio = extra.supports_audio;
    }
    if extra.supports_reasoning.is_some() {
        base.supports_reasoning = extra.supports_reasoning;
    }
    if extra.supports_web_search.is_some() {
        base.supports_web_search = extra.supports_web_search;
    }
    if extra.supports_streaming.is_some() {
        base.supports_streaming = extra.supports_streaming;
    }
    if extra.context_window.is_some() {
        base.context_window = extra.context_window;
    }
    if extra.max_output_tokens.is_some() {
        base.max_output_tokens = extra.max_output_tokens;
    }
}

fn should_skip_catalog_id(id: &str) -> bool {
    let lower = id.to_ascii_lowercase();
    let skip = [
        "embed",
        "rerank",
        "moderation",
        "whisper",
        "tts",
        "dall-e",
        "sora",
        "davinci",
        "babbage",
        "similarity",
    ];
    skip.iter().any(|needle| lower.contains(needle))
}

fn parse_openai_style_models(root: &Value, flavor: PresetFlavor, catalog_is_openrouter: bool) -> Vec<CatalogModel> {
    let items = root
        .as_array()
        .cloned()
        .or_else(|| root.get("data").and_then(|v| v.as_array()).cloned())
        .or_else(|| root.get("models").and_then(|v| v.as_array()).cloned())
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for item in items {
        let Some(id) = item
            .get("id")
            .or_else(|| item.get("name"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        if !seen.insert(id.to_string()) {
            continue;
        }
        if !catalog_is_openrouter && flavor != PresetFlavor::OpenRouter && should_skip_catalog_id(id) {
            continue;
        }
        if flavor == PresetFlavor::Generic {
            if let Some(kind) = item.get("type").and_then(|v| v.as_str()) {
                let kind = kind.to_ascii_lowercase();
                if ["embedding", "moderation", "rerank", "image-generation"].iter().any(|k| kind.contains(k)) {
                    continue;
                }
            }
        }
        let name = item
            .get("name")
            .or_else(|| item.get("display_name"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != id)
            .unwrap_or("")
            .to_string();
        let mut caps = parse_common_model_caps(&item, flavor);
        // Anthropic model list uses display_name and has no capability metadata.
        if flavor == PresetFlavor::Anthropic {
            caps = CapabilityOverrides::default();
        }
        let reasoning_mandatory = item["reasoning"]["mandatory"].as_bool();
        let reasoning_efforts = item
            .get("reasoning")
            .and_then(|r| r.get("supported_efforts"))
            .or_else(|| item.get("reasoning_efforts"))
            .and_then(|v| v.as_array())
            .map(|items| {
                let mut out: Vec<String> = Vec::new();
                for item in items {
                    let Some(raw) = item.as_str() else {
                        continue;
                    };
                    let value = raw.trim().to_ascii_lowercase();
                    if !value.is_empty() && !out.contains(&value) {
                        out.push(value);
                    }
                }
                out
            })
            .filter(|items| !items.is_empty());
        out.push(CatalogModel {
            id: id.to_string(),
            name,
            capabilities: if caps.is_empty() { None } else { Some(caps) },
            reasoning_mandatory,
            reasoning_efforts,
        });
    }
    out
}

fn parse_gemini_models(root: &Value) -> Vec<CatalogModel> {
    let items = root
        .get("models")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for item in items {
        let Some(raw_name) = item.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let id = raw_name.trim().trim_start_matches("models/").to_string();
        if id.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        if let Some(methods) = item.get("supportedGenerationMethods").and_then(|v| v.as_array()) {
            if !methods.iter().any(|m| m.as_str() == Some("generateContent")) {
                continue;
            }
        }
        if should_skip_catalog_id(&id) {
            continue;
        }
        let name = item
            .get("displayName")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let caps = CapabilityOverrides {
            context_window: item.get("inputTokenLimit").and_then(value_u64),
            max_output_tokens: item.get("outputTokenLimit").and_then(value_u64),
            ..Default::default()
        };
        out.push(CatalogModel {
            id,
            name,
            capabilities: if caps.is_empty() { None } else { Some(caps) },
            reasoning_mandatory: None,
            reasoning_efforts: None,
        });
    }
    out
}

fn parse_cohere_models(root: &Value) -> Vec<CatalogModel> {
    let items = root
        .get("models")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for item in items {
        let Some(id) = item.get("name").and_then(|v| v.as_str()).map(str::trim) else {
            continue;
        };
        if id.is_empty() || !seen.insert(id.to_string()) || should_skip_catalog_id(id) {
            continue;
        }
        if let Some(endpoints) = item.get("endpoints").and_then(|v| v.as_array()) {
            if !endpoints.iter().any(|e| e.as_str() == Some("chat")) {
                continue;
            }
        }
        let caps = CapabilityOverrides {
            context_window: item.get("context_length").and_then(value_u64),
            ..Default::default()
        };
        out.push(CatalogModel {
            id: id.to_string(),
            name: String::new(),
            capabilities: if caps.is_empty() { None } else { Some(caps) },
            reasoning_mandatory: None,
            reasoning_efforts: None,
        });
    }
    out
}

fn parse_catalog(protocol: Protocol, flavor: PresetFlavor, root: &Value) -> Vec<CatalogModel> {
    match protocol {
        Protocol::GeminiNative => parse_gemini_models(root),
        Protocol::CohereNative => parse_cohere_models(root),
        Protocol::AnthropicNative => parse_openai_style_models(root, flavor, false),
        _ => parse_openai_style_models(root, flavor, flavor == PresetFlavor::OpenRouter),
    }
}

// ---------- Planning a generation request ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ReasoningLevel {
    /// Do not send a reasoning parameter; the model keeps its own default.
    Off,
    /// Explicitly ask the provider to disable reasoning where supported.
    Disabled,
    Low,
    Medium,
    High,
}

impl ReasoningLevel {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "off" | "" => Some(Self::Off),
            "disabled" | "none" => Some(Self::Disabled),
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Disabled => "disabled",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

pub(crate) struct GenerationPlan {
    pub provider_name: String,
    pub flavor: PresetFlavor,
    pub protocol: Protocol,
    pub url: String,
    pub url_non_stream: String,
    pub headers: HeaderMap,
    pub model: String,
    pub system_prompt: String,
    pub max_output_tokens: Option<u64>,
    pub supports_streaming: bool,
    pub supports_reasoning: bool,
    pub reasoning_level: ReasoningLevel,
    pub suppress_unverified_reasoning: bool,
    pub effective_web_search: bool,
    pub search_engine: ResolvedEngine,
    pub provider_key: String,
    pub search_key: String,
    pub capabilities: ModelCapabilities,
}

pub(crate) fn prepare_plan(
    app: &AppHandle,
    cfg: &Config,
    request_web_search: bool,
) -> Result<GenerationPlan, String> {
    let provider_id = active_provider_id(cfg);
    let preset = preset_by_id(&provider_id).ok_or_else(|| tr(app, "error.provider_not_found", &[]))?;
    let provider = resolve_provider(app, preset, cfg)?;
    let provider_name = provider_display_name(app, preset);
    if provider.requires_key && provider.api_key.trim().is_empty() {
        return Err(tr(
            app,
            "error.provider_key_missing",
            &[("provider", provider_name.as_str())],
        ));
    }
    if normalize_base_url(&provider.base_url).is_none() {
        return Err(tr(
            app,
            "error.provider_base_url",
            &[("provider", provider_name.as_str())],
        ));
    }
    let model = active_model_id(cfg, &provider_id);
    if model.is_empty() {
        return Err(tr(
            app,
            "error.model_missing",
            &[("provider", provider_name.as_str())],
        ));
    }
    let saved = cfg.providers.get(&provider_id);
    let profile = saved.and_then(|p| p.models.get(&model));
    if let Some(p) = profile {
        if !p.enabled {
            return Err(tr(app, "error.model_disabled", &[("model", model.as_str())]));
        }
    }
    let cache = read_catalog_cache(app);
    let catalog_model = cache
        .providers
        .get(&provider_id)
        .and_then(|entry| entry.models.iter().find(|m| m.id == model));
    let default_profile = ModelProfile::default();
    let profile_ref = profile.unwrap_or(&default_profile);
    let heuristic = heuristic_caps(preset.flavor, &model);
    let mut caps = resolve_capabilities(
        cfg.auto_detect_capabilities,
        &profile_ref.overrides,
        catalog_model.and_then(|m| m.capabilities.as_ref()),
        &heuristic,
    );
    if cfg.auto_detect_capabilities {
        if let Some(efforts) = catalog_model.and_then(|m| m.reasoning_efforts.as_ref()) {
            caps.reasoning_levels = canonical_reasoning_levels(efforts);
        }
    }
    let mut reasoning_level = if caps.supports_reasoning {
        ReasoningLevel::parse(&profile_ref.reasoning_level).unwrap_or(ReasoningLevel::Off)
    } else {
        ReasoningLevel::Off
    };
    if !caps.reasoning_levels.is_empty()
        && reasoning_level != ReasoningLevel::Off
        && !caps
            .reasoning_levels
            .iter()
            .any(|level| level == reasoning_level.as_str())
    {
        reasoning_level = ReasoningLevel::Off;
    }
    let suppress_unverified_reasoning = preset.category == "local" || preset.id == CUSTOM_ID;
    let search_engine = resolve_engine(cfg, caps.supports_web_search);
    // Native search needs model support; external engines work with any chat model.
    let search_available = match search_engine {
        ResolvedEngine::Native => caps.supports_web_search,
        _ => true,
    };
    let effective_web_search =
        web_search_enabled(cfg.global_web_search, search_available, request_web_search);
    let search_key = if effective_web_search && search_engine.is_external() {
        let store = secret_store(app)?;
        let key_name = match search_engine {
            ResolvedEngine::Parallel => SEARCH_PARALLEL,
            ResolvedEngine::Exa => SEARCH_EXA,
            ResolvedEngine::Native => "",
        };
        store
            .get(key_name)
            .map_err(|err| secret_error_text(app, err))?
            .unwrap_or_default()
    } else {
        String::new()
    };
    let headers = build_header_map(app, &provider)?;
    let url = chat_url(provider.protocol, &provider.base_url, &model);
    let url_non_stream = non_stream_url(provider.protocol, &provider.base_url, &model);
    Ok(GenerationPlan {
        provider_name,
        flavor: preset.flavor,
        protocol: provider.protocol,
        url,
        url_non_stream,
        headers,
        model,
        system_prompt: cfg.system_prompt.clone(),
        max_output_tokens: caps.max_output_tokens,
        supports_streaming: caps.supports_streaming,
        supports_reasoning: caps.supports_reasoning,
        reasoning_level,
        suppress_unverified_reasoning,
        effective_web_search,
        search_engine,
        provider_key: provider.api_key.clone(),
        search_key,
        capabilities: caps,
    })
}

// ---------- Tauri commands ----------

#[tauri::command]
pub(crate) fn get_providers(app: AppHandle) -> Result<ProviderState, String> {
    let cfg = read_config_file(&app)?;
    let cache = read_catalog_cache(&app);
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) async fn test_provider_connection(
    app: AppHandle,
) -> Result<super::provider_stream::ConnectionTest, String> {
    let cfg = load_config(&app)?;
    let plan = prepare_plan(&app, &cfg, false)?;
    super::provider_stream::test_connection(&app, plan).await
}

#[derive(Serialize)]
pub(crate) struct QuickModelView {
    id: String,
    alias: String,
    catalog_name: String,
    enabled: bool,
    visible: bool,
    reasoning_level: String,
    capabilities: ModelCapabilities,
}

#[derive(Serialize)]
pub(crate) struct QuickProviderView {
    id: String,
    name: String,
    category: String,
    protocol: String,
    models: Vec<QuickModelView>,
}

// Non-secret snapshot for the main window: no api_key, base_url or headers.
#[derive(Serialize)]
pub(crate) struct QuickSettings {
    active_provider: String,
    active_model: String,
    global_web_search: bool,
    auto_detect: bool,
    web_search_engine: String,
    calculator: bool,
    voice_input: bool,
    voice_language: String,
    providers: Vec<QuickProviderView>,
}

#[tauri::command]
pub(crate) fn get_quick_settings(app: AppHandle) -> Result<QuickSettings, String> {
    let cfg = read_config_file(&app)?;
    let cache = read_catalog_cache(&app);
    let state = build_state(&app, &cfg, &cache)?;
    let providers = state
        .providers
        .into_iter()
        .map(|provider| QuickProviderView {
            id: provider.id,
            name: provider.name,
            category: provider.category,
            protocol: provider.protocol,
            models: provider
                .models
                .into_iter()
                .map(|model| QuickModelView {
                    id: model.id,
                    alias: model.alias,
                    catalog_name: model.catalog_name,
                    enabled: model.enabled,
                    visible: model.visible,
                    reasoning_level: model.reasoning_level,
                    capabilities: model.capabilities,
                })
                .collect(),
        })
        .collect();
    Ok(QuickSettings {
        active_provider: state.active_provider,
        active_model: state.active_model,
        global_web_search: state.global_web_search,
        auto_detect: state.auto_detect,
        web_search_engine: state.web_search_engine,
        calculator: cfg.calculator,
        voice_input: cfg.voice_input,
        voice_language: cfg.voice_language,
        providers,
    })
}

fn saved_headers_problem(headers: &BTreeMap<String, String>) -> Option<String> {
    for (name, value) in headers {
        let lower = name.trim().to_ascii_lowercase();
        let allowed = !matches!(
            lower.as_str(),
            "host" | "content-length" | "transfer-encoding" | "connection" | "upgrade"
        );
        let ok = allowed
            && valid_header_name(name.trim())
            && HeaderValue::from_str(value.trim()).is_ok();
        if !ok {
            return Some(name.clone());
        }
    }
    None
}

fn validate_saved_headers(
    app: &AppHandle,
    headers: &BTreeMap<String, String>,
) -> Result<(), String> {
    match saved_headers_problem(headers) {
        Some(header) => Err(tr(app, "error.provider_headers", &[("header", &header)])),
        None => Ok(()),
    }
}

fn valid_model_id(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= 200
        && !id.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[tauri::command]
pub(crate) fn save_provider(
    app: AppHandle,
    provider_id: String,
    api_key: Option<String>,
    base_url: Option<String>,
    protocol: Option<String>,
    auth: Option<String>,
    auth_header: Option<String>,
    headers: Option<BTreeMap<String, String>>,
) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let preset = preset_by_id(&provider_id).ok_or_else(|| tr(&app, "error.provider_not_found", &[]))?;
    let mut cfg = read_config_file(&app)?;
    let previous_endpoint = resolve_provider(&app, preset, &cfg)?;
    {
        let entry = cfg.providers.entry(preset.id.to_string()).or_default();
        if entry.protocol.is_empty() {
            entry.protocol = preset.protocol.as_str().to_string();
        }
        if entry.auth.is_empty() {
            entry.auth = preset.auth.to_string();
        }
        if entry.auth_header.is_empty() {
            entry.auth_header = preset.auth_header.to_string();
        }
    }
    let entry = cfg.providers.entry(preset.id.to_string()).or_default();
    if let Some(raw_url) = base_url {
        let trimmed = raw_url.trim();
        if trimmed.is_empty() {
            if preset.id == CUSTOM_ID {
                return Err(tr(
                    &app,
                    "error.provider_base_url",
                    &[("provider", provider_display_name(&app, preset).as_str())],
                ));
            }
            entry.base_url.clear();
        } else {
            let normalized = normalize_base_url(trimmed).ok_or_else(|| {
                tr(
                    &app,
                    "error.provider_base_url",
                    &[("provider", provider_display_name(&app, preset).as_str())],
                )
            })?;
            entry.base_url = normalized;
        }
    }
    if preset.id == CUSTOM_ID {
        if let Some(proto) = protocol {
            let parsed = Protocol::parse(&proto).ok_or_else(|| tr(&app, "error.provider_protocol", &[]))?;
            entry.protocol = parsed.as_str().to_string();
        }
    }
    if preset.id == CUSTOM_ID {
        if let Some(auth_value) = auth {
            let auth_value = auth_value.trim();
            if !valid_auth_kind(auth_value) {
                return Err(tr(&app, "error.provider_auth", &[]));
            }
            entry.auth = auth_value.to_string();
        }
    }
    if let Some(header_name) = auth_header {
        let trimmed = header_name.trim();
        if entry.auth == "custom" && !trimmed.is_empty() && !valid_header_name(trimmed) {
            return Err(tr(&app, "error.provider_auth_header", &[]));
        }
        if preset.id == CUSTOM_ID {
            entry.auth_header = trimmed.to_string();
        }
    }
    if let Some(map) = headers {
        if preset.id == CUSTOM_ID {
            let mut cleaned = BTreeMap::new();
            for (name, value) in map {
                let name = name.trim().to_string();
                let value = value.trim().to_string();
                if name.is_empty() && value.is_empty() {
                    continue;
                }
                cleaned.insert(name, value);
            }
            validate_saved_headers(&app, &cleaned)?;
            entry.headers = cleaned;
        }
    }
    // Store the secret only after every other field has passed validation.
    if let Some(key) = api_key {
        let trimmed = key.trim();
        let secret_key = provider_secret_key(preset.id);
        let store = secret_store(&app)?;
        if trimmed.is_empty() {
            store
                .delete(&secret_key)
                .map_err(|err| secret_error_text(&app, err))?;
            entry.secret_ref = None;
        } else {
            store
                .set(&secret_key, trimmed)
                .map_err(|err| secret_error_text(&app, err))?;
            entry.secret_ref = Some(secret_key);
        }
        entry.api_key.clear();
    }
    // The legacy top-level OpenRouter key lives only in the secret store now.
    if preset.id == "openrouter" {
        cfg.api_key.clear();
    }
    cfg.active_provider = active_provider_id(&cfg);
    cfg.active_model = active_model_id(&cfg, &cfg.active_provider);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    let current_endpoint = resolve_provider(&app, preset, &cfg)?;
    let mut cache = read_catalog_cache(&app);
    // A cached catalog belongs to the endpoint/protocol it was fetched from.
    if (previous_endpoint.protocol != current_endpoint.protocol
        || previous_endpoint.base_url != current_endpoint.base_url)
        && cache.providers.remove(preset.id).is_some()
    {
        write_catalog_cache(&app, &cache)?;
    }
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) async fn refresh_provider_models(
    app: AppHandle,
    provider_id: String,
) -> Result<ProviderState, String> {
    let preset = preset_by_id(&provider_id).ok_or_else(|| tr(&app, "error.provider_not_found", &[]))?;
    let name = provider_display_name(&app, preset);
    let cfg_with_env = load_config(&app)?;
    let provider = resolve_provider(&app, preset, &cfg_with_env)?;
    if provider.requires_key && provider.api_key.trim().is_empty() {
        return Err(tr(&app, "error.provider_key_missing", &[("provider", name.as_str())]));
    }
    if normalize_base_url(&provider.base_url).is_none() {
        return Err(tr(&app, "error.provider_base_url", &[("provider", name.as_str())]));
    }
    if !provider.supports_catalog {
        return Err(tr(&app, "error.catalog_not_supported", &[("provider", name.as_str())]));
    }
    let url = models_url(provider.protocol, &provider.base_url);
    let headers = build_header_map(&app, &provider)?;
    let secret = provider.api_key.as_str();
    let network_err = |err: &dyn std::fmt::Display| {
        let text = redact_text(&err.to_string(), &[secret]);
        tr(&app, "error.provider_network", &[("provider", name.as_str()), ("err", &text)])
    };
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|e| network_err(&e))?;
    let response = client
        .get(&url)
        .headers(headers)
        .send()
        .await
        .map_err(|e| network_err(&e))?;
    if !response.status().is_success() {
        let status = response.status().to_string();
        let body = response.text().await.unwrap_or_default();
        let err = redact_text(&error_message(&body), &[secret]);
        return Err(tr(
            &app,
            "error.provider_status",
            &[("provider", name.as_str()), ("status", &status), ("err", &err)],
        ));
    }
    let body = response
        .text()
        .await
        .map_err(|e| network_err(&e))?;
    let root: Value = serde_json::from_str(&body)
        .map_err(|_| tr(&app, "error.models_parse", &[("provider", name.as_str())]))?;
    let models = parse_catalog(provider.protocol, preset.flavor, &root);
    if models.is_empty() {
        return Err(tr(&app, "error.models_empty", &[("provider", name.as_str())]));
    }
    let state = {
        let _lock = lock_config();
        let mut cache = read_catalog_cache(&app);
        cache.providers.insert(
            preset.id.to_string(),
            CatalogEntry {
                updated_at: now_secs(),
                models,
            },
        );
        write_catalog_cache(&app, &cache)?;
        let mut cfg = read_config_file(&app)?;
        let before_web = cfg.global_web_search;
        normalize_web_search_for_active_model(&mut cfg, &cache);
        if cfg.global_web_search != before_web {
            save_config_file(&app, &cfg)?;
        }
        let _ = app.emit("ping:settings", ());
        build_state(&app, &cfg, &cache)?
    };
    Ok(state)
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

#[derive(Deserialize, Default)]
pub(crate) struct ModelUpdate {
    #[serde(default)]
    enabled: Option<bool>,
    #[serde(default)]
    visible: Option<bool>,
    #[serde(default)]
    alias: Option<String>,
    #[serde(default)]
    reasoning_level: Option<String>,
    #[serde(default)]
    set_overrides: Option<CapabilityOverrides>,
    #[serde(default)]
    clear_overrides: Option<Vec<String>>,
    #[serde(default)]
    reset_overrides: Option<bool>,
}

fn merge_override_fields(base: &mut CapabilityOverrides, extra: &CapabilityOverrides) {
    if extra.supports_images.is_some() {
        base.supports_images = extra.supports_images;
    }
    if extra.supports_files.is_some() {
        base.supports_files = extra.supports_files;
    }
    if extra.supports_video.is_some() {
        base.supports_video = extra.supports_video;
    }
    if extra.supports_audio.is_some() {
        base.supports_audio = extra.supports_audio;
    }
    if extra.supports_reasoning.is_some() {
        base.supports_reasoning = extra.supports_reasoning;
    }
    if extra.supports_web_search.is_some() {
        base.supports_web_search = extra.supports_web_search;
    }
    if extra.supports_streaming.is_some() {
        base.supports_streaming = extra.supports_streaming;
    }
    if extra.context_window.is_some() {
        base.context_window = extra.context_window;
    }
    if extra.max_output_tokens.is_some() {
        base.max_output_tokens = extra.max_output_tokens;
    }
}

fn pick_visible_model(models: &[ModelView], skip: &str) -> Option<String> {
    models
        .iter()
        .find(|m| m.id != skip && m.enabled && m.visible)
        .map(|m| m.id.clone())
}

#[tauri::command]
pub(crate) fn update_model(
    app: AppHandle,
    provider_id: String,
    model_id: String,
    update: ModelUpdate,
) -> Result<ProviderState, String> {
    let preset = preset_by_id(&provider_id).ok_or_else(|| tr(&app, "error.provider_not_found", &[]))?;
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    let cache = read_catalog_cache(&app);
    let in_catalog = cache
        .providers
        .get(preset.id)
        .is_some_and(|entry| entry.models.iter().any(|m| m.id == model_id));
    let has_profile = cfg
        .providers
        .get(preset.id)
        .is_some_and(|p| p.models.contains_key(&model_id));
    // A legacy active model may exist without a profile yet; editing it creates the profile.
    let is_active_model = active_provider_id(&cfg) == preset.id && active_model_id(&cfg, preset.id) == model_id;
    if !in_catalog && !has_profile && !is_active_model {
        return Err(tr(
            &app,
            "error.model_not_found",
            &[("model", model_id.as_str()), ("provider", provider_display_name(&app, preset).as_str())],
        ));
    }

    if let Some(alias) = &update.alias {
        let alias = alias.trim();
        if alias.chars().count() > 120 {
            return Err(tr(&app, "error.model_alias", &[]));
        }
    }
    if let Some(level) = &update.reasoning_level {
        if ReasoningLevel::parse(level).is_none() {
            return Err(tr(&app, "error.model_level", &[]));
        }
    }
    if let Some(overrides) = &update.set_overrides {
        for limit in [overrides.context_window, overrides.max_output_tokens].into_iter().flatten() {
            if limit == 0 || limit > 100_000_000 {
                return Err(tr(&app, "error.model_limit", &[]));
            }
        }
    }

    let provider_entry = cfg.providers.entry(preset.id.to_string()).or_default();
    let profile = provider_entry
        .models
        .entry(model_id.clone())
        .or_insert_with(|| ModelProfile {
            visible: is_active_model,
            is_custom: !in_catalog,
            ..ModelProfile::default()
        });
    if let Some(enabled) = update.enabled {
        profile.enabled = enabled;
    }
    if let Some(visible) = update.visible {
        profile.visible = visible;
    }
    if let Some(alias) = update.alias {
        profile.alias = alias.trim().to_string();
    }
    if let Some(level) = update.reasoning_level {
        profile.reasoning_level = ReasoningLevel::parse(&level)
            .unwrap_or(ReasoningLevel::Off)
            .as_str()
            .to_string();
    }
    if let Some(overrides) = update.set_overrides {
        merge_override_fields(&mut profile.overrides, &overrides);
    }
    if let Some(keys) = update.clear_overrides {
        for key in keys {
            profile.overrides.clear_key(&key);
        }
    }
    if update.reset_overrides == Some(true) {
        profile.overrides = CapabilityOverrides::default();
    }

    // Disabling or hiding the active model picks the next visible model of the same provider.
    let active_provider = active_provider_id(&cfg);
    let mut active_model = active_model_id(&cfg, &active_provider);
    let active_becomes_unavailable = update.enabled == Some(false) || update.visible == Some(false);
    if active_provider == preset.id && active_model == model_id && active_becomes_unavailable {
        let state = build_state(&app, &cfg, &cache)?;
        let replacement = state
            .providers
            .iter()
            .find(|p| p.id == preset.id)
            .and_then(|p| pick_visible_model(&p.models, &model_id));
        active_model = replacement.unwrap_or_default();
    }
    cfg.active_provider = active_provider;
    cfg.active_model = active_model;
    cfg.model = cfg.active_model.clone();
    normalize_web_search_for_active_model(&mut cfg, &cache);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) fn add_custom_model(
    app: AppHandle,
    provider_id: String,
    model_id: String,
    alias: Option<String>,
) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let preset = preset_by_id(&provider_id).ok_or_else(|| tr(&app, "error.provider_not_found", &[]))?;
    let model_id = model_id.trim().to_string();
    if !valid_model_id(&model_id) {
        return Err(tr(&app, "error.model_id", &[]));
    }
    let alias = alias.unwrap_or_default().trim().to_string();
    if alias.chars().count() > 120 {
        return Err(tr(&app, "error.model_alias", &[]));
    }
    let mut cfg = read_config_file(&app)?;
    let cache = read_catalog_cache(&app);
    let in_catalog = cache
        .providers
        .get(preset.id)
        .is_some_and(|entry| entry.models.iter().any(|m| m.id == model_id));
    let provider_entry = cfg.providers.entry(preset.id.to_string()).or_default();
    let profile = provider_entry
        .models
        .entry(model_id.clone())
        .or_insert_with(|| ModelProfile {
            is_custom: !in_catalog,
            ..ModelProfile::default()
        });
    if !in_catalog {
        profile.is_custom = true;
    }
    profile.enabled = true;
    profile.visible = true;
    if !alias.is_empty() {
        profile.alias = alias;
    }
    cfg.active_provider = active_provider_id(&cfg);
    cfg.active_model = active_model_id(&cfg, &cfg.active_provider);
    cfg.model = cfg.active_model.clone();
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) fn set_active_model(
    app: AppHandle,
    provider_id: String,
    model_id: String,
) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let preset = preset_by_id(&provider_id).ok_or_else(|| tr(&app, "error.provider_not_found", &[]))?;
    let mut cfg = read_config_file(&app)?;
    let cache = read_catalog_cache(&app);
    let model_id = model_id.trim().to_string();
    if !model_id.is_empty() {
        let in_catalog = cache
            .providers
            .get(preset.id)
            .is_some_and(|entry| entry.models.iter().any(|m| m.id == model_id));
        let has_profile = cfg
            .providers
            .get(preset.id)
            .is_some_and(|p| p.models.contains_key(&model_id));
        if !in_catalog && !has_profile {
            return Err(tr(
                &app,
                "error.model_not_found",
                &[("model", model_id.as_str()), ("provider", provider_display_name(&app, preset).as_str())],
            ));
        }
        let provider_entry = cfg.providers.entry(preset.id.to_string()).or_default();
        let profile = provider_entry
            .models
            .entry(model_id.clone())
            .or_insert_with(|| ModelProfile {
                is_custom: !in_catalog,
                ..ModelProfile::default()
            });
        if !profile.enabled {
            return Err(tr(&app, "error.model_disabled", &[("model", model_id.as_str())]));
        }
        profile.visible = true;
    }
    cfg.active_provider = preset.id.to_string();
    cfg.active_model = model_id;
    cfg.model = cfg.active_model.clone();
    normalize_web_search_for_active_model(&mut cfg, &cache);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) fn set_search_options(
    app: AppHandle,
    engine: String,
    parallel_key: Option<String>,
    exa_key: Option<String>,
) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let parsed = match engine.trim() {
        "auto" => SearchEngine::Auto,
        "native" => SearchEngine::Native,
        "parallel" => SearchEngine::Parallel,
        "exa" => SearchEngine::Exa,
        _ => return Err(tr(&app, "error.search_engine", &[])),
    };
    let mut cfg = read_config_file(&app)?;
    let store = secret_store(&app)?;
    let mut restore: Vec<(String, Option<String>)> = Vec::new();
    let result = (|| -> Result<(), String> {
        apply_search_secret(&app, &store, SEARCH_PARALLEL, parallel_key, &mut restore)?;
        apply_search_secret(&app, &store, SEARCH_EXA, exa_key, &mut restore)?;
        cfg.web_search_engine = parsed.as_str().to_string();
        save_config_file(&app, &cfg)
    })();
    if let Err(err) = result {
        for (key, previous) in restore.into_iter().rev() {
            match previous {
                Some(value) => {
                    let _ = store.set(&key, &value);
                }
                None => {
                    let _ = store.delete(&key);
                }
            }
        }
        return Err(err);
    }
    let _ = app.emit("ping:settings", ());
    let cache = read_catalog_cache(&app);
    build_state(&app, &cfg, &cache)
}

fn apply_search_secret(
    app: &AppHandle,
    store: &secrets::SecretStore,
    key: &str,
    value: Option<String>,
    restore: &mut Vec<(String, Option<String>)>,
) -> Result<(), String> {
    let Some(raw) = value else {
        return Ok(());
    };
    let previous = store
        .get(key)
        .map_err(|err| secret_error_text(app, err))?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        store
            .delete(key)
            .map_err(|err| secret_error_text(app, err))?;
    } else {
        store
            .set(key, trimmed)
            .map_err(|err| secret_error_text(app, err))?;
    }
    restore.push((key.to_string(), previous));
    Ok(())
}

fn validate_secret_key(app: &AppHandle, key: &str) -> Result<String, String> {
    let key = key.trim();
    if !is_valid_secret_key(key) {
        return Err(tr(app, "error.secret_invalid_key", &[]));
    }
    if let Some(id) = key.strip_prefix(secrets::PROVIDER_PREFIX) {
        if preset_by_id(id).is_none() {
            return Err(tr(app, "error.secret_invalid_key", &[]));
        }
    }
    Ok(key.to_string())
}

#[tauri::command]
pub(crate) fn set_secret(
    app: AppHandle,
    key: String,
    value: String,
) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let key = validate_secret_key(&app, &key)?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(tr(&app, "error.secret_empty", &[]));
    }
    let store = secret_store(&app)?;
    let mut cfg = read_config_file(&app)?;
    let previous = store
        .get(&key)
        .map_err(|err| secret_error_text(&app, err))?;
    store
        .set(&key, trimmed)
        .map_err(|err| secret_error_text(&app, err))?;
    if let Some(id) = key.strip_prefix(secrets::PROVIDER_PREFIX) {
        cfg.providers
            .entry(id.to_string())
            .or_default()
            .secret_ref = Some(key.clone());
        if id == "openrouter" {
            cfg.api_key.clear();
        }
        if let Err(err) = save_config_file(&app, &cfg) {
            match previous {
                Some(old) => {
                    let _ = store.set(&key, &old);
                }
                None => {
                    let _ = store.delete(&key);
                }
            }
            return Err(err);
        }
    }
    let _ = app.emit("ping:settings", ());
    let cache = read_catalog_cache(&app);
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) fn delete_secret(app: AppHandle, key: String) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let key = validate_secret_key(&app, &key)?;
    let store = secret_store(&app)?;
    let mut cfg = read_config_file(&app)?;
    let previous = store
        .get(&key)
        .map_err(|err| secret_error_text(&app, err))?;
    store
        .delete(&key)
        .map_err(|err| secret_error_text(&app, err))?;
    let mut changed = false;
    if let Some(id) = key.strip_prefix(secrets::PROVIDER_PREFIX) {
        if let Some(entry) = cfg.providers.get_mut(id) {
            if entry.secret_ref.as_deref() == Some(key.as_str()) {
                entry.secret_ref = None;
                changed = true;
            }
            if !entry.api_key.is_empty() {
                entry.api_key.clear();
                changed = true;
            }
        }
    }
    if changed {
        if let Err(err) = save_config_file(&app, &cfg) {
            if let Some(old) = previous {
                let _ = store.set(&key, &old);
            }
            return Err(err);
        }
    }
    let _ = app.emit("ping:settings", ());
    let cache = read_catalog_cache(&app);
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) fn has_secret(app: AppHandle, key: String) -> Result<bool, String> {
    let key = validate_secret_key(&app, &key)?;
    let store = secret_store(&app)?;
    let value = store
        .get(&key)
        .map_err(|err| secret_error_text(&app, err))?;
    Ok(value.is_some_and(|value| !value.trim().is_empty()))
}

#[tauri::command]
pub(crate) fn mask_secret(app: AppHandle, key: String) -> Result<Option<String>, String> {
    let key = validate_secret_key(&app, &key)?;
    let store = secret_store(&app)?;
    let value = store
        .get(&key)
        .map_err(|err| secret_error_text(&app, err))?;
    Ok(value
        .filter(|value| !value.trim().is_empty())
        .map(|value| secrets::mask_secret(&value)))
}

#[tauri::command]
pub(crate) fn delete_model(
    app: AppHandle,
    provider_id: String,
    model_id: String,
) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let preset = preset_by_id(&provider_id).ok_or_else(|| tr(&app, "error.provider_not_found", &[]))?;
    let model_id = model_id.trim().to_string();
    let mut cfg = read_config_file(&app)?;
    let mut cache = read_catalog_cache(&app);
    let in_catalog = cache
        .providers
        .get(preset.id)
        .is_some_and(|entry| entry.models.iter().any(|m| m.id == model_id));
    let has_profile = cfg
        .providers
        .get(preset.id)
        .is_some_and(|p| p.models.contains_key(&model_id));
    let active_provider = active_provider_id(&cfg);
    let active_model = active_model_id(&cfg, &active_provider);
    let is_active = active_provider == preset.id && active_model == model_id;
    if !in_catalog && !has_profile && !is_active {
        return Err(tr(
            &app,
            "error.model_not_found",
            &[
                ("model", model_id.as_str()),
                ("provider", provider_display_name(&app, preset).as_str()),
            ],
        ));
    }
    let mut cache_changed = false;
    if let Some(entry) = cache.providers.get_mut(preset.id) {
        let before = entry.models.len();
        entry.models.retain(|model| model.id != model_id);
        cache_changed = entry.models.len() != before;
    }
    if let Some(provider) = cfg.providers.get_mut(preset.id) {
        provider.models.remove(&model_id);
    }
    if is_active {
        cfg.active_model.clear();
        cfg.model.clear();
    }
    let state = build_state(&app, &cfg, &cache)?;
    if is_active {
        let replacement = state
            .providers
            .iter()
            .find(|p| p.id == preset.id)
            .and_then(|p| pick_visible_model(&p.models, &model_id));
        cfg.active_model = replacement.unwrap_or_default();
        cfg.model = cfg.active_model.clone();
    }
    cfg.active_provider = active_provider.clone();
    if !is_active && cfg.model == model_id {
        cfg.model = active_model_id(&cfg, &active_provider);
    }
    normalize_web_search_for_active_model(&mut cfg, &cache);
    save_config_file(&app, &cfg)?;
    if cache_changed {
        write_catalog_cache(&app, &cache)?;
    }
    let _ = app.emit("ping:settings", ());
    build_state(&app, &cfg, &cache)
}

#[tauri::command]
pub(crate) fn set_provider_options(
    app: AppHandle,
    auto_detect: bool,
    global_web_search: bool,
) -> Result<ProviderState, String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.auto_detect_capabilities = auto_detect;
    cfg.global_web_search = global_web_search;
    cfg.active_provider = active_provider_id(&cfg);
    cfg.active_model = active_model_id(&cfg, &cfg.active_provider);
    let cache = read_catalog_cache(&app);
    normalize_web_search_for_active_model(&mut cfg, &cache);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    build_state(&app, &cfg, &cache)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn preset_urls_keep_protocol_specific_paths() {
        let openai = preset_by_id("openai").unwrap();
        assert_eq!(openai.protocol, Protocol::OpenaiResponses);
        assert_eq!(
            chat_url(openai.protocol, openai.base_url, "gpt-5"),
            "https://api.openai.com/v1/responses"
        );
        assert_eq!(models_url(openai.protocol, openai.base_url), "https://api.openai.com/v1/models");

        let anthropic = preset_by_id("anthropic").unwrap();
        assert_eq!(
            chat_url(anthropic.protocol, anthropic.base_url, "claude-sonnet-4-6"),
            "https://api.anthropic.com/v1/messages"
        );

        let google = preset_by_id("google").unwrap();
        assert_eq!(google.auth, "custom");
        assert_eq!(google.auth_header, "x-goog-api-key");
        assert_eq!(
            chat_url(google.protocol, google.base_url, "models/gemini-2.5-flash"),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:streamGenerateContent?alt=sse"
        );
        assert_eq!(
            non_stream_url(google.protocol, google.base_url, "gemini-2.5-flash"),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent"
        );

        let cohere = preset_by_id("cohere").unwrap();
        assert_eq!(chat_url(cohere.protocol, cohere.base_url, "command-a"), "https://api.cohere.com/v2/chat");
        assert_eq!(models_url(cohere.protocol, cohere.base_url), "https://api.cohere.com/v1/models?page_size=1000");

        let perplexity = preset_by_id("perplexity").unwrap();
        assert_eq!(perplexity.protocol, Protocol::OpenaiResponses);
        assert_eq!(chat_url(perplexity.protocol, perplexity.base_url, "sonar"), "https://api.perplexity.ai/v1/responses");
        assert_eq!(models_url(perplexity.protocol, perplexity.base_url), "https://api.perplexity.ai/v1/models");
    }

    #[test]
    fn capability_priority_is_override_then_catalog_then_heuristic_then_default() {
        let heuristic = heuristic_caps(PresetFlavor::OpenRouter, "openai/gpt-4o");
        assert!(heuristic.supports_images);
        assert!(!heuristic.supports_reasoning);

        let catalog = CapabilityOverrides {
            supports_images: Some(false),
            supports_reasoning: Some(true),
            context_window: Some(128_000),
            ..Default::default()
        };
        let overrides = CapabilityOverrides {
            supports_images: Some(true),
            ..Default::default()
        };

        let caps = resolve_capabilities(true, &overrides, Some(&catalog), &heuristic);
        assert!(caps.supports_images, "manual override wins over catalog");
        assert!(caps.supports_reasoning, "catalog wins over heuristic");
        assert_eq!(caps.context_window, Some(128_000));

        let no_override = CapabilityOverrides::default();
        let caps = resolve_capabilities(true, &no_override, Some(&catalog), &heuristic);
        assert!(!caps.supports_images, "catalog false wins over heuristic true");
        assert!(caps.supports_streaming, "streaming defaults on");

        let manual = resolve_capabilities(false, &overrides, Some(&catalog), &heuristic);
        assert!(manual.supports_images);
        assert!(!manual.supports_reasoning, "auto-detect off ignores catalog metadata");
        assert_eq!(manual.context_window, None);
        assert!(manual.supports_streaming);

        let fallback = resolve_capabilities(true, &no_override, None, &heuristic);
        assert!(fallback.supports_images, "heuristic used without catalog");
    }

    #[test]
    fn legacy_supports_photo_override_is_ignored() {
        let profile: ModelProfile = serde_json::from_value(json!({
            "enabled": true,
            "visible": true,
            "overrides": { "supports_photo": true, "supports_images": true }
        }))
        .unwrap();
        assert_eq!(profile.overrides.supports_images, Some(true));
        let serialized = serde_json::to_value(&profile.overrides).unwrap();
        assert!(serialized.get("supports_photo").is_none());
    }

    #[test]
    fn web_search_matrix_requires_all_three_terms() {
        assert!(web_search_enabled(true, true, true));
        assert!(!web_search_enabled(false, true, true));
        assert!(!web_search_enabled(true, false, true));
        assert!(!web_search_enabled(true, true, false));
        assert!(!web_search_enabled(true, false, false));
        assert!(!web_search_enabled(false, false, true));
    }

    #[test]
    fn unsupported_active_model_turns_global_web_search_off() {
        let mut cfg = Config::default();
        cfg.global_web_search = true;
        cfg.active_provider = "ollama".into();
        cfg.active_model = "llama3.2".into();
        let cache = CatalogCache::default();
        normalize_web_search_for_active_model(&mut cfg, &cache);
        assert!(!cfg.global_web_search);

        let mut supported = Config::default();
        supported.global_web_search = true;
        supported.active_provider = "openrouter".into();
        supported.active_model = "openai/gpt-4o".into();
        normalize_web_search_for_active_model(&mut supported, &cache);
        assert!(supported.global_web_search);
    }

    #[test]
    fn catalog_parsers_extract_provider_metadata() {
        let openrouter = json!({
            "data": [{
                "id": "google/gemini-2.5-flash",
                "name": "Google: Gemini 2.5 Flash",
                "context_length": 1048576,
                "architecture": {
                    "modality": "text+image+file+audio+video->text",
                    "input_modalities": ["text", "image", "file", "audio", "video"],
                    "output_modalities": ["text"]
                },
                "supported_parameters": ["reasoning", "include_reasoning", "stream"],
                "reasoning": { "mandatory": true, "supported_efforts": ["none", "low", "medium", "high"] },
                "top_provider": { "max_completion_tokens": 65536 }
            }]
        });
        let models = parse_catalog(Protocol::OpenaiCompat, PresetFlavor::OpenRouter, &openrouter);
        assert_eq!(models.len(), 1);
        let caps = models[0].capabilities.as_ref().unwrap();
        assert_eq!(models[0].name, "Google: Gemini 2.5 Flash");
        assert_eq!(models[0].reasoning_mandatory, Some(true));
        assert_eq!(
            models[0].reasoning_efforts,
            Some(vec![
                "none".to_string(),
                "low".to_string(),
                "medium".to_string(),
                "high".to_string()
            ])
        );
        assert_eq!(
            canonical_reasoning_levels(models[0].reasoning_efforts.as_ref().unwrap()),
            vec!["disabled", "low", "medium", "high"]
        );
        assert_eq!(caps.supports_images, Some(true));
        assert_eq!(caps.supports_files, Some(true));
        assert_eq!(caps.supports_video, Some(true));
        assert_eq!(caps.supports_audio, Some(true));
        assert_eq!(caps.supports_reasoning, Some(true));
        assert_eq!(caps.context_window, Some(1_048_576));
        assert_eq!(caps.max_output_tokens, Some(65536));

        let gemini = json!({
            "models": [
                { "name": "models/gemini-2.5-flash", "displayName": "Gemini 2.5 Flash", "inputTokenLimit": 1048576, "outputTokenLimit": 65536, "supportedGenerationMethods": ["generateContent"] },
                { "name": "models/text-embedding-004", "supportedGenerationMethods": ["embedContent"] }
            ]
        });
        let models = parse_catalog(Protocol::GeminiNative, PresetFlavor::Gemini, &gemini);
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].id, "gemini-2.5-flash");
        assert_eq!(models[0].capabilities.as_ref().unwrap().context_window, Some(1_048_576));

        let cohere = json!({
            "models": [
                { "name": "command-a-plus-05-2026", "context_length": 256000, "endpoints": ["chat"] },
                { "name": "embed-v4", "endpoints": ["embed"] }
            ]
        });
        let models = parse_catalog(Protocol::CohereNative, PresetFlavor::Cohere, &cohere);
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].id, "command-a-plus-05-2026");
    }

    #[test]
    fn heuristics_classify_common_models() {
        let gpt = heuristic_caps(PresetFlavor::OpenAi, "gpt-4o-mini");
        assert!(gpt.supports_images);
        assert!(gpt.supports_web_search);
        assert!(!gpt.supports_reasoning);

        let deepseek = heuristic_caps(PresetFlavor::DeepSeek, "deepseek-r1");
        assert!(deepseek.supports_reasoning);
        assert!(!deepseek.supports_images);

        let claude = heuristic_caps(PresetFlavor::Anthropic, "claude-sonnet-4-5-20250929");
        assert!(claude.supports_reasoning);
        assert!(claude.supports_images);
        assert!(claude.supports_files);

        let gemini = heuristic_caps(PresetFlavor::Gemini, "gemini-2.5-flash");
        assert!(gemini.supports_reasoning);
        assert!(gemini.supports_video);
        assert!(gemini.supports_audio);
        assert!(gemini.supports_web_search);

        let image = heuristic_caps(PresetFlavor::OpenRouter, "google/imagen-4");
        assert!(!image.supports_images, "image-generation models are not vision inputs");

        let gpt_chat = heuristic_caps(PresetFlavor::OpenAi, "gpt-5-chat-latest");
        assert!(!gpt_chat.supports_reasoning);
    }

    #[test]
    fn replacement_model_must_be_enabled_and_visible() {
        let view = |id: &str, enabled: bool, visible: bool| ModelView {
            id: id.into(),
            alias: String::new(),
            catalog_name: String::new(),
            enabled,
            visible,
            is_custom: false,
            in_catalog: true,
            reasoning_level: "off".into(),
            overrides: CapabilityOverrides::default(),
            capabilities: ModelCapabilities::default(),
        };
        let models = vec![
            view("active", true, true),
            view("hidden", true, false),
            view("disabled", false, true),
            view("candidate", true, true),
        ];
        assert_eq!(
            pick_visible_model(&models, "active"),
            Some("candidate".to_string())
        );
        assert_eq!(pick_visible_model(&models[..3], "active"), None);
    }

    #[test]
    fn base_url_normalization_accepts_only_clean_http_roots() {
        assert_eq!(
            normalize_base_url("  https://api.example.com/v1/  ").as_deref(),
            Some("https://api.example.com/v1")
        );
        assert_eq!(
            normalize_base_url("http://localhost:11434/v1").as_deref(),
            Some("http://localhost:11434/v1")
        );
        assert!(normalize_base_url("").is_none());
        assert!(normalize_base_url("ftp://example.com").is_none());
        assert!(normalize_base_url("file:///C:/temp").is_none());
        assert!(normalize_base_url("https://example.com/v1?x=1").is_none());
        assert!(normalize_base_url("https://example.com/v1#frag").is_none());
        assert!(normalize_base_url("not a url").is_none());
    }

    #[test]
    fn saved_headers_reject_hop_by_hop_and_injection() {
        let mut ok = BTreeMap::new();
        ok.insert("X-Title".to_string(), "Ping".to_string());
        ok.insert("HTTP-Referer".to_string(), "https://example.com".to_string());
        assert_eq!(saved_headers_problem(&ok), None);

        for (name, value) in [
            ("Host", "evil.example"),
            ("Content-Length", "10"),
            ("Connection", "close"),
            ("Transfer-Encoding", "chunked"),
            ("Upgrade", "h2c"),
            ("Bad Header", "x"),
            ("X-Test", "line1\r\nInjected: 1"),
        ] {
            let mut headers = BTreeMap::new();
            headers.insert(name.to_string(), value.to_string());
            assert_eq!(
                saved_headers_problem(&headers).as_deref(),
                Some(name),
                "{name} must be rejected"
            );
        }
    }

    #[test]
    fn model_ids_reject_whitespace_controls_and_oversize() {
        assert!(valid_model_id("gpt-4o-mini"));
        assert!(valid_model_id("openrouter/qwen3:72b"));
        assert!(!valid_model_id(""));
        assert!(!valid_model_id("a b"));
        assert!(!valid_model_id("a\nb"));
        assert!(!valid_model_id(&"x".repeat(201)));
        assert!(valid_model_id(&"x".repeat(200)));
    }
}

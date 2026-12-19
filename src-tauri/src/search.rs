use std::time::Duration;

use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};

use super::secrets::redact_text;
use super::Config;

pub(crate) const MAX_SEARCH_RESULTS: usize = 10;
const MAX_SNIPPET_CHARS: usize = 600;
const PARALLEL_SEARCH_URL: &str = "https://api.parallel.ai/v1/search";
const EXA_SEARCH_URL: &str = "https://api.exa.ai/search";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SearchEngine {
    Auto,
    Native,
    Parallel,
    Exa,
}

impl SearchEngine {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "" | "auto" => Some(Self::Auto),
            "native" => Some(Self::Native),
            "parallel" => Some(Self::Parallel),
            "exa" => Some(Self::Exa),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Native => "native",
            Self::Parallel => "parallel",
            Self::Exa => "exa",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ResolvedEngine {
    Native,
    Parallel,
    Exa,
}

impl ResolvedEngine {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Native => "Native",
            Self::Parallel => "Parallel",
            Self::Exa => "Exa",
        }
    }

    pub(crate) fn is_external(self) -> bool {
        !matches!(self, Self::Native)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct SearchResult {
    pub url: String,
    pub title: String,
    pub snippet: String,
}

fn key_for(cfg: &Config, engine: ResolvedEngine) -> &str {
    match engine {
        ResolvedEngine::Parallel => cfg.search_keys.parallel.trim(),
        ResolvedEngine::Exa => cfg.search_keys.exa.trim(),
        ResolvedEngine::Native => "",
    }
}

/// Picks the actual engine for a request: explicit choices win; `auto` prefers native
/// search on the model and otherwise falls back to a configured external engine.
pub(crate) fn resolve_engine(cfg: &Config, model_supports_native: bool) -> ResolvedEngine {
    match SearchEngine::parse(&cfg.web_search_engine).unwrap_or(SearchEngine::Auto) {
        SearchEngine::Native => ResolvedEngine::Native,
        SearchEngine::Parallel => ResolvedEngine::Parallel,
        SearchEngine::Exa => ResolvedEngine::Exa,
        SearchEngine::Auto => {
            if model_supports_native {
                ResolvedEngine::Native
            } else if !key_for(cfg, ResolvedEngine::Parallel).is_empty() {
                ResolvedEngine::Parallel
            } else if !key_for(cfg, ResolvedEngine::Exa).is_empty() {
                ResolvedEngine::Exa
            } else {
                ResolvedEngine::Native
            }
        }
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    let mut out: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        out.push('…');
    }
    out.trim().to_string()
}

fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_parallel_results(root: &Value) -> Vec<SearchResult> {
    let Some(items) = root["results"].as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        let Some(url) = item["url"].as_str().map(str::trim).filter(|u| !u.is_empty()) else {
            continue;
        };
        let title = item["title"].as_str().unwrap_or("").trim().to_string();
        let excerpt = item["excerpts"]
            .as_array()
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|part| part.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        out.push(SearchResult {
            url: url.to_string(),
            title,
            snippet: truncate_chars(&collapse_ws(&excerpt), MAX_SNIPPET_CHARS),
        });
        if out.len() >= MAX_SEARCH_RESULTS {
            break;
        }
    }
    out
}

fn parse_exa_results(root: &Value) -> Vec<SearchResult> {
    let Some(items) = root["results"].as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        let Some(url) = item["url"].as_str().map(str::trim).filter(|u| !u.is_empty()) else {
            continue;
        };
        let title = item["title"].as_str().unwrap_or("").trim().to_string();
        let highlights = item["highlights"]
            .as_array()
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|part| part.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let text = if highlights.trim().is_empty() {
            item["text"]
                .as_str()
                .or_else(|| item["summary"].as_str())
                .unwrap_or("")
                .to_string()
        } else {
            highlights
        };
        out.push(SearchResult {
            url: url.to_string(),
            title,
            snippet: truncate_chars(&collapse_ws(&text), MAX_SNIPPET_CHARS),
        });
        if out.len() >= MAX_SEARCH_RESULTS {
            break;
        }
    }
    out
}

fn search_error_body(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value["error"]["message"]
                .as_str()
                .or_else(|| value["error"].as_str())
                .or_else(|| value["message"].as_str())
                .map(String::from)
        })
        .unwrap_or_else(|| body.chars().take(300).collect())
}

async fn search_at(
    client: &Client,
    engine: ResolvedEngine,
    url: &str,
    key: &str,
    query: &str,
) -> Result<Vec<SearchResult>, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("missing API key".into());
    }
    let (body, parse): (Value, fn(&Value) -> Vec<SearchResult>) = match engine {
        ResolvedEngine::Parallel => (
            json!({
                "search_queries": [query],
                "mode": "fast",
                "advanced_settings": { "max_results": MAX_SEARCH_RESULTS }
            }),
            parse_parallel_results,
        ),
        ResolvedEngine::Exa => (
            json!({
                "query": query,
                "type": "auto",
                "numResults": MAX_SEARCH_RESULTS,
                "contents": { "highlights": true }
            }),
            parse_exa_results,
        ),
        ResolvedEngine::Native => return Err("native engine is not external".into()),
    };
    let response = client
        .post(url)
        .header("x-api-key", key)
        .timeout(Duration::from_secs(25))
        .json(&body)
        .send()
        .await
        .map_err(|err| redact_text(&err.to_string(), &[key]))?;
    if !response.status().is_success() {
        let status = response.status().to_string();
        let text = response
            .text()
            .await
            .map_err(|err| redact_text(&err.to_string(), &[key]))?;
        let body = redact_text(&search_error_body(&text), &[key]);
        return Err(format!("{status}: {body}"));
    }
    let text = response
        .text()
        .await
        .map_err(|err| redact_text(&err.to_string(), &[key]))?;
    let value: Value = serde_json::from_str(&text).map_err(|_| "invalid search response".to_string())?;
    Ok(parse(&value))
}

pub(crate) async fn external_search(
    client: &Client,
    engine: ResolvedEngine,
    key: &str,
    query: &str,
) -> Result<Vec<SearchResult>, String> {
    let url = match engine {
        ResolvedEngine::Parallel => PARALLEL_SEARCH_URL,
        ResolvedEngine::Exa => EXA_SEARCH_URL,
        ResolvedEngine::Native => return Err("native engine is not external".into()),
    };
    search_at(client, engine, url, key, query).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(engine: &str, parallel: &str, exa: &str) -> Config {
        let mut cfg = Config::default();
        cfg.web_search_engine = engine.into();
        cfg.search_keys.parallel = parallel.into();
        cfg.search_keys.exa = exa.into();
        cfg
    }

    #[test]
    fn engine_selection_matrix() {
        // auto: native-capable models always search natively.
        assert_eq!(resolve_engine(&cfg("auto", "p", "e"), true), ResolvedEngine::Native);
        assert_eq!(resolve_engine(&cfg("auto", "", ""), true), ResolvedEngine::Native);
        // auto without native support: first configured external engine, else native (no search).
        assert_eq!(resolve_engine(&cfg("auto", "p", "e"), false), ResolvedEngine::Parallel);
        assert_eq!(resolve_engine(&cfg("auto", "", "e"), false), ResolvedEngine::Exa);
        assert_eq!(resolve_engine(&cfg("auto", "", ""), false), ResolvedEngine::Native);
        // explicit choices win regardless of native support or keys.
        assert_eq!(resolve_engine(&cfg("native", "p", "e"), false), ResolvedEngine::Native);
        assert_eq!(resolve_engine(&cfg("parallel", "", "e"), true), ResolvedEngine::Parallel);
        assert_eq!(resolve_engine(&cfg("exa", "p", ""), true), ResolvedEngine::Exa);
        // empty / legacy value behaves like auto.
        assert_eq!(resolve_engine(&cfg("", "p", ""), false), ResolvedEngine::Parallel);
        assert_eq!(resolve_engine(&cfg("unknown", "", ""), true), ResolvedEngine::Native);
    }

    #[tokio::test]
    async fn external_search_posts_expected_requests() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        for engine in [ResolvedEngine::Parallel, ResolvedEngine::Exa] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let handle = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                let mut header_end = None;
                let mut content_length = 0usize;
                loop {
                    let n = stream.read(&mut chunk).unwrap();
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&chunk[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let headers = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                            for line in headers.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(pos) = header_end {
                        if buf.len() >= pos + content_length {
                            break;
                        }
                    }
                }
                let body = r#"{"results":[{"url":"https://mock.example","title":"Mock","excerpts":["p snippet"],"highlights":["e snippet"]}]}"#;
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).unwrap();
                String::from_utf8_lossy(&buf).to_string()
            });
            let client = Client::builder().build().unwrap();
            let results = search_at(
                &client,
                engine,
                &format!("http://{addr}/search"),
                "secret-key",
                "rust news",
            )
            .await
            .unwrap();
            let request = handle.join().unwrap();
            let lower = request.to_ascii_lowercase();
            assert!(lower.contains("x-api-key: secret-key"), "{lower}");
            if engine == ResolvedEngine::Parallel {
                assert!(request.contains("\"search_queries\":[\"rust news\"]"));
            } else {
                assert!(request.contains("\"query\":\"rust news\""));
                assert!(request.contains("\"highlights\":true"));
            }
            assert_eq!(results[0].url, "https://mock.example");
            assert!(results[0].snippet.contains("snippet"));
        }
    }

    #[test]
    fn parses_parallel_and_exa_results() {
        let parallel = json!({
            "search_id": "s",
            "results": [
                { "url": "https://a.example/x", "title": "A", "excerpts": ["first line", "second line"] },
                { "url": "https://b.example/", "excerpts": [] },
                { "title": "no url" }
            ]
        });
        let out = parse_parallel_results(&parallel);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].url, "https://a.example/x");
        assert_eq!(out[0].title, "A");
        assert_eq!(out[0].snippet, "first line second line");
        assert_eq!(out[1].snippet, "");

        let exa = json!({
            "results": [
                { "url": "https://c.example/", "title": "C", "highlights": ["snippet one"] },
                { "url": "https://d.example/", "title": "D", "text": "fallback text" }
            ]
        });
        let out = parse_exa_results(&exa);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].snippet, "snippet one");
        assert_eq!(out[1].snippet, "fallback text");
    }

    #[test]
    fn parsers_cap_results_and_skip_invalid_items() {
        let many: Vec<Value> = (0..25)
            .map(|i| json!({ "url": format!("https://e{i}.example/"), "title": format!("T{i}") }))
            .collect();
        let out = parse_parallel_results(&json!({ "results": many }));
        assert_eq!(out.len(), MAX_SEARCH_RESULTS);
        let exa = json!({
            "results": [
                { "title": "no url" },
                { "url": "  " },
                { "url": "https://ok.example", "title": "" }
            ]
        });
        let out = parse_exa_results(&exa);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].url, "https://ok.example");
        assert!(out[0].title.is_empty());
    }

    #[tokio::test]
    async fn search_errors_are_localized_safe_and_redacted() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let client = Client::builder().build().unwrap();
        let err = search_at(
            &client,
            ResolvedEngine::Parallel,
            "http://127.0.0.1:9/search",
            "  ",
            "q",
        )
        .await
        .unwrap_err();
        assert_eq!(err, "missing API key");
        let err = external_search(&client, ResolvedEngine::Native, "k", "q")
            .await
            .unwrap_err();
        assert_eq!(err, "native engine is not external");

        for (status_line, body, expected) in [
            (
                "401 Unauthorized",
                r#"{"error":{"message":"bad key secret-key-123"}}"#,
                "401",
            ),
            (
                "500 Internal Server Error",
                "<html>oops secret-key-123</html>",
                "500",
            ),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let body = body.to_string();
            let status_line = status_line.to_string();
            let handle = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf);
                let response = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            });
            let err = search_at(
                &client,
                ResolvedEngine::Exa,
                &format!("http://{addr}/search"),
                "secret-key-123",
                "q",
            )
            .await
            .unwrap_err();
            handle.join().unwrap();
            assert!(err.contains(expected), "{err}");
            assert!(err.contains("[redacted]"), "{err}");
            assert!(!err.contains("secret-key-123"), "{err}");
        }

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let body = "not json";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        });
        let err = search_at(
            &client,
            ResolvedEngine::Parallel,
            &format!("http://{addr}/search"),
            "k",
            "q",
        )
        .await
        .unwrap_err();
        handle.join().unwrap();
        assert_eq!(err, "invalid search response");
    }
}

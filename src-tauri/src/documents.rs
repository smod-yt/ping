use anydoc::{Format, ConvertError};

const TEXT_EXTENSIONS: &[&str] = &[
    "txt", "text", "md", "markdown", "mdx", "rst", "adoc", "asciidoc", "org", "tex", "latex",
    "csv", "tsv", "json", "jsonl", "ndjson", "json5", "jsonc", "xml", "html", "htm", "xhtml",
    "css", "scss", "sass", "less", "js", "mjs", "cjs", "jsx", "ts", "tsx", "vue", "svelte",
    "py", "pyw", "rb", "go", "rs", "java", "kt", "kts", "scala", "groovy", "c", "h", "cc",
    "cpp", "cxx", "hpp", "hh", "cs", "php", "swift", "m", "mm", "dart", "lua", "r", "pl", "pm",
    "sh", "bash", "zsh", "fish", "bat", "cmd", "ps1", "psm1", "sql", "yaml", "yml", "toml",
    "ini", "cfg", "conf", "properties", "env", "log", "srt", "vtt", "ass", "diff", "patch",
    "gradle", "cmake", "graphql", "gql", "proto", "avsc", "svg", "xaml", "plist",
];

const TEXT_MIMES: &[&str] = &[
    "application/json",
    "application/xml",
    "application/javascript",
    "application/x-javascript",
    "application/yaml",
    "application/x-yaml",
    "application/toml",
    "application/sql",
    "application/x-sh",
    "application/x-httpd-php",
    "image/svg+xml",
];

#[derive(Debug)]
pub(crate) enum ExtractError {
    Unsupported,
    Encrypted,
    NeedsOcr,
    Empty,
    ResourceLimit,
    Failed(String),
}

fn extension_of(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let Some((_, ext)) = base.rsplit_once('.') else {
        return String::new();
    };
    let lower = ext.trim().to_ascii_lowercase();
    if !lower.is_empty()
        && lower.len() <= 10
        && lower.chars().all(|c| c.is_ascii_alphanumeric())
    {
        lower
    } else {
        String::new()
    }
}

fn is_text_mime(mime: &str) -> bool {
    let lower = mime.trim().to_ascii_lowercase();
    lower.starts_with("text/") || TEXT_MIMES.contains(&lower.as_str())
}

fn has_utf16_bom(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF])
}

fn looks_binary(bytes: &[u8]) -> bool {
    !has_utf16_bom(bytes) && bytes.contains(&0)
}

fn decode_text(bytes: &[u8], allow_legacy: bool) -> Option<String> {
    if bytes.is_empty() || looks_binary(bytes) {
        return None;
    }
    let text = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(rest).into_owned()
    } else if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let (text, _, _) = encoding_rs::UTF_16LE.decode(rest);
        text.into_owned()
    } else if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let (text, _, _) = encoding_rs::UTF_16BE.decode(rest);
        text.into_owned()
    } else if let Ok(text) = std::str::from_utf8(bytes) {
        text.to_string()
    } else if allow_legacy {
        let mut detector =
            chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
        detector.feed(bytes, true);
        let encoding = detector.guess(None, chardetng::Utf8Detection::Deny);
        let (text, _, _) = encoding.decode(bytes);
        text.into_owned()
    } else {
        return None;
    };
    let text = text.trim_start_matches('\u{feff}');
    if text.chars().count() > 0 {
        let suspicious = text
            .chars()
            .filter(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t' | '\u{0c}'))
            .count();
        if suspicious * 50 > text.chars().count() {
            return None;
        }
    }
    Some(text.to_string())
}

fn plain_text(bytes: &[u8], ext: &str, mime: &str) -> Option<String> {
    let known = TEXT_EXTENSIONS.contains(&ext) || is_text_mime(mime);
    let allow_legacy = known || has_utf16_bom(bytes) || bytes.starts_with(&[0xEF, 0xBB, 0xBF]);
    decode_text(bytes, allow_legacy)
}

fn finish_text(text: String) -> Result<String, ExtractError> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        Err(ExtractError::Empty)
    } else {
        Ok(trimmed.to_string())
    }
}

fn convert_anydoc(bytes: &[u8], format: Format) -> Result<String, ExtractError> {
    match anydoc::to_markdown_bytes(bytes, Some(format)) {
        Ok(text) => finish_text(text),
        Err(ConvertError::Encrypted) => Err(ExtractError::Encrypted),
        Err(ConvertError::NeedsOcr { .. }) => Err(ExtractError::NeedsOcr),
        Err(ConvertError::ResourceLimit { .. }) => Err(ExtractError::ResourceLimit),
        Err(ConvertError::Unsupported(_)) | Err(ConvertError::Malformed { .. }) => {
            Err(ExtractError::Unsupported)
        }
        Err(err) => Err(ExtractError::Failed(err.to_string().chars().take(200).collect())),
    }
}

pub(crate) fn extract(name: &str, mime: &str, bytes: &[u8]) -> Result<String, ExtractError> {
    if bytes.is_empty() {
        return Err(ExtractError::Empty);
    }
    let ext = extension_of(name);
    if let Some(format) = Format::from_extension(&ext).filter(|f| *f != Format::Csv) {
        return match convert_anydoc(bytes, format) {
            Ok(text) => Ok(text),
            Err(
                err @ (ExtractError::Encrypted
                | ExtractError::NeedsOcr
                | ExtractError::ResourceLimit),
            ) => Err(err),
            Err(err) if matches!(ext.as_str(), "doc" | "xls" | "ppt") => {
                // Office files exported as HTML/plain text are common.
                match decode_text(bytes, true) {
                    Some(text) => finish_text(text),
                    None => Err(err),
                }
            }
            Err(err) => Err(err),
        };
    }
    if let Some(format) = Format::from_bytes(bytes) {
        return convert_anydoc(bytes, format);
    }
    match plain_text(bytes, &ext, mime) {
        Some(text) => finish_text(text),
        None => Err(ExtractError::Unsupported),
    }
}

pub(crate) fn clip_chars(text: &str, max_chars: usize) -> (&str, bool) {
    match text.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => (&text[..byte_idx], true),
        None => (text, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_utf8_and_utf16_text() {
        assert_eq!(extract("note.txt", "text/plain", "Привет\r\nмир".as_bytes()).unwrap(), "Привет\nмир");
        let mut utf16 = Vec::from([0xFF, 0xFE]);
        for unit in "Hello".encode_utf16() {
            utf16.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(extract("note.txt", "text/plain", &utf16).unwrap(), "Hello");
    }

    #[test]
    fn extracts_legacy_cyrillic_text() {
        // "Привет, это текстовый файл в кодировке Windows-1251."
        let cp1251: Vec<u8> = vec![
            0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2, 0x2C, 0x20, 0xFD, 0xF2, 0xEE, 0x20, 0xF2, 0xE5,
            0xEA, 0xF1, 0xF2, 0xEE, 0xE2, 0xFB, 0xE9, 0x20, 0xF4, 0xE0, 0xE9, 0xEB, 0x20, 0xE2,
            0x20, 0xEA, 0xEE, 0xE4, 0xE8, 0xF0, 0xEE, 0xE2, 0xEA, 0xE5, 0x20, 0x57, 0x69, 0x6E,
            0x64, 0x6F, 0x77, 0x73, 0x2D, 0x31, 0x32, 0x35, 0x31, 0x2E,
        ];
        let text = extract("note.txt", "text/plain", &cp1251).unwrap();
        assert!(text.contains("Привет"), "{text}");
    }

    #[test]
    fn extracts_rich_text_documents() {
        let rtf = br"{\rtf1\ansi Hello\par World}";
        let text = extract("note.rtf", "application/rtf", rtf).unwrap();
        assert!(text.contains("Hello") && text.contains("World"), "{text}");
    }

    #[test]
    fn rejects_binary_and_empty_files() {
        assert!(matches!(extract("data.bin", "application/octet-stream", &[0, 1, 2, 3]), Err(ExtractError::Unsupported)));
        assert!(matches!(extract("note.txt", "text/plain", b"   \n "), Err(ExtractError::Empty)));
        assert!(matches!(extract("bad.pdf", "application/pdf", b"%PDF-1.4 garbage"), Err(ExtractError::Unsupported) | Err(ExtractError::Failed(_))));
    }

    #[test]
    fn clips_text_on_char_boundaries() {
        assert_eq!(clip_chars("Привет", 3), ("При", true));
        assert_eq!(clip_chars("Привет", 6), ("Привет", false));
        assert_eq!(clip_chars("abc", 0), ("", true));
    }
}

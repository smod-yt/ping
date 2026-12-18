use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex, OnceLock,
    },
    time::Duration,
};

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, Window,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;

const WIDTH: f64 = 640.0;
const BAR: f64 = 56.0;
const EDGE_MARGIN: f64 = 24.0;
const TOAST_W: f64 = 340.0;
const TOAST_H: f64 = 56.0;
const SETTINGS_ICON_SIZE: u32 = 128;
const SETTINGS_ICON: &[u8] = include_bytes!("../icons/settings-logo.rgba");
const MAX_HEIGHT_RATIO: f64 = 0.72;
const IDLE_TIMEOUT: Duration = Duration::from_secs(90);
const HINT_DELAY: Duration = Duration::from_secs(4);
const BUILTIN_EN: &str = include_str!("../../src/locales/en-US.json");
const BUILTIN_RU: &str = include_str!("../../src/locales/ru-RU.json");
const BUILTIN_RU_ID: &str = "builtin:ru-RU";
const BUILTIN_EN_ID: &str = "builtin:en-US";
const MAX_LOCALE_BYTES: usize = 512 * 1024;

fn default_screen() -> String {
    "primary".into()
}

fn default_position() -> String {
    "center-below".into()
}

fn default_true() -> bool {
    true
}

fn default_close_protection() -> u8 {
    3
}

fn normalize_close_protection(level: u8) -> u8 {
    level.clamp(1, 4)
}

#[derive(Serialize, Deserialize, Clone)]
struct Config {
    api_key: String,
    model: String,
    hotkey: String,
    system_prompt: String,
    #[serde(default = "default_screen")]
    screen: String,
    #[serde(default)]
    monitor: String,
    #[serde(default = "default_position")]
    position: String,
    #[serde(default = "default_true")]
    calculator: bool,
    #[serde(default = "default_true")]
    voice_input: bool,
    #[serde(default)]
    voice_language: String,
    #[serde(default = "default_close_protection")]
    close_protection: u8,
    #[serde(default)]
    ui_language: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model: String::new(),
            hotkey: "Ctrl+Space".into(),
            system_prompt: String::new(),
            screen: default_screen(),
            monitor: String::new(),
            position: default_position(),
            calculator: true,
            voice_input: true,
            voice_language: String::new(),
            close_protection: default_close_protection(),
            ui_language: String::new(),
        }
    }
}

#[derive(Serialize)]
struct Settings {
    hotkey: String,
    screen: String,
    monitor: String,
    position: String,
    calculator: bool,
    voice_input: bool,
    voice_language: String,
    close_protection: u8,
    ui_language: String,
    autostart: bool,
    version: String,
}

#[derive(Default)]
struct TrayItems {
    items: Mutex<Option<TrayMenuItems>>,
}

struct TrayMenuItems {
    settings: MenuItem<tauri::Wry>,
    autostart: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

#[derive(Serialize, Clone)]
struct LanguageInfo {
    id: String,
    code: String,
    name: String,
    builtin: bool,
    missing: Vec<String>,
}

#[derive(Serialize)]
struct ResolvedLanguage {
    id: String,
    code: String,
    strings: BTreeMap<String, String>,
}

#[derive(Clone)]
struct LocaleEntry {
    id: String,
    code: String,
    name: String,
    builtin: bool,
    strings: BTreeMap<String, String>,
    missing: Vec<String>,
    path: Option<PathBuf>,
}

struct ParsedLocale {
    code: String,
    name: String,
    strings: BTreeMap<String, String>,
    missing: Vec<String>,
}

#[derive(Default)]
struct LangStoreLock(Mutex<()>);

#[derive(Debug)]
struct LangErr {
    key: &'static str,
    args: Vec<(String, String)>,
}

fn lang_err(key: &'static str) -> LangErr {
    LangErr {
        key,
        args: Vec::new(),
    }
}

#[derive(Serialize)]
struct MonitorInfo {
    id: String,
    width: u32,
    height: u32,
    primary: bool,
}

#[derive(Default)]
struct HotkeyState {
    current: Mutex<String>,
    suspended: AtomicBool,
}

// Whether the window is anchored by its top edge (grows downward) or bottom edge (grows upward).
#[derive(Default)]
struct TopAnchor(AtomicBool);

fn normalize_screen(value: &str) -> String {
    match value {
        "active" | "cursor" | "custom" => value,
        _ => "primary",
    }
    .into()
}

fn normalize_position(value: &str) -> String {
    match value {
        "center-above" | "top-center" | "bottom-center" | "top-left" | "top-right"
        | "bottom-left" | "bottom-right" => value,
        _ => "center-below",
    }
    .into()
}

#[derive(Default)]
struct Gen(AtomicU64);

#[derive(Default)]
struct Listening(AtomicBool);

// Closing needs confirmation while there is typed text, voice input, or a running generation.
#[derive(Default)]
struct Protected(AtomicBool);

// 0 = not closing; otherwise the token of the close animation in progress.
#[derive(Default)]
struct Closing(AtomicU64);

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("config.json"))
}

fn read_config_file(app: &AppHandle) -> Result<Config, String> {
    let path = config_path(app)?;
    if path.exists() {
        serde_json::from_str::<Config>(&fs::read_to_string(&path).map_err(|e| e.to_string())?)
            .map_err(|e| format!("{}: {e}", path.display()))
    } else {
        let cfg = Config::default();
        fs::write(&path, serde_json::to_string_pretty(&cfg).unwrap()).map_err(|e| e.to_string())?;
        Ok(cfg)
    }
}

fn save_config_file(app: &AppHandle, cfg: &Config) -> Result<(), String> {
    let path = config_path(app)?;
    let dir = path.parent().ok_or_else(|| "no config directory".to_string())?;
    write_atomic(dir, &path, &serde_json::to_string_pretty(cfg).unwrap())
        .map_err(|e| e.to_string())
}

fn load_config(app: &AppHandle) -> Result<Config, String> {
    let mut cfg = read_config_file(app)?;
    if let Ok(key) = std::env::var("OPENROUTER_API_KEY") {
        if !key.trim().is_empty() {
            cfg.api_key = key;
        }
    }
    if let Ok(model) = std::env::var("PING_MODEL") {
        if !model.trim().is_empty() {
            cfg.model = model;
        }
    }
    Ok(cfg)
}

#[cfg(windows)]
fn system_locale() -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(locale_name: *mut u16, cch_locale_name: i32) -> i32;
    }
    let mut buf = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len > 0 {
        String::from_utf16_lossy(&buf[..len as usize - 1])
    } else {
        "en-US".into()
    }
}

#[cfg(not(windows))]
fn system_locale() -> String {
    std::env::var("LANG")
        .or_else(|_| std::env::var("LC_ALL"))
        .ok()
        .and_then(|value| value.split('.').next().map(|v| v.replace('_', "-")))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "en-US".into())
}

fn builtin_en_locale() -> LocaleEntry {
    let (code, name, strings) =
        parse_locale_raw(BUILTIN_EN).expect("valid built-in en-US locale");
    let (strings, _) = finalize_strings(strings);
    LocaleEntry {
        id: BUILTIN_EN_ID.into(),
        code,
        name,
        builtin: true,
        strings,
        missing: Vec::new(),
        path: None,
    }
}

fn builtin_ru_locale() -> LocaleEntry {
    let (code, name, strings) =
        parse_locale_raw(BUILTIN_RU).expect("valid built-in ru-RU locale");
    let (strings, missing) = finalize_strings(strings);
    LocaleEntry {
        id: BUILTIN_RU_ID.into(),
        code,
        name,
        builtin: true,
        strings,
        missing,
        path: None,
    }
}

fn canonical_keys() -> &'static BTreeSet<String> {
    static KEYS: OnceLock<BTreeSet<String>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let (_, _, strings) =
            parse_locale_raw(BUILTIN_EN).expect("valid built-in en-US locale");
        strings.keys().cloned().collect()
    })
}

fn languages_dir_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join("languages"))
}

fn ensure_languages_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = languages_dir_path(app).ok_or_else(|| "no config directory".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[cfg(windows)]
fn replace_file(tmp: &Path, target: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    let from: Vec<u16> = tmp.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let to: Vec<u16> = target
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let ok = unsafe {
        MoveFileExW(
            from.as_ptr(),
            to.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if ok == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn replace_file(tmp: &Path, target: &Path) -> std::io::Result<()> {
    fs::rename(tmp, target)
}

fn write_atomic(dir: &Path, target: &Path, content: &str) -> std::io::Result<()> {
    let name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("file");
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    fs::write(&tmp, content)?;
    let result = replace_file(&tmp, target);
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

// Translation values are always inserted with textContent; stripping markup also removes
// any HTML/script payload that could be present in a dropped or hand-edited locale file.
fn sanitize_text(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let starts_with = |at: usize, pattern: &str| -> bool {
        let pat: Vec<char> = pattern.chars().collect();
        at + pat.len() <= chars.len()
            && pat
                .iter()
                .enumerate()
                .all(|(offset, ch)| chars[at + offset].to_ascii_lowercase() == *ch)
    };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '<' {
            let block_end = if starts_with(i, "<script") {
                Some("</script>")
            } else if starts_with(i, "<style") {
                Some("</style>")
            } else {
                None
            };
            if let Some(end) = block_end {
                let end_chars: Vec<char> = end.chars().collect();
                let mut j = i + 1;
                while j + end_chars.len() <= chars.len() {
                    if end_chars
                        .iter()
                        .enumerate()
                        .all(|(offset, ch)| chars[j + offset].to_ascii_lowercase() == *ch)
                    {
                        j += end_chars.len();
                        while j < chars.len() && chars[j] != '>' {
                            j += 1;
                        }
                        if j < chars.len() {
                            j += 1;
                        }
                        break;
                    }
                    j += 1;
                }
                i = j.max(i + 1);
                continue;
            }
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '>' && j - i < 1024 {
                j += 1;
            }
            i = if j < chars.len() && chars[j] == '>' {
                j + 1
            } else {
                i + 1
            };
            continue;
        }
        if (c.is_control() && c != '\n' && c != '\t' && c != '\r') || c == '\u{feff}' {
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn valid_language_code(code: &str) -> bool {
    if code.is_empty() || code.len() > 35 {
        return false;
    }
    let mut parts = code.split('-');
    let Some(first) = parts.next() else {
        return false;
    };
    if !(2..=3).contains(&first.len()) || !first.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    parts.all(|part| {
        (2..=8).contains(&part.len()) && part.chars().all(|c| c.is_ascii_alphanumeric())
    })
}

fn flatten_strings(
    value: &Value,
    prefix: &str,
    out: &mut BTreeMap<String, String>,
) -> Result<(), LangErr> {
    let Some(map) = value.as_object() else {
        return Err(lang_err("error.lang_strings"));
    };
    for (key, value) in map {
        if key.is_empty() {
            continue;
        }
        let full = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        match value {
            Value::String(text) => {
                out.insert(full, sanitize_text(text));
            }
            Value::Object(_) => flatten_strings(value, &full, out)?,
            _ => return Err(lang_err("error.lang_strings")),
        }
    }
    Ok(())
}

fn parse_locale_raw(raw: &str) -> Result<(String, String, BTreeMap<String, String>), LangErr> {
    if raw.len() > MAX_LOCALE_BYTES {
        return Err(lang_err("error.lang_too_large"));
    }
    let text = raw.trim_start_matches('\u{feff}');
    let value: Value = json5::from_str(text).map_err(|_| lang_err("error.lang_json"))?;
    let Some(obj) = value.as_object() else {
        return Err(lang_err("error.lang_fields"));
    };
    if !obj.contains_key("code") || !obj.contains_key("name") || !obj.contains_key("strings") {
        return Err(lang_err("error.lang_fields"));
    }
    let code_raw = obj
        .get("code")
        .and_then(Value::as_str)
        .ok_or_else(|| lang_err("error.lang_code"))?;
    let code = sanitize_text(code_raw).trim().to_string();
    if !valid_language_code(&code) {
        return Err(lang_err("error.lang_code"));
    }
    let name_raw = obj
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| lang_err("error.lang_name"))?;
    let name = sanitize_text(name_raw).trim().to_string();
    if name.is_empty() {
        return Err(lang_err("error.lang_name"));
    }
    let Some(strings_value) = obj.get("strings") else {
        return Err(lang_err("error.lang_fields"));
    };
    let mut strings = BTreeMap::new();
    flatten_strings(strings_value, "", &mut strings)?;
    Ok((code, name, strings))
}

fn finalize_strings(
    mut strings: BTreeMap<String, String>,
) -> (BTreeMap<String, String>, Vec<String>) {
    let canonical = canonical_keys();
    let missing: Vec<String> = canonical
        .iter()
        .filter(|key| {
            strings
                .get(*key)
                .map(|value| value.trim().is_empty())
                .unwrap_or(true)
        })
        .cloned()
        .collect();
    strings.retain(|key, _| canonical.contains(key));
    (strings, missing)
}

fn parse_locale(raw: &str) -> Result<ParsedLocale, LangErr> {
    let (code, name, strings) = parse_locale_raw(raw)?;
    let (strings, missing) = finalize_strings(strings);
    Ok(ParsedLocale {
        code,
        name,
        strings,
        missing,
    })
}

fn is_reserved_windows_name(name: &str) -> bool {
    let base = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches([' ', '.'])
        .to_ascii_uppercase();
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    for prefix in ["COM", "LPT"] {
        if let Some(rest) = base.strip_prefix(prefix) {
            if rest.len() == 1 && matches!(rest.as_bytes()[0], b'1'..=b'9') {
                return true;
            }
        }
    }
    false
}

fn sanitize_file_id(input: &str) -> String {
    let base = input.rsplit(['/', '\\']).next().unwrap_or(input).trim();
    let stem = if base.to_ascii_lowercase().ends_with(".json") {
        &base[..base.len() - 5]
    } else {
        base
    };
    let mut out = String::new();
    for ch in stem.chars() {
        if ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.' | ' ') {
            out.push(ch);
        } else if !ch.is_control() {
            out.push('-');
        }
    }
    let mut id = out.trim_matches([' ', '.']).to_string();
    if id.is_empty() {
        id = "language".into();
    }
    if is_reserved_windows_name(&id) {
        id = format!("_{id}");
    }
    if id.chars().count() > 60 {
        id = id
            .chars()
            .take(60)
            .collect::<String>()
            .trim_end_matches([' ', '.'])
            .to_string();
    }
    if id.is_empty() {
        id = "language".into();
    }
    id
}

fn is_safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= 60
        && id == id.trim_matches([' ', '.'])
        && !is_reserved_windows_name(id)
        && id
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' '))
}

fn read_custom_entries(app: &AppHandle) -> Result<Vec<LocaleEntry>, String> {
    let Some(dir) = languages_dir_path(app) else {
        return Ok(Vec::new());
    };
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let Ok(dir_canon) = fs::canonicalize(&dir) else {
        return Ok(Vec::new());
    };
    let mut list = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() || file_type.is_symlink() {
            continue;
        }
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("json"))
            != Some(true)
        {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if !is_safe_id(stem) {
            continue;
        }
        if entry.metadata().map(|meta| meta.len()).unwrap_or(0) > MAX_LOCALE_BYTES as u64 {
            continue;
        }
        let Ok(canon) = fs::canonicalize(&path) else {
            continue;
        };
        if canon.parent() != Some(dir_canon.as_path()) {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(parsed) = parse_locale(&raw) else {
            continue;
        };
        list.push(LocaleEntry {
            id: stem.to_string(),
            code: parsed.code,
            name: parsed.name,
            builtin: false,
            strings: parsed.strings,
            missing: parsed.missing,
            path: Some(path),
        });
    }
    list.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.to_lowercase().cmp(&b.id.to_lowercase()))
    });
    Ok(list)
}

fn available_entries(app: &AppHandle) -> Vec<LocaleEntry> {
    let mut list = vec![builtin_ru_locale(), builtin_en_locale()];
    if let Ok(custom) = read_custom_entries(app) {
        list.extend(custom);
    }
    list
}

fn find_entry_by_id(app: &AppHandle, id: &str) -> Option<LocaleEntry> {
    let wanted = id.trim();
    if wanted.is_empty() {
        return None;
    }
    available_entries(app)
        .into_iter()
        .find(|entry| entry.id.eq_ignore_ascii_case(wanted))
}

fn resolve_preference(app: &AppHandle, pref: &str) -> Option<LocaleEntry> {
    let wanted = pref.trim();
    if wanted.is_empty() {
        return None;
    }
    let entries = available_entries(app);
    if let Some(entry) = entries
        .iter()
        .find(|entry| entry.id.eq_ignore_ascii_case(wanted))
    {
        return Some(entry.clone());
    }
    if wanted.eq_ignore_ascii_case("ru-RU") {
        return entries
            .iter()
            .find(|entry| entry.id == BUILTIN_RU_ID)
            .cloned();
    }
    if wanted.eq_ignore_ascii_case("en-US") {
        return entries
            .iter()
            .find(|entry| entry.id == BUILTIN_EN_ID)
            .cloned();
    }
    entries
        .into_iter()
        .find(|entry| entry.code.eq_ignore_ascii_case(wanted))
}

fn preference_id(app: &AppHandle, pref: &str) -> String {
    resolve_preference(app, pref)
        .map(|entry| entry.id)
        .unwrap_or_else(|| pref.trim().to_string())
}

fn locale_for_system(app: &AppHandle, system: &str) -> Option<LocaleEntry> {
    let entries = available_entries(app);
    if let Some(locale) = entries
        .iter()
        .find(|entry| entry.code.eq_ignore_ascii_case(system.trim()))
    {
        return Some(locale.clone());
    }
    let primary = system
        .split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    if primary.is_empty() {
        return None;
    }
    entries
        .into_iter()
        .find(|entry| entry.code.split('-').next().unwrap_or("").to_lowercase() == primary)
}

fn effective_locale(app: &AppHandle) -> LocaleEntry {
    let cfg = read_config_file(app).unwrap_or_default();
    let selected = if cfg.ui_language.trim().is_empty() {
        None
    } else {
        resolve_preference(app, &cfg.ui_language)
    };
    let selected = selected.or_else(|| locale_for_system(app, &system_locale()));
    let base = builtin_en_locale();
    let mut merged = base.strings;
    match selected {
        Some(locale) => {
            for (key, value) in &locale.strings {
                if !value.trim().is_empty() {
                    merged.insert(key.clone(), value.clone());
                }
            }
            LocaleEntry {
                id: locale.id,
                code: locale.code,
                name: locale.name,
                builtin: locale.builtin,
                strings: merged,
                missing: locale.missing,
                path: locale.path,
            }
        }
        None => LocaleEntry {
            id: base.id,
            code: base.code,
            name: base.name,
            builtin: true,
            strings: merged,
            missing: Vec::new(),
            path: None,
        },
    }
}

fn tr(app: &AppHandle, key: &str, args: &[(&str, &str)]) -> String {
    let locale = effective_locale(app);
    let mut text = locale
        .strings
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_string());
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

fn lang_err_text(app: &AppHandle, err: LangErr) -> String {
    let args: Vec<(&str, &str)> = err
        .args
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    tr(app, err.key, &args)
}

enum LocaleNode {
    Leaf(String),
    Branch(BTreeMap<String, LocaleNode>),
}

fn insert_locale_node(map: &mut BTreeMap<String, LocaleNode>, parts: &[&str], value: &str) {
    let Some((first, rest)) = parts.split_first() else {
        return;
    };
    if rest.is_empty() {
        map.insert((*first).to_string(), LocaleNode::Leaf(value.to_string()));
        return;
    }
    let node = map
        .entry((*first).to_string())
        .or_insert_with(|| LocaleNode::Branch(BTreeMap::new()));
    if let LocaleNode::Branch(children) = node {
        insert_locale_node(children, rest, value);
    }
}

fn write_locale_tree(
    out: &mut String,
    map: &BTreeMap<String, LocaleNode>,
    indent: usize,
    comment_groups: bool,
) {
    let pad = "  ".repeat(indent);
    let mut iter = map.iter().peekable();
    while let Some((key, node)) = iter.next() {
        let comma = if iter.peek().is_some() { "," } else { "" };
        let key_json = serde_json::to_string(key).unwrap();
        match node {
            LocaleNode::Leaf(value) => {
                out.push_str(&format!(
                    "{pad}{key_json}: {}{comma}\n",
                    serde_json::to_string(value).unwrap()
                ));
            }
            LocaleNode::Branch(children) => {
                if comment_groups {
                    out.push_str(&format!("{pad}// {key}\n"));
                }
                out.push_str(&format!("{pad}{key_json}: {{\n"));
                write_locale_tree(out, children, indent + 1, false);
                out.push_str(&format!("{pad}}}{comma}\n"));
            }
        }
    }
}

fn serialize_locale_jsonc(code: &str, name: &str, strings: &BTreeMap<String, String>) -> String {
    let mut tree: BTreeMap<String, LocaleNode> = BTreeMap::new();
    for (key, value) in strings {
        let parts: Vec<&str> = key.split('.').filter(|part| !part.is_empty()).collect();
        insert_locale_node(&mut tree, &parts, value);
    }
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  // Код языка / Language code (example: \"de-DE\" or \"ru-RU\")\n");
    out.push_str(&format!(
        "  \"code\": {},\n",
        serde_json::to_string(code).unwrap()
    ));
    out.push_str("  // Название языка на нём самом / Language name in its own language\n");
    out.push_str(&format!(
        "  \"name\": {},\n",
        serde_json::to_string(name).unwrap()
    ));
    out.push_str("  \"strings\": {\n");
    write_locale_tree(&mut out, &tree, 2, true);
    out.push_str("  }\n}\n");
    out
}

#[cfg(windows)]
fn open_in_system_editor(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show_cmd: i32,
        ) -> *mut std::ffi::c_void;
    }
    let verb: Vec<u16> = "openas\0".encode_utf16().collect();
    let file: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err("openas failed".into())
    }
}

#[cfg(not(windows))]
fn open_in_system_editor(_path: &Path) -> Result<(), String> {
    Err("openas unsupported".into())
}

#[tauri::command]
fn list_languages(app: AppHandle) -> Result<Vec<LanguageInfo>, String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    Ok(available_entries(&app)
        .into_iter()
        .map(|entry| LanguageInfo {
            id: entry.id,
            code: entry.code,
            name: entry.name,
            builtin: entry.builtin,
            missing: entry.missing,
        })
        .collect())
}

#[tauri::command]
fn get_ui_language(app: AppHandle) -> ResolvedLanguage {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let locale = effective_locale(&app);
    ResolvedLanguage {
        id: locale.id,
        code: locale.code,
        strings: locale.strings,
    }
}

#[tauri::command]
fn set_ui_language(app: AppHandle, id: String) -> Result<(), String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let trimmed = id.trim();
    let entry = if trimmed.is_empty() {
        None
    } else {
        Some(
            find_entry_by_id(&app, trimmed)
                .or_else(|| {
                    if trimmed.eq_ignore_ascii_case("ru-RU") || trimmed.eq_ignore_ascii_case("en-US")
                    {
                        find_entry_by_id(
                            &app,
                            if trimmed.eq_ignore_ascii_case("ru-RU") {
                                BUILTIN_RU_ID
                            } else {
                                BUILTIN_EN_ID
                            },
                        )
                    } else {
                        None
                    }
                })
                .ok_or_else(|| tr(&app, "error.lang_not_found", &[("id", trimmed)]))?,
        )
    };
    let mut cfg = read_config_file(&app)?;
    cfg.ui_language = entry.map(|e| e.id).unwrap_or_default();
    save_config_file(&app, &cfg)?;
    refresh_tray_labels(&app);
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn language_file_id(filename: String) -> String {
    sanitize_file_id(&filename)
}

#[tauri::command]
fn add_language(
    app: AppHandle,
    content: String,
    filename: String,
    overwrite: bool,
) -> Result<LanguageInfo, String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let parsed = parse_locale(&content).map_err(|err| lang_err_text(&app, err))?;
    let id = if filename.trim().is_empty() {
        sanitize_file_id(&parsed.code)
    } else {
        sanitize_file_id(&filename)
    };
    let dir = ensure_languages_dir(&app)
        .map_err(|err| tr(&app, "error.lang_io", &[("err", &err)]))?;
    let custom = read_custom_entries(&app).unwrap_or_default();
    let existing = custom
        .into_iter()
        .find(|entry| entry.id.eq_ignore_ascii_case(&id));
    let target = if let Some(entry) = existing {
        if !overwrite {
            return Err(tr(&app, "error.lang_exists", &[("id", &entry.id)]));
        }
        entry
            .path
            .ok_or_else(|| tr(&app, "error.lang_io", &[("err", "missing path")]))?
    } else {
        dir.join(format!("{id}.json"))
    };
    if target.parent() != Some(dir.as_path()) {
        return Err(tr(&app, "error.lang_io", &[("err", "invalid path")]));
    }
    write_atomic(&dir, &target, &content)
        .map_err(|err| tr(&app, "error.lang_io", &[("err", &err.to_string())]))?;
    refresh_tray_labels(&app);
    let _ = app.emit("ping:settings", ());
    Ok(LanguageInfo {
        id,
        code: parsed.code,
        name: parsed.name,
        builtin: false,
        missing: parsed.missing,
    })
}

#[tauri::command]
fn delete_language(app: AppHandle, id: String) -> Result<(), String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let wanted = id.trim();
    let custom = read_custom_entries(&app)
        .map_err(|err| tr(&app, "error.lang_delete", &[("err", &err)]))?;
    let entry = custom
        .into_iter()
        .find(|entry| entry.id.eq_ignore_ascii_case(wanted));
    let Some(entry) = entry else {
        if wanted.eq_ignore_ascii_case(BUILTIN_RU_ID)
            || wanted.eq_ignore_ascii_case(BUILTIN_EN_ID)
            || wanted.eq_ignore_ascii_case("ru-RU")
            || wanted.eq_ignore_ascii_case("en-US")
        {
            return Err(tr(&app, "error.lang_builtin_delete", &[]));
        }
        return Err(tr(&app, "error.lang_not_found", &[("id", wanted)]));
    };
    let before = read_config_file(&app)?;
    let selected_deleted = resolve_preference(&app, &before.ui_language)
        .map(|selected| selected.id.eq_ignore_ascii_case(&entry.id))
        .unwrap_or(false);
    let path = entry
        .path
        .ok_or_else(|| tr(&app, "error.lang_delete", &[("err", "missing path")]))?;
    fs::remove_file(&path)
        .map_err(|err| tr(&app, "error.lang_delete", &[("err", &err.to_string())]))?;
    if selected_deleted {
        let mut cfg = before;
        cfg.ui_language.clear();
        save_config_file(&app, &cfg)?;
    }
    refresh_tray_labels(&app);
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn fork_language(app: AppHandle, id: String) -> Result<LanguageInfo, String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let wanted = id.trim();
    let source = find_entry_by_id(&app, wanted)
        .ok_or_else(|| tr(&app, "error.lang_not_found", &[("id", wanted)]))?;
    let dir = ensure_languages_dir(&app)
        .map_err(|err| tr(&app, "error.lang_fork", &[("err", &err)]))?;
    let custom = read_custom_entries(&app).unwrap_or_default();
    let base_raw = if source.builtin {
        format!("{}-fork", source.code)
    } else {
        format!("{}-fork", source.id)
    };
    let base_id = sanitize_file_id(&base_raw);
    let mut new_id = base_id.clone();
    let mut suffix = 2;
    while custom
        .iter()
        .any(|entry| entry.id.eq_ignore_ascii_case(&new_id))
    {
        new_id = format!("{base_id}-{suffix}");
        suffix += 1;
    }
    let code_candidate = format!("{}-fork", source.code);
    let code = if valid_language_code(&code_candidate) {
        code_candidate
    } else {
        source.code.clone()
    };
    let name = format!("{} fork", source.name);
    let content = serialize_locale_jsonc(&code, &name, &source.strings);
    let target = dir.join(format!("{new_id}.json"));
    if target.parent() != Some(dir.as_path()) {
        return Err(tr(&app, "error.lang_fork", &[("err", "invalid path")]));
    }
    write_atomic(&dir, &target, &content)
        .map_err(|err| tr(&app, "error.lang_fork", &[("err", &err.to_string())]))?;
    refresh_tray_labels(&app);
    let _ = app.emit("ping:settings", ());
    Ok(LanguageInfo {
        id: new_id,
        code,
        name,
        builtin: false,
        missing: source.missing,
    })
}

#[tauri::command]
fn create_language_template(app: AppHandle) -> Result<LanguageInfo, String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let dir = ensure_languages_dir(&app)
        .map_err(|err| tr(&app, "error.lang_template", &[("err", &err)]))?;
    let custom = read_custom_entries(&app).unwrap_or_default();
    let mut id = "new-language".to_string();
    let mut suffix = 2;
    while custom
        .iter()
        .any(|entry| entry.id.eq_ignore_ascii_case(&id))
    {
        id = format!("new-language-{suffix}");
        suffix += 1;
    }
    let code = "xx-XX";
    let name = "New language";
    let base = builtin_en_locale();
    let strings: BTreeMap<String, String> = canonical_keys()
        .iter()
        .map(|key| {
            (
                key.clone(),
                base.strings.get(key).cloned().unwrap_or_default(),
            )
        })
        .collect();
    let (_, missing) = finalize_strings(strings.clone());
    let content = serialize_locale_jsonc(code, name, &strings);
    let target = dir.join(format!("{id}.json"));
    if target.parent() != Some(dir.as_path()) {
        return Err(tr(&app, "error.lang_template", &[("err", "invalid path")]));
    }
    write_atomic(&dir, &target, &content)
        .map_err(|err| tr(&app, "error.lang_template", &[("err", &err.to_string())]))?;
    refresh_tray_labels(&app);
    let _ = app.emit("ping:settings", ());
    Ok(LanguageInfo {
        id,
        code: code.into(),
        name: name.into(),
        builtin: false,
        missing,
    })
}

#[tauri::command]
fn edit_language(app: AppHandle, id: String) -> Result<(), String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let wanted = id.trim();
    if wanted.eq_ignore_ascii_case(BUILTIN_RU_ID)
        || wanted.eq_ignore_ascii_case(BUILTIN_EN_ID)
        || wanted.eq_ignore_ascii_case("ru-RU")
        || wanted.eq_ignore_ascii_case("en-US")
    {
        return Err(tr(&app, "error.lang_builtin_edit", &[]));
    }
    let custom = read_custom_entries(&app)
        .map_err(|err| tr(&app, "error.lang_edit", &[("err", &err)]))?;
    let entry = custom
        .into_iter()
        .find(|entry| entry.id.eq_ignore_ascii_case(wanted))
        .ok_or_else(|| tr(&app, "error.lang_not_found", &[("id", wanted)]))?;
    let path = entry
        .path
        .ok_or_else(|| tr(&app, "error.lang_edit", &[("err", "missing path")]))?;
    if let Err(_err) = open_in_system_editor(&path) {
        app.opener()
            .open_path(path.to_string_lossy().to_string(), None::<&str>)
            .map_err(|err| tr(&app, "error.lang_edit", &[("err", &err.to_string())]))?;
    }
    Ok(())
}

#[tauri::command]
fn open_languages_folder(app: AppHandle) -> Result<(), String> {
    let dir = ensure_languages_dir(&app)
        .map_err(|err| tr(&app, "error.lang_folder", &[("err", &err)]))?;
    app.opener()
        .open_path(dir.to_string_lossy().to_string(), None::<&str>)
        .map_err(|err| tr(&app, "error.lang_folder", &[("err", &err.to_string())]))
}

fn monitor_id(monitor: &Monitor) -> String {
    match monitor.name() {
        Some(name) if !name.is_empty() => name.clone(),
        _ => {
            let pos = monitor.position();
            let size = monitor.size();
            format!("{},{},{},{}", pos.x, pos.y, size.width, size.height)
        }
    }
}

// Monitor of the foreground window (the app the user is looking at when invoking Ping).
#[cfg(windows)]
fn foreground_monitor_rect() -> Option<(i32, i32, i32, i32)> {
    #[allow(dead_code)]
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[allow(dead_code)]
    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        flags: u32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> *mut std::ffi::c_void;
        fn MonitorFromWindow(hwnd: *mut std::ffi::c_void, flags: u32) -> *mut std::ffi::c_void;
        fn GetMonitorInfoW(monitor: *mut std::ffi::c_void, info: *mut MonitorInfo) -> i32;
    }
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    unsafe {
        let hwnd = GetForegroundWindow();
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if monitor.is_null() {
            return None;
        }
        let mut info = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            rc_monitor: Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            rc_work: Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            flags: 0,
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        let rect = info.rc_monitor;
        Some((rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top))
    }
}

fn active_monitor(available: &[Monitor]) -> Option<Monitor> {
    #[cfg(windows)]
    if let Some((x, y, w, h)) = foreground_monitor_rect() {
        if let Some(m) = available.iter().find(|m| {
            let p = m.position();
            let s = m.size();
            p.x == x && p.y == y && s.width as i32 == w && s.height as i32 == h
        }) {
            return Some(m.clone());
        }
        let cx = x as f64 + w as f64 / 2.0;
        let cy = y as f64 + h as f64 / 2.0;
        if let Some(m) = available.iter().find(|m| {
            let p = m.position();
            let s = m.size();
            cx >= p.x as f64
                && cx < p.x as f64 + s.width as f64
                && cy >= p.y as f64
                && cy < p.y as f64 + s.height as f64
        }) {
            return Some(m.clone());
        }
    }
    let _ = available;
    None
}

fn select_monitor(window: &tauri::WebviewWindow, cfg: &Config) -> Option<Monitor> {
    let primary = window.primary_monitor().ok().flatten();
    let available = window.available_monitors().unwrap_or_default();
    match cfg.screen.as_str() {
        "cursor" => {
            if let Ok(pos) = window.cursor_position() {
                if let Ok(Some(monitor)) = window.monitor_from_point(pos.x, pos.y) {
                    return Some(monitor);
                }
            }
            primary
        }
        "custom" => available
            .iter()
            .find(|m| monitor_id(m) == cfg.monitor)
            .cloned()
            .or(primary),
        "active" => active_monitor(&available).or(primary),
        _ => primary.or_else(|| available.into_iter().next()),
    }
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Result<Settings, String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap();
    let cfg = read_config_file(&app)?;
    Ok(Settings {
        hotkey: app.state::<HotkeyState>().current.lock().unwrap().clone(),
        screen: normalize_screen(&cfg.screen),
        monitor: cfg.monitor,
        position: normalize_position(&cfg.position),
        calculator: cfg.calculator,
        voice_input: cfg.voice_input,
        voice_language: cfg.voice_language,
        close_protection: normalize_close_protection(cfg.close_protection),
        ui_language: preference_id(&app, &cfg.ui_language),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        version: app.package_info().version.to_string(),
    })
}

fn autostart_label(app: &AppHandle, on: bool) -> String {
    tr(
        app,
        if on { "tray.autostart_on" } else { "tray.autostart" },
        &[],
    )
}

fn refresh_tray_labels(app: &AppHandle) {
    if let Some(items) = app.state::<TrayItems>().items.lock().unwrap().as_ref() {
        let _ = items.settings.set_text(tr(app, "tray.settings", &[]));
        let _ = items
            .autostart
            .set_text(autostart_label(app, app.autolaunch().is_enabled().unwrap_or(false)));
        let _ = items.quit.set_text(tr(app, "tray.quit", &[]));
    }
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.set_title(&tr(app, "settings.window_title", &[]));
    }
}

fn apply_autostart(app: &AppHandle, enable: bool) -> Result<bool, String> {
    let autostart = app.autolaunch();
    let result = if enable {
        autostart.enable()
    } else {
        autostart.disable()
    };
    let on = autostart.is_enabled().unwrap_or(false);
    if let Some(items) = app.state::<TrayItems>().items.lock().unwrap().as_ref() {
        let _ = items.autostart.set_text(autostart_label(app, on));
    }
    let _ = app.emit("ping:autostart", on);
    result.map_err(|e| {
        tr(
            app,
            "error.autostart",
            &[("err", &e.to_string())],
        )
    })?;
    Ok(on)
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    apply_autostart(&app, enabled)
}

#[tauri::command]
fn set_input(
    app: AppHandle,
    calculator: bool,
    voice_input: bool,
    voice_language: String,
) -> Result<(), String> {
    let mut cfg = read_config_file(&app)?;
    cfg.calculator = calculator;
    cfg.voice_input = voice_input;
    cfg.voice_language = voice_language.trim().to_string();
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn set_close_protection(app: AppHandle, level: u8) -> Result<(), String> {
    let mut cfg = read_config_file(&app)?;
    cfg.close_protection = normalize_close_protection(level);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn set_placement(
    app: AppHandle,
    screen: String,
    monitor: String,
    position: String,
) -> Result<(), String> {
    let mut cfg = read_config_file(&app)?;
    cfg.screen = normalize_screen(&screen);
    cfg.monitor = monitor;
    cfg.position = normalize_position(&position);
    save_config_file(&app, &cfg)
}

#[tauri::command]
fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(Vec::new());
    };
    let primary_id = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| monitor_id(&m));
    let mut monitors = window.available_monitors().map_err(|e| e.to_string())?;
    monitors.sort_by_key(|m| (m.position().x, m.position().y));
    Ok(monitors
        .iter()
        .map(|m| {
            let id = monitor_id(m);
            MonitorInfo {
                primary: primary_id.as_deref() == Some(id.as_str()),
                id,
                width: m.size().width,
                height: m.size().height,
            }
        })
        .collect())
}

#[tauri::command]
async fn set_hotkey(app: AppHandle, hotkey: String) -> Result<String, String> {
    let text = hotkey.trim().to_string();
    let shortcut: Shortcut = text
        .parse()
        .map_err(|_| tr(&app, "error.hotkey_parse", &[]))?;
    let state = app.state::<HotkeyState>();
    let old_text = state.current.lock().unwrap().clone();
    let old: Option<Shortcut> = old_text.parse().ok();
    let suspended = state.suspended.load(Ordering::SeqCst);
    if !suspended {
        if let Some(old) = old {
            let _ = app.global_shortcut().unregister(old);
        }
    }
    if let Err(err) = app.global_shortcut().register(shortcut) {
        if let Some(old) = old {
            let _ = app.global_shortcut().register(old);
        }
        state.suspended.store(false, Ordering::SeqCst);
        return Err(tr(
            &app,
            "error.hotkey_assign",
            &[("err", &err.to_string())],
        ));
    }
    state.suspended.store(false, Ordering::SeqCst);
    *state.current.lock().unwrap() = text.clone();
    let mut cfg = read_config_file(&app)?;
    cfg.hotkey = text.clone();
    save_config_file(&app, &cfg)?;
    Ok(text)
}

#[tauri::command]
async fn suspend_hotkey(app: AppHandle) -> Result<(), String> {
    let state = app.state::<HotkeyState>();
    let text = state.current.lock().unwrap().clone();
    if let Ok(shortcut) = text.parse::<Shortcut>() {
        let _ = app.global_shortcut().unregister(shortcut);
    }
    state.suspended.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
async fn restore_hotkey(app: AppHandle) {
    restore_current_hotkey(&app);
}

fn restore_current_hotkey(app: &AppHandle) {
    let state = app.state::<HotkeyState>();
    if !state.suspended.swap(false, Ordering::SeqCst) {
        return;
    }
    let text = state.current.lock().unwrap().clone();
    if let Ok(shortcut) = text.parse::<Shortcut>() {
        let _ = app.global_shortcut().register(shortcut);
    }
}

fn current_gen(app: &AppHandle) -> u64 {
    app.state::<Gen>().0.load(Ordering::SeqCst)
}

fn bump_generation(app: &AppHandle) {
    app.state::<Gen>().0.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
async fn ask(app: AppHandle, messages: Vec<Value>) -> Result<(), String> {
    let mock = std::env::var("PING_MOCK").is_ok();
    let cfg = load_config(&app)?;
    if !mock && (cfg.api_key.trim().is_empty() || cfg.model.trim().is_empty()) {
        let path = config_path(&app)?.display().to_string();
        return Err(tr(
            &app,
            "error.config_missing",
            &[("path", path.as_str())],
        ));
    }

    let generation = app.state::<Gen>().0.fetch_add(1, Ordering::SeqCst) + 1;
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = if mock {
            mock_stream(&handle, generation).await
        } else {
            stream_chat(&handle, cfg, messages, generation).await
        };
        if current_gen(&handle) != generation {
            return;
        }
        if let Err(err) = result {
            let _ = handle.emit("ping:error", err);
        }
        let _ = handle.emit("ping:done", ());
    });
    Ok(())
}

#[tauri::command]
fn cancel(app: AppHandle) {
    bump_generation(&app);
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    close_window(&app);
}

// Focus loss and the hotkey ask the frontend for confirmation while Protected.
fn request_close(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if !window.is_visible().unwrap_or(false)
        || app.state::<Closing>().0.load(Ordering::SeqCst) != 0
    {
        return;
    }
    if app.state::<Protected>().0.load(Ordering::SeqCst) {
        let _ = window.emit("ping:confirm", ());
        // Keep focus so the next click outside fires Focused(false) again.
        let _ = window.set_focus();
        return;
    }
    close_window(app);
}

// The window fades out in the frontend and then calls finish_hide with its token.
fn close_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        return;
    }
    bump_generation(app);
    let token = app.state::<Closing>().0.fetch_add(1, Ordering::SeqCst) + 1;
    let _ = window.emit("ping:closing", token);
    // Fallback in case the frontend does not answer.
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        finish_close(&handle, token);
    });
}

#[tauri::command]
fn finish_hide(app: AppHandle, token: u64) {
    finish_close(&app, token);
}

fn finish_close(app: &AppHandle, token: u64) {
    let closing = app.state::<Closing>();
    if closing
        .0
        .compare_exchange(token, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    if let Some(toast) = app.get_webview_window("toast") {
        set_toast_visible(&toast, false);
    }
}

fn show_window(app: &AppHandle, window: &tauri::WebviewWindow) {
    app.state::<Closing>().0.store(0, Ordering::SeqCst);
    app.state::<Protected>().0.store(false, Ordering::SeqCst);
    place_window(window);
    let _ = window.emit("ping:reset", ());
    let _ = window.show();
    let _ = window.set_focus();
    if let Some(toast) = app.get_webview_window("toast") {
        place_toast(app);
        let _ = toast.emit("toast:hide", ());
        set_toast_visible(&toast, true);
    }
}

#[tauri::command]
fn set_listening(app: AppHandle, on: bool) {
    app.state::<Listening>().0.store(on, Ordering::SeqCst);
}

#[tauri::command]
fn set_protected(app: AppHandle, on: bool) {
    app.state::<Protected>().0.store(on, Ordering::SeqCst);
}

#[tauri::command]
fn set_height(window: Window, height: f64) -> Result<(), String> {
    let app = window.app_handle();
    let top_anchor = app.state::<TopAnchor>().0.load(Ordering::SeqCst);
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let monitor = window.current_monitor().ok().flatten();
    let max = monitor
        .as_ref()
        .map(|monitor| monitor.size().height as f64 * MAX_HEIGHT_RATIO)
        .unwrap_or(1080.0 * MAX_HEIGHT_RATIO);
    let min = BAR * scale;
    let mut height = (height * scale).round().clamp(min, max.max(min));
    // Keep growth inside the monitor when anchored to the top or bottom edge.
    if let Some(monitor) = &monitor {
        let room = if top_anchor {
            monitor.position().y as f64 + monitor.size().height as f64 - pos.y as f64
        } else {
            pos.y as f64 + size.height as f64 - monitor.position().y as f64
        };
        height = height.min(room).max(min);
    }
    let height = height as u32;
    let y = if top_anchor {
        pos.y
    } else {
        pos.y + size.height as i32 - height as i32
    };

    window
        .set_size(PhysicalSize::new(size.width, height))
        .map_err(|e| e.to_string())?;
    window
        .set_position(PhysicalPosition::new(pos.x, y))
        .map_err(|e| e.to_string())?;
    place_toast(app);
    Ok(())
}

#[cfg(not(windows))]
fn set_toast_visible(toast: &tauri::WebviewWindow, visible: bool) {
    let _ = if visible { toast.show() } else { toast.hide() };
}

// Tauri's show() uses SW_SHOW and can deactivate the main window; the toast
// must never take focus from it.
#[cfg(windows)]
fn set_toast_visible(toast: &tauri::WebviewWindow, visible: bool) {
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: *mut std::ffi::c_void, cmd: i32) -> i32;
    }
    const SW_HIDE: i32 = 0;
    const SW_SHOWNOACTIVATE: i32 = 4;
    if let Ok(hwnd) = toast.hwnd() {
        unsafe {
            ShowWindow(
                hwnd.0,
                if visible { SW_SHOWNOACTIVATE } else { SW_HIDE },
            );
        }
    }
}

// The toast lives in its own transparent click-through window just above the main one.
fn place_toast(app: &AppHandle) {
    let (Some(main), Some(toast)) = (
        app.get_webview_window("main"),
        app.get_webview_window("toast"),
    ) else {
        return;
    };
    let (Ok(mp), Ok(ms), Ok(ts)) = (
        main.outer_position(),
        main.outer_size(),
        toast.outer_size(),
    ) else {
        return;
    };
    let x = mp.x + (ms.width as i32 - ts.width as i32) / 2;
    let top_anchor = app.state::<TopAnchor>().0.load(Ordering::SeqCst);
    let y = if top_anchor {
        mp.y + ms.height as i32
    } else {
        mp.y - ts.height as i32
    };
    let _ = toast.set_position(PhysicalPosition::new(x, y));
}

// The toast window is shown/hidden together with the main one, without activation.
#[tauri::command]
fn show_toast(app: AppHandle) {
    place_toast(&app);
    if let Some(toast) = app.get_webview_window("toast") {
        let _ = toast.emit("toast:show", ());
    }
}

#[tauri::command]
fn hide_toast(app: AppHandle) {
    if let Some(toast) = app.get_webview_window("toast") {
        let _ = toast.emit("toast:hide", ());
    }
}

fn place_window(window: &tauri::WebviewWindow) {
    let app = window.app_handle();
    let cfg = read_config_file(app).unwrap_or_default();
    let Some(monitor) = select_monitor(window, &cfg) else {
        return;
    };
    let position = normalize_position(&cfg.position);
    let scale = monitor.scale_factor();
    let screen = monitor.size();
    let origin = monitor.position();
    let work = monitor.work_area();
    let width = (WIDTH * scale).round() as u32;
    let height = (BAR * scale).round() as u32;
    let margin = (EDGE_MARGIN * scale).round() as i32;
    let top_anchor = matches!(
        position.as_str(),
        "center-above" | "top-center" | "top-left" | "top-right"
    );
    let x = match position.as_str() {
        "top-left" | "bottom-left" => work.position.x + margin,
        "top-right" | "bottom-right" => {
            work.position.x + work.size.width as i32 - width as i32 - margin
        }
        _ => origin.x + (screen.width as i32 - width as i32) / 2,
    };
    let y = match position.as_str() {
        "center-above" => origin.y + (screen.height as f64 * 0.22).round() as i32,
        "top-center" | "top-left" | "top-right" => work.position.y + margin,
        "center-below" => {
            origin.y + (screen.height as f64 * 0.78).round() as i32 - height as i32
        }
        _ => work.position.y + work.size.height as i32 - height as i32 - margin,
    };
    app.state::<TopAnchor>().0.store(top_anchor, Ordering::SeqCst);
    let _ = window.set_size(PhysicalSize::new(width, height));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let closing = app.state::<Closing>().0.load(Ordering::SeqCst) != 0;
    if window.is_visible().unwrap_or(false) && !closing {
        request_close(app);
    } else {
        show_window(app, &window);
    }
}

fn open_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        "settings",
        tauri::WebviewUrl::App("settings.html".into()),
    )
    .title(tr(app, "settings.window_title", &[]))
    .inner_size(820.0, 560.0)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .disable_drag_drop_handler()
    .center();
    let result = builder
        .icon(tauri::image::Image::new(
            SETTINGS_ICON,
            SETTINGS_ICON_SIZE,
            SETTINGS_ICON_SIZE,
        ))
        .and_then(|builder| builder.build());
    if let Err(err) = result {
        eprintln!("Не удалось открыть настройки: {err}");
    }
}

// Double-click always opens for input, but keeps an already open session.
fn open_for_input(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let closing = app.state::<Closing>().0.load(Ordering::SeqCst) != 0;
    if window.is_visible().unwrap_or(false) && !closing {
        let _ = window.set_focus();
    } else {
        show_window(app, &window);
    }
}

// PING_MOCK=1 streams a canned answer, for UI work without an API key.
async fn mock_stream(app: &AppHandle, generation: u64) -> Result<(), String> {
    let sample = "Чтобы запустить Redis в фоновом режиме:\n\n```bash\ndocker run -d --name redis-cache -p 6379:6379 redis:alpine\n```\n\nПроверить статус: `docker ps`. Логи: `docker logs redis-cache`. Контейнер будет автоматически перезапускаться? Нет, для этого добавьте `--restart unless-stopped`.";
    for word in sample.split_inclusive(' ') {
        if current_gen(app) != generation {
            return Ok(());
        }
        let _ = app.emit("ping:chunk", word);
        tokio::time::sleep(Duration::from_millis(35)).await;
    }
    Ok(())
}

async fn stream_chat(
    app: &AppHandle,
    cfg: Config,
    messages: Vec<Value>,
    generation: u64,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let mut body = Vec::with_capacity(messages.len() + 1);
    if !cfg.system_prompt.trim().is_empty() {
        body.push(json!({ "role": "system", "content": cfg.system_prompt }));
    }
    body.extend(messages);

    let response = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .bearer_auth(cfg.api_key.trim())
        .header("X-Title", "Ping")
        .json(&json!({
            "model": cfg.model.trim(),
            "messages": body,
            "stream": true
        }))
        .send()
        .await
        .map_err(|e| tr(app, "error.network", &[("err", &e.to_string())]))?;

    if !response.status().is_success() {
        let status = response.status().to_string();
        let text = response.text().await.unwrap_or_default();
        let err = error_text(&text);
        return Err(tr(
            app,
            "error.provider_status",
            &[("status", &status), ("err", &err)],
        ));
    }
    let is_sse = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("event-stream"));
    if !is_sse {
        // OpenRouter can answer 200 with a plain JSON error when the upstream provider fails.
        let text = response.text().await.unwrap_or_default();
        let err = error_text(&text);
        return Err(tr(app, "error.provider", &[("err", &err)]));
    }

    let mut stream = response.bytes_stream();
    let mut buffer = String::new();
    let mut got_content = false;
    let mut got_reasoning = false;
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
                buffer.push_str(&String::from_utf8_lossy(
                    &chunk.map_err(|e| tr(app, "error.network", &[("err", &e.to_string())]))?,
                ));

                while let Some(newline) = buffer.find('\n') {
                    let line: String = buffer.drain(..=newline).collect();
                    let Some(data) = line.trim().strip_prefix("data:") else {
                        continue;
                    };
                    let data = data.trim();
                    if data == "[DONE]" {
                        return finish(app, got_content, got_reasoning);
                    }
                    let Ok(value) = serde_json::from_str::<Value>(data) else {
                        continue;
                    };
                    if let Some(message) = value["error"]["message"].as_str() {
                        return Err(tr(app, "error.provider", &[("err", message)]));
                    }
                    let delta = &value["choices"][0]["delta"];
                    if let Some(reasoning) = delta["reasoning"].as_str().filter(|t| !t.is_empty()) {
                        got_reasoning = true;
                        let _ = app.emit("ping:reasoning", reasoning);
                    }
                    if let Some(text) = delta["content"].as_str().filter(|t| !t.is_empty()) {
                        got_content = true;
                        let _ = app.emit("ping:chunk", text);
                    }
                }
            }
            _ = tokio::time::sleep_until(idle_at) => {
                return Err(tr(app, "error.timeout", &[]));
            }
            _ = tokio::time::sleep_until(hint_at.unwrap_or(idle_at)),
                if hint_at.is_some() && !got_content && !got_reasoning =>
            {
                hint_at = None;
                let _ = app.emit("ping:status", tr(app, "status.thinking", &[]));
            }
        }
    }
    finish(app, got_content, got_reasoning)
}

fn finish(app: &AppHandle, got_content: bool, got_reasoning: bool) -> Result<(), String> {
    if got_content || got_reasoning {
        Ok(())
    } else {
        Err(tr(app, "error.empty", &[]))
    }
}

fn error_text(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value["error"]["message"].as_str().map(String::from))
        .unwrap_or_else(|| body.chars().take(400).collect())
}

pub fn run() {
    tauri::Builder::default()
        .manage(Gen::default())
        .manage(Listening::default())
        .manage(Protected::default())
        .manage(Closing::default())
        .manage(HotkeyState::default())
        .manage(TopAnchor::default())
        .manage(TrayItems::default())
        .manage(LangStoreLock::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle();
            let cfg = load_config(&handle).unwrap_or_default();
            let hotkey = if cfg.hotkey.trim().parse::<Shortcut>().is_ok() {
                cfg.hotkey.trim().to_string()
            } else {
                "Ctrl+Space".to_string()
            };
            *handle.state::<HotkeyState>().current.lock().unwrap() = hotkey.clone();
            let shortcut: Shortcut = hotkey.parse().unwrap();
            if let Err(err) = app.global_shortcut().register(shortcut) {
                eprintln!("Не удалось зарегистрировать {hotkey}: {err}");
            }
            let toast = tauri::WebviewWindowBuilder::new(
                app,
                "toast",
                tauri::WebviewUrl::App("toast.html".into()),
            )
            .title("Ping Toast")
            .inner_size(TOAST_W, TOAST_H)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .focused(false)
            .focusable(false)
            .build()?;
            let _ = toast.set_ignore_cursor_events(true);
            // Text checkmark instead of CheckMenuItem: native check state did not render in the Windows tray menu.
            let autostart_item = MenuItem::with_id(
                app,
                "autostart",
                autostart_label(&handle, app.autolaunch().is_enabled().unwrap_or(false)),
                true,
                None::<&str>,
            )?;
            let settings_item = MenuItem::with_id(
                app,
                "settings",
                tr(&handle, "tray.settings", &[]),
                true,
                None::<&str>,
            )?;
            let quit = MenuItem::with_id(
                app,
                "quit",
                tr(&handle, "tray.quit", &[]),
                true,
                None::<&str>,
            )?;
            let menu = Menu::with_items(app, &[&settings_item, &autostart_item, &quit])?;
            *app.state::<TrayItems>().items.lock().unwrap() = Some(TrayMenuItems {
                settings: settings_item,
                autostart: autostart_item,
                quit,
            });
            let mut tray = TrayIconBuilder::new()
                .tooltip("Ping")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } = event
                    {
                        open_for_input(tray.app_handle());
                    }
                })
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "settings" => open_settings(app),
                    "autostart" => {
                        let enabled = !app.autolaunch().is_enabled().unwrap_or(false);
                        if let Err(err) = apply_autostart(app, enabled) {
                            eprintln!("{err}");
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            match (window.label(), event) {
                ("main", tauri::WindowEvent::Focused(false)) => {
                    let app = window.app_handle();
                    if app.state::<Listening>().0.load(Ordering::SeqCst) {
                        return;
                    }
                    request_close(app);
                }
                ("settings", tauri::WindowEvent::Destroyed) => {
                    restore_current_hotkey(window.app_handle());
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            ask,
            cancel,
            hide_window,
            finish_hide,
            set_listening,
            set_protected,
            show_toast,
            hide_toast,
            set_height,
            get_settings,
            set_autostart,
            set_input,
            set_close_protection,
            set_placement,
            list_monitors,
            set_hotkey,
            suspend_hotkey,
            restore_hotkey,
            list_languages,
            get_ui_language,
            set_ui_language,
            language_file_id,
            add_language,
            delete_language,
            fork_language,
            create_language_template,
            edit_language,
            open_languages_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ping");
}

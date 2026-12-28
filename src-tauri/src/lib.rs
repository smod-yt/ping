use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering},
        Mutex, MutexGuard, OnceLock,
    },
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow,
    Window,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;

mod context;
mod documents;
mod provider_stream;
mod providers;
mod search;
mod secrets;

const EDGE_MARGIN: f64 = 24.0;
const TOAST_W: f64 = 360.0;
const TOAST_H: f64 = 68.0;
const BUBBLE_SIZE: f64 = 52.0;
const BUBBLE_MARGIN: f64 = 12.0;
const BUBBLE_CLOSE_SIZE: f64 = 40.0;
const BUBBLE_CLOSE_GAP: f64 = 6.0;
const BUBBLE_WINDOW_H: f64 = BUBBLE_SIZE + BUBBLE_CLOSE_GAP + BUBBLE_CLOSE_SIZE;
const BUBBLE_SNAP_MS: u64 = 220;
const SETTINGS_ICON_SIZE: u32 = 128;
const SETTINGS_ICON: &[u8] = include_bytes!("../icons/settings-logo.rgba");
const IDLE_TIMEOUT: Duration = Duration::from_secs(90);
const HINT_DELAY: Duration = Duration::from_secs(4);
const MAX_SYSTEM_PROMPT_CHARS: usize = 32_000;
const BUILTIN_EN: &str = include_str!("../../src/locales/en-US.json");
const BUILTIN_RU: &str = include_str!("../../src/locales/ru-RU.json");
const BUILTIN_RU_ID: &str = "builtin:ru-RU";
const BUILTIN_EN_ID: &str = "builtin:en-US";
const MAX_LOCALE_BYTES: usize = 512 * 1024;
const BUILTIN_THEME_DARK: &str = include_str!("../../src/themes/dark.json");
const BUILTIN_THEME_LIGHT: &str = include_str!("../../src/themes/light.json");
const BUILTIN_THEME_OCEAN_DARK: &str = include_str!("../../src/themes/ocean-dark.json");
const BUILTIN_THEME_OCEAN_LIGHT: &str = include_str!("../../src/themes/ocean-light.json");
const BUILTIN_THEME_VIOLET_DARK: &str = include_str!("../../src/themes/violet-dark.json");
const BUILTIN_THEME_VIOLET_LIGHT: &str = include_str!("../../src/themes/violet-light.json");
const BUILTIN_THEME_AMBER_DARK: &str = include_str!("../../src/themes/amber-dark.json");
const BUILTIN_THEME_AMBER_LIGHT: &str = include_str!("../../src/themes/amber-light.json");
const BUILTIN_THEME_MONO_DARK: &str = include_str!("../../src/themes/mono-dark.json");
const BUILTIN_THEME_MONO_LIGHT: &str = include_str!("../../src/themes/mono-light.json");
#[cfg(test)]
const BUILTIN_THEME_FILES: [(&str, &str); 10] = [
    ("orange-dark", BUILTIN_THEME_DARK),
    ("orange-light", BUILTIN_THEME_LIGHT),
    ("ocean-dark", BUILTIN_THEME_OCEAN_DARK),
    ("ocean-light", BUILTIN_THEME_OCEAN_LIGHT),
    ("violet-dark", BUILTIN_THEME_VIOLET_DARK),
    ("violet-light", BUILTIN_THEME_VIOLET_LIGHT),
    ("amber-dark", BUILTIN_THEME_AMBER_DARK),
    ("amber-light", BUILTIN_THEME_AMBER_LIGHT),
    ("mono-dark", BUILTIN_THEME_MONO_DARK),
    ("mono-light", BUILTIN_THEME_MONO_LIGHT),
];
const BUILTIN_THEME_PALETTES: [(&str, &str, &str); 5] = [
    ("orange", BUILTIN_THEME_DARK, BUILTIN_THEME_LIGHT),
    ("ocean", BUILTIN_THEME_OCEAN_DARK, BUILTIN_THEME_OCEAN_LIGHT),
    ("violet", BUILTIN_THEME_VIOLET_DARK, BUILTIN_THEME_VIOLET_LIGHT),
    ("amber", BUILTIN_THEME_AMBER_DARK, BUILTIN_THEME_AMBER_LIGHT),
    ("mono", BUILTIN_THEME_MONO_DARK, BUILTIN_THEME_MONO_LIGHT),
];
const DEFAULT_THEME_PALETTE: &str = "orange";
const DEFAULT_THEME_MODE: &str = "auto";
const MAX_THEME_BYTES: usize = 256 * 1024;
const FALLBACK_UI_FONT: &str = "system-ui, -apple-system, \"Segoe UI\", sans-serif";
const FALLBACK_CODE_FONT: &str = "ui-monospace, Consolas, monospace";

fn default_screen() -> String {
    "primary".into()
}

fn default_position() -> String {
    "center-below".into()
}

fn default_true() -> bool {
    true
}

fn default_voice_hotkey() -> String {
    "Ctrl+Shift+Space".into()
}

fn default_close_protection() -> u8 {
    3
}

fn default_search_engine() -> String {
    "auto".into()
}

fn default_screenshot_action() -> String {
    "add".into()
}

fn default_screenshot_hotkey() -> String {
    "Ctrl+S".into()
}

fn default_screenshot_region_hotkey() -> String {
    "Ctrl+Shift+S".into()
}

fn normalize_context_level(level: u8) -> u8 {
    level.min(2)
}

fn normalized_shortcut_text(value: &str, fallback: &str) -> String {
    let text = value.trim();
    if text.parse::<Shortcut>().is_ok() {
        text.to_string()
    } else {
        fallback.to_string()
    }
}

fn normalize_screenshot_action(value: &str) -> String {
    match value {
        "replace" | "remove" => value,
        _ => "add",
    }
    .into()
}

#[derive(Serialize)]
struct ContextLists {
    whitelist: Vec<context::ContextApp>,
    blacklist: Vec<context::ContextApp>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub(crate) struct SearchKeys {
    #[serde(default, skip_serializing)]
    pub parallel: String,
    #[serde(default, skip_serializing)]
    pub exa: String,
}

impl SearchKeys {
    fn is_empty(&self) -> bool {
        self.parallel.is_empty() && self.exa.is_empty()
    }
}

fn normalize_close_protection(level: u8) -> u8 {
    level.clamp(1, 4)
}

fn normalize_theme_palette(value: &str) -> String {
    let text = value.trim().to_ascii_lowercase();
    let slug = text.strip_prefix("builtin:").unwrap_or(&text);
    if let Some((id, _, _)) = BUILTIN_THEME_PALETTES
        .iter()
        .find(|(id, _, _)| *id == slug || slug.starts_with(&format!("{id}-")))
    {
        return (*id).to_string();
    }
    DEFAULT_THEME_PALETTE.to_string()
}

fn normalize_theme_mode(value: &str, legacy_theme: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "auto" | "system" => "auto".into(),
        "dark" => "dark".into(),
        "light" => "light".into(),
        _ => {
            let legacy = legacy_theme.trim().to_ascii_lowercase();
            let legacy = legacy.strip_prefix("builtin:").unwrap_or(&legacy);
            if legacy.ends_with("light") {
                "light".into()
            } else if legacy.ends_with("dark") {
                "dark".into()
            } else {
                DEFAULT_THEME_MODE.into()
            }
        }
    }
}

fn resolve_theme_scheme(mode: &str, requested: Option<&str>) -> &'static str {
    match mode {
        "dark" => "dark",
        "light" => "light",
        _ => match requested.map(|value| value.trim().to_ascii_lowercase()).as_deref() {
            Some("light") => "light",
            _ => "dark",
        },
    }
}

fn default_animations_level() -> u8 {
    2
}

fn normalize_animations_level(level: u8) -> u8 {
    level.min(3)
}

const WINDOW_WIDTH_MIN_PCT: u8 = 20;
const WINDOW_WIDTH_MAX_PCT: u8 = 90;
const WINDOW_HEIGHT_MIN_PCT: u8 = 30;
const WINDOW_HEIGHT_MAX_PCT: u8 = 95;

fn default_window_width_collapsed_pct() -> u8 {
    31
}

fn default_window_width_expanded_pct() -> u8 {
    31
}

fn default_window_max_height_pct() -> u8 {
    72
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct WindowSize {
    collapsed_width_pct: u8,
    expanded_width_pct: u8,
    max_height_pct: u8,
}

impl Default for WindowSize {
    fn default() -> Self {
        Self {
            collapsed_width_pct: default_window_width_collapsed_pct(),
            expanded_width_pct: default_window_width_expanded_pct(),
            max_height_pct: default_window_max_height_pct(),
        }
    }
}

fn normalize_window_size(collapsed: u8, expanded: u8, max_height: u8) -> WindowSize {
    let collapsed = collapsed.clamp(WINDOW_WIDTH_MIN_PCT, WINDOW_WIDTH_MAX_PCT);
    let expanded = expanded.clamp(collapsed, WINDOW_WIDTH_MAX_PCT);
    let max_height = max_height.clamp(WINDOW_HEIGHT_MIN_PCT, WINDOW_HEIGHT_MAX_PCT);
    WindowSize {
        collapsed_width_pct: collapsed,
        expanded_width_pct: expanded,
        max_height_pct: max_height,
    }
}

fn window_size_from_config(cfg: &Config) -> WindowSize {
    normalize_window_size(
        cfg.window_width_collapsed_pct,
        cfg.window_width_expanded_pct,
        cfg.window_max_height_pct,
    )
}

#[derive(Default)]
struct WindowSizeCache(Mutex<WindowSize>);

#[derive(Serialize, Deserialize, Clone)]
struct Config {
    #[serde(default, skip_serializing)]
    api_key: String,
    model: String,
    hotkey: String,
    #[serde(default = "default_voice_hotkey")]
    voice_hotkey: String,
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
    #[serde(default)]
    theme: String,
    #[serde(default)]
    theme_mode: String,
    // Existing configs without this field skip onboarding; fresh installs start with false.
    #[serde(default = "default_true")]
    onboarding_done: bool,
    #[serde(default)]
    active_provider: String,
    #[serde(default)]
    active_model: String,
    #[serde(default)]
    providers: BTreeMap<String, providers::ProviderConfig>,
    #[serde(default)]
    global_web_search: bool,
    #[serde(default = "default_true")]
    auto_detect_capabilities: bool,
    #[serde(default = "default_search_engine")]
    web_search_engine: String,
    #[serde(default, skip_serializing_if = "SearchKeys::is_empty")]
    search_keys: SearchKeys,
    #[serde(default)]
    auto_context_level: u8,
    #[serde(default)]
    auto_context_whitelist: Vec<context::ContextApp>,
    #[serde(default)]
    auto_context_blacklist: Vec<context::ContextApp>,
    #[serde(default = "default_true")]
    auto_context_screenshot_enabled: bool,
    #[serde(default = "default_true")]
    auto_context_selection_enabled: bool,
    #[serde(default = "default_true")]
    auto_context_window_enabled: bool,
    #[serde(default = "default_screen")]
    auto_context_screen: String,
    #[serde(default)]
    auto_context_monitor: String,
    #[serde(default = "default_true")]
    screenshot_hotkey_enabled: bool,
    #[serde(default = "default_true")]
    screenshot_region_hotkey_enabled: bool,
    #[serde(default = "default_screenshot_action")]
    screenshot_hotkey_action: String,
    #[serde(default = "default_screenshot_hotkey")]
    screenshot_hotkey: String,
    #[serde(default = "default_screenshot_region_hotkey")]
    screenshot_region_hotkey: String,
    #[serde(default = "default_true")]
    voice_hotkey_enabled: bool,
    #[serde(default = "default_animations_level")]
    animations_level: u8,
    #[serde(default = "default_true")]
    animations_geometry: bool,
    #[serde(default = "default_true")]
    animations_stream: bool,
    #[serde(default = "default_true")]
    animations_controls: bool,
    #[serde(default = "default_true")]
    animations_effects: bool,
    #[serde(default = "default_true")]
    animations_collapse: bool,
    #[serde(default = "default_window_width_collapsed_pct")]
    window_width_collapsed_pct: u8,
    #[serde(default = "default_window_width_expanded_pct")]
    window_width_expanded_pct: u8,
    #[serde(default = "default_window_max_height_pct")]
    window_max_height_pct: u8,
    #[serde(default)]
    collapse_on_link: bool,
    #[serde(default)]
    collapse_on_focus_loss: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bubble_x: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bubble_y: Option<i32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model: String::new(),
            hotkey: "Ctrl+Space".into(),
            voice_hotkey: default_voice_hotkey(),
            system_prompt: String::new(),
            screen: default_screen(),
            monitor: String::new(),
            position: default_position(),
            calculator: true,
            voice_input: true,
            voice_language: String::new(),
            close_protection: default_close_protection(),
            ui_language: String::new(),
            theme: DEFAULT_THEME_PALETTE.into(),
            theme_mode: DEFAULT_THEME_MODE.into(),
            onboarding_done: false,
            active_provider: String::new(),
            active_model: String::new(),
            providers: BTreeMap::new(),
            global_web_search: false,
            auto_detect_capabilities: true,
            web_search_engine: default_search_engine(),
            search_keys: SearchKeys::default(),
            auto_context_level: 0,
            auto_context_whitelist: Vec::new(),
            auto_context_blacklist: Vec::new(),
            auto_context_screenshot_enabled: true,
            auto_context_selection_enabled: true,
            auto_context_window_enabled: true,
            auto_context_screen: default_screen(),
            auto_context_monitor: String::new(),
            screenshot_hotkey_enabled: true,
            screenshot_region_hotkey_enabled: true,
            screenshot_hotkey_action: default_screenshot_action(),
            screenshot_hotkey: default_screenshot_hotkey(),
            screenshot_region_hotkey: default_screenshot_region_hotkey(),
            voice_hotkey_enabled: true,
            animations_level: default_animations_level(),
            animations_geometry: true,
            animations_stream: true,
            animations_controls: true,
            animations_effects: true,
            animations_collapse: true,
            window_width_collapsed_pct: default_window_width_collapsed_pct(),
            window_width_expanded_pct: default_window_width_expanded_pct(),
            window_max_height_pct: default_window_max_height_pct(),
            collapse_on_link: false,
            collapse_on_focus_loss: false,
            bubble_x: None,
            bubble_y: None,
        }
    }
}

#[derive(Serialize, Clone, Debug)]
struct AnimationSettings {
    level: u8,
    geometry: bool,
    stream: bool,
    controls: bool,
    effects: bool,
    collapse: bool,
}

fn animation_settings(cfg: &Config) -> AnimationSettings {
    AnimationSettings {
        level: normalize_animations_level(cfg.animations_level),
        geometry: cfg.animations_geometry,
        stream: cfg.animations_stream,
        controls: cfg.animations_controls,
        effects: cfg.animations_effects,
        collapse: cfg.animations_collapse,
    }
}

#[derive(Serialize)]
struct Settings {
    hotkey: String,
    voice_hotkey: String,
    system_prompt: String,
    screen: String,
    monitor: String,
    position: String,
    calculator: bool,
    voice_input: bool,
    voice_language: String,
    close_protection: u8,
    ui_language: String,
    theme: String,
    theme_mode: String,
    autostart: bool,
    version: String,
    auto_context_level: u8,
    auto_context_whitelist: Vec<context::ContextApp>,
    auto_context_blacklist: Vec<context::ContextApp>,
    auto_context_screenshot_enabled: bool,
    auto_context_selection_enabled: bool,
    auto_context_window_enabled: bool,
    auto_context_screen: String,
    auto_context_monitor: String,
    screenshot_hotkey_enabled: bool,
    screenshot_region_hotkey_enabled: bool,
    screenshot_hotkey_action: String,
    screenshot_hotkey: String,
    screenshot_region_hotkey: String,
    voice_hotkey_enabled: bool,
    animations_level: u8,
    animations_geometry: bool,
    animations_stream: bool,
    animations_controls: bool,
    animations_effects: bool,
    animations_collapse: bool,
    window_width_collapsed_pct: u8,
    window_width_expanded_pct: u8,
    window_max_height_pct: u8,
    collapse_on_link: bool,
    collapse_on_focus_loss: bool,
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

const THEME_COLOR_KEYS: [&str; 16] = [
    "bg_canvas",
    "bg_surface",
    "bg_surface_elevated",
    "bg_code",
    "accent_solid",
    "accent_contrast",
    "border_subtle",
    "cap_images",
    "cap_files",
    "cap_video",
    "cap_audio",
    "cap_reasoning",
    "cap_web_search",
    "text_primary",
    "text_secondary",
    "text_muted",
];
const THEME_WINDOW_KEYS: [&str; 8] = [
    "collapsed_width",
    "collapsed_min_width",
    "collapsed_max_width",
    "expanded_width",
    "expanded_min_width",
    "expanded_max_width",
    "min_height",
    "max_height_ratio",
];
const THEME_SPACING_KEYS: [&str; 5] = [
    "content_padding_x",
    "content_padding_y",
    "content_gap",
    "bar_padding_x",
    "bar_padding_y",
];

#[derive(Clone, Default)]
struct ThemeData {
    colors: BTreeMap<String, String>,
    ui_font: Option<String>,
    code_font: Option<String>,
    ui_size: Option<f64>,
    code_size: Option<f64>,
    window: BTreeMap<String, f64>,
    spacing: BTreeMap<String, f64>,
}

#[derive(Clone, Serialize)]
struct ThemeColors {
    bg_canvas: String,
    bg_surface: String,
    bg_surface_elevated: String,
    bg_code: String,
    accent_solid: String,
    accent_contrast: String,
    border_subtle: String,
    cap_images: String,
    cap_files: String,
    cap_video: String,
    cap_audio: String,
    cap_reasoning: String,
    cap_web_search: String,
    text_primary: String,
    text_secondary: String,
    text_muted: String,
}

#[derive(Clone, Serialize)]
struct ThemeFonts {
    ui: String,
    code: String,
    ui_size: f64,
    code_size: f64,
}

#[derive(Clone, Copy, Serialize)]
struct ThemeWindow {
    collapsed_width: f64,
    collapsed_min_width: f64,
    collapsed_max_width: f64,
    expanded_width: f64,
    expanded_min_width: f64,
    expanded_max_width: f64,
    min_height: f64,
    max_height_ratio: f64,
}

#[derive(Clone, Copy, Serialize)]
struct ThemeSpacing {
    content_padding_x: f64,
    content_padding_y: f64,
    content_gap: f64,
    bar_padding_x: f64,
    bar_padding_y: f64,
}

#[derive(Clone, Serialize)]
struct ThemeWarning {
    kind: String,
    text_token: String,
    background: String,
}

#[derive(Clone, Serialize)]
struct ResolvedTheme {
    id: String,
    name: String,
    builtin: bool,
    colors: ThemeColors,
    fonts: ThemeFonts,
    window: ThemeWindow,
    spacing: ThemeSpacing,
    missing: Vec<String>,
    warnings: Vec<ThemeWarning>,
}

#[derive(Serialize, Clone)]
struct ThemeChoice {
    id: String,
    accent_solid: String,
}

#[derive(Clone)]
struct ThemeEntry {
    id: String,
    name: String,
    builtin: bool,
    data: ThemeData,
    missing: Vec<String>,
    warnings: Vec<ThemeWarning>,
}

#[derive(Default)]
struct ThemeCache(Mutex<Option<ResolvedTheme>>);

#[derive(Clone, Serialize)]
struct PreviewPayload {
    data: String,
    name: String,
    mime: String,
}

#[derive(Default)]
struct PreviewState(Mutex<Option<PreviewPayload>>);

#[derive(Clone, Copy)]
struct PreviewBounds {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
}

#[derive(Default)]
struct PreviewFullscreen(Mutex<Option<PreviewBounds>>);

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
    current_voice: Mutex<String>,
    voice_enabled: AtomicBool,
    suspended: AtomicBool,
    startup_warning: Mutex<Option<String>>,
}

static CONFIG_LOCK: Mutex<()> = Mutex::new(());
static TMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static CONFIG_LOCK_DEPTH: Cell<u32> = const { Cell::new(0) };
}

pub(crate) struct ConfigLock {
    _guard: Option<MutexGuard<'static, ()>>,
}

impl Drop for ConfigLock {
    fn drop(&mut self) {
        CONFIG_LOCK_DEPTH.with(|depth| depth.set(depth.get().saturating_sub(1)));
    }
}

// Re-entrant per thread so read/save/migration helpers share one command transaction.
pub(crate) fn lock_config() -> ConfigLock {
    let depth = CONFIG_LOCK_DEPTH.with(|depth| depth.get());
    if depth > 0 {
        CONFIG_LOCK_DEPTH.with(|cell| cell.set(depth + 1));
        return ConfigLock { _guard: None };
    }
    let guard = CONFIG_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    CONFIG_LOCK_DEPTH.with(|cell| cell.set(1));
    ConfigLock { _guard: Some(guard) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ResizeTarget {
    width: u32,
    height: u32,
    x: i32,
    y: i32,
}

#[derive(Default)]
struct MainGeometryState {
    canvas: Option<ResizeTarget>,
    visual: Option<ResizeTarget>,
    region: Option<ResizeTarget>,
    anchor_top: Option<i32>,
    anchor_bottom: Option<i32>,
}

#[derive(Default)]
struct MainGeometry(Mutex<MainGeometryState>);

fn union_region(a: ResizeTarget, b: ResizeTarget) -> ResizeTarget {
    let left = a.x.min(b.x);
    let top = a.y.min(b.y);
    let right = (a.x + a.width as i32).max(b.x + b.width as i32);
    let bottom = (a.y + a.height as i32).max(b.y + b.height as i32);
    ResizeTarget {
        width: (right - left).max(1) as u32,
        height: (bottom - top).max(1) as u32,
        x: left,
        y: top,
    }
}

// Whether the window is anchored by its top edge (grows downward) or bottom edge (grows upward).
#[derive(Default)]
struct TopAnchor(AtomicBool);

// 0 = left-aligned, 1 = centered, 2 = right-aligned.
#[derive(Default)]
struct HorizontalAnchor(AtomicU8);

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
struct AutoContextEpoch(AtomicU64);

#[derive(Default)]
struct Listening(AtomicBool);

// Closing needs confirmation while there is typed text, voice input, or a running generation.
#[derive(Default)]
struct Protected(AtomicBool);

// Native file pickers and the screenshot overlay take focus without closing the main window.
#[derive(Default)]
struct DialogOpen {
    open: AtomicBool,
    epoch: AtomicU64,
}

impl DialogOpen {
    fn set(&self, on: bool) {
        self.epoch.fetch_add(1, Ordering::SeqCst);
        self.open.store(on, Ordering::SeqCst);
    }

    fn arm(&self) -> u64 {
        let epoch = self.epoch.fetch_add(1, Ordering::SeqCst) + 1;
        self.open.store(true, Ordering::SeqCst);
        epoch
    }

    fn is_open(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }

    fn clear_if_current(&self, epoch: u64) {
        if self.epoch.load(Ordering::SeqCst) == epoch {
            self.open.store(false, Ordering::SeqCst);
        }
    }
}

#[derive(Clone, Copy)]
struct MenuAnchor {
    left: f64,
    top: f64,
    bottom: f64,
    height: f64,
}

impl Default for MenuAnchor {
    fn default() -> Self {
        Self {
            left: 18.0,
            top: 0.0,
            bottom: 52.0,
            height: 52.0,
        }
    }
}

// Label and bar anchor of the currently open popup menu window ("attach_menu"/"quick_menu").
#[derive(Default)]
struct MenuState(Mutex<Option<(String, MenuAnchor)>>);

#[derive(Clone, Copy, Default)]
struct TooltipRect {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

// Text and anchor (CSS px in the main window) of the floating tooltip window.
#[derive(Default)]
struct TooltipState(Mutex<Option<(String, TooltipRect)>>);

// 0 = not closing; otherwise the token of the close animation in progress.
#[derive(Default)]
struct Closing(AtomicU64);

// Main window is hidden while the bubble is shown and keeps its conversation.
#[derive(Default)]
struct Collapsed(AtomicBool);

#[derive(Default)]
struct BubbleDragging(AtomicBool);

// 0 = no collapse animation; otherwise the token of the collapse in progress.
#[derive(Default)]
struct Collapsing(AtomicU64);

// Generation of the bubble position; bumping it cancels an active snap animation.
#[derive(Default)]
struct BubbleMove(AtomicU64);

// True while the collapsed bubble is docked to a bottom corner.
#[derive(Default)]
struct BubbleDock(AtomicBool);

// True while the pointer is over the bubble and the close button may be visible.
#[derive(Default)]
struct BubbleHover(AtomicBool);

fn config_error(app: &AppHandle, key: &'static str, err: impl std::fmt::Display) -> String {
    tr(app, key, &[("err", &err.to_string())])
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| config_error(app, "error.config_read", e))?;
    fs::create_dir_all(&dir).map_err(|e| config_error(app, "error.config_read", e))?;
    Ok(dir.join("config.json"))
}

pub(crate) fn secret_store(app: &AppHandle) -> Result<secrets::SecretStore, String> {
    let path = config_path(app)?;
    let dir = path
        .parent()
        .ok_or_else(|| "no config directory".to_string())?;
    Ok(secrets::SecretStore::open(dir))
}

pub(crate) fn secret_error_text(app: &AppHandle, err: secrets::SecretError) -> String {
    let key = match err {
        secrets::SecretError::InvalidKey => "error.secret_invalid_key",
        secrets::SecretError::Missing => "error.secret_missing",
        secrets::SecretError::Unavailable => "error.secret_unavailable",
        secrets::SecretError::Store => "error.secret_store",
    };
    tr(app, key, &[])
}

fn migrate_legacy_secrets_with(
    cfg: &mut Config,
    store: &secrets::SecretStore,
) -> Result<bool, secrets::SecretError> {
    let mut changed = false;
    let mut pending: BTreeMap<String, String> = BTreeMap::new();
    let mut provider_refs: Vec<(String, String)> = Vec::new();
    for (id, provider) in cfg.providers.iter() {
        let key = provider.api_key.trim().to_string();
        if !key.is_empty() {
            let target = secrets::provider_secret_key(id);
            pending.entry(target.clone()).or_insert(key);
            provider_refs.push((id.clone(), target));
            changed = true;
        }
    }
    let legacy = cfg.api_key.trim().to_string();
    let legacy_present = !legacy.is_empty();
    if legacy_present {
        changed = true;
        let target = secrets::provider_secret_key("openrouter");
        if !pending.contains_key(&target) && store.get(&target)?.is_none() {
            pending.insert(target.clone(), legacy);
        }
    }
    let parallel = cfg.search_keys.parallel.trim().to_string();
    let parallel_present = !parallel.is_empty();
    if parallel_present {
        pending.insert(secrets::SEARCH_PARALLEL.to_string(), parallel);
        changed = true;
    }
    let exa = cfg.search_keys.exa.trim().to_string();
    let exa_present = !exa.is_empty();
    if exa_present {
        pending.insert(secrets::SEARCH_EXA.to_string(), exa);
        changed = true;
    }
    for (key, value) in pending {
        store.set(&key, &value)?;
    }
    // Commit in-memory clearing only after every secret has been stored.
    for (id, target) in provider_refs {
        if let Some(provider) = cfg.providers.get_mut(&id) {
            provider.api_key.clear();
            provider.secret_ref = Some(target);
        }
    }
    if legacy_present {
        cfg.api_key.clear();
        cfg.providers
            .entry("openrouter".to_string())
            .or_default()
            .secret_ref = Some(secrets::provider_secret_key("openrouter"));
    }
    if parallel_present {
        cfg.search_keys.parallel.clear();
    }
    if exa_present {
        cfg.search_keys.exa.clear();
    }
    Ok(changed)
}

fn migrate_legacy_secrets(app: &AppHandle, cfg: &mut Config) -> Result<(), String> {
    let store = secret_store(app)?;
    if migrate_legacy_secrets_with(cfg, &store)
        .map_err(|err| secret_error_text(app, err))?
    {
        save_config_file(app, cfg)?;
    }
    Ok(())
}

// Backs up a corrupted config file so the app can recover with defaults instead of failing every command.
fn parse_or_backup_config(path: &Path, raw: &str) -> Result<(Config, Option<PathBuf>), String> {
    match serde_json::from_str::<Config>(raw) {
        Ok(cfg) => Ok((cfg, None)),
        Err(err) => {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let mut backup = path.with_extension(format!("json.corrupt-{stamp}"));
            let mut suffix = 1;
            while backup.exists() {
                backup = path.with_extension(format!("json.corrupt-{stamp}-{suffix}"));
                suffix += 1;
            }
            fs::rename(path, &backup).map_err(|rename_err| {
                format!("{err}; backup failed: {rename_err}")
            })?;
            Ok((Config::default(), Some(backup)))
        }
    }
}

fn read_config_file(app: &AppHandle) -> Result<Config, String> {
    let _lock = lock_config();
    let path = config_path(app)?;
    if path.exists() {
        let raw = fs::read_to_string(&path).map_err(|e| config_error(app, "error.config_read", e))?;
        let (mut cfg, backup) = parse_or_backup_config(&path, &raw)
            .map_err(|e| config_error(app, "error.config_corrupt", e))?;
        if let Some(backup) = backup {
            eprintln!(
                "Ping: config.json was corrupted; backed up to {} and reset to defaults",
                backup.display()
            );
            let fresh = Config::default();
            save_config_file(app, &fresh)?;
            return Ok(fresh);
        }
        if let Err(err) = migrate_legacy_secrets(app, &mut cfg) {
            // Keep working with the legacy plaintext config when secure storage is temporarily unavailable.
            eprintln!("Ping: could not migrate legacy secrets: {err}");
        }
        Ok(cfg)
    } else {
        let cfg = Config::default();
        save_config_file(app, &cfg)?;
        Ok(cfg)
    }
}

fn save_config_file(app: &AppHandle, cfg: &Config) -> Result<(), String> {
    let _lock = lock_config();
    let path = config_path(app)?;
    let dir = path
        .parent()
        .ok_or_else(|| config_error(app, "error.config_save", "no config directory"))?;
    write_atomic(dir, &path, &serde_json::to_string_pretty(cfg).unwrap())
        .map_err(|e| config_error(app, "error.config_save", e))
}

fn load_config(app: &AppHandle) -> Result<Config, String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(app)?;
    let store = secret_store(app)?;
    for (key, slot) in [
        (secrets::SEARCH_PARALLEL, &mut cfg.search_keys.parallel),
        (secrets::SEARCH_EXA, &mut cfg.search_keys.exa),
    ] {
        *slot = store
            .get(key)
            .map_err(|err| secret_error_text(app, err))?
            .unwrap_or_default();
    }
    if let Ok(key) = std::env::var("OPENROUTER_API_KEY") {
        if !key.trim().is_empty() {
            cfg.api_key = key.clone();
            cfg.providers
                .entry("openrouter".to_string())
                .or_default()
                .api_key = key;
        }
    }
    if let Ok(model) = std::env::var("PING_MODEL") {
        if !model.trim().is_empty() {
            cfg.model = model.clone();
            cfg.active_model = model;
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
    let seq = TMP_FILE_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
    let tmp = dir.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    if let Err(err) = fs::write(&tmp, content) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    let mut last_err = None;
    // Windows can transiently deny MoveFileExW while another handle is closing.
    for attempt in 0..8u64 {
        match replace_file(&tmp, target) {
            Ok(()) => {
                last_err = None;
                break;
            }
            Err(err) => {
                last_err = Some(err);
                std::thread::sleep(Duration::from_millis(5 * (attempt + 1)));
            }
        }
    }
    if let Some(err) = last_err {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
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

fn sanitize_file_id_with(input: &str, fallback: &str) -> String {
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
        id = fallback.into();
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
        id = fallback.into();
    }
    id
}

fn sanitize_file_id(input: &str) -> String {
    sanitize_file_id_with(input, "language")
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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
    let _lock = lock_config();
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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
    let _lock = lock_config();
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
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

fn theme_field_err(key: &'static str, field: &str) -> LangErr {
    LangErr {
        key,
        args: vec![("field".into(), field.into())],
    }
}

fn normalize_hex_color(input: &str) -> Option<String> {
    let hex = input.trim().strip_prefix('#')?;
    if !matches!(hex.len(), 3 | 4 | 6 | 8) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", hex.to_ascii_lowercase()))
}

fn normalize_font_stack(input: &str) -> Option<String> {
    let mut out = Vec::new();
    for raw in input.split(',') {
        let part = raw.trim();
        if part.is_empty() {
            return None;
        }
        let unquoted = if part.len() >= 2
            && ((part.starts_with('"') && part.ends_with('"'))
                || (part.starts_with('\'') && part.ends_with('\'')))
        {
            part[1..part.len() - 1].trim()
        } else {
            part
        };
        if unquoted.is_empty() || unquoted.chars().count() > 64 {
            return None;
        }
        if !unquoted
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
        {
            return None;
        }
        let lower = unquoted.to_ascii_lowercase();
        let generic = matches!(
            lower.as_str(),
            "serif"
                | "sans-serif"
                | "monospace"
                | "cursive"
                | "fantasy"
                | "system-ui"
                | "ui-sans-serif"
                | "ui-monospace"
                | "ui-serif"
                | "ui-rounded"
                | "-apple-system"
                | "blinkmacsystemfont"
        );
        if generic {
            out.push(unquoted.to_string());
        } else {
            out.push(format!("\"{unquoted}\""));
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out.join(", "))
    }
}

fn parse_theme_raw(raw: &str) -> Result<(String, ThemeData), LangErr> {
    if raw.len() > MAX_THEME_BYTES {
        return Err(lang_err("error.theme_too_large"));
    }
    let text = raw.trim_start_matches('\u{feff}');
    let value: Value = json5::from_str(text).map_err(|_| lang_err("error.theme_json"))?;
    let Some(obj) = value.as_object() else {
        return Err(lang_err("error.theme_fields"));
    };
    let Some(name_raw) = obj.get("name").and_then(Value::as_str) else {
        return Err(lang_err("error.theme_name"));
    };
    let name = sanitize_text(name_raw).trim().to_string();
    if name.is_empty() {
        return Err(lang_err("error.theme_name"));
    }
    let mut data = ThemeData::default();

    if let Some(value) = obj.get("colors") {
        let Some(map) = value.as_object() else {
            return Err(lang_err("error.theme_fields"));
        };
        for key in THEME_COLOR_KEYS {
            let Some(value) = map.get(key) else {
                continue;
            };
            match value {
                Value::String(text) if text.trim().is_empty() => {}
                Value::String(text) => {
                    let hex = normalize_hex_color(text)
                        .ok_or_else(|| theme_field_err("error.theme_color", &format!("colors.{key}")))?;
                    data.colors.insert(key.to_string(), hex);
                }
                _ => {
                    return Err(theme_field_err(
                        "error.theme_color",
                        &format!("colors.{key}"),
                    ))
                }
            }
        }
    }

    if let Some(value) = obj.get("fonts") {
        let Some(map) = value.as_object() else {
            return Err(lang_err("error.theme_fields"));
        };
        for (key, value) in map {
            match key.as_str() {
                "ui" | "code" => {
                    let stack = match value {
                        Value::String(text) if text.trim().is_empty() => continue,
                        Value::String(text) => normalize_font_stack(&sanitize_text(text))
                            .ok_or_else(|| theme_field_err("error.theme_font", &format!("fonts.{key}")))?,
                        _ => {
                            return Err(theme_field_err(
                                "error.theme_font",
                                &format!("fonts.{key}"),
                            ))
                        }
                    };
                    if key == "ui" {
                        data.ui_font = Some(stack);
                    } else {
                        data.code_font = Some(stack);
                    }
                }
                "ui_size" | "code_size" => {
                    let num = value.as_f64().filter(|n| n.is_finite()).ok_or_else(|| {
                        theme_field_err("error.theme_number", &format!("fonts.{key}"))
                    })?;
                    let (min, max) = if key == "ui_size" {
                        (10.0, 32.0)
                    } else {
                        (9.0, 28.0)
                    };
                    if !(min..=max).contains(&num) {
                        return Err(theme_field_err(
                            "error.theme_number",
                            &format!("fonts.{key}"),
                        ));
                    }
                    if key == "ui_size" {
                        data.ui_size = Some(num);
                    } else {
                        data.code_size = Some(num);
                    }
                }
                _ => {}
            }
        }
    }

    if let Some(value) = obj.get("window") {
        let Some(map) = value.as_object() else {
            return Err(lang_err("error.theme_fields"));
        };
        for key in THEME_WINDOW_KEYS {
            let Some(value) = map.get(key) else {
                continue;
            };
            let num = value.as_f64().filter(|n| n.is_finite()).ok_or_else(|| {
                theme_field_err("error.theme_number", &format!("window.{key}"))
            })?;
            let range = match key {
                "max_height_ratio" => 0.3..=1.0,
                "min_height" => 48.0..=400.0,
                _ => 200.0..=3000.0,
            };
            if !range.contains(&num) {
                return Err(theme_field_err(
                    "error.theme_number",
                    &format!("window.{key}"),
                ));
            }
            data.window.insert(key.to_string(), num);
        }
    }

    if let Some(value) = obj.get("spacing") {
        let Some(map) = value.as_object() else {
            return Err(lang_err("error.theme_fields"));
        };
        for key in THEME_SPACING_KEYS {
            let Some(value) = map.get(key) else {
                continue;
            };
            let num = value.as_f64().filter(|n| n.is_finite()).ok_or_else(|| {
                theme_field_err("error.theme_number", &format!("spacing.{key}"))
            })?;
            let range = match key {
                "content_gap" => 0.0..=48.0,
                "bar_padding_x" => 0.0..=40.0,
                "bar_padding_y" => 0.0..=32.0,
                _ => 0.0..=64.0,
            };
            if !range.contains(&num) {
                return Err(theme_field_err(
                    "error.theme_number",
                    &format!("spacing.{key}"),
                ));
            }
            data.spacing.insert(key.to_string(), num);
        }
    }

    Ok((name, data))
}

fn theme_missing(data: &ThemeData) -> Vec<String> {
    let mut missing = Vec::new();
    for key in THEME_COLOR_KEYS {
        if !data.colors.contains_key(key) {
            missing.push(format!("colors.{key}"));
        }
    }
    if data.ui_font.is_none() {
        missing.push("fonts.ui".into());
    }
    if data.code_font.is_none() {
        missing.push("fonts.code".into());
    }
    if data.ui_size.is_none() {
        missing.push("fonts.ui_size".into());
    }
    if data.code_size.is_none() {
        missing.push("fonts.code_size".into());
    }
    for key in THEME_WINDOW_KEYS {
        if !data.window.contains_key(key) {
            missing.push(format!("window.{key}"));
        }
    }
    for key in THEME_SPACING_KEYS {
        if !data.spacing.contains_key(key) {
            missing.push(format!("spacing.{key}"));
        }
    }
    missing
}

fn default_theme_data() -> &'static ThemeData {
    static DEFAULT: OnceLock<ThemeData> = OnceLock::new();
    DEFAULT.get_or_init(|| {
        parse_theme_raw(BUILTIN_THEME_DARK)
            .expect("valid built-in dark theme")
            .1
    })
}

#[derive(Clone, Copy)]
struct Rgba {
    r: u8,
    g: u8,
    b: u8,
    a: f64,
}

fn parse_hex_color(input: &str) -> Option<Rgba> {
    let hex = input.trim().strip_prefix('#')?;
    let bytes = hex.as_bytes();
    let expand = |byte: u8| -> Option<u8> {
        let value = (byte as char).to_digit(16)? as u8;
        Some(value * 16 + value)
    };
    let pair = |part: &str| -> Option<u8> { u8::from_str_radix(part, 16).ok() };
    match bytes.len() {
        3 | 4 => {
            let r = expand(bytes[0])?;
            let g = expand(bytes[1])?;
            let b = expand(bytes[2])?;
            let a = if bytes.len() == 4 {
                expand(bytes[3])? as f64 / 255.0
            } else {
                1.0
            };
            Some(Rgba { r, g, b, a })
        }
        6 | 8 => {
            let r = pair(&hex[0..2])?;
            let g = pair(&hex[2..4])?;
            let b = pair(&hex[4..6])?;
            let a = if bytes.len() == 8 {
                pair(&hex[6..8])? as f64 / 255.0
            } else {
                1.0
            };
            Some(Rgba { r, g, b, a })
        }
        _ => None,
    }
}

fn blend_over(fg: Rgba, bg: (u8, u8, u8)) -> (u8, u8, u8) {
    let a = fg.a.clamp(0.0, 1.0);
    let mix = |f: u8, b: u8| -> u8 {
        (f as f64 * a + b as f64 * (1.0 - a)).round().clamp(0.0, 255.0) as u8
    };
    (mix(fg.r, bg.0), mix(fg.g, bg.1), mix(fg.b, bg.2))
}

fn relative_luminance(rgb: (u8, u8, u8)) -> f64 {
    let channel = |c: u8| -> f64 {
        let v = c as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgb.0) + 0.7152 * channel(rgb.1) + 0.0722 * channel(rgb.2)
}

fn contrast_ratio(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn theme_contrast_warnings(colors: &ThemeColors) -> Vec<ThemeWarning> {
    let mut warnings = Vec::new();
    let mut check = |token: &str, fg_hex: &str, background: &str, bg_hex: &str| {
        let Some(fg) = parse_hex_color(fg_hex) else {
            return;
        };
        let Some(bg) = parse_hex_color(bg_hex) else {
            return;
        };
        let bg_eff = blend_over(bg, (0, 0, 0));
        let fg_eff = blend_over(fg, bg_eff);
        if fg_eff == bg_eff {
            warnings.push(ThemeWarning {
                kind: "invisible".into(),
                text_token: token.into(),
                background: background.into(),
            });
        } else if contrast_ratio(fg_eff, bg_eff) < 3.0 {
            warnings.push(ThemeWarning {
                kind: "low_contrast".into(),
                text_token: token.into(),
                background: background.into(),
            });
        }
    };
    let pairs = [
        ("text_primary", &colors.text_primary, "bg_canvas", &colors.bg_canvas),
        ("text_primary", &colors.text_primary, "bg_surface", &colors.bg_surface),
        ("text_primary", &colors.text_primary, "bg_surface_elevated", &colors.bg_surface_elevated),
        ("text_primary", &colors.text_primary, "bg_code", &colors.bg_code),
        ("text_secondary", &colors.text_secondary, "bg_canvas", &colors.bg_canvas),
        ("text_secondary", &colors.text_secondary, "bg_surface", &colors.bg_surface),
        ("text_secondary", &colors.text_secondary, "bg_surface_elevated", &colors.bg_surface_elevated),
        ("text_muted", &colors.text_muted, "bg_canvas", &colors.bg_canvas),
        ("text_muted", &colors.text_muted, "bg_surface", &colors.bg_surface),
        ("text_muted", &colors.text_muted, "bg_code", &colors.bg_code),
    ];
    for (token, fg, background, bg) in pairs {
        check(token, fg, background, bg);
    }
    warnings
}

fn make_theme_entry(id: String, name: String, builtin: bool, data: ThemeData) -> ThemeEntry {
    let mut entry = ThemeEntry {
        id,
        name,
        builtin,
        data,
        missing: Vec::new(),
        warnings: Vec::new(),
    };
    entry.missing = theme_missing(&entry.data);
    let resolved = resolve_theme_values(&entry);
    entry.warnings = resolved.warnings;
    entry
}

fn resolve_theme_values(entry: &ThemeEntry) -> ResolvedTheme {
    let def = default_theme_data();
    let data = &entry.data;
    let color = |key: &str| {
        data.colors
            .get(key)
            .or_else(|| def.colors.get(key))
            .cloned()
            .unwrap_or_else(|| "#000000".into())
    };
    let colors = ThemeColors {
        bg_canvas: color("bg_canvas"),
        bg_surface: color("bg_surface"),
        bg_surface_elevated: color("bg_surface_elevated"),
        bg_code: color("bg_code"),
        accent_solid: color("accent_solid"),
        accent_contrast: color("accent_contrast"),
        border_subtle: color("border_subtle"),
        cap_images: color("cap_images"),
        cap_files: color("cap_files"),
        cap_video: color("cap_video"),
        cap_audio: color("cap_audio"),
        cap_reasoning: color("cap_reasoning"),
        cap_web_search: color("cap_web_search"),
        text_primary: color("text_primary"),
        text_secondary: color("text_secondary"),
        text_muted: color("text_muted"),
    };
    let num = |map: &BTreeMap<String, f64>, def_map: &BTreeMap<String, f64>, key: &str, fallback: f64| {
        map.get(key).or_else(|| def_map.get(key)).copied().unwrap_or(fallback)
    };
    let ui_stack = data
        .ui_font
        .as_deref()
        .or(def.ui_font.as_deref())
        .unwrap_or("Inter");
    let code_stack = data
        .code_font
        .as_deref()
        .or(def.code_font.as_deref())
        .unwrap_or("monospace");
    let fonts = ThemeFonts {
        ui: format!("{ui_stack}, {FALLBACK_UI_FONT}"),
        code: format!("{code_stack}, {FALLBACK_CODE_FONT}"),
        ui_size: data.ui_size.or(def.ui_size).unwrap_or(15.0).clamp(10.0, 32.0),
        code_size: data.code_size.or(def.code_size).unwrap_or(13.0).clamp(9.0, 28.0),
    };
    let collapsed_min = num(&data.window, &def.window, "collapsed_min_width", 340.0).clamp(200.0, 3000.0);
    let collapsed_max = num(&data.window, &def.window, "collapsed_max_width", 960.0).clamp(collapsed_min, 3000.0);
    let collapsed_width = num(&data.window, &def.window, "collapsed_width", 600.0).clamp(collapsed_min, collapsed_max);
    let expanded_min = num(&data.window, &def.window, "expanded_min_width", 340.0).clamp(200.0, 3000.0);
    let expanded_max = num(&data.window, &def.window, "expanded_max_width", 960.0).clamp(expanded_min, 3000.0);
    let expanded_width = num(&data.window, &def.window, "expanded_width", 600.0).clamp(expanded_min, expanded_max);
    let window = ThemeWindow {
        collapsed_width,
        collapsed_min_width: collapsed_min,
        collapsed_max_width: collapsed_max,
        expanded_width,
        expanded_min_width: expanded_min,
        expanded_max_width: expanded_max,
        min_height: num(&data.window, &def.window, "min_height", 52.0).clamp(48.0, 400.0),
        max_height_ratio: num(&data.window, &def.window, "max_height_ratio", 0.72).clamp(0.3, 1.0),
    };
    let spacing = ThemeSpacing {
        content_padding_x: num(&data.spacing, &def.spacing, "content_padding_x", 20.0).clamp(0.0, 64.0),
        content_padding_y: num(&data.spacing, &def.spacing, "content_padding_y", 18.0).clamp(0.0, 64.0),
        content_gap: num(&data.spacing, &def.spacing, "content_gap", 14.0).clamp(0.0, 48.0),
        bar_padding_x: num(&data.spacing, &def.spacing, "bar_padding_x", 7.0).clamp(0.0, 40.0),
        bar_padding_y: num(&data.spacing, &def.spacing, "bar_padding_y", 7.0).clamp(0.0, 32.0),
    };
    let warnings = theme_contrast_warnings(&colors);
    ResolvedTheme {
        id: entry.id.clone(),
        name: entry.name.clone(),
        builtin: entry.builtin,
        colors,
        fonts,
        window,
        spacing,
        missing: entry.missing.clone(),
        warnings,
    }
}

fn palette_theme_entry(palette: &str, scheme: &str) -> ThemeEntry {
    let palette = normalize_theme_palette(palette);
    let raw = BUILTIN_THEME_PALETTES
        .iter()
        .find(|(id, _, _)| *id == palette)
        .map(|(_, dark, light)| if scheme == "light" { *light } else { *dark })
        .unwrap_or(BUILTIN_THEME_DARK);
    let (name, data) = parse_theme_raw(raw).expect("valid built-in theme");
    make_theme_entry(format!("builtin:{palette}"), name, true, data)
}

fn effective_scheme(app: &AppHandle, requested: Option<&str>) -> &'static str {
    let cfg = read_config_file(app).unwrap_or_default();
    let mode = normalize_theme_mode(&cfg.theme_mode, &cfg.theme);
    resolve_theme_scheme(&mode, requested)
}

fn effective_theme_entry(app: &AppHandle, requested: Option<&str>) -> ThemeEntry {
    let cfg = read_config_file(app).unwrap_or_default();
    let palette = normalize_theme_palette(&cfg.theme);
    let mode = normalize_theme_mode(&cfg.theme_mode, &cfg.theme);
    let scheme = resolve_theme_scheme(&mode, requested);
    palette_theme_entry(&palette, scheme)
}

fn effective_theme_resolved(app: &AppHandle, requested: Option<&str>) -> ResolvedTheme {
    resolve_theme_values(&effective_theme_entry(app, requested))
}

fn refresh_theme_cache(app: &AppHandle) {
    let resolved = effective_theme_resolved(app, Some("dark"));
    if let Ok(mut guard) = app.state::<ThemeCache>().0.lock() {
        *guard = Some(resolved);
    }
}

fn cached_window_size(app: &AppHandle) -> WindowSize {
    *app
        .state::<WindowSizeCache>()
        .0
        .lock()
        .unwrap_or_else(|err| err.into_inner())
}

fn store_window_size(app: &AppHandle, size: WindowSize) {
    *app
        .state::<WindowSizeCache>()
        .0
        .lock()
        .unwrap_or_else(|err| err.into_inner()) = size;
}

fn cached_theme_window(app: &AppHandle) -> ThemeWindow {
    let cached = {
        let cache = app.state::<ThemeCache>();
        let guard = cache.0.lock().unwrap_or_else(|err| err.into_inner());
        guard.as_ref().map(|resolved| resolved.window)
    };
    if let Some(window) = cached {
        return window;
    }
    let resolved = effective_theme_resolved(app, Some("dark"));
    let window = resolved.window;
    if let Ok(mut guard) = app.state::<ThemeCache>().0.lock() {
        *guard = Some(resolved);
    }
    window
}

#[tauri::command]
fn list_themes(app: AppHandle, scheme: Option<String>) -> Result<Vec<ThemeChoice>, String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
    let scheme = effective_scheme(&app, scheme.as_deref());
    Ok(BUILTIN_THEME_PALETTES
        .iter()
        .map(|(id, _, _)| {
            let resolved = resolve_theme_values(&palette_theme_entry(id, scheme));
            ThemeChoice {
                id: (*id).into(),
                accent_solid: resolved.colors.accent_solid,
            }
        })
        .collect())
}

#[tauri::command]
fn get_theme(app: AppHandle, scheme: Option<String>) -> ResolvedTheme {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
    let resolved = effective_theme_resolved(&app, scheme.as_deref());
    if let Ok(mut guard) = app.state::<ThemeCache>().0.lock() {
        *guard = Some(resolved.clone());
    }
    resolved
}

#[tauri::command]
fn set_theme(app: AppHandle, id: String) -> Result<(), String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    let mode = normalize_theme_mode(&cfg.theme_mode, &cfg.theme);
    cfg.theme = normalize_theme_palette(&id);
    cfg.theme_mode = mode;
    save_config_file(&app, &cfg)?;
    refresh_theme_cache(&app);
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn set_theme_mode(app: AppHandle, mode: String) -> Result<(), String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
    let mode = match mode.trim().to_ascii_lowercase().as_str() {
        "auto" | "system" => "auto",
        "dark" => "dark",
        "light" => "light",
        _ => return Err(tr(&app, "error.theme_mode", &[])),
    };
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.theme = normalize_theme_palette(&cfg.theme);
    cfg.theme_mode = mode.into();
    save_config_file(&app, &cfg)?;
    refresh_theme_cache(&app);
    let _ = app.emit("ping:settings", ());
    Ok(())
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

fn select_monitor_by(
    window: &tauri::WebviewWindow,
    screen: &str,
    monitor: &str,
) -> Option<Monitor> {
    let primary = window.primary_monitor().ok().flatten();
    let available = window.available_monitors().unwrap_or_default();
    match normalize_screen(screen).as_str() {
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
            .find(|m| monitor_id(m) == monitor)
            .cloned()
            .or(primary),
        "active" => active_monitor(&available).or(primary),
        _ => primary.or_else(|| available.into_iter().next()),
    }
}

fn select_monitor(window: &tauri::WebviewWindow, cfg: &Config) -> Option<Monitor> {
    select_monitor_by(window, &cfg.screen, &cfg.monitor)
}

#[tauri::command]
fn complete_onboarding(app: AppHandle) -> Result<(), String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.onboarding_done = true;
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    if let Some(window) = app.get_webview_window("onboarding") {
        let _ = window.close();
    }
    Ok(())
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Result<Settings, String> {
    let store = app.state::<LangStoreLock>();
    let _guard = store.0.lock().unwrap_or_else(|err| err.into_inner());
    let cfg = read_config_file(&app)?;
    let window_size = window_size_from_config(&cfg);
    Ok(Settings {
        hotkey: app.state::<HotkeyState>().current.lock().unwrap_or_else(|err| err.into_inner()).clone(),
        voice_hotkey: app
            .state::<HotkeyState>()
            .current_voice
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .clone(),
        system_prompt: cfg.system_prompt,
        screen: normalize_screen(&cfg.screen),
        monitor: cfg.monitor,
        position: normalize_position(&cfg.position),
        calculator: cfg.calculator,
        voice_input: cfg.voice_input,
        voice_language: cfg.voice_language,
        close_protection: normalize_close_protection(cfg.close_protection),
        ui_language: preference_id(&app, &cfg.ui_language),
        theme: normalize_theme_palette(&cfg.theme),
        theme_mode: normalize_theme_mode(&cfg.theme_mode, &cfg.theme),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        version: app.package_info().version.to_string(),
        auto_context_level: normalize_context_level(cfg.auto_context_level),
        auto_context_whitelist: context::resolve_entries(cfg.auto_context_whitelist),
        auto_context_blacklist: context::resolve_entries(cfg.auto_context_blacklist),
        auto_context_screenshot_enabled: cfg.auto_context_screenshot_enabled,
        auto_context_selection_enabled: cfg.auto_context_selection_enabled,
        auto_context_window_enabled: cfg.auto_context_window_enabled,
        auto_context_screen: normalize_screen(&cfg.auto_context_screen),
        auto_context_monitor: cfg.auto_context_monitor,
        screenshot_hotkey_enabled: cfg.screenshot_hotkey_enabled,
        screenshot_region_hotkey_enabled: cfg.screenshot_region_hotkey_enabled,
        screenshot_hotkey_action: normalize_screenshot_action(&cfg.screenshot_hotkey_action),
        screenshot_hotkey: normalized_shortcut_text(
            &cfg.screenshot_hotkey,
            &default_screenshot_hotkey(),
        ),
        screenshot_region_hotkey: normalized_shortcut_text(
            &cfg.screenshot_region_hotkey,
            &default_screenshot_region_hotkey(),
        ),
        voice_hotkey_enabled: cfg.voice_hotkey_enabled,
        animations_level: normalize_animations_level(cfg.animations_level),
        animations_geometry: cfg.animations_geometry,
        animations_stream: cfg.animations_stream,
        animations_controls: cfg.animations_controls,
        animations_effects: cfg.animations_effects,
        animations_collapse: cfg.animations_collapse,
        window_width_collapsed_pct: window_size.collapsed_width_pct,
        window_width_expanded_pct: window_size.expanded_width_pct,
        window_max_height_pct: window_size.max_height_pct,
        collapse_on_link: cfg.collapse_on_link,
        collapse_on_focus_loss: cfg.collapse_on_focus_loss,
    })
}

#[tauri::command]
fn get_animations(app: AppHandle) -> Result<AnimationSettings, String> {
    let cfg = read_config_file(&app)?;
    Ok(animation_settings(&cfg))
}

#[tauri::command]
fn set_animations(
    app: AppHandle,
    level: u8,
    geometry: bool,
    stream: bool,
    controls: bool,
    effects: bool,
    collapse: bool,
) -> Result<AnimationSettings, String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.animations_level = normalize_animations_level(level);
    cfg.animations_geometry = geometry;
    cfg.animations_stream = stream;
    cfg.animations_controls = controls;
    cfg.animations_effects = effects;
    cfg.animations_collapse = collapse;
    save_config_file(&app, &cfg)?;
    let payload = animation_settings(&cfg);
    let _ = app.emit("ping:animations", payload.clone());
    Ok(payload)
}

#[tauri::command]
fn set_window_size(
    app: AppHandle,
    collapsed_width_pct: u8,
    expanded_width_pct: u8,
    max_height_pct: u8,
) -> Result<WindowSize, String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    let size = normalize_window_size(collapsed_width_pct, expanded_width_pct, max_height_pct);
    cfg.window_width_collapsed_pct = size.collapsed_width_pct;
    cfg.window_width_expanded_pct = size.expanded_width_pct;
    cfg.window_max_height_pct = size.max_height_pct;
    save_config_file(&app, &cfg)?;
    store_window_size(&app, size);
    let _ = app.emit("ping:settings", ());
    Ok(size)
}

#[tauri::command]
fn set_collapse_triggers(
    app: AppHandle,
    on_link: bool,
    on_focus_loss: bool,
) -> Result<(), String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.collapse_on_link = on_link;
    cfg.collapse_on_focus_loss = on_focus_loss;
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

fn autostart_label(app: &AppHandle, on: bool) -> String {
    tr(
        app,
        if on { "tray.autostart_on" } else { "tray.autostart" },
        &[],
    )
}

fn refresh_tray_labels(app: &AppHandle) {
    if let Some(items) = app.state::<TrayItems>().items.lock().unwrap_or_else(|err| err.into_inner()).as_ref() {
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
    if let Some(items) = app.state::<TrayItems>().items.lock().unwrap_or_else(|err| err.into_inner()).as_ref() {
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
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.calculator = calculator;
    cfg.voice_input = voice_input;
    cfg.voice_language = voice_language.trim().to_string();
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn set_system_prompt(app: AppHandle, system_prompt: String) -> Result<(), String> {
    if system_prompt.chars().count() > MAX_SYSTEM_PROMPT_CHARS {
        return Err(tr(
            &app,
            "error.system_prompt_long",
            &[("max", &MAX_SYSTEM_PROMPT_CHARS.to_string())],
        ));
    }
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.system_prompt = system_prompt;
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn set_close_protection(app: AppHandle, level: u8) -> Result<(), String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.close_protection = normalize_close_protection(level);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

fn context_lists(cfg: &Config) -> ContextLists {
    ContextLists {
        whitelist: context::resolve_entries(cfg.auto_context_whitelist.clone()),
        blacklist: context::resolve_entries(cfg.auto_context_blacklist.clone()),
    }
}

#[tauri::command]
fn set_auto_context_level(app: AppHandle, level: u8) -> Result<(), String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.auto_context_level = normalize_context_level(level);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn add_context_app(
    app: AppHandle,
    list: String,
    exe: String,
    name: String,
    path: String,
) -> Result<ContextLists, String> {
    let entry = context::normalize_entry(&exe, &name, &path)
        .map_err(|key| tr(&app, key, &[]))?;
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    let target = match list.as_str() {
        "white" => &mut cfg.auto_context_whitelist,
        "black" => &mut cfg.auto_context_blacklist,
        _ => return Err(tr(&app, "error.context_list", &[])),
    };
    if target.iter().any(|item| item.exe.eq_ignore_ascii_case(&entry.exe)) {
        return Err(tr(
            &app,
            "error.context_app_duplicate",
            &[("exe", &entry.exe)],
        ));
    }
    target.push(entry);
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(context_lists(&cfg))
}

#[tauri::command]
fn remove_context_app(app: AppHandle, list: String, exe: String) -> Result<ContextLists, String> {
    let key = context::exe_key(&exe);
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    let target = match list.as_str() {
        "white" => &mut cfg.auto_context_whitelist,
        "black" => &mut cfg.auto_context_blacklist,
        _ => return Err(tr(&app, "error.context_list", &[])),
    };
    target.retain(|item| !item.exe.eq_ignore_ascii_case(&key));
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(context_lists(&cfg))
}

#[tauri::command]
fn set_screenshot_hotkeys(
    app: AppHandle,
    screen_enabled: bool,
    region_enabled: bool,
    action: String,
) -> Result<(), String> {
    let action = match action.as_str() {
        "add" | "replace" | "remove" => action,
        _ => return Err(tr(&app, "error.screenshot_action", &[])),
    };
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.screenshot_hotkey_enabled = screen_enabled;
    cfg.screenshot_region_hotkey_enabled = region_enabled;
    cfg.screenshot_hotkey_action = action;
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn set_screenshot_hotkey(app: AppHandle, kind: String, hotkey: String) -> Result<String, String> {
    let text = hotkey.trim().to_string();
    text.parse::<Shortcut>()
        .map_err(|_| tr(&app, "error.hotkey_parse", &[]))?;
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    match kind.as_str() {
        "screen" => cfg.screenshot_hotkey = text.clone(),
        "region" => cfg.screenshot_region_hotkey = text.clone(),
        _ => return Err(tr(&app, "error.hotkey_parse", &[])),
    }
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(text)
}

#[tauri::command]
fn set_auto_context_types(
    app: AppHandle,
    screenshot_enabled: bool,
    selection_enabled: bool,
    window_enabled: bool,
) -> Result<(), String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.auto_context_screenshot_enabled = screenshot_enabled;
    cfg.auto_context_selection_enabled = selection_enabled;
    cfg.auto_context_window_enabled = window_enabled;
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(())
}

#[tauri::command]
fn set_auto_context_screen(
    app: AppHandle,
    screen: String,
    monitor: String,
) -> Result<(), String> {
    let _lock = lock_config();
    let mut cfg = read_config_file(&app)?;
    cfg.auto_context_screen = normalize_screen(&screen);
    cfg.auto_context_monitor = monitor;
    save_config_file(&app, &cfg)?;
    Ok(())
}

#[tauri::command]
async fn pick_context_executable(app: AppHandle) -> Result<Option<String>, String> {
    let title = tr(&app, "settings.auto_context.browse_title", &[]);
    let filter_exe = tr(&app, "settings.auto_context.file_filter_exe", &[]);
    let filter_all = tr(&app, "settings.auto_context.file_filter_all", &[]);
    tauri::async_runtime::spawn_blocking(move || {
        context::pick_executable(&title, &filter_exe, &filter_all)
    })
    .await
    .map_err(|err| tr(&app, "error.context_pick", &[("err", &err.to_string())]))
}

#[tauri::command]
fn list_context_windows() -> Vec<context::AppCandidate> {
    context::list_windows()
}

#[tauri::command]
async fn list_context_apps() -> Vec<context::AppCandidate> {
    tauri::async_runtime::spawn_blocking(context::list_apps)
        .await
        .unwrap_or_default()
}

#[tauri::command]
fn set_placement(
    app: AppHandle,
    screen: String,
    monitor: String,
    position: String,
) -> Result<(), String> {
    let _lock = lock_config();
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

fn hotkey_conflicts(a: &str, b: &str) -> bool {
    match (a.parse::<Shortcut>(), b.parse::<Shortcut>()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

#[tauri::command]
async fn set_hotkey(app: AppHandle, hotkey: String) -> Result<String, String> {
    let _lock = lock_config();
    let text = hotkey.trim().to_string();
    let shortcut: Shortcut = text
        .parse()
        .map_err(|_| tr(&app, "error.hotkey_parse", &[]))?;
    let state = app.state::<HotkeyState>();
    let old_text = state.current.lock().unwrap_or_else(|err| err.into_inner()).clone();
    let old: Option<Shortcut> = old_text.parse().ok();
    let voice_text = state.current_voice.lock().unwrap_or_else(|err| err.into_inner()).clone();
    let voice_enabled = state.voice_enabled.load(Ordering::SeqCst);
    if voice_enabled && hotkey_conflicts(&text, &voice_text) {
        return Err(tr(&app, "error.hotkey_conflict", &[]));
    }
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
        if suspended && voice_enabled {
            if let Ok(voice) = voice_text.parse::<Shortcut>() {
                let _ = app.global_shortcut().register(voice);
            }
        }
        state.suspended.store(false, Ordering::SeqCst);
        return Err(tr(
            &app,
            "error.hotkey_assign",
            &[("err", &err.to_string())],
        ));
    }
    if suspended && voice_enabled {
        if let Ok(voice) = voice_text.parse::<Shortcut>() {
            if let Err(err) = app.global_shortcut().register(voice) {
                eprintln!("Не удалось восстановить {voice_text}: {err}");
            }
        }
    }
    state.suspended.store(false, Ordering::SeqCst);
    *state.current.lock().unwrap_or_else(|err| err.into_inner()) = text.clone();
    let mut cfg = read_config_file(&app)?;
    cfg.hotkey = text.clone();
    save_config_file(&app, &cfg)?;
    Ok(text)
}

#[tauri::command]
async fn set_voice_hotkey(app: AppHandle, hotkey: String) -> Result<String, String> {
    let _lock = lock_config();
    let text = hotkey.trim().to_string();
    let shortcut: Shortcut = text
        .parse()
        .map_err(|_| tr(&app, "error.hotkey_parse", &[]))?;
    let state = app.state::<HotkeyState>();
    let old_text = state.current_voice.lock().unwrap_or_else(|err| err.into_inner()).clone();
    let old: Option<Shortcut> = old_text.parse().ok();
    let main_text = state.current.lock().unwrap_or_else(|err| err.into_inner()).clone();
    if hotkey_conflicts(&text, &main_text) {
        return Err(tr(&app, "error.hotkey_conflict", &[]));
    }
    let enabled = state.voice_enabled.load(Ordering::SeqCst);
    let suspended = state.suspended.load(Ordering::SeqCst);
    if enabled && !suspended {
        if let Some(old) = old {
            let _ = app.global_shortcut().unregister(old);
        }
    }
    if enabled {
        if let Err(err) = app.global_shortcut().register(shortcut) {
            if suspended {
                if let Ok(main) = main_text.parse::<Shortcut>() {
                    let _ = app.global_shortcut().register(main);
                }
            }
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
    }
    if enabled && suspended {
        if let Ok(main) = main_text.parse::<Shortcut>() {
            if let Err(err) = app.global_shortcut().register(main) {
                eprintln!("Не удалось восстановить {main_text}: {err}");
            }
        }
    }
    if enabled {
        state.suspended.store(false, Ordering::SeqCst);
    }
    *state.current_voice.lock().unwrap_or_else(|err| err.into_inner()) = text.clone();
    let mut cfg = read_config_file(&app)?;
    cfg.voice_hotkey = text.clone();
    save_config_file(&app, &cfg)?;
    Ok(text)
}

#[tauri::command]
fn set_voice_hotkey_enabled(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let _lock = lock_config();
    let state = app.state::<HotkeyState>();
    let voice_text = state.current_voice.lock().unwrap_or_else(|err| err.into_inner()).clone();
    let main_text = state.current.lock().unwrap_or_else(|err| err.into_inner()).clone();
    let was_enabled = state.voice_enabled.swap(enabled, Ordering::SeqCst);
    let suspended = state.suspended.load(Ordering::SeqCst);
    if enabled && !was_enabled && !suspended {
        if hotkey_conflicts(&voice_text, &main_text) {
            state.voice_enabled.store(was_enabled, Ordering::SeqCst);
            return Err(tr(&app, "error.hotkey_conflict", &[]));
        }
        if let Ok(shortcut) = voice_text.parse::<Shortcut>() {
            if let Err(err) = app.global_shortcut().register(shortcut) {
                state.voice_enabled.store(was_enabled, Ordering::SeqCst);
                return Err(tr(
                    &app,
                    "error.hotkey_assign",
                    &[("err", &err.to_string())],
                ));
            }
        }
    } else if !enabled && was_enabled && !suspended {
        if let Ok(shortcut) = voice_text.parse::<Shortcut>() {
            let _ = app.global_shortcut().unregister(shortcut);
        }
    }
    let mut cfg = read_config_file(&app)?;
    cfg.voice_hotkey_enabled = enabled;
    save_config_file(&app, &cfg)?;
    let _ = app.emit("ping:settings", ());
    Ok(enabled)
}

#[tauri::command]
async fn suspend_hotkey(app: AppHandle) -> Result<(), String> {
    let state = app.state::<HotkeyState>();
    let text = state.current.lock().unwrap_or_else(|err| err.into_inner()).clone();
    if let Ok(shortcut) = text.parse::<Shortcut>() {
        let _ = app.global_shortcut().unregister(shortcut);
    }
    if state.voice_enabled.load(Ordering::SeqCst) {
        let voice_text = state.current_voice.lock().unwrap_or_else(|err| err.into_inner()).clone();
        if let Ok(shortcut) = voice_text.parse::<Shortcut>() {
            let _ = app.global_shortcut().unregister(shortcut);
        }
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
    let text = state.current.lock().unwrap_or_else(|err| err.into_inner()).clone();
    if let Ok(shortcut) = text.parse::<Shortcut>() {
        if let Err(err) = app.global_shortcut().register(shortcut) {
            eprintln!("Не удалось восстановить {text}: {err}");
        }
    }
    if state.voice_enabled.load(Ordering::SeqCst) {
        let voice_text = state.current_voice.lock().unwrap_or_else(|err| err.into_inner()).clone();
        if let Ok(shortcut) = voice_text.parse::<Shortcut>() {
            if let Err(err) = app.global_shortcut().register(shortcut) {
                eprintln!("Не удалось восстановить {voice_text}: {err}");
            }
        }
    }
}

fn current_gen(app: &AppHandle) -> u64 {
    app.state::<Gen>().0.load(Ordering::SeqCst)
}

fn bump_generation(app: &AppHandle) {
    app.state::<Gen>().0.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
async fn ask(
    app: AppHandle,
    messages: Vec<Value>,
    request_web_search: Option<bool>,
) -> Result<(), String> {
    let mock = std::env::var("PING_MOCK").is_ok();
    let plan = if mock {
        None
    } else {
        let cfg = load_config(&app)?;
        Some(providers::prepare_plan(
            &app,
            &cfg,
            request_web_search.unwrap_or(true),
        )?)
    };

    let generation = app.state::<Gen>().0.fetch_add(1, Ordering::SeqCst) + 1;
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = match plan {
            None => mock_stream(&handle, generation).await,
            Some(plan) => provider_stream::stream_chat(&handle, plan, messages, generation).await,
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
    // A native picker or screenshot overlay owns focus; closing is not an outside click.
    if app.state::<DialogOpen>().is_open()
        || app.get_webview_window("screenshot").is_some()
    {
        return;
    }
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
    hide_tooltip_window(app);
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
    close_menu_windows(app);
    app.state::<Collapsed>().0.store(false, Ordering::SeqCst);
    app.state::<Collapsing>().0.store(0, Ordering::SeqCst);
    app.state::<BubbleMove>().0.fetch_add(1, Ordering::SeqCst);
    if let Some(bubble) = app.get_webview_window("bubble") {
        hide_no_activate(&bubble);
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    if let Some(toast) = app.get_webview_window("toast") {
        set_toast_visible(&toast, false);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BubblePlacement {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    bottom: bool,
}

impl BubblePlacement {
    fn circle_center(&self) -> (f64, f64) {
        let cx = self.x as f64 + self.width as f64 / 2.0;
        let cy = if self.bottom {
            self.y as f64 + self.height as f64 - self.width as f64 / 2.0
        } else {
            self.y as f64 + self.width as f64 / 2.0
        };
        (cx, cy)
    }
}

fn bubble_bounds(work: (i32, i32, u32, u32), scale: f64, target: (f64, f64)) -> BubblePlacement {
    let (wx, wy, ww, wh) = work;
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let size = (BUBBLE_SIZE * scale).round().max(1.0) as i32;
    let window_h = (BUBBLE_WINDOW_H * scale).round().max(size as f64) as i32;
    let inset = (BUBBLE_MARGIN * scale).round() as i32;
    let left = wx + inset;
    let right = (wx + ww as i32 - size - inset).max(left);
    let top = wy + inset;
    let bottom_y = (wy + wh as i32 - window_h - inset).max(wy);
    let cx = wx as f64 + ww as f64 / 2.0;
    let cy = wy as f64 + wh as f64 / 2.0;
    let top_side = target.1 < cy;
    let x = if target.0 < cx { left } else { right };
    let y = if top_side { top } else { bottom_y };
    BubblePlacement {
        x,
        y,
        width: size as u32,
        height: window_h as u32,
        bottom: !top_side,
    }
}

#[cfg(windows)]
fn os_animations_enabled() -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, winini: u32) -> i32;
    }
    const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
    let mut enabled: i32 = 1;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            &mut enabled as *mut i32 as *mut c_void,
            0,
        )
    };
    ok == 0 || enabled != 0
}

#[cfg(not(windows))]
fn os_animations_enabled() -> bool {
    true
}

fn snap_animation_enabled(app: &AppHandle) -> bool {
    os_animations_enabled()
        && read_config_file(app)
            .map(|cfg| normalize_animations_level(cfg.animations_level) > 0)
            .unwrap_or(false)
}

fn collapse_animation_enabled(app: &AppHandle) -> bool {
    os_animations_enabled()
        && read_config_file(app)
            .map(|cfg| {
                normalize_animations_level(cfg.animations_level) > 0 && cfg.animations_collapse
            })
            .unwrap_or(false)
}

fn bump_bubble_move(app: &AppHandle) -> u64 {
    app.state::<BubbleMove>().0.fetch_add(1, Ordering::SeqCst) + 1
}

fn set_bubble_dock(app: &AppHandle, bottom: bool) {
    let dock = app.state::<BubbleDock>();
    if dock.0.swap(bottom, Ordering::SeqCst) == bottom {
        return;
    }
    if let Some(bubble) = app.get_webview_window("bubble") {
        let _ = bubble.emit("ping:bubble_dock", json!({ "bottom": bottom }));
    }
}

fn remember_bubble_point(app: &AppHandle, point: (f64, f64)) {
    let x = point.0.round() as i32;
    let y = point.1.round() as i32;
    let _lock = lock_config();
    let Ok(mut cfg) = read_config_file(app) else {
        return;
    };
    if cfg.bubble_x == Some(x) && cfg.bubble_y == Some(y) {
        return;
    }
    cfg.bubble_x = Some(x);
    cfg.bubble_y = Some(y);
    let _ = save_config_file(app, &cfg);
}

fn stored_bubble_point(app: &AppHandle) -> Option<(f64, f64)> {
    let cfg = read_config_file(app).ok()?;
    let point = (cfg.bubble_x? as f64, cfg.bubble_y? as f64);
    let bubble = app.get_webview_window("bubble")?;
    bubble.monitor_from_point(point.0, point.1).ok().flatten()?;
    Some(point)
}

#[cfg(windows)]
fn apply_bubble_region(window: &WebviewWindow, full: bool, bottom: bool) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowRgn(hwnd: *mut c_void, rgn: *mut c_void, redraw: i32) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> *mut c_void;
        fn DeleteObject(obj: *mut c_void) -> i32;
    }
    let (Ok(size), Ok(hwnd)) = (window.outer_size(), window.hwnd()) else {
        return;
    };
    let (w, h) = (size.width as i32, size.height as i32);
    let (left, top, right, bottom_y) = if full {
        (0, 0, w, h)
    } else if bottom {
        (0, h - w, w, h)
    } else {
        (0, 0, w, w)
    };
    unsafe {
        let rgn = CreateRectRgn(left, top, right, bottom_y);
        if rgn.is_null() {
            return;
        }
        if SetWindowRgn(hwnd.0 as *mut c_void, rgn, 1) == 0 {
            DeleteObject(rgn);
        }
    }
}

#[cfg(not(windows))]
fn apply_bubble_region(_window: &WebviewWindow, _full: bool, _bottom: bool) {}

fn sync_bubble_region(app: &AppHandle) {
    let Some(bubble) = app.get_webview_window("bubble") else {
        return;
    };
    let full = app.state::<BubbleHover>().0.load(Ordering::SeqCst);
    let bottom = app.state::<BubbleDock>().0.load(Ordering::SeqCst);
    apply_bubble_region(&bubble, full, bottom);
}

fn bubble_ease(progress: f64) -> f64 {
    let t = progress.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn snap_step(
    start: (i32, i32, u32, u32),
    target: (i32, i32, u32, u32),
    progress: f64,
) -> (i32, i32, u32, u32) {
    let e = bubble_ease(progress);
    let mix_i = |a: i32, b: i32| -> i32 {
        (a as f64 + (b as f64 - a as f64) * e).round() as i32
    };
    let mix_u = |a: u32, b: u32| -> u32 {
        (a as f64 + (b as f64 - a as f64) * e).round().max(1.0) as u32
    };
    (
        mix_i(start.0, target.0),
        mix_i(start.1, target.1),
        mix_u(start.2, target.2),
        mix_u(start.3, target.3),
    )
}

fn bubble_target(app: &AppHandle, point: (f64, f64)) -> Option<(WebviewWindow, BubblePlacement)> {
    let bubble = app.get_webview_window("bubble")?;
    let monitor = bubble
        .monitor_from_point(point.0, point.1)
        .ok()
        .flatten()
        .or_else(|| bubble.primary_monitor().ok().flatten())?;
    let work = monitor.work_area();
    let bounds = bubble_bounds(
        (
            work.position.x,
            work.position.y,
            work.size.width,
            work.size.height,
        ),
        monitor.scale_factor(),
        point,
    );
    Some((bubble, bounds))
}

fn place_bubble_at(app: &AppHandle, point: (f64, f64)) {
    bump_bubble_move(app);
    if let Some((bubble, placement)) = bubble_target(app, point) {
        set_bubble_dock(app, placement.bottom);
        remember_bubble_point(app, placement.circle_center());
        let _ = apply_window_bounds(&bubble, placement.x, placement.y, placement.width, placement.height);
        sync_bubble_region(app);
    }
}

fn snap_bubble_to(app: &AppHandle, point: (f64, f64)) {
    let Some((bubble, target)) = bubble_target(app, point) else {
        return;
    };
    remember_bubble_point(app, target.circle_center());
    let (Ok(pos), Ok(size)) = (bubble.outer_position(), bubble.outer_size()) else {
        set_bubble_dock(app, target.bottom);
        bump_bubble_move(app);
        let _ = apply_window_bounds(&bubble, target.x, target.y, target.width, target.height);
        sync_bubble_region(app);
        return;
    };
    if !bubble.is_visible().unwrap_or(false) || !snap_animation_enabled(app) {
        set_bubble_dock(app, target.bottom);
        bump_bubble_move(app);
        let _ = apply_window_bounds(&bubble, target.x, target.y, target.width, target.height);
        sync_bubble_region(app);
        return;
    }
    let current_bottom = app.state::<BubbleDock>().0.load(Ordering::SeqCst);
    let circle_size = size.width as f64;
    let center_y = if current_bottom {
        pos.y as f64 + size.height as f64 - circle_size / 2.0
    } else {
        pos.y as f64 + circle_size / 2.0
    };
    let mut start = (pos.x, pos.y, size.width, size.height);
    if target.bottom != current_bottom {
        set_bubble_dock(app, target.bottom);
        start.1 = if target.bottom {
            (center_y - (size.height as f64 - circle_size / 2.0)).round() as i32
        } else {
            (center_y - circle_size / 2.0).round() as i32
        };
        let _ = apply_window_bounds(&bubble, start.0, start.1, start.2, start.3);
        sync_bubble_region(app);
    }
    let target_rect = (target.x, target.y, target.width, target.height);
    if start == target_rect {
        bump_bubble_move(app);
        sync_bubble_region(app);
        return;
    }
    let token = bump_bubble_move(app);
    let handle = app.clone();
    std::thread::spawn(move || {
        let Some(bubble) = handle.get_webview_window("bubble") else {
            return;
        };
        let begun = Instant::now();
        let total = Duration::from_millis(BUBBLE_SNAP_MS);
        loop {
            if handle.state::<BubbleMove>().0.load(Ordering::SeqCst) != token
                || !bubble.is_visible().unwrap_or(false)
            {
                return;
            }
            let progress = begun.elapsed().as_secs_f64() / total.as_secs_f64();
            let (x, y, width, height) = snap_step(start, target_rect, progress);
            let _ = apply_window_bounds(&bubble, x, y, width, height);
            if progress >= 1.0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(8));
        }
        sync_bubble_region(&handle);
    });
}

fn main_focus_point(app: &AppHandle) -> Option<(f64, f64)> {
    let visual = app
        .state::<MainGeometry>()
        .0
        .lock()
        .ok()
        .and_then(|guard| guard.visual);
    if let Some(visual) = visual {
        return Some((
            visual.x as f64 + visual.width as f64 / 2.0,
            visual.y as f64 + visual.height as f64 / 2.0,
        ));
    }
    let main = app.get_webview_window("main")?;
    let pos = main.outer_position().ok()?;
    let size = main.outer_size().ok()?;
    Some((
        pos.x as f64 + size.width as f64 / 2.0,
        pos.y as f64 + size.height as f64 / 2.0,
    ))
}

fn complete_collapse(app: &AppHandle, animate_in: bool) {
    app.state::<BubbleHover>().0.store(false, Ordering::SeqCst);
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
    if let Some(bubble) = app.get_webview_window("bubble") {
        show_no_activate(&bubble);
        sync_bubble_region(app);
        if animate_in {
            let _ = bubble.emit("ping:bubble_in", ());
        }
    }
}

fn finish_collapse_impl(app: &AppHandle, token: u64) {
    let collapsing = app.state::<Collapsing>();
    if collapsing
        .0
        .compare_exchange(token, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    complete_collapse(app, true);
}

fn hide_bubble_if_expanded(app: &AppHandle) {
    if !app.state::<Collapsed>().0.load(Ordering::SeqCst) {
        if let Some(bubble) = app.get_webview_window("bubble") {
            hide_no_activate(&bubble);
        }
    }
}

fn collapse_window_impl(app: &AppHandle) {
    let Some(main) = app.get_webview_window("main") else {
        return;
    };
    if !main.is_visible().unwrap_or(false)
        || app.state::<Closing>().0.load(Ordering::SeqCst) != 0
        || app.state::<Collapsed>().0.swap(true, Ordering::SeqCst)
    {
        return;
    }
    close_menu_windows(app);
    if let Some(toast) = app.get_webview_window("toast") {
        let _ = toast.emit("toast:hide", ());
        set_toast_visible(&toast, false);
    }
    app.state::<BubbleHover>().0.store(false, Ordering::SeqCst);
    if let Some(bubble) = app.get_webview_window("bubble") {
        hide_no_activate(&bubble);
    }
    if let Some(point) = stored_bubble_point(app).or_else(|| main_focus_point(app)) {
        place_bubble_at(app, point);
    }
    if collapse_animation_enabled(app) {
        let token = app.state::<Collapsing>().0.fetch_add(1, Ordering::SeqCst) + 1;
        let _ = main.emit("ping:collapsed", json!({ "animate": true, "token": token }));
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(450)).await;
            finish_collapse_impl(&handle, token);
        });
    } else {
        let _ = main.emit("ping:collapsed", json!({ "animate": false, "token": 0 }));
        complete_collapse(app, false);
    }
}

fn expand_bubble_impl(app: &AppHandle) {
    let was_collapsed = app.state::<Collapsed>().0.swap(false, Ordering::SeqCst);
    let was_collapsing = app.state::<Collapsing>().0.swap(0, Ordering::SeqCst) != 0;
    app.state::<BubbleHover>().0.store(false, Ordering::SeqCst);
    bump_bubble_move(app);
    sync_bubble_region(app);
    let Some(main) = app.get_webview_window("main") else {
        return;
    };
    let visible = main.is_visible().unwrap_or(false);
    if !was_collapsed && !was_collapsing && visible {
        if let Some(bubble) = app.get_webview_window("bubble") {
            hide_no_activate(&bubble);
        }
        return;
    }
    app.state::<Closing>().0.store(0, Ordering::SeqCst);
    MENU_OUTSIDE_CLOSE.store(false, Ordering::SeqCst);
    close_menu_windows(app);
    let animate = (was_collapsed || was_collapsing) && collapse_animation_enabled(app);
    let _ = main.show();
    let _ = main.set_focus();
    let _ = main.emit("ping:expanded", json!({ "animate": animate }));
    let Some(bubble) = app.get_webview_window("bubble") else {
        return;
    };
    if bubble.is_visible().unwrap_or(false) && animate {
        let _ = bubble.emit("ping:bubble_out", ());
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(350)).await;
            hide_bubble_if_expanded(&handle);
        });
    } else {
        hide_no_activate(&bubble);
    }
}

#[tauri::command]
fn collapse_window(app: AppHandle) {
    collapse_window_impl(&app);
}

#[tauri::command]
fn expand_bubble(app: AppHandle) {
    expand_bubble_impl(&app);
}

fn close_bubble_impl(app: &AppHandle) {
    bump_generation(app);
    app.state::<Collapsed>().0.store(false, Ordering::SeqCst);
    app.state::<Collapsing>().0.store(0, Ordering::SeqCst);
    app.state::<BubbleHover>().0.store(false, Ordering::SeqCst);
    bump_bubble_move(app);
    close_menu_windows(app);
    if let Some(bubble) = app.get_webview_window("bubble") {
        hide_no_activate(&bubble);
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
    if let Some(toast) = app.get_webview_window("toast") {
        let _ = toast.emit("toast:hide", ());
        set_toast_visible(&toast, false);
    }
}

#[tauri::command]
fn finish_collapse(app: AppHandle, token: u64) {
    finish_collapse_impl(&app, token);
}

#[tauri::command]
fn finish_expand(app: AppHandle) {
    hide_bubble_if_expanded(&app);
}

#[tauri::command]
fn close_bubble(app: AppHandle) {
    close_bubble_impl(&app);
}

#[tauri::command]
fn set_bubble_hover(app: AppHandle, on: bool) {
    app.state::<BubbleHover>().0.store(on, Ordering::SeqCst);
    sync_bubble_region(&app);
}

#[tauri::command]
fn get_bubble_dock(app: AppHandle) -> bool {
    app.state::<BubbleDock>().0.load(Ordering::SeqCst)
}

#[cfg(windows)]
fn cursor_position_win() -> Option<(i32, i32)> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
    }
    let mut point = Point { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut point) } != 0 {
        Some((point.x, point.y))
    } else {
        None
    }
}

#[cfg(windows)]
fn primary_button_down() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(vk: i32) -> i16;
    }
    const VK_LBUTTON: i32 = 0x01;
    (unsafe { GetAsyncKeyState(VK_LBUTTON) } as u16 & 0x8000) != 0
}

#[cfg(windows)]
fn drag_bubble(app: &AppHandle) {
    let Some(bubble) = app.get_webview_window("bubble") else {
        return;
    };
    if !bubble.is_visible().unwrap_or(false) {
        return;
    }
    let (Ok(start_pos), Ok(size)) = (bubble.outer_position(), bubble.outer_size()) else {
        return;
    };
    let Some(start_cursor) = cursor_position_win() else {
        return;
    };
    let mut dragging = false;
    loop {
        std::thread::sleep(Duration::from_millis(8));
        if !bubble.is_visible().unwrap_or(false) {
            return;
        }
        let Some((cx, cy)) = cursor_position_win() else {
            break;
        };
        let dx = cx - start_cursor.0;
        let dy = cy - start_cursor.1;
        if !dragging && (dx.abs() > 4 || dy.abs() > 4) {
            dragging = true;
        }
        if dragging {
            let _ = apply_window_bounds(&bubble, start_pos.x + dx, start_pos.y + dy, size.width, size.height);
        }
        if !primary_button_down() {
            break;
        }
    }
    if dragging {
        if let Some((cx, cy)) = cursor_position_win() {
            snap_bubble_to(app, (cx as f64, cy as f64));
        }
    } else {
        expand_bubble_impl(app);
    }
}

#[tauri::command]
fn bubble_press(app: AppHandle) -> bool {
    if !app.state::<Collapsed>().0.load(Ordering::SeqCst) {
        return false;
    }
    #[cfg(windows)]
    {
        if app.state::<BubbleDragging>().0.swap(true, Ordering::SeqCst) {
            return true;
        }
        bump_bubble_move(&app);
        std::thread::spawn(move || {
            drag_bubble(&app);
            app.state::<BubbleDragging>().0.store(false, Ordering::SeqCst);
        });
        true
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[tauri::command]
fn bubble_snap(app: AppHandle) {
    let Some(bubble) = app.get_webview_window("bubble") else {
        return;
    };
    let point = if let Ok(pos) = bubble.cursor_position() {
        (pos.x, pos.y)
    } else if let (Ok(pos), Ok(size)) = (bubble.outer_position(), bubble.outer_size()) {
        (
            pos.x as f64 + size.width as f64 / 2.0,
            pos.y as f64 + size.height as f64 / 2.0,
        )
    } else {
        return;
    };
    snap_bubble_to(&app, point);
}

fn auto_context_screenshot(
    rect: Option<(i32, i32, u32, u32)>,
    blacklist: &[String],
) -> Option<String> {
    let (x, y, width, height) = rect?;
    let rgba = capture_screen_without_ping(x, y, width, height, blacklist).ok()?;
    let png = encode_png_rgba(width, height, &rgba).ok()?;
    use base64::Engine as _;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

fn show_window(app: &AppHandle, window: &tauri::WebviewWindow) {
    app.state::<Closing>().0.store(0, Ordering::SeqCst);
    app.state::<Protected>().0.store(false, Ordering::SeqCst);
    app.state::<Collapsed>().0.store(false, Ordering::SeqCst);
    app.state::<Collapsing>().0.store(0, Ordering::SeqCst);
    app.state::<BubbleMove>().0.fetch_add(1, Ordering::SeqCst);
    MENU_OUTSIDE_CLOSE.store(false, Ordering::SeqCst);
    if let Some(bubble) = app.get_webview_window("bubble") {
        hide_no_activate(&bubble);
    }
    close_menu_windows(app);
    place_window(window);
    let cfg = read_config_file(app).unwrap_or_default();
    let level = normalize_context_level(cfg.auto_context_level);
    let epoch = app
        .state::<AutoContextEpoch>()
        .0
        .fetch_add(1, Ordering::SeqCst)
        + 1;
    let screenshot_enabled = cfg.auto_context_screenshot_enabled;
    let selection_enabled = cfg.auto_context_selection_enabled;
    let window_enabled = cfg.auto_context_window_enabled;
    let any_type = screenshot_enabled || selection_enabled || window_enabled;
    let monitor_rect = if screenshot_enabled {
        select_monitor_by(
            window,
            &cfg.auto_context_screen,
            &cfg.auto_context_monitor,
        )
        .map(|monitor| {
            let pos = monitor.position();
            let size = monitor.size();
            (pos.x, pos.y, size.width, size.height)
        })
    } else {
        None
    };
    let capture = if level > 0 && any_type {
        context::capture_foreground(
            level,
            &cfg.auto_context_whitelist,
            &cfg.auto_context_blacklist,
            selection_enabled,
            window_enabled,
        )
    } else {
        context::ForegroundContext::default()
    };
    let blacklist: Vec<String> = cfg
        .auto_context_blacklist
        .iter()
        .map(|app| app.exe.to_lowercase())
        .collect();
    let _ = window.show();
    let _ = window.set_focus();
    let _ = window.emit("ping:reset", epoch);
    if capture.allowed {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let screenshot = if screenshot_enabled {
                auto_context_screenshot(monitor_rect, &blacklist)
            } else {
                None
            };
            if handle.state::<AutoContextEpoch>().0.load(Ordering::SeqCst) != epoch {
                return;
            }
            let payload = serde_json::json!({
                "epoch": epoch,
                "allowed": true,
                "windowTitle": capture.window_title,
                "processName": capture.process_name,
                "selectedText": capture.selected_text,
                "screenshot": screenshot,
            });
            if let Some(main) = handle.get_webview_window("main") {
                let _ = main.emit("ping:auto-context", payload);
            }
        });
    }
    let warning = app
        .state::<HotkeyState>()
        .startup_warning
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .take();
    if let Some(message) = warning {
        let _ = window.emit("ping:error", message);
    }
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
fn set_dialog_open(app: AppHandle, on: bool) {
    if !on && app.get_webview_window("screenshot").is_some() {
        return;
    }
    app.state::<DialogOpen>().set(on);
}

#[cfg(windows)]
fn make_no_activate(window: &WebviewWindow) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn GetWindowLongPtrW(hwnd: *mut c_void, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: *mut c_void, index: i32, value: isize) -> isize;
    }
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let hwnd = hwnd.0 as *mut c_void;
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW);
        }
    }
}

#[cfg(not(windows))]
fn make_no_activate(_window: &WebviewWindow) {}

#[cfg(windows)]
fn show_no_activate(window: &WebviewWindow) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowPos(
            hwnd: *mut c_void,
            hwnd_after: *mut c_void,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
    }
    const HWND_TOPMOST: *mut c_void = -1isize as *mut c_void;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    if let Ok(hwnd) = window.hwnd() {
        // The main window is topmost too; reassert menu topmost so the chat doesn't cover it.
        unsafe {
            SetWindowPos(
                hwnd.0 as *mut c_void,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

#[cfg(not(windows))]
fn show_no_activate(window: &WebviewWindow) {
    let _ = window.show();
}

#[cfg(windows)]
fn hide_no_activate(window: &WebviewWindow) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
    }
    const SW_HIDE: i32 = 0;
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            ShowWindow(hwnd.0 as *mut c_void, SW_HIDE);
        }
    }
}

#[cfg(not(windows))]
fn hide_no_activate(window: &WebviewWindow) {
    let _ = window.hide();
}

trait BoundsWindow {
    fn bounds_hwnd(&self) -> Option<*mut std::ffi::c_void>;
    fn set_bounds_size(&self, width: u32, height: u32) -> Result<(), String>;
    fn set_bounds_position(&self, x: i32, y: i32) -> Result<(), String>;
}

impl BoundsWindow for Window {
    fn bounds_hwnd(&self) -> Option<*mut std::ffi::c_void> {
        #[cfg(windows)]
        {
            return self.hwnd().ok().map(|hwnd| hwnd.0 as *mut std::ffi::c_void);
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn set_bounds_size(&self, width: u32, height: u32) -> Result<(), String> {
        self.set_size(PhysicalSize::new(width, height))
            .map_err(|e| e.to_string())
    }

    fn set_bounds_position(&self, x: i32, y: i32) -> Result<(), String> {
        self.set_position(PhysicalPosition::new(x, y))
            .map_err(|e| e.to_string())
    }
}

impl BoundsWindow for tauri::WebviewWindow {
    fn bounds_hwnd(&self) -> Option<*mut std::ffi::c_void> {
        #[cfg(windows)]
        {
            return self.hwnd().ok().map(|hwnd| hwnd.0 as *mut std::ffi::c_void);
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn set_bounds_size(&self, width: u32, height: u32) -> Result<(), String> {
        self.set_size(PhysicalSize::new(width, height))
            .map_err(|e| e.to_string())
    }

    fn set_bounds_position(&self, x: i32, y: i32) -> Result<(), String> {
        self.set_position(PhysicalPosition::new(x, y))
            .map_err(|e| e.to_string())
    }
}

fn apply_window_bounds<W: BoundsWindow>(
    window: &W,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> Result<(), String> {
    #[cfg(windows)]
    if let Some(hwnd) = window.bounds_hwnd() {
        use std::ffi::c_void;
        #[link(name = "user32")]
        extern "system" {
            fn SetWindowPos(
                hwnd: *mut c_void,
                hwnd_after: *mut c_void,
                x: i32,
                y: i32,
                cx: i32,
                cy: i32,
                flags: u32,
            ) -> i32;
        }
        const SWP_NOZORDER: u32 = 0x0004;
        const SWP_NOACTIVATE: u32 = 0x0010;
        let ok = unsafe {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                x,
                y,
                width as i32,
                height as i32,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
        if ok != 0 {
            return Ok(());
        }
    }
    window.set_bounds_size(width, height)?;
    window.set_bounds_position(x, y)
}

#[cfg(windows)]
fn set_window_region<W: BoundsWindow>(window: &W, x: i32, y: i32, width: u32, height: u32) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowRgn(hwnd: *mut c_void, rgn: *mut c_void, redraw: i32) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> *mut c_void;
        fn DeleteObject(obj: *mut c_void) -> i32;
    }
    let Some(hwnd) = window.bounds_hwnd() else {
        return;
    };
    let rgn = unsafe {
        CreateRectRgn(
            x,
            y,
            x + width.max(1) as i32,
            y + height.max(1) as i32,
        )
    };
    if rgn.is_null() {
        return;
    }
    let ok = unsafe { SetWindowRgn(hwnd, rgn, 1) };
    if ok == 0 {
        unsafe {
            DeleteObject(rgn);
        }
    }
}

#[cfg(not(windows))]
fn set_window_region<W: BoundsWindow>(_window: &W, _x: i32, _y: i32, _width: u32, _height: u32) {}

fn menu_bounds(
    app: &AppHandle,
    label: &str,
    menu_width: u32,
    menu_height: u32,
) -> Option<ResizeTarget> {
    let main = app.get_webview_window("main")?;
    let (Ok(mpos), Ok(msize)) = (main.outer_position(), main.outer_size()) else {
        return None;
    };
    let anchor = app
        .state::<MenuState>()
        .0
        .lock()
        .ok()
        .and_then(|guard| match guard.as_ref() {
            Some((current, anchor)) if current == label => Some(*anchor),
            _ => None,
        })
        .unwrap_or_default();
    let scale = main.scale_factor().unwrap_or(1.0);
    let gap = (6.0 * scale).round() as i32;
    // Transparent padding inside the menu window (16 px).
    let menu_pad = (16.0 * scale).round() as i32;
    let top_anchor = app.state::<TopAnchor>().0.load(Ordering::SeqCst);
    let mut x = mpos.x + (anchor.left * scale).round() as i32 - menu_pad;
    // A bottom-anchored window grows upward, so the bar row moves down relative to its top.
    let height_delta = if top_anchor {
        0.0
    } else {
        msize.height as f64 / scale - anchor.height
    };
    // Menus overlay the chat next to the input bar instead of leaving the monitor.
    let mut y = if top_anchor {
        mpos.y + (anchor.bottom * scale).round() as i32 + gap - menu_pad
    } else {
        mpos.y + ((anchor.top + height_delta) * scale).round() as i32 - menu_height as i32
            - gap
            + menu_pad
    };
    if let Ok(Some(monitor)) = main.current_monitor() {
        let work = monitor.work_area();
        let margin = (8.0 * scale).round() as i32;
        let min_x = work.position.x + margin;
        let max_x =
            (work.position.x + work.size.width as i32 - menu_width as i32 - margin).max(min_x);
        let min_y = work.position.y + margin;
        let max_y =
            (work.position.y + work.size.height as i32 - menu_height as i32 - margin).max(min_y);
        x = x.clamp(min_x, max_x);
        y = y.clamp(min_y, max_y);
    }
    Some(ResizeTarget {
        width: menu_width,
        height: menu_height,
        x,
        y,
    })
}

fn position_menu_window(app: &AppHandle, label: &str) {
    let Some(menu) = app.get_webview_window(label) else {
        return;
    };
    let Ok(menu_size) = menu.outer_size() else {
        return;
    };
    if let Some(bounds) = menu_bounds(app, label, menu_size.width, menu_size.height) {
        let _ = apply_window_bounds(&menu, bounds.x, bounds.y, bounds.width, bounds.height);
    }
}

#[cfg(windows)]
fn foreground_is_own_process() -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid == GetCurrentProcessId()
    }
}

#[cfg(not(windows))]
fn foreground_is_own_process() -> bool {
    false
}

fn menu_is_open(app: &AppHandle) -> bool {
    app.state::<MenuState>()
        .0
        .lock()
        .map(|guard| guard.is_some())
        .unwrap_or(false)
}

fn hide_tooltip_window(app: &AppHandle) {
    if let Ok(mut guard) = app.state::<TooltipState>().0.lock() {
        *guard = None;
    }
    if let Some(window) = app.get_webview_window("tooltip") {
        hide_no_activate(&window);
    }
}

#[tauri::command]
fn hide_tooltip(app: AppHandle) {
    hide_tooltip_window(&app);
}

#[tauri::command]
async fn show_tooltip(
    app: AppHandle,
    text: String,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
) -> Result<(), String> {
    let text = text.trim().to_string();
    if text.is_empty() || text.chars().count() > 400 {
        hide_tooltip_window(&app);
        return Ok(());
    }
    let clean = |value: f64, fallback: f64| {
        if value.is_finite() {
            value.max(0.0)
        } else {
            fallback
        }
    };
    let rect = TooltipRect {
        left: clean(left, 0.0),
        top: clean(top, 0.0),
        width: clean(width, 1.0),
        height: clean(height, 1.0),
    };
    {
        let state = app.state::<TooltipState>();
        let mut guard = state.0.lock().map_err(|e| e.to_string())?;
        *guard = Some((text, rect));
    }
    if let Some(window) = app.get_webview_window("tooltip") {
        hide_no_activate(&window);
        let _ = window.emit("ping:tooltip-show", ());
        return Ok(());
    }
    let built = tauri::WebviewWindowBuilder::new(
        &app,
        "tooltip",
        tauri::WebviewUrl::App("tooltip.html".into()),
    )
    .title("Ping Tooltip")
    .inner_size(320.0, 80.0)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build();
    match built {
        Ok(window) => {
            make_no_activate(&window);
            Ok(())
        }
        Err(err) => {
            if let Ok(mut guard) = app.state::<TooltipState>().0.lock() {
                *guard = None;
            }
            Err(format!("tooltip: {err}"))
        }
    }
}

#[tauri::command]
fn get_tooltip(app: AppHandle) -> Result<String, String> {
    app.state::<TooltipState>()
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .as_ref()
        .map(|(text, _)| text.clone())
        .ok_or_else(|| "no tooltip".to_string())
}

#[tauri::command]
fn tooltip_ready(
    app: AppHandle,
    window: WebviewWindow,
    width: f64,
    height: f64,
) -> Result<(), String> {
    if window.label() != "tooltip" {
        return Ok(());
    }
    let Some((_, rect)) = app
        .state::<TooltipState>()
        .0
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
    else {
        return Ok(());
    };
    let Some(main) = app.get_webview_window("main") else {
        return Ok(());
    };
    let w = if width.is_finite() {
        width.clamp(40.0, 400.0)
    } else {
        200.0
    };
    let h = if height.is_finite() {
        height.clamp(20.0, 300.0)
    } else {
        40.0
    };
    let scale = main.scale_factor().unwrap_or(1.0);
    let Ok(mpos) = main.outer_position() else {
        return Ok(());
    };
    let w_px = (w * scale).round().max(1.0) as u32;
    let h_px = (h * scale).round().max(1.0) as u32;
    let gap = (8.0 * scale).round() as i32;
    // Transparent padding inside the tooltip window keeps the card shadow unclipped.
    let pad = (10.0 * scale).round() as i32;
    let anchor_cx = mpos.x + ((rect.left + rect.width / 2.0) * scale).round() as i32;
    let anchor_top = mpos.y + (rect.top * scale).round() as i32;
    let anchor_bottom = mpos.y + ((rect.top + rect.height) * scale).round() as i32;
    let mut x = anchor_cx - w_px as i32 / 2;
    let mut y = anchor_top - h_px as i32 - gap + pad;
    if let Ok(Some(monitor)) = main.current_monitor() {
        let work = monitor.work_area();
        let margin = (6.0 * scale).round() as i32;
        let min_x = work.position.x + margin;
        let max_x = (work.position.x + work.size.width as i32 - w_px as i32 - margin).max(min_x);
        let min_y = work.position.y + margin;
        let max_y = (work.position.y + work.size.height as i32 - h_px as i32 - margin).max(min_y);
        let work_bottom = work.position.y + work.size.height as i32 - margin;
        if y < min_y {
            let below = anchor_bottom + gap - pad;
            if below + h_px as i32 <= work_bottom {
                y = below;
            } else {
                y = min_y;
            }
        }
        x = x.clamp(min_x, max_x);
        y = y.clamp(min_y, max_y);
    }
    apply_window_bounds(&window, x, y, w_px, h_px)?;
    show_no_activate(&window);
    Ok(())
}

fn close_menu_windows(app: &AppHandle) {
    hide_tooltip_window(app);
    let had_current = app
        .state::<MenuState>()
        .0
        .lock()
        .map(|mut guard| guard.take().is_some())
        .unwrap_or(false);
    let mut was_visible = false;
    for label in ["attach_menu", "quick_menu"] {
        if let Some(window) = app.get_webview_window(label) {
            was_visible = was_visible || window.is_visible().unwrap_or(false);
            hide_no_activate(&window);
        }
    }
    if was_visible || had_current {
        if let Some(main) = app.get_webview_window("main") {
            let _ = main.emit("ping:menu_state", Value::Null);
        }
    }
}

fn build_menu_window(app: &AppHandle, label: &str) -> Result<WebviewWindow, tauri::Error> {
    let window = tauri::WebviewWindowBuilder::new(
        app,
        label,
        tauri::WebviewUrl::App("menu.html".into()),
    )
    .title("Ping Menu")
    .inner_size(320.0, 120.0)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()?;
    make_no_activate(&window);
    Ok(window)
}

fn reposition_menu_windows(app: &AppHandle) {
    let active = app
        .state::<MenuState>()
        .0
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().map(|(label, _)| label.clone()));
    if let Some(label) = active {
        if app.get_webview_window(&label).is_some() {
            position_menu_window(app, &label);
        }
    }
}

#[tauri::command]
async fn toggle_menu(
    app: AppHandle,
    menu: String,
    anchor_left: Option<f64>,
    anchor_top: Option<f64>,
    anchor_bottom: Option<f64>,
) -> Result<(), String> {
    let (kind, label) = match menu.as_str() {
        "attach" => ("attach", "attach_menu"),
        "quick" => ("quick", "quick_menu"),
        _ => return Err("unknown menu".into()),
    };
    let already_open = app
        .state::<MenuState>()
        .0
        .lock()
        .map(|guard| {
            guard
                .as_ref()
                .map(|(current, _)| current == label)
                .unwrap_or(false)
        })
        .unwrap_or(false);
    if already_open {
        close_menu_windows(&app);
        return Ok(());
    }
    let Some(main) = app.get_webview_window("main") else {
        return Ok(());
    };
    if !main.is_visible().unwrap_or(false) {
        return Ok(());
    }
    close_menu_windows(&app);
    let default_anchor = MenuAnchor::default();
    let scale = main.scale_factor().unwrap_or(1.0);
    let height = main
        .outer_size()
        .map(|size| size.height as f64 / scale)
        .unwrap_or(default_anchor.height);
    let anchor = MenuAnchor {
        left: anchor_left.filter(|v| v.is_finite()).unwrap_or(default_anchor.left),
        top: anchor_top.filter(|v| v.is_finite()).unwrap_or(default_anchor.top),
        bottom: anchor_bottom.filter(|v| v.is_finite()).unwrap_or(default_anchor.bottom),
        height,
    };
    if let Some(window) = app.get_webview_window(label) {
        if let Ok(mut guard) = app.state::<MenuState>().0.lock() {
            *guard = Some((label.to_string(), anchor));
        }
        let _ = main.emit("ping:menu_state", kind);
        let _ = window.emit("ping:menu-show", ());
        return Ok(());
    }
    if let Ok(mut guard) = app.state::<MenuState>().0.lock() {
        *guard = Some((label.to_string(), anchor));
    }
    match build_menu_window(&app, label) {
        Ok(_window) => {
            let _ = main.emit("ping:menu_state", kind);
            Ok(())
        }
        Err(err) => {
            if let Ok(mut guard) = app.state::<MenuState>().0.lock() {
                *guard = None;
            }
            Err(format!("menu: {err}"))
        }
    }
}

static MENU_OUTSIDE_WATCH: AtomicU64 = AtomicU64::new(0);
static MENU_OUTSIDE_CLOSE: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
#[derive(Clone, Copy)]
#[repr(C)]
struct WinPoint {
    x: i32,
    y: i32,
}

#[cfg(windows)]
#[repr(C)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[cfg(windows)]
fn mouse_buttons_down() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(vk: i32) -> i16;
    }
    [0x01, 0x02, 0x04, 0x05, 0x06]
        .iter()
        .any(|&vk| unsafe { GetAsyncKeyState(vk) } < 0)
}

#[cfg(windows)]
fn cursor_position() -> Option<WinPoint> {
    #[link(name = "user32")]
    extern "system" {
        fn GetCursorPos(point: *mut WinPoint) -> i32;
    }
    let mut point = WinPoint { x: 0, y: 0 };
    (unsafe { GetCursorPos(&mut point) } != 0).then_some(point)
}

#[cfg(windows)]
fn window_screen_rect(window: &WebviewWindow) -> Option<WinRect> {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn GetWindowRect(hwnd: *mut c_void, rect: *mut WinRect) -> i32;
    }
    let hwnd = window.hwnd().ok()?;
    let mut rect = WinRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    (unsafe { GetWindowRect(hwnd.0 as *mut c_void, &mut rect) } != 0).then_some(rect)
}

#[cfg(windows)]
fn window_hit_at(window: &WebviewWindow, point: WinPoint) -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn WindowFromPoint(point: WinPoint) -> *mut c_void;
        fn GetAncestor(hwnd: *mut c_void, flags: u32) -> *mut c_void;
    }
    const GA_ROOT: u32 = 2;
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    let target = hwnd.0 as *mut c_void;
    unsafe {
        let hit = WindowFromPoint(point);
        !hit.is_null() && GetAncestor(hit, GA_ROOT) == target
    }
}

// Menus are non-activating, so main's focus loss is not a reliable outside click signal.
fn watch_menu_outside_click(app: AppHandle, label: String) {
    #[cfg(windows)]
    {
        let token = MENU_OUTSIDE_WATCH.fetch_add(1, Ordering::SeqCst) + 1;
        tauri::async_runtime::spawn(async move {
            let mut was_down = mouse_buttons_down();
            let mut was_menu_open = true;
            loop {
                tokio::time::sleep(Duration::from_millis(16)).await;
                if MENU_OUTSIDE_WATCH.load(Ordering::SeqCst) != token {
                    return;
                }
                let Some(main) = app.get_webview_window("main") else {
                    return;
                };
                if !main.is_visible().unwrap_or(false) {
                    return;
                }
                let menu_open = menu_is_open(&app);
                if !menu_open && !MENU_OUTSIDE_CLOSE.load(Ordering::SeqCst) {
                    return;
                }
                // The focus handler may close the menu before this tick sees the press.
                let menu_closed_by_focus = was_menu_open && !menu_open;
                was_menu_open = menu_open;
                let down = mouse_buttons_down();
                let pressed = down && !was_down;
                was_down = down;
                if !pressed || menu_closed_by_focus {
                    continue;
                }
                // Clicks inside a native file picker must not dismiss the menu or close main.
                if app.state::<DialogOpen>().is_open()
                    || app.get_webview_window("screenshot").is_some()
                {
                    continue;
                }
                let Some(point) = cursor_position() else {
                    continue;
                };
                let in_menu = app
                    .get_webview_window(&label)
                    .filter(|window| window.is_visible().unwrap_or(false))
                    .and_then(|window| window_screen_rect(&window))
                    .map(|rect| {
                        point.x >= rect.left
                            && point.x < rect.right
                            && point.y >= rect.top
                            && point.y < rect.bottom
                    })
                    .unwrap_or(false);
                if in_menu {
                    continue;
                }
                if window_hit_at(&main, point) {
                    if !menu_open {
                        return;
                    }
                    continue;
                }
                if menu_open {
                    MENU_OUTSIDE_CLOSE.store(true, Ordering::SeqCst);
                    close_menu_windows(&app);
                    continue;
                }
                request_close(&app);
                return;
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = (app, label);
    }
}

#[tauri::command]
fn menu_ready(app: AppHandle, window: WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    let active = app
        .state::<MenuState>()
        .0
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().map(|(label, _)| label == window.label()))
        .unwrap_or(false);
    if !active {
        return Ok(());
    }
    let w = if width.is_finite() { width.clamp(120.0, 600.0) } else { 320.0 };
    let h = if height.is_finite() { height.clamp(40.0, 800.0) } else { 200.0 };
    let scale = window.scale_factor().unwrap_or(1.0);
    let w_px = (w * scale).round().max(1.0) as u32;
    let h_px = (h * scale).round().max(1.0) as u32;
    if let Some(bounds) = menu_bounds(&app, window.label(), w_px, h_px) {
        apply_window_bounds(&window, bounds.x, bounds.y, bounds.width, bounds.height)?;
    } else {
        window
            .set_size(tauri::Size::Logical(LogicalSize::new(w, h)))
            .map_err(|e| e.to_string())?;
    }
    show_no_activate(&window);
    watch_menu_outside_click(app, window.label().to_string());
    Ok(())
}

#[tauri::command]
fn close_menu(app: AppHandle) {
    close_menu_windows(&app);
}

#[derive(Deserialize, Clone, Copy)]
struct ScreenRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("empty screenshot region".into());
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

fn crop_rgba(
    rgba: &[u8],
    src_w: u32,
    src_h: u32,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
) -> Result<Vec<u8>, String> {
    let x = x.min(src_w);
    let y = y.min(src_h);
    let w = w.min(src_w - x);
    let h = h.min(src_h - y);
    if w == 0
        || h == 0
        || rgba.len() < (src_w as usize) * (src_h as usize) * 4
    {
        return Err("empty screenshot region".into());
    }
    let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
    let row_bytes = (w as usize) * 4;
    for row in 0..h as usize {
        let src_start = ((y as usize + row) * src_w as usize + x as usize) * 4;
        let dst_start = row * row_bytes;
        out[dst_start..dst_start + row_bytes]
            .copy_from_slice(&rgba[src_start..src_start + row_bytes]);
    }
    Ok(out)
}

#[cfg(windows)]
mod wcap {
    use std::{collections::HashMap, ffi::c_void};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    impl Rect {
        fn width(self) -> i32 {
            (self.right - self.left).max(0)
        }

        fn height(self) -> i32 {
            (self.bottom - self.top).max(0)
        }

        fn intersect(self, other: Rect) -> Option<Rect> {
            let left = self.left.max(other.left);
            let top = self.top.max(other.top);
            let right = self.right.min(other.right);
            let bottom = self.bottom.min(other.bottom);
            (right > left && bottom > top).then_some(Rect {
                left,
                top,
                right,
                bottom,
            })
        }
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_x_pels_per_meter: i32,
        bi_y_pels_per_meter: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    #[repr(C)]
    struct BitmapInfo {
        bmi_header: BitmapInfoHeader,
        bmi_colors: [u32; 1],
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetDC(hwnd: *mut c_void) -> *mut c_void;
        fn ReleaseDC(hwnd: *mut c_void, hdc: *mut c_void) -> i32;
        fn EnumWindows(
            cb: Option<unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32>,
            lparam: *mut c_void,
        ) -> i32;
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
        fn IsIconic(hwnd: *mut c_void) -> i32;
        fn GetWindowRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn PrintWindow(hwnd: *mut c_void, hdc: *mut c_void, flags: u32) -> i32;
        fn GetClassNameW(hwnd: *mut c_void, buf: *mut u16, max: i32) -> i32;
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
        fn GetWindowRgnBox(hwnd: *mut c_void, rect: *mut Rect) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
        fn CreateCompatibleBitmap(hdc: *mut c_void, width: i32, height: i32) -> *mut c_void;
        fn SelectObject(hdc: *mut c_void, obj: *mut c_void) -> *mut c_void;
        fn BitBlt(
            dest: *mut c_void,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            src: *mut c_void,
            sx: i32,
            sy: i32,
            rop: u32,
        ) -> i32;
        fn GetDIBits(
            hdc: *mut c_void,
            bmp: *mut c_void,
            start: u32,
            lines: u32,
            bits: *mut c_void,
            info: *mut BitmapInfo,
            usage: u32,
        ) -> i32;
        fn DeleteObject(obj: *mut c_void) -> i32;
        fn DeleteDC(hdc: *mut c_void) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: *mut c_void,
            attr: u32,
            pv: *mut c_void,
            cb: u32,
        ) -> i32;
    }

    const SRCCOPY: u32 = 0x00CC_0020;
    const PW_RENDERFULLCONTENT: u32 = 0x0000_0002;
    const DWMWA_CLOAKED: u32 = 14;
    const DIB_RGB_COLORS: u32 = 0;

    fn grab_bgra(
        width: i32,
        height: i32,
        mut draw: impl FnMut(*mut c_void, *mut c_void) -> bool,
    ) -> Option<Vec<u8>> {
        if width <= 0 || height <= 0 {
            return None;
        }
        unsafe {
            let screen = GetDC(std::ptr::null_mut());
            if screen.is_null() {
                return None;
            }
            let mem = CreateCompatibleDC(screen);
            if mem.is_null() {
                ReleaseDC(std::ptr::null_mut(), screen);
                return None;
            }
            let bmp = CreateCompatibleBitmap(screen, width, height);
            if bmp.is_null() {
                DeleteDC(mem);
                ReleaseDC(std::ptr::null_mut(), screen);
                return None;
            }
            let old = SelectObject(mem, bmp);
            let drawn = draw(mem, screen);
            let mut info = BitmapInfo {
                bmi_header: BitmapInfoHeader {
                    bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    bi_width: width,
                    bi_height: -height,
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: 0,
                    bi_size_image: 0,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                },
                bmi_colors: [0],
            };
            let mut bgra = vec![0u8; (width as usize) * (height as usize) * 4];
            let lines = if drawn {
                GetDIBits(
                    mem,
                    bmp,
                    0,
                    height as u32,
                    bgra.as_mut_ptr() as *mut c_void,
                    &mut info,
                    DIB_RGB_COLORS,
                )
            } else {
                0
            };
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
            if !drawn || lines == 0 {
                None
            } else {
                Some(bgra)
            }
        }
    }

    fn screen_bgra(x: i32, y: i32, width: i32, height: i32) -> Option<Vec<u8>> {
        grab_bgra(width, height, |mem, screen| unsafe {
            BitBlt(mem, 0, 0, width, height, screen, x, y, SRCCOPY) != 0
        })
    }

    fn window_bgra(hwnd: *mut c_void, width: i32, height: i32) -> Option<Vec<u8>> {
        if width <= 0 || height <= 0 || width as i64 * height as i64 > 64_000_000 {
            return None;
        }
        grab_bgra(width, height, |mem, _| unsafe {
            PrintWindow(hwnd, mem, PW_RENDERFULLCONTENT) != 0
        })
        .or_else(|| {
            grab_bgra(width, height, |mem, _| unsafe {
                PrintWindow(hwnd, mem, 0) != 0
            })
        })
    }

    fn window_rect(hwnd: *mut c_void) -> Option<Rect> {
        let mut rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let ok = unsafe { GetWindowRect(hwnd, &mut rect) };
        (ok != 0 && rect.width() > 0 && rect.height() > 0).then_some(rect)
    }

    fn visible_window_rect(hwnd: *mut c_void) -> Option<Rect> {
        let base = window_rect(hwnd)?;
        let mut boxed = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let kind = unsafe { GetWindowRgnBox(hwnd, &mut boxed) };
        if (kind == 2 || kind == 3) && boxed.width() > 0 && boxed.height() > 0 {
            return Some(Rect {
                left: base.left + boxed.left,
                top: base.top + boxed.top,
                right: base.left + boxed.right,
                bottom: base.top + boxed.bottom,
            });
        }
        Some(base)
    }

    fn window_pid(hwnd: *mut c_void) -> u32 {
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        pid
    }

    fn is_cloaked(hwnd: *mut c_void) -> bool {
        let mut cloaked = 0u32;
        let res = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                &mut cloaked as *mut u32 as *mut c_void,
                4,
            )
        };
        res == 0 && cloaked != 0
    }

    fn class_name(hwnd: *mut c_void) -> String {
        let mut buf = [0u16; 64];
        let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len as usize])
    }

    unsafe extern "system" fn collect_window(hwnd: *mut c_void, lparam: *mut c_void) -> i32 {
        let list = &mut *(lparam as *mut Vec<*mut c_void>);
        list.push(hwnd);
        1
    }

    fn enum_windows() -> Vec<*mut c_void> {
        let mut list: Vec<*mut c_void> = Vec::new();
        unsafe {
            EnumWindows(Some(collect_window), &mut list as *mut _ as *mut c_void);
        }
        list
    }

    fn mark_rect(need: &mut [bool], image_w: i32, origin: Rect, rect: Rect) {
        let Some(inter) = rect.intersect(origin) else {
            return;
        };
        for sy in inter.top..inter.bottom {
            let start = (sy - origin.top) as usize * image_w as usize
                + (inter.left - origin.left) as usize;
            let len = (inter.right - inter.left) as usize;
            for value in &mut need[start..start + len] {
                *value = true;
            }
        }
    }

    fn has_need(need: &[bool], image_w: i32, origin: Rect, rect: Rect) -> bool {
        let Some(inter) = rect.intersect(origin) else {
            return false;
        };
        for sy in inter.top..inter.bottom {
            let start = (sy - origin.top) as usize * image_w as usize
                + (inter.left - origin.left) as usize;
            let len = (inter.right - inter.left) as usize;
            if need[start..start + len].iter().any(|value| *value) {
                return true;
            }
        }
        false
    }

    fn copy_from_window(
        image: &mut [u8],
        need: &mut [bool],
        image_w: i32,
        origin: Rect,
        rect: Rect,
        printed: &[u8],
    ) {
        let Some(inter) = rect.intersect(origin) else {
            return;
        };
        let win_w = rect.width() as usize;
        for sy in inter.top..inter.bottom {
            for sx in inter.left..inter.right {
                let px = (sy - origin.top) as usize * image_w as usize
                    + (sx - origin.left) as usize;
                if !need[px] {
                    continue;
                }
                let wpx = (sy - rect.top) as usize * win_w
                    + (sx - rect.left) as usize;
                image[px * 4..px * 4 + 4]
                    .copy_from_slice(&printed[wpx * 4..wpx * 4 + 4]);
                need[px] = false;
            }
        }
    }

    pub fn capture_screen_without_ping(
        mx: i32,
        my: i32,
        width: u32,
        height: u32,
        blacklist: &[String],
    ) -> Result<Vec<u8>, String> {
        let w = width as i32;
        let h = height as i32;
        let mut bgra =
            screen_bgra(mx, my, w, h).ok_or_else(|| "screen capture failed".to_string())?;
        let origin = Rect {
            left: mx,
            top: my,
            right: mx + w,
            bottom: my + h,
        };
        let pid = unsafe { GetCurrentProcessId() };
        let windows = enum_windows();
        let mut exe_cache: HashMap<u32, Option<String>> = HashMap::new();
        let mut is_excluded = |hwnd: *mut c_void| -> bool {
            let wpid = window_pid(hwnd);
            if wpid == pid {
                return true;
            }
            if wpid == 0 || blacklist.is_empty() {
                return false;
            }
            let exe = exe_cache
                .entry(wpid)
                .or_insert_with(|| crate::context::process_exe(wpid));
            exe.as_deref()
                .map(|name| blacklist.iter().any(|b| b.eq_ignore_ascii_case(name)))
                .unwrap_or(false)
        };
        let mut need = vec![false; (w as usize) * (h as usize)];
        let mut any_hidden = false;
        for &hwnd in &windows {
            let visible = unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
            if !visible || !is_excluded(hwnd) {
                continue;
            }
            if let Some(rect) = visible_window_rect(hwnd) {
                if rect.intersect(origin).is_some() {
                    mark_rect(&mut need, w, origin, rect);
                    any_hidden = true;
                }
            }
        }
        if any_hidden {
            // Rebuild the area covered by Ping or blacklisted windows from the windows below them.
            for &hwnd in &windows {
                let visible = unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
                if !visible || is_cloaked(hwnd) || is_excluded(hwnd) {
                    continue;
                }
                let class = class_name(hwnd);
                if class == "Progman" || class == "WorkerW" {
                    continue;
                }
                let Some(rect) = window_rect(hwnd) else {
                    continue;
                };
                if !has_need(&need, w, origin, rect) {
                    continue;
                }
                let Some(printed) = window_bgra(hwnd, rect.width(), rect.height()) else {
                    continue;
                };
                copy_from_window(&mut bgra, &mut need, w, origin, rect, &printed);
            }
            if need.iter().any(|value| *value) {
                let class: Vec<u16> = "Progman\0".encode_utf16().collect();
                let progman = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
                if !progman.is_null() {
                    if let Some(rect) = window_rect(progman) {
                        if let Some(printed) = window_bgra(progman, rect.width(), rect.height()) {
                            copy_from_window(&mut bgra, &mut need, w, origin, rect, &printed);
                        }
                    }
                }
            }
            // Never leave pixels of Ping's own window in the capture if the background failed.
            for (px, &pending) in need.iter().enumerate() {
                if pending {
                    bgra[px * 4..px * 4 + 4].copy_from_slice(&[0, 0, 0, 255]);
                }
            }
        }
        let mut rgba = vec![0u8; bgra.len()];
        for (src, dst) in bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4)) {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            dst[3] = 255;
        }
        Ok(rgba)
    }
}

#[cfg(not(windows))]
fn capture_screen_without_ping(
    _x: i32,
    _y: i32,
    _width: u32,
    _height: u32,
    _blacklist: &[String],
) -> Result<Vec<u8>, String> {
    Err("screen capture is supported on Windows only".into())
}

#[cfg(windows)]
fn set_window_visible_native(window: &WebviewWindow, visible: bool) -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }
    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;
    match window.hwnd() {
        Ok(hwnd) => {
            let hwnd = hwnd.0 as *mut c_void;
            unsafe {
                if visible {
                    ShowWindow(hwnd, SW_SHOW);
                    SetForegroundWindow(hwnd);
                } else {
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
            true
        }
        Err(_) => false,
    }
}

#[cfg(not(windows))]
fn set_window_visible_native(window: &WebviewWindow, visible: bool) -> bool {
    let ok = if visible {
        window.show().is_ok()
    } else {
        window.hide().is_ok()
    };
    ok
}

#[cfg(windows)]
fn capture_screen_without_ping(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    blacklist: &[String],
) -> Result<Vec<u8>, String> {
    wcap::capture_screen_without_ping(x, y, width, height, blacklist)
}

struct CapturedScreen {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    data_url: String,
}

#[derive(Default)]
struct ScreenshotOverlay {
    capture: Option<CapturedScreen>,
    main_hidden: bool,
    via_hotkey: bool,
}

#[derive(Default)]
struct ScreenshotState(Mutex<ScreenshotOverlay>);

fn emit_screenshot_event(app: &AppHandle, data_url: String, via_hotkey: bool) {
    if let Some(main) = app.get_webview_window("main") {
        let event = if via_hotkey {
            "ping:screenshot-hotkey"
        } else {
            "ping:screenshot"
        };
        let _ = main.emit(event, data_url);
    }
}

fn restore_main_after_overlay(app: &AppHandle) {
    let hidden = match app.state::<ScreenshotState>().0.lock() {
        Ok(mut guard) => {
            guard.capture = None;
            guard.via_hotkey = false;
            std::mem::take(&mut guard.main_hidden)
        }
        Err(_) => false,
    };
    if let Some(main) = app.get_webview_window("main") {
        if hidden {
            if !set_window_visible_native(&main, true) {
                let _ = main.show();
            }
            let _ = main.set_focus();
        } else if main.is_visible().unwrap_or(false) {
            let _ = main.set_focus();
        }
    }
}

fn release_dialog_guard_later(app: &AppHandle, epoch: u64) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(700)).await;
        handle.state::<DialogOpen>().clear_if_current(epoch);
    });
}

fn close_screenshot_overlay(app: &AppHandle) {
    // Keep the focus-loss guard during the overlay close/focus handoff, otherwise the
    // main window can receive Focused(false) mid-transition and hide itself.
    let epoch = app.state::<DialogOpen>().arm();
    if let Some(overlay) = app.get_webview_window("screenshot") {
        let _ = overlay.close();
    } else {
        restore_main_after_overlay(app);
    }
    release_dialog_guard_later(app, epoch);
}

#[tauri::command]
async fn take_screenshot(
    app: AppHandle,
    window: Window,
    region: Option<ScreenRect>,
    via_hotkey: Option<bool>,
) -> Result<(), String> {
    close_menu_windows(&app);
    if let Some(rect) = region {
        let result: Result<(), String> = (|| {
            let (capture, hotkey) = match app.state::<ScreenshotState>().0.lock() {
                Ok(mut guard) => (guard.capture.take(), guard.via_hotkey),
                Err(_) => (None, false),
            };
            let capture = capture.ok_or_else(|| tr(&app, "error.screenshot", &[]))?;
            let rx = rect.x.clamp(0.0, 1.0);
            let ry = rect.y.clamp(0.0, 1.0);
            let rw = rect.width.clamp(0.0, 1.0 - rx);
            let rh = rect.height.clamp(0.0, 1.0 - ry);
            if rw * (capture.width as f64) < 4.0 || rh * (capture.height as f64) < 4.0 {
                return Err(tr(&app, "error.screenshot", &[]));
            }
            let px = (rx * capture.width as f64).round() as u32;
            let py = (ry * capture.height as f64).round() as u32;
            let pw = ((rw * capture.width as f64).round() as u32)
                .clamp(1, capture.width.saturating_sub(px).max(1));
            let ph = ((rh * capture.height as f64).round() as u32)
                .clamp(1, capture.height.saturating_sub(py).max(1));
            let cropped = crop_rgba(&capture.rgba, capture.width, capture.height, px, py, pw, ph)
                .map_err(|_| tr(&app, "error.screenshot", &[]))?;
            let png = encode_png_rgba(pw, ph, &cropped)
                .map_err(|_| tr(&app, "error.screenshot", &[]))?;
            use base64::Engine as _;
            let data_url = format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(png)
            );
            emit_screenshot_event(&app, data_url, hotkey);
            Ok(())
        })();
        close_screenshot_overlay(&app);
        return result;
    }
    // Let the popup disappear before capturing the screen.
    tokio::time::sleep(Duration::from_millis(120)).await;
    let main_monitor = app
        .get_webview_window("main")
        .and_then(|main| main.current_monitor().ok().flatten());
    let monitor = main_monitor
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten())
        .ok_or_else(|| tr(&app, "error.screenshot", &[]))?;
    let mpos = monitor.position();
    let msize = monitor.size();
    let rgba = capture_screen_without_ping(mpos.x, mpos.y, msize.width, msize.height, &[])
        .map_err(|_| tr(&app, "error.screenshot", &[]))?;
    let png = encode_png_rgba(msize.width, msize.height, &rgba)
        .map_err(|_| tr(&app, "error.screenshot", &[]))?;
    use base64::Engine as _;
    let data_url = format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    );
    emit_screenshot_event(&app, data_url, via_hotkey.unwrap_or(false));
    close_screenshot_overlay(&app);
    Ok(())
}

#[tauri::command]
async fn open_screenshot_overlay(app: AppHandle, via_hotkey: Option<bool>) -> Result<(), String> {
    close_menu_windows(&app);
    if let Some(existing) = app.get_webview_window("screenshot") {
        let _ = existing.set_focus();
        return Ok(());
    }
    // Let the popup disappear before freezing the background.
    tokio::time::sleep(Duration::from_millis(120)).await;
    let main = app
        .get_webview_window("main")
        .ok_or_else(|| tr(&app, "error.screenshot", &[]))?;
    let monitor = main
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| main.primary_monitor().ok().flatten())
        .ok_or_else(|| tr(&app, "error.screenshot", &[]))?;
    let pos = *monitor.position();
    let size = *monitor.size();
    let rgba = capture_screen_without_ping(pos.x, pos.y, size.width, size.height, &[])
        .map_err(|_| tr(&app, "error.screenshot", &[]))?;
    let png = encode_png_rgba(size.width, size.height, &rgba)
        .map_err(|_| tr(&app, "error.screenshot", &[]))?;
    use base64::Engine as _;
    let data_url = format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    );
    {
        let state = app.state::<ScreenshotState>();
        let mut guard = state
            .0
            .lock()
            .map_err(|_| tr(&app, "error.screenshot", &[]))?;
        *guard = ScreenshotOverlay {
            capture: Some(CapturedScreen {
                width: size.width,
                height: size.height,
                rgba,
                data_url,
            }),
            main_hidden: false,
            via_hotkey: via_hotkey.unwrap_or(false),
        };
    }
    app.state::<DialogOpen>().arm();
    let built = tauri::WebviewWindowBuilder::new(
        &app,
        "screenshot",
        tauri::WebviewUrl::App("screenshot.html".into()),
    )
    .title("Ping Screenshot")
    .inner_size(640.0, 480.0)
    .resizable(false)
    .decorations(false)
    .transparent(false)
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .visible(false)
    .focused(false)
    .build();
    match built {
        Ok(overlay) => {
            let _ = apply_window_bounds(&overlay, pos.x, pos.y, size.width, size.height);
            Ok(())
        }
        Err(err) => {
            let state = app.state::<ScreenshotState>();
            if let Ok(mut guard) = state.0.lock() {
                *guard = ScreenshotOverlay::default();
            }
            app.state::<DialogOpen>().set(false);
            Err(format!("{}: {err}", tr(&app, "error.screenshot", &[])))
        }
    }
}

#[tauri::command]
fn get_screenshot_background(app: AppHandle) -> Result<String, String> {
    let state = app.state::<ScreenshotState>();
    let guard = state
        .0
        .lock()
        .map_err(|_| tr(&app, "error.screenshot", &[]))?;
    guard
        .capture
        .as_ref()
        .map(|capture| capture.data_url.clone())
        .ok_or_else(|| tr(&app, "error.screenshot", &[]))
}

#[tauri::command]
fn screenshot_ready(app: AppHandle, window: Window) -> Result<(), String> {
    if window.label() != "screenshot" {
        return Ok(());
    }
    let Some(overlay) = app.get_webview_window("screenshot") else {
        return Ok(());
    };
    let _ = overlay.show();
    let _ = overlay.set_focus();
    if let Some(main) = app.get_webview_window("main") {
        if !set_window_visible_native(&main, false) {
            let _ = main.hide();
        }
        if let Ok(mut guard) = app.state::<ScreenshotState>().0.lock() {
            guard.main_hidden = true;
        }
    }
    Ok(())
}

#[tauri::command]
fn cancel_screenshot(app: AppHandle) {
    close_screenshot_overlay(&app);
}

fn valid_preview_data(mime: &str, data: &str) -> bool {
    let mime = mime.trim().to_ascii_lowercase();
    if !mime.starts_with("image/") && !mime.starts_with("video/") && !mime.starts_with("audio/") {
        return false;
    }
    let Some(rest) = data.strip_prefix("data:") else {
        return false;
    };
    let Some((meta, b64)) = rest.split_once(',') else {
        return false;
    };
    meta.contains(";base64")
        && b64.len() <= 20 * 1024 * 1024
        && b64
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'-' | b'_'))
}

#[tauri::command]
async fn open_attachment_preview(
    app: AppHandle,
    data: String,
    name: String,
    mime: String,
) -> Result<(), String> {
    if !valid_preview_data(&mime, &data) {
        return Err(tr(&app, "error.preview", &[]));
    }
    let payload = PreviewPayload {
        data,
        name: name.chars().take(200).collect(),
        mime: mime.trim().to_ascii_lowercase(),
    };
    if let Ok(mut guard) = app.state::<PreviewState>().0.lock() {
        *guard = Some(payload);
    } else {
        return Err(tr(&app, "error.preview", &[]));
    }
    app.state::<DialogOpen>().set(true);
    if let Some(window) = app.get_webview_window("preview") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.emit("ping:preview-updated", ());
        return Ok(());
    }
    let builder = tauri::WebviewWindowBuilder::new(
        &app,
        "preview",
        tauri::WebviewUrl::App("preview.html".into()),
    )
    .title(tr(&app, "preview.window_title", &[]))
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
    if result.is_err() {
        if let Ok(mut guard) = app.state::<PreviewState>().0.lock() {
            *guard = None;
        }
        app.state::<DialogOpen>().set(false);
        return Err(tr(&app, "error.preview", &[]));
    }
    Ok(())
}

#[tauri::command]
fn get_attachment_preview(app: AppHandle) -> Result<PreviewPayload, String> {
    app.state::<PreviewState>()
        .0
        .lock()
        .map_err(|_| tr(&app, "error.preview", &[]))?
        .clone()
        .ok_or_else(|| tr(&app, "error.preview", &[]))
}

// Manual borderless fullscreen avoids Windows restoring a visible frame on transparent windows.
#[tauri::command]
fn set_preview_fullscreen(
    app: AppHandle,
    window: WebviewWindow,
    fullscreen: bool,
) -> Result<(), String> {
    if window.label() != "preview" {
        return Ok(());
    }
    if fullscreen {
        let state = app.state::<PreviewFullscreen>();
        let mut guard = state.0.lock().map_err(|err| err.to_string())?;
        if guard.is_none() {
            let monitor = window
                .current_monitor()
                .map_err(|err| err.to_string())?
                .ok_or_else(|| "no monitor".to_string())?;
            let position = window.outer_position().map_err(|err| err.to_string())?;
            let size = window.outer_size().map_err(|err| err.to_string())?;
            *guard = Some(PreviewBounds { position, size });
            window
                .set_always_on_top(true)
                .map_err(|err| err.to_string())?;
            apply_window_bounds(
                &window,
                monitor.position().x,
                monitor.position().y,
                monitor.size().width,
                monitor.size().height,
            )?;
        }
        Ok(())
    } else {
        let saved = app
            .state::<PreviewFullscreen>()
            .0
            .lock()
            .ok()
            .and_then(|mut guard| guard.take());
        if let Some(bounds) = saved {
            window
                .set_always_on_top(false)
                .map_err(|err| err.to_string())?;
            apply_window_bounds(
                &window,
                bounds.position.x,
                bounds.position.y,
                bounds.size.width,
                bounds.size.height,
            )?;
        }
        Ok(())
    }
}

// Width is a percentage of the logical screen width, with the theme's minimum as a safety floor.
fn window_width_physical(
    geo: &ThemeWindow,
    sizing: WindowSize,
    expanded: bool,
    scale: f64,
    screen_width_physical: u32,
    max_physical: f64,
) -> u32 {
    let (pct, min_logical) = if expanded {
        (sizing.expanded_width_pct as f64, geo.expanded_min_width)
    } else {
        (sizing.collapsed_width_pct as f64, geo.collapsed_min_width)
    };
    let scale = scale.max(0.001);
    let screen_logical = screen_width_physical as f64 / scale;
    let width_logical = (screen_logical * pct / 100.0)
        .max(min_logical)
        .min(screen_logical);
    (width_logical * scale)
        .round()
        .clamp(1.0, max_physical.max(1.0)) as u32
}

fn aligned_x(anchor: u8, monitor: &Monitor, width: u32, margin: i32) -> i32 {
    let work = monitor.work_area();
    let origin = monitor.position();
    match anchor {
        0 => work.position.x + margin,
        2 => work.position.x + work.size.width as i32 - width as i32 - margin,
        _ => origin.x + (monitor.size().width as i32 - width as i32) / 2,
    }
}

fn canvas_bounds_for(
    monitor: &Monitor,
    geo: &ThemeWindow,
    sizing: WindowSize,
    top_anchor: bool,
    h_anchor: u8,
    anchor_top: i32,
    anchor_bottom: i32,
    scale: f64,
) -> ResizeTarget {
    let screen = monitor.size();
    let origin = monitor.position();
    let margin = (EDGE_MARGIN * scale).round();
    let avail_w = (screen.width as f64 - margin * 2.0).max(1.0);
    let width = window_width_physical(geo, sizing, false, scale, screen.width, avail_w)
        .max(window_width_physical(geo, sizing, true, scale, screen.width, avail_w));
    let x = aligned_x(h_anchor, monitor, width, margin as i32);
    let min_h = (geo.min_height * scale).round().max(1.0);
    let collapsed_h = ((geo.min_height + 20.0) * scale).round().max(min_h);
    let ratio_h = (screen.height as f64 * sizing.max_height_pct as f64 / 100.0)
        .round()
        .max(min_h);
    let room = if top_anchor {
        origin.y as f64 + screen.height as f64 - anchor_top as f64
    } else {
        anchor_bottom as f64 - origin.y as f64
    };
    let height = ratio_h.min(room.max(min_h)).max(collapsed_h).max(1.0) as u32;
    let y = if top_anchor {
        anchor_top
    } else {
        anchor_bottom - height as i32
    };
    ResizeTarget {
        width,
        height,
        x,
        y,
    }
}

fn collapsed_visual_bounds(
    monitor: &Monitor,
    geo: &ThemeWindow,
    sizing: WindowSize,
    top_anchor: bool,
    h_anchor: u8,
    anchor_top: i32,
    anchor_bottom: i32,
    scale: f64,
) -> ResizeTarget {
    let margin = (EDGE_MARGIN * scale).round();
    let avail_w = (monitor.size().width as f64 - margin * 2.0).max(1.0);
    let width = window_width_physical(geo, sizing, false, scale, monitor.size().width, avail_w);
    let x = aligned_x(h_anchor, monitor, width, margin as i32);
    let height = ((geo.min_height + 20.0) * scale).round().max(1.0) as u32;
    let y = if top_anchor {
        anchor_top
    } else {
        anchor_bottom - height as i32
    };
    ResizeTarget {
        width,
        height,
        x,
        y,
    }
}

#[tauri::command]
async fn set_height(
    window: Window,
    height: f64,
    expanded: bool,
    animate: Option<bool>,
) -> Result<(), String> {
    if !height.is_finite() || height < 0.0 {
        return Err("invalid window height".into());
    }
    let app = window.app_handle();
    let top_anchor = app.state::<TopAnchor>().0.load(Ordering::SeqCst);
    let h_anchor = app.state::<HorizontalAnchor>().0.load(Ordering::SeqCst);
    let state = app.state::<MainGeometry>();
    let (stored_canvas, stored_region, anchor_top, anchor_bottom) = {
        let guard = state.0.lock().map_err(|e| e.to_string())?;
        (
            guard.canvas,
            guard.region,
            guard.anchor_top,
            guard.anchor_bottom,
        )
    };
    let (Some(stored_canvas), Some(anchor_top), Some(anchor_bottom)) =
        (stored_canvas, anchor_top, anchor_bottom)
    else {
        return Ok(());
    };
    let Some(monitor) = window.current_monitor().ok().flatten() else {
        return Ok(());
    };
    let geo = cached_theme_window(app);
    let sizing = cached_window_size(app);
    let scale = monitor.scale_factor();
    let canvas = canvas_bounds_for(
        &monitor,
        &geo,
        sizing,
        top_anchor,
        h_anchor,
        anchor_top,
        anchor_bottom,
        scale,
    );
    let canvas_changed = canvas != stored_canvas;
    if canvas_changed {
        apply_window_bounds(&window, canvas.x, canvas.y, canvas.width, canvas.height)?;
    }
    let margin = (EDGE_MARGIN * scale).round();
    let avail_w = (monitor.size().width as f64 - margin * 2.0).max(1.0);
    let width = window_width_physical(
        &geo,
        sizing,
        expanded,
        scale,
        monitor.size().width,
        avail_w,
    );
    let x = aligned_x(h_anchor, &monitor, width, margin as i32);
    let min_h = (geo.min_height * scale).round().max(1.0);
    let height_px = (height * scale)
        .round()
        .clamp(min_h, canvas.height as f64)
        .max(1.0) as u32;
    let y = if top_anchor {
        anchor_top
    } else {
        anchor_bottom - height_px as i32
    };
    let target = ResizeTarget {
        width,
        height: height_px,
        x,
        y,
    };
    let rect = ResizeTarget {
        x: target.x - canvas.x,
        y: target.y - canvas.y,
        width: target.width,
        height: target.height,
    };
    // Growth matches the target directly (the frontend reports growth immediately),
    // while the old rect keeps a shrinking panel covered until the resting report.
    let region = if animate.unwrap_or(false) && !canvas_changed {
        stored_region.map(|old| union_region(old, rect)).unwrap_or(rect)
    } else {
        rect
    };
    let mut visual_changed = canvas_changed;
    let mut region_changed = canvas_changed;
    {
        let mut guard = state.0.lock().map_err(|e| e.to_string())?;
        visual_changed = visual_changed || guard.visual != Some(target);
        region_changed = region_changed || guard.region != Some(region);
        guard.canvas = Some(canvas);
        guard.visual = Some(target);
        guard.region = Some(region);
    }
    if region_changed {
        set_window_region(&window, region.x, region.y, region.width, region.height);
    }
    if visual_changed {
        place_toast(app);
        reposition_menu_windows(app);
    }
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
    let Ok(ts) = toast.outer_size() else {
        return;
    };
    let visual = app
        .state::<MainGeometry>()
        .0
        .lock()
        .ok()
        .and_then(|guard| guard.visual);
    let (mx, my, mw, mh) = if let Some(visual) = visual {
        (
            visual.x,
            visual.y,
            visual.width as i32,
            visual.height as i32,
        )
    } else {
        let (Ok(mp), Ok(ms)) = (main.outer_position(), main.outer_size()) else {
            return;
        };
        (mp.x, mp.y, ms.width as i32, ms.height as i32)
    };
    let mut x = mx + (mw - ts.width as i32) / 2;
    let top_anchor = app.state::<TopAnchor>().0.load(Ordering::SeqCst);
    // Account for the main window's transparent shadow padding (10) and the toast's own padding (14).
    let offset = 16;
    let mut y = if top_anchor {
        my + mh - offset
    } else {
        my - ts.height as i32 + offset
    };
    if let Ok(Some(monitor)) = main.current_monitor() {
        let work = monitor.work_area();
        let scale = main.scale_factor().unwrap_or(1.0);
        let margin = (8.0 * scale).round() as i32;
        let min_x = work.position.x + margin;
        let max_x = (work.position.x + work.size.width as i32 - ts.width as i32 - margin)
            .max(min_x);
        let min_y = work.position.y + margin;
        let max_y = (work.position.y + work.size.height as i32 - ts.height as i32 - margin)
            .max(min_y);
        x = x.clamp(min_x, max_x);
        y = y.clamp(min_y, max_y);
    }
    let _ = toast.set_position(PhysicalPosition::new(x, y));
}

// The toast window is shown/hidden together with the main one, without activation.
#[tauri::command]
fn show_toast(app: AppHandle, message: Option<String>) {
    place_toast(&app);
    if let Some(toast) = app.get_webview_window("toast") {
        set_toast_visible(&toast, true);
        let _ = toast.emit("toast:show", message);
    }
}

#[tauri::command]
fn hide_toast(app: AppHandle) {
    if let Some(toast) = app.get_webview_window("toast") {
        let _ = toast.emit("toast:hide", ());
        set_toast_visible(&toast, false);
    }
}

fn place_window(window: &tauri::WebviewWindow) {
    let app = window.app_handle();
    let cfg = read_config_file(app).unwrap_or_default();
    let Some(monitor) = select_monitor(window, &cfg) else {
        return;
    };
    let position = normalize_position(&cfg.position);
    let geo = cached_theme_window(app);
    let sizing = window_size_from_config(&cfg);
    store_window_size(app, sizing);
    let scale = monitor.scale_factor();
    let screen = monitor.size();
    let origin = monitor.position();
    let work = monitor.work_area();
    let margin = (EDGE_MARGIN * scale).round();
    let top_anchor = matches!(
        position.as_str(),
        "center-above" | "top-center" | "top-left" | "top-right"
    );
    let h_anchor = match position.as_str() {
        "top-left" | "bottom-left" => 0,
        "top-right" | "bottom-right" => 2,
        _ => 1,
    };
    let work_top = work.position.y + margin as i32;
    let work_bottom = work.position.y + work.size.height as i32 - margin as i32;
    let (anchor_top, anchor_bottom) = if top_anchor {
        let top = match position.as_str() {
            "center-above" => origin.y + (screen.height as f64 * 0.22).round() as i32,
            _ => work_top,
        };
        (top, work_bottom)
    } else {
        let bottom = match position.as_str() {
            "center-below" => origin.y + (screen.height as f64 * 0.78).round() as i32,
            _ => work_bottom,
        };
        (work_top, bottom)
    };
    let canvas = canvas_bounds_for(
        &monitor,
        &geo,
        sizing,
        top_anchor,
        h_anchor,
        anchor_top,
        anchor_bottom,
        scale,
    );
    let visual = collapsed_visual_bounds(
        &monitor,
        &geo,
        sizing,
        top_anchor,
        h_anchor,
        anchor_top,
        anchor_bottom,
        scale,
    );
    let region = ResizeTarget {
        x: visual.x - canvas.x,
        y: visual.y - canvas.y,
        width: visual.width,
        height: visual.height,
    };
    app.state::<TopAnchor>().0.store(top_anchor, Ordering::SeqCst);
    app.state::<HorizontalAnchor>().0.store(h_anchor, Ordering::SeqCst);
    let geometry = app.state::<MainGeometry>();
    if let Ok(mut guard) = geometry.0.lock() {
        guard.canvas = Some(canvas);
        guard.visual = Some(visual);
        guard.region = Some(region);
        guard.anchor_top = Some(anchor_top);
        guard.anchor_bottom = Some(anchor_bottom);
    }
    let _ = apply_window_bounds(window, canvas.x, canvas.y, canvas.width, canvas.height);
    set_window_region(window, region.x, region.y, region.width, region.height);
}

fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if app.state::<Collapsed>().0.load(Ordering::SeqCst) {
        expand_bubble_impl(app);
        return;
    }
    let closing = app.state::<Closing>().0.load(Ordering::SeqCst) != 0;
    if window.is_visible().unwrap_or(false) && !closing {
        request_close(app);
    } else {
        show_window(app, &window);
    }
}

fn toggle_voice(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let collapsed = app.state::<Collapsed>().0.load(Ordering::SeqCst);
    if collapsed {
        expand_bubble_impl(app);
    } else {
        let closing = app.state::<Closing>().0.load(Ordering::SeqCst) != 0;
        if window.is_visible().unwrap_or(false) && !closing {
            let _ = window.set_focus();
        } else {
            show_window(app, &window);
        }
    }
    let _ = window.emit("ping:voice_start", ());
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

fn open_onboarding(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("onboarding") {
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(());
    }
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        "onboarding",
        tauri::WebviewUrl::App("onboarding.html".into()),
    )
    .title(tr(app, "onboarding.window_title", &[]))
    .inner_size(760.0, 660.0)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .center();
    builder
        .icon(tauri::image::Image::new(
            SETTINGS_ICON,
            SETTINGS_ICON_SIZE,
            SETTINGS_ICON_SIZE,
        ))
        .and_then(|builder| builder.build())
        .map(|_| ())
        .map_err(|err| err.to_string())
}

#[tauri::command]
async fn open_onboarding_window(app: AppHandle) -> Result<(), String> {
    open_onboarding(&app).map_err(|err| {
        eprintln!("Не удалось открыть первичную настройку: {err}");
        tr(&app, "error.onboarding_open", &[("err", &err)])
    })
}

// Double-click always opens for input, but keeps an already open session.
fn open_for_input(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if app.state::<Collapsed>().0.load(Ordering::SeqCst) {
        expand_bubble_impl(app);
        return;
    }
    let closing = app.state::<Closing>().0.load(Ordering::SeqCst) != 0;
    if window.is_visible().unwrap_or(false) && !closing {
        let _ = window.set_focus();
    } else {
        show_window(app, &window);
    }
}

// PING_MOCK=1 streams a canned answer, for UI work without an API key.
async fn mock_stream(app: &AppHandle, generation: u64) -> Result<(), String> {
    let stale = || current_gen(app) != generation;
    let search_log = [
        "Searching the web…\n",
        "Engine: native\n",
        "Query: run Redis in the background with Docker\n",
        "Found sources: 2\n",
        "1. Install Redis with Docker | Redis Docs\n",
        "2. redis - Official Image | Docker Hub\n",
    ];
    let _ = app.emit("ping:search", json!({ "active": true }));
    for line in search_log {
        if stale() {
            return Ok(());
        }
        let _ = app.emit("ping:search_log", line);
        tokio::time::sleep(Duration::from_millis(140)).await;
    }
    if stale() {
        return Ok(());
    }
    let _ = app.emit(
        "ping:sources",
        json!([
            {
                "url": "https://redis.io/docs/latest/operate/oss_and_stack/install/install-stack/docker/",
                "title": "Install Redis with Docker | Redis Docs"
            },
            {
                "url": "https://hub.docker.com/_/redis",
                "title": "redis - Official Image | Docker Hub"
            }
        ]),
    );
    tokio::time::sleep(Duration::from_millis(180)).await;
    if stale() {
        return Ok(());
    }
    let _ = app.emit("ping:search", json!({ "active": false }));

    let reasoning = "The user wants to run Redis in the background. I should cover detached mode, a stable container name, port mapping, automatic restarts, and data persistence. A named Docker volume is safer than a bind mount for a quick local setup. I will also show how to verify the server, mention RDB vs AOF, and warn about setting a password before exposing Redis.";
    for word in reasoning.split_inclusive(' ') {
        if stale() {
            return Ok(());
        }
        let _ = app.emit("ping:reasoning", word);
        tokio::time::sleep(Duration::from_millis(28)).await;
    }

    let answer = r#"# Running Redis in the Background with Docker

Here is a practical setup for a local **Redis** container with persistence and automatic restarts. The official image is available on [Docker Hub](https://hub.docker.com/_/redis) [2].

## Quick start

1. Start the container with a named volume and a restart policy:
   ```bash
   docker run -d --name redis-cache -p 6379:6379 --restart unless-stopped -v redis-data:/data redis:alpine
   ```
2. Verify that it is running with `docker ps`.
3. Follow the logs with `docker logs -f redis-cache`.

> **Tip:** `--restart unless-stopped` brings the container back after a crash or reboot unless you stop it manually.

## What the flags do

| Flag | Purpose |
| --- | --- |
| `-d` | Runs the container in the background |
| `--name redis-cache` | Gives the container a stable name |
| `-p 6379:6379` | Publishes Redis on localhost port 6379 |
| `--restart unless-stopped` | Restarts automatically after a crash or reboot |
| `-v redis-data:/data` | Persists data in a named Docker volume |

## Verify the connection

```bash
docker exec -it redis-cache redis-cli ping
# PONG
```

Check the persistence configuration inside Redis:

```text
127.0.0.1:6379> CONFIG GET appendonly
```

## Good to know

- Redis uses *RDB snapshots* by default; enable AOF if you need durability between snapshots [1].
- The container starts **without a password**. Configure `requirepass` before using it beyond local development.
- Project checklist:
  - [x] Runs in the background
  - [x] Data survives restarts
  - [ ] Password protected

---

To remove the container and its volume:

```bash
docker rm -f redis-cache && docker volume rm redis-data
```

*That gives you a reproducible Redis instance ready for local apps.*"#;
    for word in answer.split_inclusive(' ') {
        if stale() {
            return Ok(());
        }
        let _ = app.emit("ping:chunk", word);
        tokio::time::sleep(Duration::from_millis(18)).await;
    }
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .manage(Gen::default())
        .manage(Listening::default())
        .manage(Protected::default())
        .manage(DialogOpen::default())
        .manage(ScreenshotState::default())
        .manage(MenuState::default())
        .manage(TooltipState::default())
        .manage(Closing::default())
        .manage(Collapsed::default())
        .manage(Collapsing::default())
        .manage(BubbleMove::default())
        .manage(BubbleDock::default())
        .manage(BubbleHover::default())
        .manage(BubbleDragging::default())
        .manage(HotkeyState::default())
        .manage(AutoContextEpoch::default())
        .manage(TopAnchor::default())
        .manage(HorizontalAnchor::default())
        .manage(WindowSizeCache::default())
        .manage(ThemeCache::default())
        .manage(PreviewState::default())
        .manage(PreviewFullscreen::default())
        .manage(TrayItems::default())
        .manage(LangStoreLock::default())
        .manage(MainGeometry::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let state = app.state::<HotkeyState>();
                        let voice = state.current_voice.lock().unwrap_or_else(|err| err.into_inner()).clone();
                        let voice_enabled = state.voice_enabled.load(Ordering::SeqCst);
                        if voice_enabled && voice.parse::<Shortcut>().ok().as_ref() == Some(shortcut) {
                            toggle_voice(app);
                        } else {
                            toggle(app);
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle();
            refresh_theme_cache(&handle);
            let loaded = load_config(&handle);
            let show_onboarding = loaded.as_ref().map(|c| !c.onboarding_done).unwrap_or(false);
            let cfg = loaded.unwrap_or_default();
            store_window_size(&handle, window_size_from_config(&cfg));
            let hotkey = if cfg.hotkey.trim().parse::<Shortcut>().is_ok() {
                cfg.hotkey.trim().to_string()
            } else {
                "Ctrl+Space".to_string()
            };
            let voice_hotkey = if cfg.voice_hotkey.trim().parse::<Shortcut>().is_ok() {
                cfg.voice_hotkey.trim().to_string()
            } else {
                default_voice_hotkey()
            };
            {
                let state = handle.state::<HotkeyState>();
                *state.current.lock().unwrap_or_else(|err| err.into_inner()) = hotkey.clone();
                *state.current_voice.lock().unwrap_or_else(|err| err.into_inner()) = voice_hotkey.clone();
                state
                    .voice_enabled
                    .store(cfg.voice_hotkey_enabled, Ordering::SeqCst);
            }
            let shortcut: Shortcut = hotkey.parse().unwrap();
            if let Err(err) = app.global_shortcut().register(shortcut) {
                let warning = tr(
                    &handle,
                    "error.hotkey_unavailable",
                    &[("hotkey", hotkey.as_str())],
                );
                eprintln!("Ping: could not register {hotkey}: {err}");
                *handle
                    .state::<HotkeyState>()
                    .startup_warning
                    .lock()
                    .unwrap_or_else(|err| err.into_inner()) = Some(warning);
            }
            if cfg.voice_hotkey_enabled {
                if let Ok(voice_shortcut) = voice_hotkey.parse::<Shortcut>() {
                    if !hotkey_conflicts(&hotkey, &voice_hotkey) {
                        if let Err(err) = app.global_shortcut().register(voice_shortcut) {
                            eprintln!("Не удалось зарегистрировать {voice_hotkey}: {err}");
                        }
                    }
                }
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
            let bubble = tauri::WebviewWindowBuilder::new(
                app,
                "bubble",
                tauri::WebviewUrl::App("bubble.html".into()),
            )
            .title("Ping")
            .inner_size(BUBBLE_SIZE, BUBBLE_WINDOW_H)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .focused(false)
            .build()?;
            make_no_activate(&bubble);
            for label in ["attach_menu", "quick_menu"] {
                let _ = build_menu_window(handle, label);
            }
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
            *app.state::<TrayItems>().items.lock().unwrap_or_else(|err| err.into_inner()) = Some(TrayMenuItems {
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
            if show_onboarding {
                if let Err(err) = open_onboarding(&handle) {
                    eprintln!("Не удалось открыть первичную настройку: {err}");
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            match (window.label(), event) {
                ("main", tauri::WindowEvent::Focused(true)) => {
                    MENU_OUTSIDE_CLOSE.store(false, Ordering::SeqCst);
                }
                ("main", tauri::WindowEvent::Focused(false)) => {
                    let app = window.app_handle();
                    if app.state::<Collapsed>().0.load(Ordering::SeqCst) {
                        return;
                    }
                    if app.state::<DialogOpen>().is_open()
                        || app.get_webview_window("screenshot").is_some()
                    {
                        return;
                    }
                    // Clicking inside or outside a popup menu must not close the input window.
                    if menu_is_open(app) {
                        if foreground_is_own_process() {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(40));
                        if foreground_is_own_process() {
                            return;
                        }
                        MENU_OUTSIDE_CLOSE.store(true, Ordering::SeqCst);
                        close_menu_windows(app);
                        return;
                    }
                    if MENU_OUTSIDE_CLOSE.load(Ordering::SeqCst) {
                        return;
                    }
                    if app.state::<Listening>().0.load(Ordering::SeqCst) {
                        return;
                    }
                    if read_config_file(app)
                        .map(|cfg| cfg.collapse_on_focus_loss)
                        .unwrap_or(false)
                        && app.state::<Closing>().0.load(Ordering::SeqCst) == 0
                    {
                        collapse_window_impl(app);
                        return;
                    }
                    request_close(app);
                }
                ("attach_menu" | "quick_menu", tauri::WindowEvent::Destroyed) => {
                    let app = window.app_handle();
                    let label = window.label();
                    let was_current = app
                        .state::<MenuState>()
                        .0
                        .lock()
                        .map(|mut guard| {
                            let matches = guard
                                .as_ref()
                                .map(|(current, _)| current == label)
                                .unwrap_or(false);
                            if matches {
                                *guard = None;
                            }
                            matches
                        })
                        .unwrap_or(false);
                    if was_current {
                        if let Some(main) = app.get_webview_window("main") {
                            let _ = main.emit("ping:menu_state", Value::Null);
                        }
                    }
                }
                ("screenshot", tauri::WindowEvent::Destroyed) => {
                    let app = window.app_handle();
                    let epoch = app.state::<DialogOpen>().arm();
                    restore_main_after_overlay(app);
                    release_dialog_guard_later(app, epoch);
                }
                ("preview", tauri::WindowEvent::Destroyed) => {
                    let app = window.app_handle();
                    if let Ok(mut guard) = app.state::<PreviewState>().0.lock() {
                        *guard = None;
                    }
                    if let Ok(mut guard) = app.state::<PreviewFullscreen>().0.lock() {
                        *guard = None;
                    }
                    app.state::<DialogOpen>().set(false);
                    if let Some(main) = app.get_webview_window("main") {
                        if main.is_visible().unwrap_or(false) {
                            let _ = main.set_focus();
                        }
                    }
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
            set_dialog_open,
            toggle_menu,
            menu_ready,
            close_menu,
            show_tooltip,
            hide_tooltip,
            get_tooltip,
            tooltip_ready,
            take_screenshot,
            open_screenshot_overlay,
            get_screenshot_background,
            screenshot_ready,
            cancel_screenshot,
            open_attachment_preview,
            get_attachment_preview,
            set_preview_fullscreen,
            show_toast,
            hide_toast,
            set_height,
            complete_onboarding,
            open_onboarding_window,
            get_settings,
            get_animations,
            set_animations,
            set_window_size,
            set_collapse_triggers,
            collapse_window,
            finish_collapse,
            expand_bubble,
            finish_expand,
            close_bubble,
            set_bubble_hover,
            get_bubble_dock,
            bubble_press,
            bubble_snap,
            set_autostart,
            set_input,
            set_close_protection,
            set_auto_context_level,
            set_auto_context_types,
            set_auto_context_screen,
            pick_context_executable,
            add_context_app,
            remove_context_app,
            set_screenshot_hotkeys,
            set_screenshot_hotkey,
            set_voice_hotkey_enabled,
            list_context_windows,
            list_context_apps,
            set_placement,
            list_monitors,
            set_hotkey,
            set_voice_hotkey,
            suspend_hotkey,
            restore_hotkey,
            set_system_prompt,
            list_languages,
            get_ui_language,
            set_ui_language,
            language_file_id,
            add_language,
            delete_language,
            fork_language,
            create_language_template,
            edit_language,
            open_languages_folder,
            list_themes,
            get_theme,
            set_theme,
            set_theme_mode,
            providers::get_providers,
            providers::save_provider,
            providers::refresh_provider_models,
            providers::add_custom_model,
            providers::update_model,
            providers::set_active_model,
            providers::set_provider_options,
            providers::set_search_options,
            providers::set_secret,
            providers::delete_secret,
            providers::has_secret,
            providers::mask_secret,
            providers::delete_model,
            providers::test_provider_connection,
            providers::get_quick_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ping");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_config_gets_default_voice_hotkey() {
        let cfg: Config = serde_json::from_str(
            r#"{"api_key":"","model":"","hotkey":"Ctrl+Space","system_prompt":""}"#,
        )
        .unwrap();
        assert_eq!(cfg.voice_hotkey, "Ctrl+Shift+Space");
        assert!(cfg.system_prompt.is_empty());
        assert_eq!(cfg.auto_context_level, 0);
        assert!(cfg.auto_context_whitelist.is_empty());
        assert!(cfg.auto_context_blacklist.is_empty());
        assert!(cfg.screenshot_hotkey_enabled);
        assert!(cfg.screenshot_region_hotkey_enabled);
        assert_eq!(cfg.screenshot_hotkey_action, "add");
        assert_eq!(cfg.screenshot_hotkey, "Ctrl+S");
        assert_eq!(cfg.screenshot_region_hotkey, "Ctrl+Shift+S");
        assert!(cfg.auto_context_screenshot_enabled);
        assert!(cfg.auto_context_selection_enabled);
        assert!(cfg.auto_context_window_enabled);
        assert_eq!(cfg.auto_context_screen, "primary");
        assert!(cfg.auto_context_monitor.is_empty());
        assert!(cfg.voice_hotkey_enabled);
        assert_eq!(cfg.animations_level, 2);
        assert!(cfg.animations_geometry);
        assert!(cfg.animations_stream);
        assert!(cfg.animations_controls);
        assert!(cfg.animations_effects);
        assert!(cfg.animations_collapse);
        assert!(!cfg.collapse_on_link);
        assert!(!cfg.collapse_on_focus_loss);
        assert_eq!(cfg.bubble_x, None);
        assert_eq!(cfg.bubble_y, None);
    }

    #[test]
    fn collapse_triggers_roundtrip_and_bubble_snaps_to_corners() {
        let cfg: Config = serde_json::from_str(
            r#"{"model":"","hotkey":"Ctrl+Space","system_prompt":"","collapse_on_link":true,"collapse_on_focus_loss":true,"animations_collapse":false,"bubble_x":-380,"bubble_y":42}"#,
        )
        .unwrap();
        assert!(cfg.collapse_on_link && cfg.collapse_on_focus_loss && !cfg.animations_collapse);
        assert_eq!((cfg.bubble_x, cfg.bubble_y), (Some(-380), Some(42)));

        let work = (0, 0, 1920, 1040);
        assert_eq!(
            bubble_bounds(work, 1.0, (100.0, 100.0)),
            BubblePlacement { x: 12, y: 12, width: 52, height: 98, bottom: false }
        );
        assert_eq!(
            bubble_bounds(work, 1.0, (1800.0, 980.0)),
            BubblePlacement { x: 1856, y: 930, width: 52, height: 98, bottom: true }
        );
        assert_eq!(
            bubble_bounds(work, 2.0, (-10.0, 5000.0)),
            BubblePlacement { x: 24, y: 820, width: 104, height: 196, bottom: true }
        );
        assert_eq!(
            bubble_bounds((-1280, 0, 1280, 720), 1.0, (-100.0, 20.0)),
            BubblePlacement { x: -64, y: 12, width: 52, height: 98, bottom: false }
        );

        let top = bubble_bounds(work, 1.0, (100.0, 100.0));
        let bottom = bubble_bounds(work, 1.0, (1800.0, 980.0));
        assert_eq!(top.circle_center(), (38.0, 38.0));
        assert_eq!(bottom.circle_center(), (1882.0, 1002.0));

        let start = (12, 12, 52, 98);
        let target = (1856, 930, 52, 98);
        assert_eq!(snap_step(start, target, 0.0), start);
        assert_eq!(snap_step(start, target, 1.0), target);
        assert_eq!(snap_step(start, target, 0.5), (1626, 815, 52, 98));
        assert_eq!(
            bubble_bounds(work, f64::NAN, (1800.0, 980.0)),
            BubblePlacement { x: 1856, y: 930, width: 52, height: 98, bottom: true }
        );
    }

    #[test]
    fn region_union_keeps_both_rects() {
        let old = ResizeTarget {
            width: 600,
            height: 72,
            x: 0,
            y: 706,
        };
        let next = ResizeTarget {
            width: 600,
            height: 128,
            x: 0,
            y: 650,
        };
        assert_eq!(
            union_region(old, next),
            ResizeTarget {
                width: 600,
                height: 128,
                x: 0,
                y: 650,
            }
        );
        let shrunk = ResizeTarget {
            width: 600,
            height: 72,
            x: 0,
            y: 706,
        };
        assert_eq!(
            union_region(next, shrunk),
            ResizeTarget {
                width: 600,
                height: 128,
                x: 0,
                y: 650,
            }
        );
    }

    #[test]
    fn animation_level_is_clamped() {
        assert_eq!(normalize_animations_level(0), 0);
        assert_eq!(normalize_animations_level(3), 3);
        assert_eq!(normalize_animations_level(9), 3);
    }

    #[test]
    fn window_size_percentages_are_clamped_and_ordered() {
        let low = normalize_window_size(5, 99, 5);
        assert_eq!(low.collapsed_width_pct, WINDOW_WIDTH_MIN_PCT);
        assert_eq!(low.expanded_width_pct, WINDOW_WIDTH_MAX_PCT);
        assert_eq!(low.max_height_pct, WINDOW_HEIGHT_MIN_PCT);
        let ordered = normalize_window_size(60, 30, 120);
        assert_eq!(ordered.collapsed_width_pct, 60);
        assert_eq!(ordered.expanded_width_pct, 60);
        assert_eq!(ordered.max_height_pct, WINDOW_HEIGHT_MAX_PCT);
        let legacy: Config =
            serde_json::from_str(r#"{"api_key":"","model":"","hotkey":"Ctrl+Space","system_prompt":""}"#)
                .unwrap();
        assert_eq!(window_size_from_config(&legacy), WindowSize::default());
        assert_eq!(
            window_width_physical(
                &resolve_theme_values(&palette_theme_entry("orange", "dark")).window,
                WindowSize {
                    collapsed_width_pct: 25,
                    expanded_width_pct: 50,
                    max_height_pct: 72,
                },
                true,
                1.0,
                1920,
                1904.0,
            ),
            960
        );
    }

    #[test]
    fn preview_validation_accepts_media_data_urls_only() {
        assert!(valid_preview_data("image/png", "data:image/png;base64,AAAA"));
        assert!(valid_preview_data("video/mp4", "data:video/mp4;base64,AA-B_="));
        assert!(valid_preview_data("audio/mpeg", "data:audio/mpeg;base64,AAAA"));
        assert!(!valid_preview_data("application/pdf", "data:application/pdf;base64,AAAA"));
        assert!(!valid_preview_data("image/png", "data:image/png,AAAA"));
        assert!(!valid_preview_data("image/png", "data:image/png;base64,AA\nAA"));
        assert!(!valid_preview_data("image/png", "not-a-data-url"));
    }

    #[test]
    fn context_level_and_screenshot_action_are_normalized() {
        assert_eq!(normalize_context_level(0), 0);
        assert_eq!(normalize_context_level(1), 1);
        assert_eq!(normalize_context_level(2), 2);
        assert_eq!(normalize_context_level(9), 2);
        assert_eq!(normalize_screenshot_action("add"), "add");
        assert_eq!(normalize_screenshot_action("replace"), "replace");
        assert_eq!(normalize_screenshot_action("remove"), "remove");
        assert_eq!(normalize_screenshot_action("weird"), "add");
    }

    #[test]
    fn onboarding_runs_only_for_fresh_configs() {
        assert!(!Config::default().onboarding_done);
        let legacy: Config =
            serde_json::from_str(r#"{"api_key":"","model":"","hotkey":"Ctrl+Space","system_prompt":""}"#)
                .unwrap();
        assert!(legacy.onboarding_done);
        let explicit: Config = serde_json::from_str(
            r#"{"model":"","hotkey":"Ctrl+Space","system_prompt":"","onboarding_done":false}"#,
        )
        .unwrap();
        assert!(!explicit.onboarding_done);
    }

    #[test]
    fn hotkey_conflict_compares_parsed_shortcuts() {
        assert!(hotkey_conflicts("Ctrl+Shift+Space", "Ctrl+Shift+Space"));
        assert!(!hotkey_conflicts("Ctrl+Space", "Ctrl+Shift+Space"));
    }

    #[test]
    fn stale_dialog_guard_release_is_ignored() {
        let guard = DialogOpen::default();
        let first = guard.arm();
        let second = guard.arm();
        guard.clear_if_current(first);
        assert!(guard.is_open());
        guard.clear_if_current(second);
        assert!(!guard.is_open());
    }

    #[test]
    fn crop_rgba_copies_requested_rectangle() {
        let pixels: Vec<u8> = (0u8..16).flat_map(|i| [i, i, i, 255]).collect();
        let cropped = crop_rgba(&pixels, 4, 4, 1, 1, 2, 2).unwrap();
        assert_eq!(cropped.len(), 16);
        assert_eq!(&cropped[0..4], &[5, 5, 5, 255]);
        assert_eq!(&cropped[4..8], &[6, 6, 6, 255]);
        assert_eq!(&cropped[8..12], &[9, 9, 9, 255]);
        assert_eq!(&cropped[12..16], &[10, 10, 10, 255]);
        assert!(crop_rgba(&pixels, 4, 4, 4, 4, 2, 2).is_err());
    }

    struct TestBackend {
        values: Mutex<BTreeMap<String, String>>,
    }

    impl secrets::SecretBackend for TestBackend {
        fn source(&self) -> secrets::SecretSource {
            secrets::SecretSource::Keyring
        }
        fn probe(&self) -> bool {
            true
        }
        fn get(&self, key: &str) -> Result<Option<String>, secrets::SecretError> {
            Ok(self.values.lock().unwrap_or_else(|err| err.into_inner()).get(key).cloned())
        }
        fn set(&self, key: &str, value: &str) -> Result<(), secrets::SecretError> {
            self.values
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .insert(key.to_string(), value.to_string());
            Ok(())
        }
        fn delete(&self, key: &str) -> Result<(), secrets::SecretError> {
            self.values.lock().unwrap_or_else(|err| err.into_inner()).remove(key);
            Ok(())
        }
    }

    #[test]
    fn legacy_keys_migrate_to_secret_refs_and_never_serialize() {
        let mut cfg = Config::default();
        cfg.api_key = "legacy-top-level".into();
        cfg.search_keys.parallel = "parallel-secret".into();
        cfg.search_keys.exa = "exa-secret".into();
        let mut provider = providers::ProviderConfig::default();
        provider.api_key = "provider-secret".into();
        cfg.providers.insert("openrouter".into(), provider);
        let backend = std::sync::Arc::new(TestBackend {
            values: Mutex::new(BTreeMap::new()),
        });
        struct Shared(std::sync::Arc<TestBackend>);
        impl secrets::SecretBackend for Shared {
            fn source(&self) -> secrets::SecretSource {
                self.0.source()
            }
            fn probe(&self) -> bool {
                self.0.probe()
            }
            fn get(&self, key: &str) -> Result<Option<String>, secrets::SecretError> {
                self.0.get(key)
            }
            fn set(&self, key: &str, value: &str) -> Result<(), secrets::SecretError> {
                self.0.set(key, value)
            }
            fn delete(&self, key: &str) -> Result<(), secrets::SecretError> {
                self.0.delete(key)
            }
        }
        let store = secrets::SecretStore::new(Box::new(Shared(backend.clone())), None);
        assert!(migrate_legacy_secrets_with(&mut cfg, &store).unwrap());
        assert_eq!(store.get("provider:openrouter").unwrap().as_deref(), Some("provider-secret"));
        assert_eq!(store.get(secrets::SEARCH_PARALLEL).unwrap().as_deref(), Some("parallel-secret"));
        assert_eq!(store.get(secrets::SEARCH_EXA).unwrap().as_deref(), Some("exa-secret"));
        assert!(cfg.api_key.is_empty());
        assert!(cfg.search_keys.parallel.is_empty());
        assert!(cfg.search_keys.exa.is_empty());
        let serialized = serde_json::to_value(&cfg).unwrap();
        let text = serialized.to_string();
        assert!(!text.contains("provider-secret"));
        assert!(!text.contains("legacy-top-level"));
        assert!(!text.contains("parallel-secret"));
        assert!(!text.contains("exa-secret"));
        assert!(serialized.get("api_key").is_none());
        assert!(serialized.get("search_keys").is_none());
        let provider = &serialized["providers"]["openrouter"];
        assert!(provider.get("api_key").is_none());
        assert_eq!(provider["secret_ref"], "provider:openrouter");
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ping-test-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn corrupt_config_is_backed_up_and_reset_to_defaults() {
        let dir = temp_dir("config-recover");
        let path = dir.join("config.json");
        let raw = "{ not valid json";
        fs::write(&path, raw).unwrap();
        let (cfg, backup) = parse_or_backup_config(&path, raw).unwrap();
        assert!(!cfg.onboarding_done);
        assert!(cfg.providers.is_empty());
        let backup = backup.expect("backup path");
        assert!(!path.exists());
        assert_eq!(fs::read_to_string(&backup).unwrap(), raw);
        assert!(backup
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("config.json.corrupt-"));

        let valid = serde_json::to_string(&Config::default()).unwrap();
        fs::write(&path, &valid).unwrap();
        let (_, backup) = parse_or_backup_config(&path, &valid).unwrap();
        assert!(backup.is_none());
        assert!(path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_config_types_are_backed_up_too() {
        let dir = temp_dir("config-types");
        let path = dir.join("config.json");
        let raw =
            r#"{"model": "", "hotkey": "Ctrl+Space", "system_prompt": "", "close_protection": "oops"}"#;
        fs::write(&path, raw).unwrap();
        let (cfg, backup) = parse_or_backup_config(&path, raw).unwrap();
        assert_eq!(cfg.close_protection, 3);
        assert!(backup.is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_atomic_replaces_and_handles_concurrent_writers() {
        let dir = temp_dir("atomic");
        let target = dir.join("config.json");
        write_atomic(&dir, &target, "first").unwrap();
        write_atomic(&dir, &target, "second").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "second");
        let tail = "x".repeat(4000);
        let mut handles = Vec::new();
        for worker in 0..6 {
            let dir = dir.clone();
            let target = target.clone();
            let tail = tail.clone();
            handles.push(std::thread::spawn(move || {
                let content = format!("{worker}-{tail}");
                for _ in 0..40 {
                    write_atomic(&dir, &target, &content).unwrap();
                    let current = fs::read_to_string(&target).unwrap();
                    let complete_worker_write = current.len() == 4002
                        && current.as_bytes()[1] == b'-'
                        && current[2..].bytes().all(|byte| byte == b'x');
                    assert!(
                        current == "second" || complete_worker_write,
                        "torn write of {} bytes",
                        current.len()
                    );
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    struct FailingBackend;

    impl secrets::SecretBackend for FailingBackend {
        fn source(&self) -> secrets::SecretSource {
            secrets::SecretSource::Keyring
        }
        fn probe(&self) -> bool {
            true
        }
        fn get(&self, _key: &str) -> Result<Option<String>, secrets::SecretError> {
            Ok(None)
        }
        fn set(&self, _key: &str, _value: &str) -> Result<(), secrets::SecretError> {
            Err(secrets::SecretError::Store)
        }
        fn delete(&self, _key: &str) -> Result<(), secrets::SecretError> {
            Ok(())
        }
    }

    #[test]
    fn failed_secret_migration_keeps_legacy_keys_intact() {
        let mut cfg = Config::default();
        cfg.api_key = "legacy".into();
        cfg.search_keys.exa = "exa-secret".into();
        let mut provider = providers::ProviderConfig::default();
        provider.api_key = "provider-secret".into();
        cfg.providers.insert("openai".into(), provider);
        let store = secrets::SecretStore::new(Box::new(FailingBackend), None);
        assert_eq!(
            migrate_legacy_secrets_with(&mut cfg, &store),
            Err(secrets::SecretError::Store)
        );
        assert_eq!(cfg.api_key, "legacy");
        assert_eq!(cfg.search_keys.exa, "exa-secret");
        assert_eq!(cfg.providers["openai"].api_key, "provider-secret");
        assert_eq!(cfg.providers["openai"].secret_ref, None);
    }

    #[test]
    fn builtin_locales_share_keys_and_cover_template() {
        let (code_en, name_en, en) = parse_locale_raw(BUILTIN_EN).unwrap();
        let (code_ru, name_ru, ru) = parse_locale_raw(BUILTIN_RU).unwrap();
        assert_eq!(code_en, "en-US");
        assert_eq!(code_ru, "ru-RU");
        assert!(!name_en.trim().is_empty() && !name_ru.trim().is_empty());
        let en_keys: BTreeSet<String> = en.keys().cloned().collect();
        let ru_keys: BTreeSet<String> = ru.keys().cloned().collect();
        assert_eq!(en_keys, ru_keys);
        assert_eq!(&en_keys, canonical_keys());
        for (key, value) in &en {
            assert!(!value.trim().is_empty(), "empty en value for {key}");
        }
        for (key, value) in &ru {
            assert!(!value.trim().is_empty(), "empty ru value for {key}");
        }
    }

    #[test]
    fn invalid_locale_and_theme_files_are_rejected() {
        assert!(parse_locale_raw("not json").is_err());
        assert!(parse_locale_raw(r#"{"code":"x","name":"X"}"#).is_err());
        assert!(parse_theme_raw(r#"{"name":"T","colors":{"bg_canvas":"red"}}"#).is_err());
        assert!(parse_theme_raw(r#"{"colors":{}}"#).is_err());
        let (name, data) =
            parse_theme_raw(r##"{"name":"Test","colors":{"bg_canvas":"#112233"}}"##).unwrap();
        assert_eq!(name, "Test");
        assert_eq!(data.colors.get("bg_canvas").map(String::as_str), Some("#112233"));
    }

    #[test]
    fn builtin_themes_share_color_keys_and_have_no_contrast_warnings() {
        let expected: BTreeSet<String> = THEME_COLOR_KEYS.iter().map(|k| k.to_string()).collect();
        let mut base: Option<BTreeSet<String>> = None;
        for (id, raw) in BUILTIN_THEME_FILES {
            let (name, data) = parse_theme_raw(raw).unwrap_or_else(|err| panic!("{id}: {err:?}"));
            assert!(!name.trim().is_empty(), "{id} name");
            assert!(
                theme_missing(&data).is_empty(),
                "{id} missing {:?}",
                theme_missing(&data)
            );
            let keys: BTreeSet<String> = data.colors.keys().cloned().collect();
            assert_eq!(keys, expected, "{id}");
            if let Some(first) = &base {
                assert_eq!(first, &keys, "{id}");
            } else {
                base = Some(keys);
            }
            let entry = make_theme_entry(id.to_string(), name, true, data);
            let resolved = resolve_theme_values(&entry);
            assert!(resolved.warnings.is_empty(), "{id} has contrast warnings");
        }
    }

    #[test]
    fn legacy_theme_preferences_migrate_to_palette_and_mode() {
        assert_eq!(normalize_theme_palette("builtin:ocean-light"), "ocean");
        assert_eq!(normalize_theme_palette("violet-dark"), "violet");
        assert_eq!(normalize_theme_palette("custom"), "orange");
        assert_eq!(normalize_theme_palette("missing-user-theme"), "orange");
        assert_eq!(normalize_theme_mode("", "builtin:light"), "light");
        assert_eq!(normalize_theme_mode("", "builtin:amber-dark"), "dark");
        assert_eq!(normalize_theme_mode("", "orange"), "auto");
        assert_eq!(normalize_theme_mode("dark", "builtin:light"), "dark");
        assert_eq!(resolve_theme_scheme("auto", Some("light")), "light");
        assert_eq!(resolve_theme_scheme("auto", Some("dark")), "dark");
        assert_eq!(resolve_theme_scheme("light", Some("dark")), "light");
    }

    #[test]
    fn config_lock_is_reentrant_and_serializes_threads() {
        let outer = lock_config();
        {
            let _inner = lock_config();
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(move || {
            let _guard = lock_config();
            let _ = tx.send(());
        });
        assert!(rx.recv_timeout(Duration::from_millis(50)).is_err());
        drop(outer);
        assert!(rx.recv_timeout(Duration::from_millis(1000)).is_ok());
        handle.join().unwrap();
    }

    #[test]
    fn crop_rgba_rejects_empty_and_truncated_regions() {
        let pixels: Vec<u8> = (0u8..16).flat_map(|i| [i, i, i, 255]).collect();
        assert!(crop_rgba(&pixels, 4, 4, 0, 0, 0, 2).is_err());
        assert!(crop_rgba(&pixels, 4, 4, 0, 0, 2, 0).is_err());
        assert!(crop_rgba(&pixels[..8], 4, 4, 0, 0, 2, 2).is_err());
        let clamped = crop_rgba(&pixels, 4, 4, 3, 3, 99, 99).unwrap();
        assert_eq!(clamped.len(), 4);
        assert_eq!(&clamped[0..4], &[15, 15, 15, 255]);
    }
}

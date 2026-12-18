use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex,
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
    autostart: bool,
    version: String,
}

#[derive(Default)]
struct AutostartItem(Mutex<Option<MenuItem<tauri::Wry>>>);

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
    fs::write(&path, serde_json::to_string_pretty(cfg).unwrap()).map_err(|e| e.to_string())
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
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        version: app.package_info().version.to_string(),
    })
}

fn autostart_label(on: bool) -> &'static str {
    if on {
        "✓ Автозапуск"
    } else {
        "Автозапуск"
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
    if let Some(item) = app.state::<AutostartItem>().0.lock().unwrap().as_ref() {
        let _ = item.set_text(autostart_label(on));
    }
    let _ = app.emit("ping:autostart", on);
    result.map_err(|e| format!("Не удалось изменить автозапуск: {e}"))?;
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
        .map_err(|_| "Не удалось распознать комбинацию клавиш".to_string())?;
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
        return Err(format!("Не удалось назначить комбинацию: {err}"));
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
        return Err(format!(
            "Укажите api_key и model в {}",
            config_path(&app)?.display()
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
    .title("Ping — Настройки")
    .inner_size(820.0, 560.0)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .shadow(false)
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
        .map_err(|e| format!("Сеть: {e}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(format!("OpenRouter {status}: {}", error_text(&text)));
    }
    let is_sse = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("event-stream"));
    if !is_sse {
        // OpenRouter can answer 200 with a plain JSON error when the upstream provider fails.
        let text = response.text().await.unwrap_or_default();
        return Err(format!("OpenRouter: {}", error_text(&text)));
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
                    &chunk.map_err(|e| format!("Сеть: {e}"))?,
                ));

                while let Some(newline) = buffer.find('\n') {
                    let line: String = buffer.drain(..=newline).collect();
                    let Some(data) = line.trim().strip_prefix("data:") else {
                        continue;
                    };
                    let data = data.trim();
                    if data == "[DONE]" {
                        return finish(got_content, got_reasoning);
                    }
                    let Ok(value) = serde_json::from_str::<Value>(data) else {
                        continue;
                    };
                    if let Some(message) = value["error"]["message"].as_str() {
                        return Err(format!("OpenRouter: {message}"));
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
                return Err(
                    "Модель не ответила за 90 секунд. Попробуйте другую модель или повторите позже."
                        .into(),
                );
            }
            _ = tokio::time::sleep_until(hint_at.unwrap_or(idle_at)),
                if hint_at.is_some() && !got_content && !got_reasoning =>
            {
                hint_at = None;
                let _ = app.emit("ping:status", "Думает…");
            }
        }
    }
    finish(got_content, got_reasoning)
}

fn finish(got_content: bool, got_reasoning: bool) -> Result<(), String> {
    if got_content || got_reasoning {
        Ok(())
    } else {
        Err("Модель вернула пустой ответ".into())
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
        .manage(AutostartItem::default())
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
                autostart_label(app.autolaunch().is_enabled().unwrap_or(false)),
                true,
                None::<&str>,
            )?;
            let settings_item =
                MenuItem::with_id(app, "settings", "Настройки", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Выйти", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&settings_item, &autostart_item, &quit])?;
            *app.state::<AutostartItem>().0.lock().unwrap() = Some(autostart_item);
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
            restore_hotkey
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ping");
}

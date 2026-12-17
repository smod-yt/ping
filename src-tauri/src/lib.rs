use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::Duration,
};

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Window,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const WIDTH: f64 = 640.0;
const BAR: f64 = 56.0;
const TOAST_W: f64 = 340.0;
const TOAST_H: f64 = 56.0;
const MAX_HEIGHT_RATIO: f64 = 0.72;
const IDLE_TIMEOUT: Duration = Duration::from_secs(90);
const HINT_DELAY: Duration = Duration::from_secs(4);

#[derive(Serialize, Deserialize, Clone)]
struct Config {
    api_key: String,
    model: String,
    hotkey: String,
    system_prompt: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model: String::new(),
            hotkey: "Ctrl+Space".into(),
            system_prompt: String::new(),
        }
    }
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

fn load_config(app: &AppHandle) -> Result<Config, String> {
    let path = config_path(app)?;
    let mut cfg = if path.exists() {
        serde_json::from_str::<Config>(&fs::read_to_string(&path).map_err(|e| e.to_string())?)
            .map_err(|e| format!("{}: {e}", path.display()))?
    } else {
        let cfg = Config::default();
        fs::write(&path, serde_json::to_string_pretty(&cfg).unwrap()).map_err(|e| e.to_string())?;
        cfg
    };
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
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let max = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|monitor| monitor.size().height as f64 * MAX_HEIGHT_RATIO)
        .unwrap_or(1080.0 * MAX_HEIGHT_RATIO);
    let min = BAR * scale;
    let height = (height * scale).round().clamp(min, max.max(min)) as u32;
    let y = pos.y + size.height as i32 - height as i32;

    window
        .set_size(PhysicalSize::new(size.width, height))
        .map_err(|e| e.to_string())?;
    window
        .set_position(PhysicalPosition::new(pos.x, y))
        .map_err(|e| e.to_string())?;
    place_toast(window.app_handle());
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
    let y = mp.y - ts.height as i32;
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
    let Ok(Some(monitor)) = window.primary_monitor() else {
        return;
    };
    let scale = monitor.scale_factor();
    let screen = monitor.size();
    let origin = monitor.position();
    let width = (WIDTH * scale).round() as u32;
    let height = (BAR * scale).round() as u32;
    let x = origin.x + (screen.width as i32 - width as i32) / 2;
    let y = origin.y + (screen.height as f64 * 0.78).round() as i32 - height as i32;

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
    let result = tauri::WebviewWindowBuilder::new(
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
    .center()
    .build();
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
            let shortcut: Shortcut = cfg
                .hotkey
                .parse()
                .unwrap_or_else(|_| "Ctrl+Space".parse().unwrap());
            if let Err(err) = app.global_shortcut().register(shortcut) {
                eprintln!("Не удалось зарегистрировать {}: {err}", cfg.hotkey);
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
            let autostart_label = |on: bool| {
                if on {
                    "✓ Автозапуск"
                } else {
                    "Автозапуск"
                }
            };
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
                        let autostart = app.autolaunch();
                        if autostart.is_enabled().unwrap_or(false) {
                            let _ = autostart.disable();
                        } else {
                            let _ = autostart.enable();
                        }
                        let _ = autostart_item.set_text(autostart_label(
                            autostart.is_enabled().unwrap_or(false),
                        ));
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
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::Focused(false) = event {
                let app = window.app_handle();
                if app.state::<Listening>().0.load(Ordering::SeqCst) {
                    return;
                }
                request_close(app);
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
            set_height
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ping");
}

# Ping

**English** · [Русский](README.ru.md)

Ping is a lightweight assistant for Windows: press the global hotkey (Ctrl+Space by default), type or dictate a question, and get an answer from a model via [OpenRouter](https://openrouter.ai) right on top of whatever you are doing. The compact window grows as the answer streams; history is not saved between sessions.

![Ping — lightweight desktop assistant in Rust](docs/Ping%20Banner%20EN.png)

![Ping usage example](docs/Ping%20Chat%20EN.png)

## Installation

Release builds are distributed as Windows installers (`Ping_<version>_x64-setup.exe` for NSIS or `Ping_<version>_x64_en-US.msi` for MSI). Run the installer and follow the wizard. Ping is installed for the current user; Windows 10/11 and the WebView2 runtime are required (WebView2 is included in Windows 11).

### Build from source

Requirements: Windows, Rust (MSVC toolchain) with Visual Studio C++ Build Tools, Node.js 18+, WebView2.

```powershell
npm install
npm run dev      # development
npm run build    # release build + installer in src-tauri/target/release/bundle
```

After `npm run build`, the installers are in `src-tauri/target/release/bundle/nsis/` and `src-tauri/target/release/bundle/msi/`, and the standalone executable is `src-tauri/target/release/ping.exe`.

### Updates

To update, install a newer version over the existing one with the same installer type — your settings in `%APPDATA%\ping.desktop\config.json` are kept, and the autostart setting continues to work. If you build from source, pull the new code, then run `npm install` (if dependencies changed) and `npm run build` again.

## Configuration

On first launch Ping creates:

```
%APPDATA%\ping.desktop\config.json
```

Fill in your OpenRouter API key (create one at [openrouter.ai/keys](https://openrouter.ai/keys)) and a model ID from [openrouter.ai/models](https://openrouter.ai/models):

```json
{
  "api_key": "sk-or-v1-...",
  "model": "openai/gpt-4o-mini",
  "hotkey": "Ctrl+Space",
  "system_prompt": "",
  "screen": "primary",
  "monitor": "",
  "position": "center-below",
  "calculator": true,
  "voice_input": true,
  "voice_language": "",
  "close_protection": 3
}
```

- `api_key`, `model` — OpenRouter key and model ID (required).
- `hotkey` — global combination such as `Ctrl+Space`, `Alt+Space`, `Ctrl+Shift+Space`. Easy to change in **Настройки → Ввод** by pressing the keys; the new combination takes effect immediately. When editing the file, restart Ping; an invalid value falls back to `Ctrl+Space`.
- `system_prompt` — optional system message; empty by default and not sent when empty.
- `screen` — which monitor opens the window: `primary` (default), `active` (monitor of the active window), `cursor` (under the mouse pointer) or `custom` (a specific monitor).
- `monitor` — identifier of the monitor for `screen: "custom"`; chosen in settings, empty means primary.
- `position` — where the window appears: `center-below` (default, slightly below center), `center-above`, `top-center`, `bottom-center`, `top-left`, `top-right`, `bottom-left`, `bottom-right`. Top positions grow downward with the input bar staying at the top and the chat growing below it; bottom positions grow upward with the input bar staying at the bottom.
- `calculator` — inline calculator mode, `true` by default.
- `voice_input` — microphone button for voice input, `true` by default. It is unavailable if WebView2 doesn't support the Web Speech API.
- `voice_language` — speech recognition language as a BCP 47 code (for example `ru-RU` or `en-US`); empty uses the system language. Can be chosen in **Настройки → Локализация**.
- `close_protection` — accidental-close protection level from `1` to `4` (default `3`): `1` off, `2` while typing or dictating, `3` also during generation, `4` also while a finished answer is shown. Each level includes the previous ones. Can be changed with the slider in **Настройки → Окно и экран**.
- `OPENROUTER_API_KEY` and `PING_MODEL` environment variables override the corresponding config fields.
- `PING_MOCK=1` streams a canned response instead of calling OpenRouter, for UI work without a key.

The config is re-read on every request; no restart is needed after editing (the hotkey can be changed in settings without restarting, or in the file with a restart). The key is stored locally only and is sent only to `openrouter.ai`.

### Choosing a model

- If your key has a `$0` limit, paid models return `403 Key limit exceeded` — use models with the `:free` suffix or `openrouter/free` (the router picks an available free model itself).
- Free models are often queued or rate-limited with 429 at the provider. If the model doesn't respond within 90 seconds, Ping shows an error; if it's silent for more than 4 seconds, a "Думает…" hint appears.
- Reasoning models stream their reasoning in `delta.reasoning` — Ping shows it as a collapsible block above the answer.

### Tray menu

Right-click the Ping icon in the system tray:

- **Настройки** — opens the settings window with search across categories and individual settings (**Окно и экран**, **Ввод**, **Запуск**, **Внешний вид**, **Локализация**, **Провайдеры и модели**). In **Окно и экран** you can choose the screen on cards with animated diagrams (primary, active, under cursor, or a specific monitor), pick the window position on a screen diagram, and set the accidental-close protection level with a four-point slider. In **Ввод** you can set the global hotkey (press the keys instead of typing) and toggle calculator mode and voice input; if voice input is not supported, its toggle is disabled with an explanation. In **Запуск** you can turn autostart with Windows on or off. In **Локализация** you choose the voice input language with a dropdown input: typing filters the languages, and empty or unknown input is not saved (popular languages first, plus many more). Other categories are not implemented yet.
- **Автозапуск** — toggles starting Ping with Windows (a checkmark ✓ means enabled); the same setting is available in **Настройки → Запуск**.
- **Выйти** — fully quits the app.

Ping does not start with a visible window: it lives in the tray and waits for the hotkey.

## Features

- **Global hotkey** — `Ctrl+Space` (configurable in settings) shows or hides the window from anywhere. Each opening starts a new session.
- **Screen and position** — the window can open on the primary monitor, the monitor with the active window, the monitor under the cursor, or a chosen monitor, and at a chosen position (slightly above/below center, top/bottom center, corners). Top positions grow downward with the input bar staying at the top, bottom positions grow upward with the input bar staying at the bottom; the close confirmation toast appears on the opposite side of the window.
- **Streaming answers** — the window grows with the answer, up to 72% of the monitor height, then scrolls internally.
- **Follow-up questions** — within one session the whole conversation is sent with each request. Closing the window resets the session; history is never written to disk.
- **Markdown and code** — answers are rendered as GFM (headings, lists, checklists, tables, quotes, links, inline code, code blocks) and sanitized. Code blocks are syntax-highlighted with automatic language detection, show the language name and an icon copy button that expands on hover; the full answer has an icon copy button. Links open in the system browser. Images in Markdown are not displayed (CSP forbids external images).
- **Calculator** — type an arithmetic expression (`2+2*2`, parentheses, `^`, `**`, `%`) and the result appears inline in orange (`= 6`). `Enter` does not send such input to the model; with the caret in the field and no selection, `Ctrl+C` copies the result. Can be turned off in **Настройки → Ввод** — then expressions are sent as regular text.

  ![Inline calculator](docs/calc.png)

- **Voice input** — microphone button using the Web Speech API (hidden if WebView2 doesn't support it or voice input is turned off in **Настройки → Ввод**; then only the send button remains). The recognition language is chosen in **Настройки → Локализация** (system language by default). While recording, `Space` stops recording, `Enter` stops and sends; sending a message or hiding the window also ends recording.
- **Cancellation** — the send button turns into a stop button during generation; `Esc`, clicking outside, or the hotkey do not cancel generation or hide the window.
- **Autostart** — optionally starts Ping with Windows, hidden in the tray; toggle it in **Настройки → Запуск** or from the tray menu.
- **Tray** — double-click opens the input window; right-click opens the menu with settings, autostart and quit.
- **Lightweight** — native Rust backend, no bundler, no background work while idle.

The interface text is currently Russian; localization is planned.

## Protection against accidental closing

The protection level is chosen with a slider in **Настройки → Окно и экран**: 1 — off, 2 — while typing or dictating, 3 — also while an answer is being generated (default), 4 — also while a finished answer is shown. Each level includes all previous ones.

When protected, Ping asks for confirmation before closing: the first close attempt (`Esc`, clicking outside, or the hotkey) does not close the window — a small toast **«Повторите действие, чтобы закрыть»** appears next to it for a while (above for bottom positions, below for top positions). Repeat any close action during that time (second `Esc`, second click outside, hotkey again) to force close. While voice input is active, clicking outside does not close the window at all.

When calculator mode is enabled, a draft that is only a valid math expression, or an idle window with no text, closes without confirmation. The prompt hides and the confirmation resets when you type, send, start or stop voice input, close, or when the window stops being protected.

## Warning: fullscreen games

When you play a game in **exclusive fullscreen** and switch to another window, the monitor may briefly go black or flicker — the same thing happens when you invoke Ping over such a game, because Ping is an always-on-top window and Windows performs a fullscreen display-mode switch. This is Windows behavior, not something Ping can avoid.

**Workaround:** run the game in **Windowed** or **Borderless Windowed** mode — invoking Ping then appears without the black-screen flicker.

## Resource consumption and stack

Ping is designed to stay out of the way: while hidden in the background it uses near-zero CPU with no polling or network activity. Most of the memory belongs to WebView2: right after launch in the background the processes total about 90 MB of private working set (8 processes: the Rust process and its WebView2 helpers), and about 120–130 MB after the window has been opened and used. The Rust process itself is about 5 MB of private working set (around 30 MB working set). Conversation history lives only in memory.

Stack:

- **Backend:** Rust, Tauri v2 (tray, global shortcut, opener, autostart plugins), `reqwest` with rustls and `tokio` for HTTP/SSE streaming; network requests to OpenRouter are made from Rust.
- **Frontend:** vanilla HTML/CSS/JavaScript, no bundler or frameworks; vendored `marked` (GFM), `DOMPurify` (sanitization) and `highlight.js` (syntax highlighting).
- **Platform:** Windows WebView2, config in a plain JSON file under `%APPDATA%`.

## Controls

| Action | Control |
| --- | --- |
| Show/hide window | `Ctrl+Space` (or your configured `hotkey`) |
| Send | `Enter` |
| Line break | `Shift+Enter` |
| Stop recording and send | `Enter` while dictating |
| Stop recording | `Space` while dictating |
| Close | `Esc`, click outside, or the hotkey |
| Copy calculator result | `Ctrl+C` with the caret in the field and no selection |
| Open tray menu | Right-click the tray icon |
| Open settings | Right-click the tray icon → **Настройки** (search: `Ctrl+F`, close: `Esc`) |
| Change screen, position or close protection | **Настройки → Окно и экран** |
| Change hotkey, calculator or voice input | **Настройки → Ввод** |
| Enable or disable autostart | **Настройки → Запуск** (or tray → **Автозапуск**) |
| Change voice input language | **Настройки → Локализация** |

## Developing the UI without a key

```powershell
$env:PING_MOCK="1"; npm run dev
```

Instead of OpenRouter, a predefined response is streamed (`mock_stream` in `src-tauri/src/lib.rs`).

## What's not done yet

- The `+` menu (attachments, screenshots, audio recording) — not implemented.
- The settings window implements only **Окно и экран** (screen, position, close protection), **Ввод** (hotkey, calculator, voice input), **Запуск** (autostart) and **Локализация** (voice input language); other categories are still placeholders.
- Localization: interface text and errors are Russian-only; localization through JSON dictionaries is planned.
- Other providers besides OpenRouter.
- Optional local conversation saving (off by default; history is not saved now).
- Cross-platform support (macOS/Linux); Windows is the primary target.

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
  "close_protection": 3,
  "ui_language": "",
  "theme": ""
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
- `ui_language` — interface language ID: `builtin:ru-RU` or `builtin:en-US` for the built-in languages, or the file name without `.json` for a user language file (for example `de-DE` or `ru-RU-fork`); empty (default) uses the system language, falling back to English if there is no translation for it. Old values with a language code such as `ru-RU` are still recognized. Chosen in **Настройки → Локализация**.
- `theme` — interface theme ID: `builtin:dark`, `builtin:light`, `builtin:ocean-dark`, `builtin:ocean-light`, `builtin:violet-dark`, `builtin:violet-light`, `builtin:amber-dark`, `builtin:amber-light`, `builtin:mono-dark`, `builtin:mono-light` or `builtin:custom` for the built-in themes, or the file name without `.json` for a user theme file (for example `my-theme`); empty (default) uses the built-in dark theme. Old short values like `dark`, `light`, `custom` and built-in slugs like `ocean-dark` are still recognized. Chosen in **Настройки → Внешний вид**.
- `OPENROUTER_API_KEY` and `PING_MODEL` environment variables override the corresponding config fields.
- `PING_MOCK=1` streams a canned response instead of calling OpenRouter, for UI work without a key.

The config is re-read on every request; no restart is needed after editing (the hotkey can be changed in settings without restarting, or in the file with a restart). The key is stored locally only and is sent only to `openrouter.ai`.

### Localization files

Ping ships with built-in Russian and English interface languages; they are always available and have no files in the languages folder. Additional languages are JSONC files in:

```
%APPDATA%\ping.desktop\languages
```

Each file must contain `code` (language code such as `de-DE`), `name` (the language name written in that language, e.g. `Deutsch`) and `strings` (translations grouped by sections; comments `//` and `/* */`, trailing commas and nested groups are supported). Example:

```jsonc
{
  "code": "de-DE",
  "name": "Deutsch",
  "strings": {
    // Main window
    "main": {
      "send": "Senden",
      "stop": "Stopp"
    }
  }
}
```

Missing translation keys are allowed: they fall back to the default language (built-in English), and empty string values work the same way. Unknown keys are ignored, so older files keep working when new UI strings are added. The file name is the language ID, so different files may reuse the same `code` (for example, several variants of the same language). If a translation is incomplete, the language shows a yellow warning icon with a short summary; expanding it lists the missing keys.

Text values are sanitized when read (HTML/script markup is stripped) and always rendered as plain text, so editing a file by hand in the folder is safe. Use **Настройки → Локализация** to:
- select the interface language (system by default, falling back to English);
- drag and drop a JSONC file onto the drop area — a file with the same name asks for confirmation before replacing, while a different file name with the same `code` is added as a separate variant;
- **Открыть папку с языками** — opens the languages folder;
- **Создать шаблон перевода** — creates `new-language.json` (or `new-language-2.json` and so on if that name is taken) with all current keys and groups prefilled with the default (English) text, so you only need to replace values with your translation;
- use the actions menu of a language: **Изменить** (user files only; on Windows opens the system "Open with" chooser, otherwise the default editor), **Форкнуть** (creates a copy with `fork` appended to the name and code, e.g. `Русский fork`, `ru-RU-fork`), **Удалить** (user files only, with confirmation).

Built-in languages cannot be deleted or edited directly — fork them first. Deleting the currently selected language switches the interface back to the system language (or English fallback).

### Theme files

Ping ships with read-only built-in themes Dark, Light, Ocean Dark, Ocean Light, Violet Dark, Violet Light, Amber Dark, Amber Light, Mono Dark and Mono Light, plus the editable built-in **Custom** theme stored as `custom.json` in the themes folder (built-in theme names are shown in the interface language; in Russian — Тёмная, Светлая, Океан (тёмная), Океан (светлая), Фиолетовая (тёмная), Фиолетовая (светлая), Янтарная (тёмная), Янтарная (светлая), Монохромная (тёмная), Монохромная (светлая) and Пользовательская):

```
%APPDATA%\ping.desktop\themes
```

Other user themes are also JSONC files in the same folder; the file name `custom.json` is reserved for the built-in Custom theme. `custom.json` is created with the default look on first launch and can be edited both in the file and in settings. All built-in themes except Custom can only be forked; Custom and user themes can be edited, forked (Custom too) and the user themes deleted.

A theme file has a required `name` and optional sections `colors`, `fonts`, `window` and `spacing`; missing fields fall back to the built-in dark theme. Only hex colors (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`) and plain comma-separated font names are accepted — no CSS, `eval` or arbitrary code is loaded. Example:

```jsonc
{
  "name": "My theme",
  "colors": {
    "bg_canvas": "#0d0c0b",
    "bg_surface": "#161412",
    "bg_surface_elevated": "#1e1b18",
    "bg_code": "#11100e",
    "accent_solid": "#ff6214",
    "accent_end": "#e6480b",
    "accent_contrast": "#ffffff",
    "border_subtle": "#ffffff12",
    "text_primary": "#f5f3f0",
    "text_secondary": "#a39e98",
    "text_muted": "#69645e"
  },
  "fonts": {
    "ui": "Segoe UI",
    "code": "Consolas",
    "ui_size": 15,
    "code_size": 13
  },
  "window": {
    "collapsed_width": 640,
    "collapsed_min_width": 360,
    "collapsed_max_width": 960,
    "expanded_width": 640,
    "expanded_min_width": 360,
    "expanded_max_width": 960,
    "min_height": 56,
    "max_height_ratio": 0.72
  },
  "spacing": {
    "content_padding_x": 20,
    "content_padding_y": 18,
    "content_gap": 14,
    "bar_padding_x": 10,
    "bar_padding_y": 8
  }
}
```

`window` controls the collapsed input width and expanded chat width with their min/max bounds in DIPs (monitor DPI and screen bounds are respected, so the window never overflows a smaller monitor); `max_height_ratio` is the share of monitor height the window may occupy. `fonts.ui` and `fonts.code` are used for regular text and code separately, with fallback stacks appended automatically; built-in themes use common system fonts (Segoe UI for the interface, Consolas for code), and on light themes the code background matches the main window background. `accent_contrast` sets the icon/text color on accent controls such as the microphone button (light on dark themes, dark on light themes). `spacing` adjusts the main content paddings/gap and input bar paddings. If a text color is too close to the background it is used on, the theme gets a yellow warning icon with an explanation in the tooltip (expanding lists the warnings; an exact match says the text will not be visible), and missing fields are listed too.

Use **Настройки → Внешний вид** to select a theme, drag and drop a theme JSONC file (replacement by file name asks for confirmation), open the themes folder, create a template, and edit/fork/delete user themes from the actions menu. **Создать шаблон темы** creates `new-theme.json` (or `new-theme-2.json` and so on) prefilled with all current keys and the default Dark theme values. All built-in themes except Custom can be forked but not edited or deleted directly; Custom can be edited in the file or in settings; deleting the selected user theme returns to the default dark theme.

Below the theme list, **Настройки темы** provides real-time controls for Custom and user themes: color pickers with hex fields (including `accent_contrast`), interface/code fonts and sizes, collapsed/expanded window widths with their min/max bounds, minimum height, max height ratio and main spacing. Every change is previewed immediately in all Ping windows (including the notification window), theme warnings update during preview, and invalid values are highlighted and are neither previewed nor saved until fixed. An unsaved-changes bar appears with **Сохранить** / **Отклонить** buttons. Saving writes the theme back to its JSONC file; discarding restores the saved look. Switching to another theme or closing settings with unsaved changes asks to save, discard or cancel. For Custom there is also a **Сбросить тему** button that returns all fields to the default Dark values (then **Сохранить** applies them or **Отклонить** restores the previous state). Read-only built-in themes show a message with a hint to fork them.

### Choosing a model

- If your key has a `$0` limit, paid models return `403 Key limit exceeded` — use models with the `:free` suffix or `openrouter/free` (the router picks an available free model itself).
- Free models are often queued or rate-limited with 429 at the provider. If the model doesn't respond within 90 seconds, Ping shows an error; if it's silent for more than 4 seconds, a "Думает…" hint appears.
- Reasoning models stream their reasoning in `delta.reasoning` — Ping shows it as a collapsible block above the answer.

### Tray menu

Right-click the Ping icon in the system tray:

- **Настройки** — opens the settings window with search across categories and individual settings (**Окно и экран**, **Ввод**, **Запуск**, **Внешний вид**, **Локализация**, **Провайдеры и модели**). In **Окно и экран** you can choose the screen on cards with animated diagrams (primary, active, under cursor, or a specific monitor), pick the window position on a screen diagram, and set the accidental-close protection level with a four-point slider. In **Ввод** you can set the global hotkey (press the keys instead of typing) and toggle calculator mode and voice input; if voice input is not supported, its toggle is disabled with an explanation. In **Запуск** you can turn autostart with Windows on or off. In **Внешний вид** you choose a theme (one of the built-in themes such as Dark, Light, Ocean, Violet, Amber or Mono in dark/light variants, or a user JSONC file), drag and drop theme files, open the themes folder, create a theme template, edit/fork/delete custom themes from their actions menu, and see legibility warnings for low-contrast or invisible text. In **Локализация** you choose the interface language (system language by default, falling back to English), add localization JSONC files by drag and drop, open the localization folder, create a translation template, edit/fork/delete languages from their actions menu (with confirmation for deletion), and choose the voice input language with a dropdown input: typing filters the languages, and empty or unknown input is not saved (popular languages first, plus many more). **Провайдеры и модели** is not implemented yet.
- **Автозапуск** — toggles starting Ping with Windows (a checkmark ✓ means enabled); the same setting is available in **Настройки → Запуск**.
- **Выйти** — fully quits the app.

Ping does not start with a visible window: it lives in the tray and waits for the hotkey.

## Features

- **Global hotkey** — `Ctrl+Space` (configurable in settings) shows or hides the window from anywhere. Each opening starts a new session.
- **Screen and position** — the window can open on the primary monitor, the monitor with the active window, the monitor under the cursor, or a chosen monitor, and at a chosen position (slightly above/below center, top/bottom center, corners). Top positions grow downward with the input bar staying at the top, bottom positions grow upward with the input bar staying at the bottom; the close confirmation toast appears on the opposite side of the window.
- **Input field** — grows with multi-line text up to 120 px and then scrolls; voice dictation appends to whatever is already typed.
- **Streaming answers** — the window grows with the answer, up to 72% of the monitor height (or the theme's max height ratio), then scrolls internally. The view follows new text only while you are at the bottom; scrolling up stops following until you scroll back to the bottom.
- **Follow-up questions** — within one session the whole conversation is sent with each request. Closing the window resets the session; history is never written to disk.
- **Markdown and code** — answers are rendered as GFM (headings, lists, checklists, tables, quotes, links, inline code, code blocks) and sanitized. Code blocks are syntax-highlighted with automatic language detection, show the language name and an icon copy button that expands on hover; the full answer has an icon copy button. Links open in the system browser. Images in Markdown are not displayed (CSP forbids external images).
- **Calculator** — type an arithmetic expression (`2+2*2`, parentheses, `^`, `**`, `%`, also `×`, `÷` and decimal commas) and the result appears inline in orange (`= 6`). `Enter` does not send such input to the model; with the caret in the field and no selection, `Ctrl+C` copies the result. Can be turned off in **Настройки → Ввод** — then expressions are sent as regular text.

  ![Inline calculator](docs/calc.png)

- **Voice input** — microphone button using the Web Speech API (hidden if WebView2 doesn't support it or voice input is turned off in **Настройки → Ввод**; then only the send button remains). The recognition language is chosen in **Настройки → Локализация** (system language by default; falls back to `ru-RU` if WebView2 reports no language). While recording, `Space` stops recording, `Enter` stops and sends; sending a message or hiding the window also ends recording.
- **Interface localization** — Russian and English are built in; you can add more languages as JSONC files in **Настройки → Локализация** (drag and drop onto the language area), fork or edit them, create a ready template, and remove added ones with confirmation. Missing keys fall back to English and are shown as a warning. The interface uses the system language by default and falls back to English if no translation exists for it. See [Localization files](#localization-files) for the file format.
- **Interface themes** — Dark, Light, Ocean, Violet, Amber and Mono (each in dark and light variants) are built in, plus an editable built-in Custom theme; built-in names are localized; custom JSONC themes change colors (including `accent_contrast`), UI and code fonts/sizes, collapsed/expanded window widths and main spacing. Custom and user themes can be edited live in **Настройки → Внешний вид** (previewed in all windows with Save/Discard) or directly in their JSONC file; Custom can be reset to the Dark defaults. Switching between light and dark themes smoothly transitions colors (respecting reduced motion). The window adapts to monitor DPI and size, and theme warnings flag low-contrast or invisible text. See [Theme files](#theme-files) for the format.
- **Cancellation** — the send button turns into a stop button during generation; `Esc`, clicking outside, or the hotkey do not cancel generation or hide the window.
- **Autostart** — optionally starts Ping with Windows, hidden in the tray; toggle it in **Настройки → Запуск** or from the tray menu.
- **Tray** — double-click opens the input window without resetting an already open session; right-click opens the menu with settings, autostart and quit.
- **Lightweight** — native Rust backend, no bundler, no background work while idle.

## Protection against accidental closing

The protection level is chosen with a slider in **Настройки → Окно и экран** (it can also be controlled with the arrow keys and `Home`/`End` when focused): 1 — off, 2 — while typing or dictating, 3 — also while an answer is being generated (default), 4 — also while a finished answer is shown. Each level includes all previous ones.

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
| Change interface language | **Настройки → Локализация** → **Язык интерфейса** |
| Add an interface language | **Настройки → Локализация** → drag a JSONC file onto the drop area |
| Fork, edit or delete a language | **Настройки → Локализация** → actions menu (⋮) on the language |
| Create a translation template | **Настройки → Локализация** → **Создать шаблон перевода** |
| Change voice input language | **Настройки → Локализация** → **Язык голосового ввода** |
| Change theme | **Настройки → Внешний вид** → **Тема** |
| Add a theme | **Настройки → Внешний вид** → drag a JSONC file onto the drop area |
| Fork, edit or delete a theme | **Настройки → Внешний вид** → actions menu (⋮) on the theme |
| Create a theme template | **Настройки → Внешний вид** → **Создать шаблон темы** |
| Edit Custom or a user theme live | **Настройки → Внешний вид** → **Настройки темы** → **Сохранить** / **Отклонить** |
| Reset the Custom theme | **Настройки → Внешний вид** → **Настройки темы** → **Сбросить тему** |

## Developing the UI without a key

```powershell
$env:PING_MOCK="1"; npm run dev
```

Instead of OpenRouter, a predefined response is streamed (`mock_stream` in `src-tauri/src/lib.rs`).

## What's not done yet

- The `+` menu (attachments, screenshots, audio recording) — not implemented.
- The settings window implements **Окно и экран** (screen, position, close protection), **Ввод** (hotkey, calculator, voice input), **Запуск** (autostart), **Внешний вид** (themes and files) and **Локализация** (interface language and files, voice input language); **Провайдеры и модели** is still a placeholder.
- Other providers besides OpenRouter.
- Optional local conversation saving (off by default; history is not saved now).
- Cross-platform support (macOS/Linux); Windows is the primary target.

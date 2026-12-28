# Ping

**English** · [Russian](README.ru.md)

Ping is a lightweight assistant for Windows: press the global hotkey (`Ctrl+Space` by default), type or dictate a question, and get an answer from the provider and model you choose — OpenRouter, OpenAI, Anthropic, Google, DeepSeek, other cloud APIs, or a local runtime — right on top of whatever you are doing. The compact window grows as the answer streams; history is not saved between sessions.

![Ping — lightweight desktop assistant in Rust](docs/Ping%20Banner%20EN.png)

![Ping usage example](docs/Ping%20Chat%20EN.png)

## Features

- **Global hotkeys** — `Ctrl+Space` shows or hides the window from anywhere; `Ctrl+Shift+Space` opens it and starts voice input right away. Each opening starts a fresh session, and conversation history lives only in memory.
- **Interface design** — a compact capsule-shaped main window with a soft shadow and the vector Ping signal mark; a redesigned setup wizard and a six-category settings window (Providers & models, Input & shortcuts, Window & startup, Interface, Automatic context, Other) with icon headers, live demos, theme color swatches and a searchable sidebar; redesigned quick settings and attachment menus, custom unified hover tooltips and dropdown selects instead of native ones, flat solid surfaces without liquid glass or gradients, theme-aware shadows across dark and light themes, and a built-in attachment preview window.
- **Animations and effects** — four animation levels in **Settings → Interface**: off (all animations and transitions disabled, content shown in its final state), minimal (only short 120 ms opacity/border/color micro-transitions), balanced (default: smooth window resizing, message flow from the input bar, buffered line/block answer reveal through container clipping and smooth scrolling, smooth expand/collapse of reasoning/search and settings blocks, popup menu scale-in, menu/category/modal fades, button press shrink and control response) and maximum (longer and staggered reveal of reasoning/search blocks, sources and newly appearing elements, onboarding progress dots). Separate switches control window geometry, collapse/expand animation, answer text/scrolling, switches/buttons/hover, and shadows (the collapse/expand switch is enabled at every non-off level and smooth corner snapping follows the overall animation level); switches disabled by the current level are shown locked, and system reduced-motion preferences are respected.
- **Providers and models** - 17 built-in presets (OpenRouter, OpenAI, Anthropic, Google, DeepSeek, Groq, Together AI, Fireworks AI, Hugging Face, Cerebras, Perplexity, xAI, Mistral, Cohere, Ollama, LM Studio, vLLM) plus a custom provider with five protocols. Per-model profiles, capability auto-detection with colored capability icons, reasoning levels (derived from model metadata when available, otherwise presets including model default), cached model catalog and a connection test. API keys are stored in Windows Credential Manager (with a DPAPI-encrypted fallback), never in plain text.
- **Streaming answers** — sanitized Markdown, syntax-highlighted code with copy buttons, copy buttons for the full answer and user messages, collapsible reasoning, and follow-up questions within the session. Text appears in complete lines and list items rather than raw token jumps, list bursts are spread across frames, and new blocks are revealed through container clipping. The window grows with the answer up to a chosen share of the screen height (72% by default), then scrolls smoothly in step with panel growth and reveal; the bottom signal indicator stays anchored while the answer keeps streaming.
- **Web search** - native provider search or external Parallel/Exa engines, a collapsible streamed search log, source chips, clickable citations and a hover popover with source details (title, domain, snippet when available and URL). Off by default; disabled and turned off automatically for models that do not support search.
- **Automatic context** — off by default: when Ping is invoked it can attach a screenshot of the chosen monitor, selected text and the active window title/process from the previous application to the next request; the screenshot is attached only for models that support images, and each part can be toggled separately. Choose the context level (off, simple — every app except the blacklist, strict — whitelist only), the screenshot monitor (primary, active, under cursor or a selected monitor), and shared application whitelist/blacklist (pick from active windows or installed apps, search, or browse for an executable). The blacklist wins: blacklisted apps give no selected text or window info, and their windows are excluded from automatic screenshots. On the Windows desktop no selected text or active-window context is added. Automatic attachments are marked with an accent outline, live only in memory and are sent only with the request; hovering the selected-text or active-window chip shows the selected text (trimmed with an ellipsis when long) or the window title and process name. Selected text is read via UI Automation with a clipboard fallback (console windows are skipped). A warning in the setup wizard and **Settings → Automatic context** reminds you to be careful not to send confidential data. Configure it in the setup wizard or **Settings → Automatic context**.
- **Attachments and quick settings** — attach files, photos, video and audio via `+` or `Ctrl+V`, or take a full-screen / selected-area screenshot (Windows); previews are kept in sent messages. Documents are read locally and sent to the selected model as text, so they work with any provider and model: Word (`.doc`, `.docx`, `.docm`), Excel (`.xls`, `.xlsx`, `.xlsm`, `.xlsb`), PowerPoint (`.ppt`, `.pptx`, `.pptm`, `.pps`, `.ppsx`, `.ppsm`), OpenDocument (`.odt`, `.ods`, `.odp`), PDF, RTF, EPUB, CSV/TSV, plain text, Markdown, JSON, XML, HTML and common code/config formats; UTF-8, UTF-16 and legacy encodings such as Windows-1251 are supported. Long documents are truncated to fit the request. PDFs with a text layer are sent natively to models that support files and extracted to text for other models; scanned PDFs without a text layer are not supported (no OCR), and password-protected or damaged files report an error. Clicking an image, video or audio attachment opens an in-app preview window: images support wheel/button zoom and drag panning, media playback uses built-in controls, and `F11` or the header button toggles fullscreen (`Esc` exits fullscreen or closes the preview). While Ping is focused, configurable screenshot hotkeys (default `Ctrl+S` / `Ctrl+Shift+S`) take screenshots; each can be disabled, and the screenshot action can add, replace or remove. The quick settings panel switches provider, model, reasoning level, web search, calculator and voice input. Both popup menus close on `Esc` or a click outside the menu.
- **Voice input and calculator** — dictation via Web Speech API in the chosen language (also triggered by its own hotkey) and inline arithmetic right in the input bar.
- **Themes and localization** — five built-in theme accent colors with a separate appearance mode (auto following Windows, dark or light); built-in Russian and English plus JSONC user languages.
- **Window behavior** — choose the screen and position, window sizes in percent of the screen (collapsed and expanded width, maximum chat height), accidental-close protection (4 levels), collapse to a draggable Ping bubble that remembers its last corner and snaps smoothly to the nearest corner of whichever monitor it lands on and restores the window with its conversation on click, hotkey or tray double-click (hovering the bubble slides out a slightly smaller close button above or below it depending on the corner; the small button at the top-left of the chat window always collapses; extra triggers — opening a link and focus loss — are enabled in **Settings → Window & startup**; collapse/expand, corner snapping and the close button slide are animated unless animations are off), tray icon, optional autostart, and a stop button during generation. Native Rust/Tauri core: near-zero CPU in the tray and about 90–130 MB of RAM (mostly WebView2).

## Installation

Release builds are distributed as Windows installers (`Ping_<version>_x64-setup.exe` for NSIS or `Ping_<version>_x64_en-US.msi` for MSI). Run the installer and follow the wizard. Ping is installed for the current user; Windows 10/11 and the WebView2 runtime are required (WebView2 is included in Windows 11).

On first launch a short setup wizard walks through language, provider and model (with a connection test), invocation screen and automatic context, window behavior, theme color and appearance mode, hotkey and autostart. You can skip it and reopen it later from **Settings → Other → Setup wizard**.

### Build from source

Requirements: Windows, Rust (MSVC toolchain) with Visual Studio C++ Build Tools, Node.js 18+, WebView2.

```powershell
npm install
npm run dev      # development
npm run build    # release build + installer in src-tauri/target/release/bundle
```

After `npm run build`, installers are in `src-tauri/target/release/bundle/nsis/` and `src-tauri/target/release/bundle/msi/`, and the standalone executable is `src-tauri/target/release/ping.exe`.

### Updates

Install a newer version over the existing one with the same installer type — your settings in `%APPDATA%\ping.desktop\config.json` are kept. If you build from source, pull the new code, run `npm install` if dependencies changed, then `npm run build`.

## Configuration

Everything is configured in **Settings** (tray icon → **Settings**, with search via `Ctrl+F`): providers and models, API keys, web search, system prompt, hotkeys, voice input, automatic context and its application lists, window and startup, interface (theme color, dark/light mode, animations and effects, languages).

On first launch Ping creates `%APPDATA%\ping.desktop\config.json`; the file is re-read on every request, so most edits apply without a restart (hotkey edits in the file require one). API keys are kept only in secure storage, sent only to their own provider or search API, and redacted from errors; legacy plaintext keys are migrated automatically. The model catalog cache lives in `%APPDATA%\ping.desktop\models-cache.json`.

Custom languages are JSONC files in `%APPDATA%\ping.desktop\languages`. Use **Settings → Interface** to drag-and-drop files, create templates, fork built-in languages (built-in languages are read-only), edit user files and see warnings. Accepted files are validated and rendered as plain text only. Interface themes are built in: pick an accent color and appearance mode in **Settings → Interface**.

Environment variables: `OPENROUTER_API_KEY` and `PING_MODEL` override the OpenRouter key and active model; `PING_MOCK=1` streams a canned response for UI work without a key.

## Controls

| Action | Control |
| --- | --- |
| Show/hide window | `Ctrl+Space` (configurable `hotkey`) |
| Open window and start voice input | `Ctrl+Shift+Space` (configurable `voice_hotkey`) |
| Send / line break | `Enter` / `Shift+Enter` |
| Stop recording / stop and send | `Space` / `Enter` while dictating |
| Close window | `Esc`, click outside, or the hotkey |
| Collapse to bubble / restore | Small button at the top-left of the chat window / click the bubble, the hotkey or double-click the tray icon |
| Close collapsed window | Hover the bubble and click the slide-out cross button |
| Collapse triggers (link, focus loss) | **Settings → Window & startup** |
| Copy calculator result | `Ctrl+C` with the caret in the field and no selection |
| Attach files, media or take a screenshot | `+` button in the input bar |
| Screenshot screen / selected area (while Ping is focused) | `Ctrl+S` / `Ctrl+Shift+S` by default (configurable in **Settings → Input & shortcuts**) |
| Paste attachment | `Ctrl+V` in the input field |
| Quick settings (provider, model, reasoning, search, calculator, voice) | Sliders button in the input bar |
| Open settings / search settings | Tray icon → **Settings** / `Ctrl+F` |
| Run the setup wizard again | **Settings → Other → Setup wizard** |
| Change hotkeys, screenshot hotkeys or voice input | **Settings → Input & shortcuts** |
| Configure automatic context and app lists | **Settings → Automatic context** |
| Change window size (collapsed/expanded width and maximum height) | **Settings → Interface** |
| Change animation level and effects | **Settings → Interface** |
| Change theme color or dark/light mode | **Settings → Interface** |
| Change screen, position, close protection or collapse triggers | **Settings → Window & startup** |
| Toggle autostart | **Settings → Window & startup** or tray → **Autostart** |

## Notes

- **Accidental close protection** (default level 3): the first close attempt shows a **"Repeat the action to close"** toast; repeat during the toast to force close. It can protect while typing/dictating (2), during generation (3), or while an answer is shown (4); level 1 turns it off.
- **Fullscreen games:** exclusive-fullscreen games may flicker when Ping is invoked over them because Ping is always-on-top. Run the game in Windowed or Borderless Windowed mode to avoid it.
- **If something fails:** a message that could not be sent (for example, with no API key) keeps the typed text and attachments in the input bar; a corrupted `config.json` is backed up as `config.json.corrupt-…` and Ping starts with defaults; if the global hotkey is already taken by another app, Ping tells you on first open.
- **Not implemented yet:** audio recording as an attachment (attaching existing audio works) and optional local conversation saving (history is never saved now).
- **Platforms:** Windows only for now; macOS/Linux support is dropped until the project gains popularity.

## Developing the UI without a key

```powershell
$env:PING_MOCK="1"; npm run dev
```

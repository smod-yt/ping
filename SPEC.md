# SPEC.md — Ping

Product specification and technical contracts. Source of truth for behavior; visual details — in `DESIGN_SYSTEM.md`, user instructions — in `README.md`.

## 1. Purpose

A lightweight desktop assistant (primary target — Windows; cross-platform support is a planned direction): the user invokes the window with a global hotkey, asks a question by text or voice, and receives a streaming response from a model via OpenRouter. Within a session the dialogue can continue with follow-up questions. The window is compact, grows upward as the answer streams, and hides on `Esc` or focus loss (with confirmation while there is a draft, voice input, or a running generation).

Principles:

- minimal CPU/RAM consumption in the background;
- ephemerality by default: chat history is not saved between sessions; optional local saving is planned only as an explicit user action, off by default;
- a single Tauri binary, frontend without a bundler;
- lightweight visuals by default: no heavy animations or backdrop blur in the default look; animation amount and visual effects will be adjustable in planned settings (including turning animations off).

## 2. Scope

Included in the product:

- global hotkey to show/hide the window (default `Ctrl+Space`);
- text input, send on `Enter`, line break on `Shift+Enter`;
- local evaluation of arithmetic expressions with an inline result in the input field (never sent to the model);
- OpenRouter response streaming (SSE), rendering Markdown (GFM), syntax highlighting with language detection for code blocks, and a "Reasoning" block for reasoning models;
- copying the full answer and code blocks to the clipboard;
- follow-up within a single session: the entire conversation is sent in the request;
- generation cancellation, window closing on `Esc`/click outside (with confirmation for unsaved draft/voice/generation), show/hide animations;
- tray with "Settings", "Autostart" and "Quit" items;
- settings window with search (focused by `Ctrl+F`) and categories sidebar: "Окно и экран", "Ввод", "Внешний вид", "Локализация", "Провайдеры и модели"; implemented sections: window screen/position, input hotkey/calculator/voice input, voice input language; other categories are placeholders for now;
- voice input via the Web Speech API (if WebView2 supports it, otherwise the button is hidden), with the recognition language configured in settings;
- config at `%APPDATA%\ping.desktop\config.json`, re-read on every request (except `hotkey`);
- `PING_MOCK=1` mode for developing the UI without a key.

Planned for future updates (not implemented yet, do not treat as existing):

- `+` menu and attachments: files, photos, video, audio, documents, and screenshots (full screen or a selected area) sent to the model through the configured provider API.
- audio recording as an attachment (distinct from voice dictation via the Web Speech API).
- settings inside the existing settings window: window screen/position (primary, active, under cursor, manual; center, above/below center, corners), UI customization (fonts, colors, sizes), animation amount (more / less / none), visual effects (smooth appearance/disappearance, blur, etc.), localization language, provider/API configuration.
- localization through JSON files: each file stores a language code (e.g. `"En-en"` / `"Ru-ru"`), a language name (`"English"` / `"Русский"`), and translations as key-value pairs; currently UI text and errors are Russian-only.
- integration with third-party APIs besides OpenRouter (OpenAI, Anthropic/Claude, OpenCode, etc.); currently only OpenRouter is supported.
- optional local conversation saving: a separate button, off by default — nothing is saved anywhere unless the user explicitly saves the dialogue.
- cross-platform support (macOS/Linux); Windows remains the primary target.

Not included (not yet implemented, do not treat as existing):

- images in Markdown;
- automated tests, linter, CI.

## 3. Architecture and files

- `src-tauri/src/lib.rs` — Tauri app: commands, events, window, tray, config, OpenRouter HTTP/SSE client, mock stream.
- `src/main.js` — session state, DOM, stream rendering, Markdown, voice input, handling Tauri events.
- `src/index.html`, `src/styles.css` — markup and styles.
- `src/toast.html`, `src/toast.js` — separate transparent click-through notification window (`toast`), shown above the main window.
- `src/settings.html`, `src/settings.js`, `src/settings.css` — separate settings window (`settings`): category sidebar, search, category description placeholder; no settings controls yet.
- `src/vendor/marked.umd.js`, `src/vendor/purify.min.js`, `src/vendor/highlight.min.js` — vendored libraries, not edited.
- `src-tauri/tauri.conf.json` — 640 px window, no decorations, `alwaysOnTop`, `skipTaskbar`, `visible: false`, CSP.
- `src-tauri/capabilities/default.json` — frontend permissions for `main`, `toast` and `settings` windows (including `core:window:allow-close` and `core:window:allow-start-dragging` for the settings window).

Request flow: JS `invoke('ask', { messages })` → Rust `ask` → `stream_chat` (or `mock_stream`) → `ping:*` events → JS updates the DOM and window height.

Future-update constraints:

- providers: OpenRouter is currently the only provider (`stream_chat`); when adding another API, keep request building and response/SSE parsing isolated per provider, and keep messages in OpenAI-compatible `role`/`content` form (attachments map to content parts).
- config: new settings fields are planned; when adding them, keep existing `config.json` files readable (missing fields fall back to defaults) and re-read changes on the next request like the current config.
- localization: planned as JSON dictionaries in `src/` with language code, language name, and key-value translations; new UI strings should remain easy to move into dictionaries.
- UI customization: colors and fonts already live in CSS variables; runtime theming and animation/effects settings are planned on top of them.
- cross-platform: Tauri v2; OS-specific code stays behind `#[cfg(...)]` with a non-Windows fallback (see the toast window).

## 4. Contracts

### Tauri commands (JS → Rust)

- `ask(messages: {role, content}[])` — starts a new generation; the previous one becomes stale. Returns `Ok(())` immediately; the result arrives via events. Config/network/API errors arrive via the `ping:error` event.
- `cancel()` — cancels the current generation (increments the token).
- `hide_window()` — force-closes: starts the closing animation with a token and a fallback hide after 400 ms (used when closure is confirmed or not protected).
- `finish_hide(token)` — confirms the animation finished and hides the window if the token is current.
- `get_settings()` — returns current settings: hotkey, screen, monitor, position, calculator, voice input and voice input language, version.
- `set_input(calculator: boolean, voice_input: boolean, voice_language: string)` — saves input settings (including the BCP 47 voice language code; empty means system language) and emits `ping:settings`.
- `set_listening(on: boolean)` — don't close the window on focus loss during voice input.
- `set_protected(on: boolean)` — closing requires confirmation (typed non-math draft, active voice input, or running generation); focus loss and the hotkey then emit `ping:confirm` instead of closing.
- `set_height(height: number)` — changes the window height while keeping the bottom edge in place; clamped from `56 px` to `72%` of the monitor height.
- `show_toast()` — positions the separate `toast` window centered directly above the main window (top edge) and animates the notification in; the main window height does not change.
- `hide_toast()` — animates the notification out. The `toast` window itself is shown/hidden together with the main window (so showing it never steals focus from the input).

### Events (Rust → JS)

- `ping:chunk(string)` — next fragment of the response.
- `ping:reasoning(string)` — fragment of a reasoning model's reasoning.
- `ping:status(string)` — waiting status ("Model is thinking…" after 4 s without tokens).
- `ping:done` — generation finished (successfully or after an error).
- `ping:error(string)` — error text for the user.
- `ping:reset` — session reset when the window is shown.
- `ping:confirm` — close was requested (focus loss or hotkey) while protected; JS shows the repeat-action toast and closes on the repeated action. On focus loss Rust re-focuses the window so the next outside click fires `Focused(false)` again.
- `ping:closing(token)` — start of the closing animation.
- `toast:show` / `toast:hide` — sent to the `toast` window to play the notification animation.

JS also calls `plugin:opener|open_url` for external links.

### Config

The file `%APPDATA%\ping.desktop\config.json` is created on first launch:

```json
{
  "api_key": "",
  "model": "",
  "hotkey": "Ctrl+Space",
  "system_prompt": "You are Ping, a concise desktop assistant...",
  "voice_language": ""
}
```

- `OPENROUTER_API_KEY` and `PING_MODEL` override the corresponding fields.
- `hotkey` is read only at startup; an invalid value falls back to `Ctrl+Space`.
- If `system_prompt` is empty — it is not sent.
- `voice_language` is the speech recognition language as a BCP 47 code (e.g. `ru-RU`, `en-US`); an empty value (default) uses `navigator.language` from WebView2 (normally the Windows interface language), falling back to `ru-RU`. The setting is optional so existing config files remain valid.
- `PING_MOCK` (any value) enables `mock_stream` instead of OpenRouter.
- Fields planned for future updates (UI localization language, fonts/colors, animation/effects level, provider and its keys, etc.) are not in the config yet; when added, they must be optional with defaults so existing config files remain valid.

## 5. Behavior and states

- Startup: window hidden, app lives in the tray, global hotkey registered. Tray: "Настройки", "Autostart" with a text checkmark `✓`, and "Quit".
- Settings window: opened (or focused if already open) from the tray "Настройки" item as a separate frameless centered 820×560 window built lazily; closes with `×` or `Esc`. Top bar has a draggable title and search field (`Ctrl+F` focuses it). Left sidebar has categories: "Окно и экран" (screen choice + window position), "Ввод" (hotkey, calculator, voice input), "Внешний вид" (colors, sizes, fonts), "Локализация" (voice input language: searchable list of popular and additional languages, placeholder for UI localization), "Провайдеры и модели". Search filters categories and individual settings by title, description and keywords and shows "Ничего не найдено" when nothing matches. Implemented categories show their controls; unimplemented ones show a placeholder.
- Opening: horizontally centered, bottom edge at ~78% of the primary monitor height; session reset, focus in the input field.
- Input: placeholder "What do you want to ask?", after the first message — "Clarify details...". The send button turns into "stop" during generation and calls `cancel()`.
- Calculator: if the whole input is a valid arithmetic expression (`+ - * / % ^ **`, parentheses, unary signs, decimal `.` or `,`), the result is evaluated locally and shown in the input field in `--accent-solid` right after the expression (` = N`); pressing `Enter`/send does not send such input to the model. Plain numbers and invalid expressions are treated as normal text. With the input focused and no selection, `Ctrl+C` copies the result and the window stays open; with a selection, normal copying applies.
- Response: user message — a `#161412` card; response — no bubble, on the canvas background; during generation an orange ping indicator is visible. Window height grows upward with content, internal scroll when the limit is exceeded.
- Reasoning: streamed into a collapsible "Reasoning" block under the answer (collapsed by default, stays in the chat after completion); while the model is thinking — the "Думает…" heading with shimmer.
- Completion: the answer is rendered as GFM (`marked`, `breaks: true`) and sanitized by `DOMPurify` (`img` and the `style` attribute are forbidden). Links open in the system browser only for `http:`, `https:`, `mailto:`.
- Code blocks: each block is one card with a top panel (language name on the left, "Копировать" button on the right) and highlighted code below. The language comes from the fence info string; for unlabeled blocks it is detected automatically (`highlight.js`), showing "Текст" when detection fails. Highlighted HTML is sanitized by `DOMPurify`. A copy button under a completed answer copies its raw Markdown text; copy buttons briefly show "Скопировано".
- Errors: shown as text in the content area; silence timeout — 90 s; empty response — error; non-SSE 200 response from OpenRouter with a JSON error — error.
- Closing: `Esc`, click outside (focus loss), pressing the hotkey again. Cancels generation; during voice input, focus loss does not close the window. While protected — non-empty draft that is not a valid arithmetic expression, active voice input, or a running generation — the first close attempt does not close: a toast `Повторите действие, чтобы закрыть` animates in a separate transparent, click-through, non-focusable always-on-top window centered directly above the main window for 2.5 s (the main window height does not change), and repeating any close action during that time (second `Esc`, second click outside, hotkey again) force-closes; the toast follows the main window's top edge if the answer grows upward. After focus loss while protected the window returns focus to itself so the next outside click fires focus loss again. The toast hides and arming resets when typing, sending, starting/stopping voice, resetting, closing, or when the session stops being protected. A draft that is a valid math expression and idle state close without confirmation.
- Voice: Web Speech API, `interimResults`, language from `voice_language` or, when empty, `navigator.language` (fallback `ru-RU`); `Space` stops recording, `Enter` stops and sends; sending or hiding the window stops recording; if the API is unavailable the button is hidden.
- Stream: events from a stale generation are ignored/not sent; cancellation must not result in rendering an old response.

## 6. Security and data

- The API key is stored only in the local config/environment variable and is sent only to the configured provider endpoint (currently only `https://openrouter.ai`); with multi-provider support each key goes only to its own provider. It never appears in logs or the repository.
- The CSP from `tauri.conf.json` is not weakened; network requests to OpenRouter are made by Rust, not the webview.
- The model's response HTML always passes through `DOMPurify`; external links — only via `opener` with scheme validation.
- Conversation history lives only in JS session memory and is reset each time the window is shown.
- Build artifacts, `node_modules`, `src-tauri/target`, `src-tauri/gen` are not committed.

## 7. UI / design

Color tokens, Liquid Glass highlights, typography, radii, component states, and the brand mark are described in `DESIGN_SYSTEM.md`. Any new interface elements use its tokens and do not add heavy blur/shaders by default; heavy visual effects are allowed only as an optional, user-disableable setting.

## 8. Definition of done for a change

- Scenarios from section 5 are not broken; new behavior is reproducible.
- Command/event/config contracts are synchronized between Rust, JS, and this file.
- Cancellation and errors do not leave the UI in a hung state and do not show a stale stream.
- Rust passes `cargo check`, JS — `node --check`; UI behavior is verified in `PING_MOCK=1` where possible.
- The app is launched and checked during development; after the change, `npm run build` succeeds and the release binary starts without crashing.
- The change does not expand dependencies or add unrequested features.
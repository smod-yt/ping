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
- tray with localized "Settings", "Autostart" and "Quit" items;
- settings window with search (focused by `Ctrl+F`) and categories sidebar: "Окно и экран", "Ввод", "Запуск", "Внешний вид", "Локализация", "Провайдеры и модели"; implemented sections: window screen/position/close protection, input hotkey/calculator/voice input, autostart, appearance (themes), interface and voice localization; providers are placeholders for now;
- interface themes: built-in JSONC themes in `src/themes/` (Dark, Light, Ocean Dark/Light, Violet Dark/Light, Amber Dark/Light, Mono Dark/Light) plus the editable built-in Custom theme stored as `custom.json` in `%APPDATA%\ping.desktop\themes`; user JSONC themes in the same folder with drag-and-drop import, replacing by file name confirmation, editing, forking, deletion with confirmation, a generated theme template, localized built-in theme names, contrast/missing-field warnings, and a live theme editor for Custom and user themes;
- voice input via the Web Speech API (if WebView2 supports it, otherwise the button is hidden), with the recognition language configured in settings;
- interface localization: built-in Russian and English JSONC dictionaries in `src/locales/` (not files in the languages folder), user JSONC files in `%APPDATA%\ping.desktop\languages` with drag-and-drop import, replacing by file name confirmation, editing, forking, deletion with confirmation, a generated translation template with all current keys prefilled from the default language, fallback to built-in English for missing/empty keys, incomplete-translation warnings with an expandable missing-key list; system language by default, English fallback;
- config at `%APPDATA%\ping.desktop\config.json`, re-read on every request (except `hotkey`);
- `PING_MOCK=1` mode for developing the UI without a key.

Planned for future updates (not implemented yet, do not treat as existing):

- `+` menu and attachments: files, photos, video, audio, documents, and screenshots (full screen or a selected area) sent to the model through the configured provider API.
- audio recording as an attachment (distinct from voice dictation via the Web Speech API).
- settings inside the existing settings window: animation amount (more / less / none), visual effects (smooth appearance/disappearance, blur, etc.), provider/API configuration.
- integration with third-party APIs besides OpenRouter (OpenAI, Anthropic/Claude, OpenCode, etc.); currently only OpenRouter is supported.
- optional local conversation saving: a separate button, off by default — nothing is saved anywhere unless the user explicitly saves the dialogue.
- cross-platform support (macOS/Linux); Windows remains the primary target.

Not included (not yet implemented, do not treat as existing):

- images in Markdown;
- automated tests, linter, CI.

## 3. Architecture and files

- `src-tauri/src/lib.rs` — Tauri app: commands, events, window, tray, config, OpenRouter HTTP/SSE client, mock stream, localization storage/validation/fork/template/editor integration, theme storage/validation/fork/template/editor integration.
- `src/i18n.js` — shared frontend dictionary loader (`I18n.load`, `I18n.apply`, `I18n.t`).
- `src/locales/en-US.json`, `src/locales/ru-RU.json` — built-in JSONC dictionaries (language code, native name, grouped `strings`); embedded in Rust via `include_str!`, never copied to the user languages folder.
- `src/themes/*.json` — built-in JSONC themes (`dark`, `light`, `ocean-dark`, `ocean-light`, `violet-dark`, `violet-light`, `amber-dark`, `amber-light`, `mono-dark`, `mono-light`); embedded in Rust via `include_str!`; built-in display names are localized through `settings.theme.builtin_*` keys.
- `src/theme.js` — shared frontend theme applier (`Theme.load`, `Theme.apply`): CSS color/font/spacing variables, accent gradient/glow/contrast color and light/dark color scheme.
- `src/main.js` — session state, DOM, stream rendering, Markdown, voice input, handling Tauri events, localized UI.
- `src/index.html`, `src/styles.css` — markup and styles.
- `src/toast.html`, `src/toast.js` — separate transparent click-through notification window (`toast`), shown above the main window.
- `src/settings.html`, `src/settings.js`, `src/settings.css` — separate settings window (`settings`): category sidebar, search, all implemented settings sections.
- `src/vendor/marked.umd.js`, `src/vendor/purify.min.js`, `src/vendor/highlight.min.js` — vendored libraries, not edited.
- `src-tauri/tauri.conf.json` — 640 px window, no decorations, `alwaysOnTop`, `skipTaskbar`, `visible: false`, CSP.
- `src-tauri/capabilities/default.json` — frontend permissions for `main`, `toast` and `settings` windows (including `core:window:allow-close` and `core:window:allow-start-dragging` for the settings window).

Request flow: JS `invoke('ask', { messages })` → Rust `ask` → `stream_chat` (or `mock_stream`) → `ping:*` events → JS updates the DOM and window height.

Future-update constraints:

- providers: OpenRouter is currently the only provider (`stream_chat`); when adding another API, keep request building and response/SSE parsing isolated per provider, and keep messages in OpenAI-compatible `role`/`content` form (attachments map to content parts).
- config: new settings fields are planned; when adding them, keep existing `config.json` files readable (missing fields fall back to defaults) and re-read changes on the next request like the current config.
- localization: built-in JSONC dictionaries in `src/locales/` and user JSONC files in `%APPDATA%\ping.desktop\languages`. Each file has required top-level `code`, `name` and `strings`; `strings` may be flat dotted keys or nested groups, supports `//` and `/* */` comments, trailing commas and empty/unknown keys. New UI strings must be added to both built-in locales (`en-US` and `ru-RU`) with English and Russian values, keep both key sets identical, and are picked up automatically by the generated template (derived from built-in `en-US` keys/values prefilled as defaults). Missing or empty keys fall back to built-in English. Translation values are rendered only through `textContent`/attributes and sanitized (HTML/script markup stripped) on read, so hand-edited files remain safe. Language identity is the file name (ID) inside the languages folder, not `code`: duplicate `code` values are allowed for variants; built-in IDs are `builtin:ru-RU` and `builtin:en-US`. File operations are serialized under a mutex, paths are kept inside the languages folder with safe single-component IDs, and writes are atomic (temp file + replace).
- themes: built-in JSONC themes live in `src/themes/`, are embedded via `include_str!` and listed in `BUILTIN_THEME_FILES`; the editable built-in Custom theme is stored as `%APPDATA%\ping.desktop\themes\custom.json`, and user themes are JSONC files in the same folder with filename IDs (single safe component; `custom` reserved). Each theme file has a required `name` and optional sections `colors`, `fonts`, `window` and `spacing`; missing fields fall back to the default built-in dark theme, unknown fields are ignored, only hex colors (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`) and safe plain font names are accepted, and validation rejects wrong types, invalid values and oversized files (>256 KiB). Built-in themes are read-only and can only be forked, except Custom which can be edited; deleting the selected user theme resets the selection to the default dark theme. Built-in theme names are localized through `settings.theme.builtin_*` keys in both built-in locales (IDs are `builtin:<slug>`; legacy bare `dark`, `light`, `custom` and built-in slugs are still accepted), use common system fonts (Segoe UI for UI, Consolas for code), keep code background equal to the main background on light themes, and set `accent_contrast` to a light value on dark themes and a dark value on light themes. UI elements must use the existing CSS color tokens from `DESIGN_SYSTEM.md`; if a new or changed element genuinely needs its own unique color not covered by an existing token, add that color key to ALL built-in themes in `src/themes/` with suitable dark and light values, and to `THEME_COLOR_KEYS`/`ThemeColors`/theme resolution in Rust and to `COLOR_VARS`/`THEME_COLOR_KEYS`/editor fields and token labels in both built-in locales in the same change; keep the color key set identical across all built-in themes. The theme template and serialized theme JSON are generated from the default built-in dark theme keys/values, so new color keys automatically appear in the template and editor. Theme colors are applied as CSS variables; accent controls use the `accent_contrast` token for icons/text (including the microphone button), glow is derived from `accent_solid`, and switching between light and dark schemes transitions colors smoothly (respecting reduced motion).
- UI effects: animation amount and visual effects settings are planned on top of the existing CSS variables.
- cross-platform: Tauri v2; OS-specific code stays behind `#[cfg(...)]` with a non-Windows fallback (see the toast window).

## 4. Contracts

### Tauri commands (JS → Rust)

- `ask(messages: {role, content}[])` — starts a new generation; the previous one becomes stale. Returns `Ok(())` immediately; the result arrives via events. Config/network/API errors arrive via the `ping:error` event.
- `cancel()` — cancels the current generation (increments the token).
- `hide_window()` — force-closes: starts the closing animation with a token and a fallback hide after 400 ms (used when closure is confirmed or not protected).
- `finish_hide(token)` — confirms the animation finished and hides the window if the token is current.
- `get_settings()` — returns current settings: hotkey, screen, monitor, position, calculator, voice input and voice input language, close protection, `ui_language` (normalized language ID or empty for system), `theme` (normalized theme ID or empty for default), autostart, version.
- `set_input(calculator: boolean, voice_input: boolean, voice_language: string)` — saves input settings (including the BCP 47 voice language code; empty means system language) and emits `ping:settings`.
- `list_languages()` — returns languages: `{id, code, name, builtin, missing: string[]}` (built-ins first, then user files sorted by name; `missing` lists canonical keys absent or empty in the file).
- `get_ui_language()` — resolves the effective language (selected ID → system match → built-in English) and returns `{id, code, strings}` with all canonical keys: user values override built-in English, missing/empty keys fall back to English.
- `set_ui_language(id: string)` — validates that the language exists (`builtin:ru-RU` / `builtin:en-US` or a valid user file ID; legacy `ru-RU` / `en-US` accepted), saves `ui_language` (empty = system), refreshes tray labels, emits `ping:settings`; invalid/deleted/corrupted language returns a localized error and leaves config unchanged.
- `language_file_id(filename: string)` — returns the safe language ID derived from a dropped file name (single path component, `.json` stripped, invalid characters replaced, Windows reserved names avoided).
- `add_language(content: string, filename: string, overwrite: boolean)` — parses/validates JSONC (`code`, `name`, `strings` required; missing/unknown keys allowed; sanitizes markup on read), writes the raw file atomically into the languages folder under the filename-derived ID; if a user file with that ID exists and `overwrite` is false returns a localized "already exists" error, otherwise replaces it.
- `delete_language(id: string)` — deletes a user file by ID; built-in IDs are rejected; if the deleted language is selected, resets `ui_language` to empty (system fallback); emits `ping:settings`.
- `fork_language(id: string)` — copies a built-in or user language into a new user file (unique ID `*-fork[-N]`, name `"… fork"`, code `"…-fork"` when valid), preserving existing keys and missing-key state; emits `ping:settings`.
- `create_language_template()` — creates a unique `new-language[-N].json` JSONC file (placeholder `code: "xx-XX"`, `name: "New language"`) containing all current canonical keys grouped as in built-in English, with values prefilled from built-in English so the template is complete and translatable; emits `ping:settings`.
- `edit_language(id: string)` — opens a user language file in the system editor chooser (Windows "Open with" / `openas`), falling back to the default opener on other platforms; built-in IDs are rejected.
- `open_languages_folder()` — opens `%APPDATA%\ping.desktop\languages` (no files are seeded there).
- `list_themes()` — returns themes: `{id, name, builtin, missing: string[], warnings, colors, font_ui, font_code, ui_size, code_size, window, spacing}` (built-ins first, then user files sorted by name; `missing` lists canonical fields absent from the file; `warnings` lists low-contrast/invisible text pairs).
- `get_theme()` — returns the resolved effective theme (`id, name, builtin, colors, fonts, window, spacing, missing, warnings`); preview overrides it while active.
- `set_theme(id: string)` — validates that the theme exists (`builtin:<slug>`, legacy bare built-in names/slugs, `custom`, or a valid user file ID), saves `theme` (empty = default dark), refreshes the cache and emits `ping:settings`; unknown themes return a localized error and leave config unchanged.
- `preview_theme(content: string)` / `discard_theme_preview()` — validates and applies a temporary theme for live editing across windows via `ping:theme`, or drops the preview and returns to the selected theme.
- `save_theme(id, content)`, `add_theme(content, filename, overwrite)`, `delete_theme(id)`, `fork_theme(id)` — validate/sanitize JSONC themes, write user or Custom theme files atomically inside the themes folder, fork built-in/user themes into unique `*-fork[-N]` files (localized built-in name + `" fork"`), emit `ping:settings`; built-in IDs are rejected for edit/delete except Custom for edit.
- `create_theme_template()`, `edit_theme(id)`, `open_themes_folder()`, `theme_file_id(filename)` — create a unique `new-theme[-N].json` template prefilled from the default dark theme (all current color/font/window/spacing keys), open a user/Custom file in the system editor chooser, open the themes folder, or derive a safe theme ID from a dropped filename.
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
- `ping:settings` — settings changed (including the interface language and theme); windows reload settings/dictionary/theme.
- `ping:theme` — theme preview or preview discard changed the effective theme; windows apply the resolved theme immediately.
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
  "voice_language": "",
  "ui_language": "",
  "theme": ""
}
```

- `OPENROUTER_API_KEY` and `PING_MODEL` override the corresponding fields.
- `hotkey` is read only at startup; an invalid value falls back to `Ctrl+Space`.
- If `system_prompt` is empty — it is not sent.
- `voice_language` is the speech recognition language as a BCP 47 code (e.g. `ru-RU`, `en-US`); an empty value (default) uses `navigator.language` from WebView2 (normally the Windows interface language), falling back to `ru-RU`. The setting is optional so existing config files remain valid.
- `ui_language` is the interface language ID: `builtin:ru-RU` / `builtin:en-US` or the user language file name without `.json`; empty (default) uses the system locale, falling back to built-in English. Optional so existing config files remain valid; legacy `ru-RU` / `en-US` values are resolved for compatibility.
- `theme` is the interface theme ID: `builtin:<slug>` for built-in themes (`builtin:dark`, `builtin:light`, `builtin:ocean-dark`, `builtin:ocean-light`, `builtin:violet-dark`, `builtin:violet-light`, `builtin:amber-dark`, `builtin:amber-light`, `builtin:mono-dark`, `builtin:mono-light`, `builtin:custom`) or the user theme file name without `.json`; empty (default) uses the built-in dark theme. Optional so existing config files remain valid; legacy bare `dark` / `light` / `custom` values and built-in slugs are resolved for compatibility.
- `PING_MOCK` (any value) enables `mock_stream` instead of OpenRouter.
- Fields planned for future updates (animation/effects level, provider and its keys, etc.) are not in the config yet; when added, they must be optional with defaults so existing config files remain valid.

## 5. Behavior and states

- Startup: window hidden, app lives in the tray, global hotkey registered. Tray labels are localized: "Настройки"/"Settings", "Autostart" with a text checkmark `✓`, and "Quit"; labels update when the interface language changes.
- Settings window: opened (or focused if already open) from the tray settings item as a separate frameless centered 820×560 window built lazily; closes with `×` or `Esc`. Top bar has a draggable title and search field (`Ctrl+F` focuses it). Left sidebar has localized categories: "Окно и экран" (screen choice + window position + close protection), "Ввод" (hotkey, calculator, voice input), "Запуск" (autostart), "Внешний вид" (themes and live theme editor), "Локализация" (interface language and files first, then voice input language with a searchable dropdown list of popular and additional languages), "Провайдеры и модели" (placeholder). Search filters categories and individual settings by localized title, description and keywords and shows a localized "Nothing found"/"Ничего не найдено" when nothing matches. Implemented categories show their controls; unimplemented ones show a localized placeholder.
- Interface localization UI: languages list is scrollable with a system-language option and built-in badge; each language has an actions menu (`Изменить` for user files, `Форкнуть`, `Удалить` for user files with a confirmation modal). Drag-and-drop accepts JSONC files (HTML5 file drop enabled by disabling Tauri's internal drag-drop handler in the settings window); a file whose derived ID matches an existing user file asks for replacement confirmation, a different file name with the same code is added as a separate variant. User files with missing/empty keys show a yellow warning icon with a short summary and a collapsible scrollable list of missing keys; selecting, replacing, adding, forking, templating, or deleting a language re-validates via Rust, reloads the effective dictionary, re-renders the settings window and updates other windows/tray through `ping:settings`. Deleting the selected language resets to system/English fallback. The drop area and buttons `Открыть папку с языками` and `Создать шаблон перевода` are localized. Template creation prefills every current key from built-in English. `Изменить` on Windows always opens the system "Open with" chooser (`openas`), where the user can pick an app or check "Always" to remember the choice; to change it later, use `Изменить` again or Windows' default-app settings for `.json`. Non-Windows opens the default editor.
- Interface themes UI: themes list is scrollable with built-in badges and localized built-in names; each theme has an actions menu (`Изменить` for Custom/user themes, `Форкнуть`, `Удалить` for user themes with confirmation). Drag-and-drop accepts theme JSONC files with replacement confirmation by file ID; themes with missing fields or low-contrast/invisible text pairs show a yellow warning icon with an expandable list. Selecting a theme previews it in all windows, persists `theme`, and re-renders through `ping:settings`; Custom and user themes can be edited live below the list (color pickers/hex fields, fonts, window sizes, spacing) with Save/Discard and unsaved-change prompts, while read-only built-in themes show a hint to fork. Built-in theme names are localized; changing the interface language updates them. Switching between light and dark themes smoothly transitions colors.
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
- Locale files: validation rejects missing required top-level fields, wrong types, invalid codes and oversized files (>512 KiB); translation strings are rendered only as plain text (`textContent`/attributes), and HTML/script/style markup is stripped from locale values on read and use, including hand-edited files. File names/IDs are restricted to a single safe component without separators; all file operations resolve inside the canonical languages folder, reject symlinks/other directories, and ignore unsafe names. Writes (config and locale files) use a temporary file and atomic replace. Language mutations are serialized under a mutex; the template and fork operations use generated safe IDs.
- Theme files: validation accepts only a required plain-text name, hex colors and safe plain font names (no CSS/code), rejects wrong types/invalid values/oversized files (>256 KiB); names are sanitized and rendered as plain text, and unknown keys are ignored. File IDs are restricted to a single safe component inside the canonical themes folder, symlinks/unsafe files are ignored, and writes (including `custom.json`) use a temporary file and atomic replace. Theme mutations are serialized under the same mutex; built-in IDs cannot be deleted or edited (except Custom), and color derivation (glow/contrast) is computed from validated hex values only.
- Conversation history lives only in JS session memory and is reset each time the window is shown.
- Build artifacts, `node_modules`, `src-tauri/target`, `src-tauri/gen` are not committed.

## 7. UI / design

Color tokens, Liquid Glass highlights, typography, radii, component states, and the brand mark are described in `DESIGN_SYSTEM.md`. Any new interface elements use its tokens and do not add heavy blur/shaders by default; heavy visual effects are allowed only as an optional, user-disableable setting.

## 8. Definition of done for a change

- Scenarios from section 5 are not broken; new behavior is reproducible.
- Command/event/config contracts are synchronized between Rust, JS, and this file.
- Cancellation and errors do not leave the UI in a hung state and do not show a stale stream.
- Rust passes `cargo check`, JS — `node --check`; UI behavior is verified in `PING_MOCK=1` where possible.
- New/changed UI strings are added to both built-in locales (`en-US` and `ru-RU`) with English and Russian values, both key sets stay identical, and the generated translation template includes them prefilled from built-in English.
- New/changed UI colors use existing tokens; if a unique color key is added, it exists in all built-in themes in `src/themes/` (dark and light variants adapted for contrast), the Rust/JS key lists, editor fields and both built-in locale files, and appears in the generated theme template; built-in theme display names are localized in both built-in locales and theme contrast warnings are absent on built-in themes.
- The app is launched and checked during development; after the change, `npm run build` succeeds and the release binary starts without crashing.
- The change does not expand dependencies or add unrequested features (the approved JSONC parser `json5` is the documented exception).
# SPEC.md — Ping

Product specification and technical contracts. Source of truth for behavior; visual details — in `DESIGN_SYSTEM.md`, user instructions — in `README.md`.

## 1. Purpose

A lightweight desktop assistant (primary target — Windows; cross-platform support is a planned direction): the user invokes the window with a global hotkey, asks a question by text or voice, and receives a streaming response from the selected provider and model. Within a session the dialogue can continue with follow-up questions. The window is compact, grows upward (or downward for top positions) as the answer streams, and hides on `Esc` or focus loss (with confirmation while protected).

Principles:

- minimal CPU/RAM consumption in the background;
- ephemerality by default: chat history is not saved between sessions; optional local saving is planned only as an explicit user action, off by default;
- a single Tauri binary, frontend without a bundler;
- lightweight visuals by default: no heavy animations or backdrop blur in the default look; animation amount and effects settings are planned;
- API keys stay local and are sent only to their own provider's configured endpoint.

## 2. Scope

Included in the product:

- global hotkey to show/hide the window (default `Ctrl+Space`);
- text input, send on `Enter`, line break on `Shift+Enter`;
- local evaluation of arithmetic expressions with an inline result in the input field (never sent to the model);
- **providers and models**:
  - 17 built-in presets — OpenAI, Anthropic, Google, DeepSeek, OpenRouter, Groq, Together AI, Fireworks AI, Hugging Face, Cerebras, Perplexity, xAI (Grok), Mistral, Cohere, Ollama, LM Studio, vLLM — plus one editable **Custom provider**;
  - per-provider `api_key`, `base_url`, `protocol`, `auth` (`bearer`, `x-api-key`, `custom`), `auth_header` and `extra headers`; local runtimes and the custom provider do not require a key;
  - five protocols: `openai_compat` (`/chat/completions`), `openai_responses` (`/responses`), `anthropic_native` (`/messages`), `gemini_native` (`:streamGenerateContent` / `:generateContent`), `cohere_native` (`/v2/chat`); request and `/models` paths are built from the stored protocol and `base_url`, never guessed from the domain;
  - model catalog: **Load/Reload list** via the provider's models endpoint, cached in `%APPDATA%\ping.desktop\models-cache.json` with raw IDs and any metadata the API returns; **Hide/Show list**, filter, **Add custom model**;
  - user model profiles in `config.json`: `enabled`, `visible`, `alias`, `is_custom`, `reasoning_level`, `overrides`; custom/profile entries survive catalog refreshes; the **Model** selector next to **Provider** in settings lists only enabled models marked visible; hiding or disabling the active model switches to the next visible model or clears the selection; selecting/adding a model makes it visible;
  - capabilities: images (vision input, including photo attachments), files, video, audio, reasoning, web search, streaming, optional context window and max output tokens; manual overrides per field; **Reset overrides**;
  - capability auto-detection switch (on by default): manual override → catalog metadata → model ID heuristics → safe text-only default; when off, only manual overrides and streaming apply and switching models does not rewrite flags;
  - reasoning level per model: `off`, `low`, `medium`, `high`; mapped per protocol (OpenRouter `reasoning.effort`; DeepSeek/compatible `reasoning_effort`; Responses `reasoning.effort` or OpenAI summary, Perplexity top-level `effort`; Anthropic adaptive thinking/output effort for newer models or extended thinking budget for older ones; Gemini `thinkingBudget`/`thinkingLevel`; Cohere `thinking`);
  - validation before sending: provider key where required, selected/enabled model, valid `base_url`; disabling streaming sends a non-streaming request and renders the completed answer at once;
  - backward compatibility with legacy `api_key`/`model` OpenRouter configs and `OPENROUTER_API_KEY` / `PING_MODEL` overrides;
- **web search**:
  - global permission `global_web_search` (off by default), per-model `supports_web_search`, per-request `request_web_search`, and engine choice `web_search_engine`: `auto` (default) | `native` | `parallel` | `exa`; `effective_web_search` is the common gate: global && request && search available (native requires model support; external engines work with any chat model); `resolve_engine`: `native` → native; `parallel`/`exa` → that external engine; `auto` → native when the model supports native search, otherwise first configured external engine (Parallel, then Exa), otherwise native (no search when the model is unsupported);
  - protocol-specific native search only when effective and the resolved engine is native: OpenRouter `plugins: [{id:"web"}]`, DeepSeek `tools: [{type:"deepseek_web_search"}]`, OpenAI/xAI/Perplexity Responses and Anthropic `web_search` tools, Gemini `google_search`, generic `web_search_options` when manually enabled; soft validation warns when the active model cannot search and no external engine applies;
  - external engines: Parallel Search API (`POST https://api.parallel.ai/v1/search`, header `x-api-key`, `search_queries: [query]`, results from `results[].url/title/excerpts`) and Exa Search API (`POST https://api.exa.ai/search`, header `x-api-key`, `query`, `type: "auto"`, `contents.highlights`, results from `results[].url/title/highlights|text`); keys live in `config.json` under `search_keys: { parallel, exa }` and are sent only to their own API; results are added as a leading system context message with numbered sources (title, URL, snippet) and no native search parameters are added to the protocol request;
  - cost warning in settings: some providers charge for web search or make a request more expensive; warning when the selected external engine has no key;
  - chat visuals: a single collapsible search block above the answer that combines the search log and source chips; collapsed by default (body hidden until toggled), header shows the search icon and chevron, shimmers **Searching the web…** while `searchActive` (same 3.6 s shimmer as reasoning, icon rotates) and becomes **Web search** after completion; the body holds the streamed log (`searchLogText`, auto-scrolled, same render cadence as reasoning) followed by the sources section (header "Sources · N", compact chips with title + domain, up to 20, deduplicated, `http`/`https` only), all revealed together on expand; Markdown links inside answers styled as small clickable chips; chips open via the system opener; all state resets per answer and on cancel/error;
- **attachments**: round `+` button on the left of the input bar opens a dropdown menu with **File**, **Photo**, **Video**, **Audio** and a two-button row **Screenshot screen** / **Screenshot selected area**; each entry opens the hidden file input with its own `accept` filter (`image/*`, `video/*`, `audio/*`, or document extensions `.pdf,.txt,.md,.csv,.json,.doc,.docx,.xls,.xlsx,.ppt,.pptx`); the native file dialog and the screenshot overlay never close the main window (a `DialogOpen` guard suppresses focus-loss closing until the window regains focus); previews render above the input row (square 46 px thumbnails for images/video via object URLs, name/size chips for other files), removal and object URL cleanup; limits: 8 files, 10 MB per file, 20 MB total; attachment kinds image/file/audio/video sent as content parts and converted per protocol (`openai_compat`: `image_url`/`input_audio`/`file`/`video_url`; `openai_responses`: `input_image`/`input_file`/`input_audio`; `anthropic_native`: base64 image and PDF `document` blocks; `gemini_native`: `inline_data` with `mime_type`; `cohere_native`: `image_url`); hard validation against resolved capabilities (`image` → `supports_images`, `file` → `supports_files`, `video` → `supports_video`, `audio` → `supports_audio`) and protocol support before any request; history keeps attachments in memory and replaces older heavy ones with a text note when the payload exceeds the budget;
- **screenshots (Windows)**: **Screenshot screen** captures the current monitor via GDI `BitBlt` in Rust, encodes PNG (`png` crate) and adds it as an `image/png` attachment named `screenshot-YYYYMMDD-HHMMSS.png`; **Screenshot selected area** opens a fullscreen transparent overlay window (`screenshot.html`/`screenshot.js`) on the monitor, lets the user drag a rectangle (Esc cancels), sends normalized coordinates to `take_screenshot`, and returns the PNG as a data URL via `ping:screenshot`;
- **quick settings**: round sliders button next to the attach button opens a left-aligned dropdown menu (in-flow card above the input bar, or below it for top-anchored windows) with all items stacked in one column: provider, model (only `enabled && visible`), reasoning level, and switches styled like the settings window for web search, calculator and voice input; saved through `set_active_model`, `update_model`, `set_provider_options` (global web search, chosen option), `set_input`; the main window reads non-secret state via `get_quick_settings` and refreshes on `ping:settings`; only one of the attach/quick menus is open at a time, Esc or a click elsewhere closes them without closing the window;
- response streaming for all five protocols (SSE plus non-streaming fallback), rendering Markdown (GFM), syntax highlighting, reasoning blocks, answer/code copying, follow-up context, cancellation/stale-stream guards;
- settings window with search (`Ctrl+F`) and categories: "Окно и экран", "Ввод", "Запуск", "Внешний вид", "Локализация", "Провайдеры и модели" — all implemented;
- themes, localization, voice input, autostart, tray menu and `PING_MOCK=1` mode as described below.

Planned for future updates (not implemented yet, do not treat as existing):

- Audio recording as an attachment, animation amount and visual-effects settings, optional local conversation saving (explicit action, off by default), cross-platform support (macOS/Linux; screenshots are currently Windows-only).

Not included (not yet implemented, do not treat as existing):

- images in Markdown answers (CSP forbids external images);
- automated UI/e2e tests, linter, CI.

## 3. Architecture and files

- `src-tauri/src/lib.rs` — Tauri app: commands, events, window, tray, config, `ask` command, mock stream, localization storage/validation/fork/template/editor, theme storage/validation/fork/template/editor.
- `src-tauri/src/providers.rs` — provider presets and protocols, provider/model config structs, catalog cache, model capability resolution and heuristics, catalog parsing, provider/model Tauri commands (`get_providers`, `save_provider`, `refresh_provider_models`, `add_custom_model`, `update_model`, `set_active_model`, `set_provider_options`); unit tests under `#[cfg(test)]`.
- `src-tauri/src/search.rs` — search engine choice (`SearchEngine`, `resolve_engine`) and external search clients (`parallel`, `exa`: `external_search`, `SearchResult`), unit tests.
- `src-tauri/src/provider_stream.rs` — building requests and parsing SSE/non-streaming responses per protocol, reasoning level mapping, native web search parameters, external search context injection, attachment validation and per-protocol content-part conversion, source extraction and streamed search log (`SearchState`), streaming events (`ping:chunk`, `ping:reasoning`, `ping:search`, `ping:search_log`, `ping:sources`, `ping:status`), UTF-8-safe SSE line buffering; unit tests under `#[cfg(test)]`.
- `src/i18n.js` — shared frontend localization loader (`I18n.load`, `I18n.apply`, `I18n.t`).
- `src/locales/en-US.json`, `src/locales/ru-RU.json` — built-in JSONC dictionaries (language code, native name, grouped `strings`); embedded in Rust via `include_str!`, never copied to the user languages folder.
- `src/themes/*.json` — built-in JSONC themes (`dark`, `light`, `ocean-dark`, `ocean-light`, `violet-dark`, `violet-light`, `amber-dark`, `amber-light`, `mono-dark`, `mono-light`); embedded via `include_str!`; built-in display names localized through `settings.theme.builtin_*` keys.
- `src/theme.js` — shared theme applier (`Theme.load`, `Theme.apply`): CSS color/font/spacing variables, accent gradient/glow/contrast and color scheme.
- `src/main.js` — session state, DOM, stream rendering, web search block/source chips, Markdown link chips, attachments and dropdown menus, quick settings, voice input, Tauri events, localized UI.
- `src/index.html`, `src/styles.css` — main window markup and styles.
- `src/screenshot.html`, `src/screenshot.js` — fullscreen transparent region-selection overlay for the selected-area screenshot (loads `i18n.js`).
- `src/toast.html`, `src/toast.js` — separate transparent click-through notification window (`toast`).
- `src/settings.html`, `src/settings.js`, `src/settings.css` — settings window: category sidebar, search, all implemented sections including Providers & models.
- `src/vendor/marked.umd.js`, `src/vendor/purify.min.js`, `src/vendor/highlight.min.js` — vendored libraries, not edited.
- `src-tauri/tauri.conf.json` — 640 px window, no decorations, `alwaysOnTop`, `skipTaskbar`, `visible: false`, CSP.
- `src-tauri/capabilities/default.json` — frontend permissions for `main`, `toast` and `settings` windows.
- `%APPDATA%\ping.desktop\config.json` — settings, provider configs/keys and model profiles; `%APPDATA%\ping.desktop\models-cache.json` — cached provider catalogs.

Request flow: JS `invoke('ask', { messages, requestWebSearch? })` → Rust `ask` → `providers::prepare_plan` (validates config, resolves capabilities and search engine, builds headers and URLs) → `provider_stream::stream_chat` (validates attachments, optionally runs external search, builds the request; or `mock_stream` with `PING_MOCK`) → `ping:*` events → JS updates the DOM and window height. A message `content` is either a string or an array of parts: `{type:"text", text}`, `{type:"image"|"file"|"audio"|"video", mime, name, data}` where `data` is a base64 data URL.

Future-update constraints:

- providers: keep request building and response/SSE parsing isolated per protocol in `provider_stream.rs` and add presets in `PRESETS` in `providers.rs`; messages use `role`/`content` where `content` is a string or an array of attachment/text parts mapped to protocol content parts in `provider_stream.rs`. Never infer the protocol from the domain: protocol + `base_url` are stored.
- search engines: `web_search_engine` (`auto` | `native` | `parallel` | `exa`, default `auto`) and `search_keys: { parallel, exa }` are optional config fields; keep `effective_web_search` as the gate. External engines call their Search API from Rust with their own stored key, inject numbered results as context and emit the same `ping:search`/`ping:search_log`/`ping:sources` events. External search keys must never be sent anywhere except their own API and are returned only to the settings window (`get_providers`), never to `get_quick_settings`.
- search activity: `SearchState::log` emits `ping:search_log` chunks; the frontend renders a single collapsible block modeled on the reasoning block that contains both the streamed log and the source chips (collapsed by default, rAF render cadence, 3.6 s shimmer header while searching, preserved after completion). Keep `ping:search {active:false}` before first content and on finish/error/timeout.
- attachments and quick settings: keep the 36 px round controls on the left side of the input bar and the dropdown cards per `DESIGN_SYSTEM.md`; file pickers and the screenshot overlay set `DialogOpen` so losing focus does not close the main window. Attachments are validated against resolved model capabilities and protocol support before sending (hard error) and mapped per protocol; images/video get square object-URL previews (CSP allows `blob:` only in `img-src`/`media-src`), other files get name chips; object URLs are revoked on removal/reset. Screenshots run from Rust (Windows GDI + PNG, no external files) and arrive as an `image/png` data URL; overlay coordinates are normalized to the monitor. `get_quick_settings` must return only non-secret provider/model data (id/name/category/protocol, model id/alias/enabled/visible/reasoning_level/capabilities) plus calculator/voice/search flags — no `api_key`, `base_url` or `headers` — and settings changes reuse `set_active_model`, `update_model`, `set_provider_options` (web search is global), `set_input`; the main window refreshes on `ping:settings`.
- photo generation was removed: `supports_photo` is gone from capabilities/overrides/catalog parsing/heuristics/UI/locales; old configs and `models-cache.json` containing `supports_photo` still deserialize (unknown fields ignored — do not add `deny_unknown_fields`); image/photo attachments remain input and are gated by `supports_images`.
- config: new settings fields remain optional with defaults so existing `config.json` files stay readable and are re-read on the next request like the current config. Unknown fields in provider/model overrides are ignored on deserialization.
- localization: built-in JSONC dictionaries in `src/locales/` and user JSONC files in `%APPDATA%\ping.desktop\languages`. Each file has required top-level `code`, `name` and `strings`; `strings` may be flat dotted keys or nested groups, supports `//` and `/* */` comments, trailing commas and empty/unknown keys. New/changed UI strings must be added to both built-in locales with English and Russian values, keeping key sets identical, and are picked up automatically by the generated template (derived from built-in `en-US`). Missing/empty keys fall back to built-in English. Translation values are rendered only through `textContent`/attributes and sanitized on read. Language IDs are file names inside the languages folder; built-in IDs are `builtin:ru-RU` and `builtin:en-US`. File operations are serialized under a mutex, IDs are safe single components, writes are atomic.
- themes: built-in JSONC themes in `src/themes/`, embedded and listed in `BUILTIN_THEME_FILES`; editable built-in Custom theme in `%APPDATA%\ping.desktop\themes\custom.json`; user themes are JSONC files in the same folder (filename IDs, `custom` reserved). Each theme has required `name` and optional `colors`, `fonts`, `window`, `spacing`; missing fields fall back to default Dark; only hex colors and safe plain font names are accepted, files >256 KiB rejected. Built-in themes are read-only except Custom. Deleting the selected user theme resets to default Dark. Built-in theme names are localized; UI uses existing CSS color tokens, and any new unique color key must be added to all built-in themes, Rust/JS key lists, editor fields and both locales in the same change. Code background equals main background on light themes; `accent_contrast` is light on dark themes and dark on light themes. Theme template/editor derive from default Dark.
- UI effects (planned): animation amount and visual-effects settings on top of existing CSS variables; respect `prefers-reduced-motion`.
- cross-platform (planned): Tauri v2; OS-specific code stays behind `#[cfg(...)]` with a non-Windows fallback.

## 4. Contracts

### Tauri commands (JS → Rust)

Existing window/input/localization/theme commands remain as before:

- `ask(messages: {role, content}[], request_web_search?: boolean)` — `content` is a string or an array of parts (`text`, `image`, `file`, `audio`, `video` with `mime`, `name`, `data` as a base64 data URL); validates the active provider/model (key, enabled model, valid base URL, capabilities) and starts a new generation; previous generation becomes stale; returns `Ok(())` immediately. Result arrives via events. `request_web_search` defaults to `true` (effective search still requires global permission and search availability). Attachments are validated against resolved capabilities and protocol support before the request and fail with a localized error when unsupported.
- `cancel()`, `hide_window()`, `finish_hide(token)`, `set_listening(on)`, `set_protected(on)`, `set_height(height, expanded)`, `show_toast()`, `hide_toast()`.
- `get_settings()` — hotkey, screen, monitor, position, calculator, voice input/language, close protection, `ui_language`, `theme`, autostart, version.
- `set_input(calculator, voice_input, voice_language)`, `set_close_protection(level)`, `set_placement(screen, monitor, position)`, `list_monitors()`, `set_hotkey(hotkey)`, `suspend_hotkey()`, `restore_hotkey()`, `set_autostart(enabled)`.
- language commands: `list_languages`, `get_ui_language`, `set_ui_language(id)`, `language_file_id(filename)`, `add_language(content, filename, overwrite)`, `delete_language(id)`, `fork_language(id)`, `create_language_template()`, `edit_language(id)`, `open_languages_folder()`.
- theme commands: `list_themes`, `get_theme`, `set_theme(id)`, `preview_theme(content)`, `discard_theme_preview()`, `save_theme(id, content)`, `theme_file_id(filename)`, `add_theme(content, filename, overwrite)`, `delete_theme(id)`, `fork_theme(id)`, `create_theme_template()`, `edit_theme(id)`, `open_themes_folder()`.

Provider/model commands:

- `get_providers()` — returns `{ active_provider, active_model, global_web_search, auto_detect, effective_web_search, web_search_engine, search_keys: { parallel, exa }, providers }`. Each provider: `{ id, name, category, builtin, protocol, base_url, default_base_url, auth, auth_header, headers, api_key, requires_key, catalog_updated_at, models }`; each model: `{ id, alias, catalog_name, enabled, visible, is_custom, in_catalog, reasoning_level, overrides, capabilities }`. Only enabled+visible models are intended for the active-model selector; the active model is always shown as visible; a legacy virtual model entry is synthesized when top-level `model` is active but has no profile/catalog entry. Provider and search API keys are returned only to the trusted settings window for editing.
- `set_search_options(engine, parallel_key?, exa_key?)` — validates `engine` (`auto` | `native` | `parallel` | `exa`), updates the engine and any provided search keys (trimmed; `null`/omitted keeps the current key), saves config, emits `ping:settings`, returns the new provider state.
- `set_dialog_open(on)` — marks that a native file picker or the screenshot overlay is active; the main window ignores `Focused(false)` while set.
- `open_screenshot_overlay()` — creates the fullscreen transparent `screenshot` window on the active monitor and sets the dialog guard; `cancel_screenshot()` closes it, clears the guard and focuses the main window; `take_screenshot(region?: { x, y, width, height })` captures the calling window's monitor (or the normalized region of it) to PNG, emits `ping:screenshot` with the `data:image/png;base64,...` URL to the main window, closes the overlay and focuses main; errors return a localized message.
- `get_quick_settings()` — non-secret snapshot for the main window: `{ active_provider, active_model, global_web_search, auto_detect, web_search_engine, calculator, voice_input, voice_language, providers: [{ id, name, category, protocol, models: [{ id, alias, catalog_name, enabled, visible, reasoning_level, capabilities }] }] }`. Never includes `api_key`, `base_url` or `headers`.
- `save_provider(provider_id, api_key?, base_url?, protocol?, auth?, auth_header?, headers?)` — validates and stores provider settings; validates URL (`http`/`https`, no query/fragment), auth kind, custom header names/values; rejects unsafe hop-by-hop headers; for built-ins protocol/auth are preset-fixed while `base_url` may be overridden (empty resets to default); custom provider requires a non-empty valid `base_url` and accepts any of five protocols; removes the cached catalog when the effective endpoint or protocol changes; syncs legacy OpenRouter `api_key`; emits `ping:settings`; returns new state.
- `refresh_provider_models(provider_id)` — calls the provider's models endpoint with its auth/headers (45 s timeout), parses provider-specific catalog shapes (OpenAI-style/Anthropic `data`, Gemini `models`, Cohere `models`), skips obvious non-chat entries, caches raw IDs/metadata in `models-cache.json`, emits `ping:settings`, returns new state. Errors leave the cache untouched.
- `add_custom_model(provider_id, model_id, alias?)` — validates ID (no whitespace/control chars, ≤200 chars) and alias (≤120 chars); creates/updates a profile with `enabled=true`, `visible=true`, `is_custom=true` when not in catalog; does not change the active model; emits `ping:settings`.
- `update_model(provider_id, model_id, update)` — `update` is `{ enabled?, visible?, alias?, reasoning_level?, set_overrides?, clear_overrides?, reset_overrides? }`; validates alias/level/limits (positive integers ≤100,000,000), merges/clears overrides, allows creating a profile for the active/legacy model; disabling or hiding the active model switches to the next enabled+visible model or clears the selection; emits `ping:settings`.
- `set_active_model(provider_id, model_id)` — empty `model_id` clears the active model for that provider; non-empty model must exist (catalog/profile/legacy active) and be enabled; sets `visible=true`; saves `active_provider`, `active_model` and mirrors legacy `model`; emits `ping:settings`.
- `set_provider_options(auto_detect, global_web_search)` — saves both switches; emits `ping:settings`.

### Events (Rust → JS)

- `ping:chunk(string)` — next fragment of the answer.
- `ping:reasoning(string)` — fragment of reasoning.
- `ping:status(string)` — waiting hint ("Thinking…" after 4 s without tokens, suppressed while a web search is active).
- `ping:search({ active: boolean })` — web-search progress: `true` at request start when `effective_web_search` is true; `false` before the first answer content chunk, on finish, on timeout, on HTTP/network failure before content, on external search errors, or via frontend fallback on cancel/error/done.
- `ping:search_log(string)` — chunk of the search activity log: synthetic stages in small chunks ("Searching the web…", "Engine: …", "Query: …", "Found sources: N", numbered source lines, search errors) for both external and native engines; rendered incrementally by `renderAnswer()`.
- `ping:sources([{ url, title }])` — cumulative deduplicated list (max 20, valid `http`/`https`, title fallback to domain) extracted from provider annotations/tool results/grounding or from external search results; emitted whenever a new source appears.
- `ping:screenshot(dataUrl)` — PNG data URL of a finished full-screen or selected-area screenshot, sent to the main window to add as an image attachment.
- `ping:done` — generation finished (successfully or after an error).
- `ping:error(string)` — localized error text (provider errors include `{provider}: ...` / `{provider} {status}: ...`; validation errors for key/model/base URL).
- `ping:settings`, `ping:theme`, `ping:reset`, `ping:confirm`, `ping:closing(token)`, `ping:autostart`, `toast:show`, `toast:hide` as before.

JS also calls `plugin:opener|open_url` for external links.

### Config

`%APPDATA%\ping.desktop\config.json` is created on first launch. Current fields:

```json
{
  "api_key": "",
  "model": "",
  "hotkey": "Ctrl+Space",
  "system_prompt": "You are Ping, a concise desktop assistant...",
  "voice_language": "",
  "ui_language": "",
  "theme": "",
  "active_provider": "",
  "active_model": "",
  "providers": {},
  "global_web_search": false,
  "auto_detect_capabilities": true,
  "web_search_engine": "auto",
  "search_keys": {
    "parallel": "",
    "exa": ""
  }
}
```

- `api_key`, `model` — legacy OpenRouter key/model; still used when OpenRouter is active and the provider entry has no key/model profile; OpenRouter key saves mirror into `api_key`.
- `active_provider`, `active_model` — active provider ID and model ID; empty provider defaults to `openrouter`; empty model on OpenRouter falls back to top-level `model`.
- `providers` — map keyed by provider ID: `{ api_key, base_url, protocol, auth, auth_header, headers, models }`. `models` maps model ID → `{ enabled, visible, alias, is_custom, reasoning_level, overrides }`; `overrides` stores only explicitly set fields among `supports_images`, `supports_files`, `supports_video`, `supports_audio`, `supports_reasoning`, `supports_web_search`, `supports_streaming`, `context_window`, `max_output_tokens` (a legacy `supports_photo` is ignored). Missing fields use defaults (`enabled=true`, `visible=false`, `reasoning_level="off"`, empty overrides).
- `global_web_search` — global web-search permission (default `false`).
- `auto_detect_capabilities` — capability auto-detection (default `true`).
- `web_search_engine` — `auto` (default) | `native` | `parallel` | `exa`; empty or unknown values behave as `auto`.
- `search_keys` — `{ parallel, exa }` keys for external search engines (default empty); stored only in `config.json` and sent only to the matching API (`api.parallel.ai` / `api.exa.ai`).
- `OPENROUTER_API_KEY` and `PING_MODEL` env variables override the OpenRouter key / active model respectively.
- `PING_MOCK` (any value) enables `mock_stream` instead of calling the selected provider.
- `%APPDATA%\ping.desktop\models-cache.json` — `{ providers: { <id>: { updated_at, models: [{ id, name, capabilities?, reasoning_mandatory? }] } } }`; corrupted cache is ignored.
- Existing fields from earlier versions (`screen`, `monitor`, `position`, `calculator`, `voice_input`, `close_protection`) remain as documented in README; new fields are optional with defaults.

## 5. Behavior and states

- Startup: window hidden, app lives in tray, global hotkey registered. Tray labels localized: "Настройки"/"Settings", "Autostart" with text checkmark `✓`, "Quit"; labels update when interface language changes.
- Settings window: separate frameless centered 820×560 window, opened lazily; closes with `×` or `Esc`; top bar draggable, search field (`Ctrl+F`); categories as above. Search filters categories and individual settings by localized title, description and keywords, including provider/model names for the providers section. Settings window uses `overflow: clip` on the root and positioned `.switch` elements so focusing hidden toggle inputs never scrolls the whole window.
- Providers & models section:
  - selects the active provider/model (the model list shows only enabled+visible models; automatic selection on provider switch picks the first enabled+visible model or clears the selection); key/base URL changes save on blur/change; custom provider exposes protocol/auth/header name/extra headers;
  - web search switch with always-visible cost warning and effective status (active/global off/model unsupported), search engine selector (`auto` | `native` | `parallel` | `exa`), password fields with Show toggle for Parallel/Exa keys stored on change, and a warning when the selected external engine has no key; capability auto-detect switch with priority hint; model catalog buttons (Load/Reload, Hide/Show, Add custom model), filter, empty states, inline add form (Enter adds, Esc closes);
  - model rows show active state, alias/catalog name/ID, badges (active, custom, not in catalog, disabled), capability chips and reasoning-level chip, eye toggle for visible, chevron expanding an inline editor (enabled/visible switches, alias, reasoning level, capability checkboxes with override markers, context/max-output numeric overrides, Reset overrides); errors/statuses are localized and shown inline;
  - provider switch discards catalog-dependent state; cached catalog is invalidated when base URL/protocol changes.
- Main window:
  - opening and input behavior as before; placeholder idle/follow-up; send button turns stop during generation;
  - while generating, `answerEl` contains (in order) web-search block when relevant, reasoning block, answer body, copy actions;
  - web-search block: header button with chevron and search icon; label shimmers "Searching the web…" while `searchActive` with the same `3.6s` shimmer timing as the reasoning header (icon rotates) and becomes "Web search" after completion; a single `.thoughts-body` (collapsed by default, expands on click) contains streamed `ping:search_log` text (same font/padding/height limit/auto-scroll as reasoning, rendered incrementally through `renderAnswer()`/`requestAnimationFrame`) followed by the sources section (header "Sources · N", chips with title/domain) when `ping:sources` has entries; sources and log are revealed together and persist after completion; if `!searchActive && !searchLogText && !sources` the block is hidden; no block is created for other answers; `searchLogText`, `searchOpen=false`, `searchStick` reset in `clearAnswerState()`;
  - Markdown links inside `.answer-body` render as compact chips with external-arrow marker; source chips are anchors validated to `http`/`https`, opened through the system opener; no `innerHTML` with provider data; search state/log/sources reset per answer, on cancel, error, done and reset;
  - reasoning streaming as before; while waiting for first token, thoughts header shimmers; no separate thinking hint while search is active;
  - attachments: round `+` button on the left opens a dropdown card with File, Photo, Video, Audio and a two-button row Screenshot screen / Screenshot selected area (`data-i18n` labels); each file item opens the hidden input with its accept filter (`set_dialog_open(true)` is awaited first so the main window does not close when focus moves to the system dialog; the input's `cancel`/`change` and the window `focus` clear the guard); previews render above the input row (square 46 px image/video thumbnails via object URLs or screenshot data URLs with a remove button; other files as chips with extension badge, name, size); removing or clearing revokes blob object URLs; invalid type, too many files (max 8), too large file (max 10 MB) or total (max 20 MB) show a localized inline error; screenshot buttons call `take_screenshot` / `open_screenshot_overlay`, and `ping:screenshot` adds the PNG as an `image` attachment; sending builds content parts and shows file-name chips on the prompt card; before `ask`, older heavy attachments beyond the history payload budget are replaced with a localized text note; attachment presence counts as input for close protection;
  - quick settings: round sliders button on the left toggles a dropdown card (above the input row, below it for `.top-anchor`; same placement logic for the attach menu, only one open at a time) with all controls in one column: provider/model/reasoning selects and settings-style track switches for web search, calculator and voice input; model list only `enabled && visible`; reasoning disabled when unsupported; provider switch picks the first enabled+visible model or clears; web search calls `set_provider_options` (global `global_web_search`), calculator/voice call `set_input`, model/reasoning call `set_active_model`/`update_model`; state is re-read after each change and on `ping:settings`; `Esc` closes the menu before closing the window; clicking elsewhere in the window closes menus; errors shown inline;
  - calculator, voice, closing behavior, stream cancellation/stale guards as before (including non-streaming responses checking generation before emitting).
- Errors: localized validation errors before sending (missing key, missing/disabled model, invalid URL, unsupported/invalid/oversized attachment, missing external search key); provider HTTP errors `{provider} {status}: {err}`; search errors `Search error ({engine}): {err}`; network/timeout/empty responses; non-SSE 200 JSON errors parsed and shown; no stale rendering.
- Attachments: validation counts all attachment parts (max 16, ≤18M data chars each, ≤36M total) and checks data URL/base64 shape; capability gate comes from resolved capabilities (`image` → `supports_images`, `file` → `supports_files`, `audio` → `supports_audio`, `video` → `supports_video`); protocol support: `openai_compat` and `gemini_native` all kinds (gated by capabilities), `openai_responses` all except video, `anthropic_native` images and PDF only, `cohere_native` images only. Conversion: `openai_compat` maps parts to `text`/`image_url`/`input_audio`/`file`/`video_url`; `openai_responses` to `input_text`/`input_image`/`input_file`/`input_audio`; `anthropic_native` to `text`/`image`/`document` base64 sources; `gemini_native` to `text`/`inline_data` with `mime_type`; `cohere_native` to `text`/`image_url`. External search adapter: `parallel` uses `POST https://api.parallel.ai/v1/search` (`x-api-key`, `search_queries: [query]`, `mode: "fast"`, `advanced_settings.max_results: 10`; snippet = joined `excerpts`); `exa` uses `POST https://api.exa.ai/search` (`x-api-key`, `query`, `type: "auto"`, `numResults: 10`, `contents: {highlights: true}`; snippet = joined `highlights`, falling back to `text`/`summary`); snippets trimmed to 600 chars, max 10 results.
- Capability resolution: manual overrides win; with auto-detect on catalog metadata overrides heuristics, heuristics override safe defaults (`streaming=true`, other booleans false, limits none); with auto-detect off base is text-only + streaming, then manual overrides apply. The active model is presented as visible even if an older profile stored `visible=false`.
- Web search sources: parse OpenAI-compatible `annotations`/`citations`/`search_results` (delta, message, root), Responses `response.output_text.annotation.added` + output `message` annotations, `search_results` items, `web_search_call.action.sources`; Anthropic `web_search_tool_result` blocks, `citations_delta`, non-stream citations; Gemini `groundingMetadata.groundingChunks[].web`; Cohere message/content citations when present. Sources are not emitted for stale generations; frontend defensively drops non-http(s) and duplicate URLs.

## 6. Security and data

- Each API key (provider and external search engine) is stored locally in `config.json` (or environment override for providers) and sent only to its own configured endpoint/API; custom provider's endpoint is user-defined (`http`/`https` validated). Keys never appear in logs or the repository. Provider settings state returns keys only to the settings webview for editing; `get_quick_settings` for the main window never includes `api_key`, `base_url` or `headers`, and search keys/shape are not part of it either.
- The CSP from `tauri.conf.json` is not weakened beyond allowing local `blob:` previews in `img-src`/`media-src` (`img-src 'self' data: blob:; media-src 'self' data: blob:`); network requests (chat, catalog, external search) are made from Rust, not the webview. Attachment parts are validated (kind, MIME shape, base64, size) before being put into provider requests; backend limits are 16 attachment parts, ≤18M data chars each and ≤36M total.
- Model response HTML always passes through `DOMPurify`; external links open only via `opener` with `http:`, `https:`, `mailto:` scheme checks. Source chips are built with DOM APIs/`textContent` and only `http`/`https` URLs are accepted/rendered.
- Screenshots are captured entirely in Rust memory (GDI `GetDC`/`BitBlt`/`GetDIBits` + PNG encoder, base64 data URL) and are never written to disk; region coordinates from the overlay are clamped to `[0,1]` and bounded by the monitor size; the overlay is a local `screenshot.html` page allowed in capabilities for the `screenshot` window.
- Catalog responses and provider errors are treated as untrusted data: limits on displayed error length, source count (20), title length (200 chars), catalog cache corruption ignored; custom header/URL/alias/level/limit inputs validated before saving.
- System prompts and request payloads are constructed per protocol; OpenAI-compatible messages remain the internal format; no arbitrary frontend-supplied provider paths or headers bypass validation (provider settings commands are the only way to change them).
- Locale files: validation rejects missing required top-level fields, wrong types, invalid codes and oversized files (>512 KiB); translation values are stripped of markup and rendered as plain text; IDs are safe single file names inside the canonical languages folder; symlinks/unsafe names ignored; writes atomic; mutations serialized under a mutex.
- Theme files: only required plain-text name, hex colors and safe plain font names; wrong types/invalid values/>256 KiB rejected; names sanitized/plain text; unknown keys ignored; IDs restricted to canonical themes folder; symlinks ignored; atomic writes; built-in IDs read-only except Custom; mutations serialized; glow/contrast derived only from validated hex.
- Conversation history (including attachment data, pruned oldest-first past the history budget with text notes), pending attachments (object URLs revoked on removal/reset) and search sources live only in JS session memory; reset on window show; never written to disk.
- Build artifacts, `node_modules`, `src-tauri/target`, `src-tauri/gen` are not committed.

## 7. UI / design

Color tokens, Liquid Glass highlights, typography, radii, component states and brand mark are in `DESIGN_SYSTEM.md`. New provider settings, model rows/editor and web-search chips/indicators use existing CSS tokens (`--bg-surface`, `--bg-surface-elevated`, `--bg-code`, `--border-subtle`, `--accent-solid`, `--text-*`); warning text uses the existing amber `#f5be3c` convention. Attachment controls and the quick-settings panel use the same 36×36 circular secondary buttons (`--bg-surface`, `--border-subtle`, `--bg-surface-elevated` on hover, accent outline on focus) and tokens (`--bg-surface-elevated` chips, `--accent-solid` badges); the quick-settings panel is a `--bg-surface` card with Liquid Glass rim. Lightweight CSS animations only; `prefers-reduced-motion` disables the search icon spin, reasoning/search-log shimmer and chip transitions. No heavy blur/shaders by default.

## 8. Definition of done for a change

- Scenarios from section 4/5 are not broken; new behavior is reproducible.
- Command/event/config contracts are synchronized between Rust, JS, README and this file.
- Rust passes `cargo check` and `cargo test --manifest-path src-tauri/Cargo.toml`; JS passes `node --check src/main.js` and `node --check src/settings.js`.
- UI behavior is verified in `PING_MOCK=1` and/or with an isolated config + local mock provider where possible; real user config/keys are not modified.
- New/changed UI strings exist in both built-in locales with identical key sets and appear in the generated translation template; new/changed colors use existing tokens or are added to all built-in themes/Rust/JS key lists/editor fields/both locales.
- `npm run build` succeeds, the release binary launches without crashing, and is closed (or the user's previously running release instance is restored if it had to be closed for the build).
- Cancellation, errors and stale generations do not leave the UI hung, do not render stale chunks/sources, and do not leave the search indicator stuck.
- The change does not expand dependencies or add unrequested features.

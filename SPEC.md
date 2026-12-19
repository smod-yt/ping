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
  - capabilities: images (vision input), files, photo generation, video, audio, reasoning, web search, streaming, optional context window and max output tokens; manual overrides per field; **Reset overrides**;
  - capability auto-detection switch (on by default): manual override → catalog metadata → model ID heuristics → safe text-only default; when off, only manual overrides and streaming apply and switching models does not rewrite flags;
  - reasoning level per model: `off`, `low`, `medium`, `high`; mapped per protocol (OpenRouter `reasoning.effort`; DeepSeek/compatible `reasoning_effort`; Responses `reasoning.effort` or OpenAI summary, Perplexity top-level `effort`; Anthropic adaptive thinking/output effort for newer models or extended thinking budget for older ones; Gemini `thinkingBudget`/`thinkingLevel`; Cohere `thinking`);
  - validation before sending: provider key where required, selected/enabled model, valid `base_url`; disabling streaming sends a non-streaming request and renders the completed answer at once;
  - backward compatibility with legacy `api_key`/`model` OpenRouter configs and `OPENROUTER_API_KEY` / `PING_MODEL` overrides;
- **web search**:
  - global permission `global_web_search` (off by default), per-model `supports_web_search`, and per-request `request_web_search`; `effective_web_search = global_web_search && model.supports_web_search && request_web_search`;
  - protocol-specific native search only when effective: OpenRouter `plugins: [{id:"web"}]`, DeepSeek `tools: [{type:"deepseek_web_search"}]`, OpenAI/xAI/Perplexity Responses and Anthropic `web_search` tools, Gemini `google_search`, generic `web_search_options` when manually enabled; soft validation warns when the active model cannot search and requests go without search parameters;
  - cost warning in settings: some providers charge for web search or make a request more expensive;
  - chat visuals: animated **Searching the web…** indicator while an effective search request is running, provider links collected as compact source chips (title + domain, up to 20, deduplicated, `http`/`https` only) above the answer, and Markdown links inside answers styled as small clickable chips; chips open via the system opener; all state resets per answer and on cancel/error;
- response streaming for all five protocols (SSE plus non-streaming fallback), rendering Markdown (GFM), syntax highlighting, reasoning blocks, answer/code copying, follow-up context, cancellation/stale-stream guards;
- settings window with search (`Ctrl+F`) and categories: "Окно и экран", "Ввод", "Запуск", "Внешний вид", "Локализация", "Провайдеры и модели" — all implemented;
- themes, localization, voice input, autostart, tray menu and `PING_MOCK=1` mode as described below.

Planned for future updates (not implemented yet, do not treat as existing):

- **Main-window attachments and quick settings**: buttons in the input bar for picking images/photos, video, audio and other files, with a small square preview for images/video and file-name chips for other files; a quick-settings entry in the input bar (provider, model, reasoning + level, web search, calculator mode, voice input and similar settings).
- **Search engine selection**: `auto`, `native`, `parallel`, `exa` for web search, with keys/settings for external engines.
- **Streamed search activity**: search progress text streamed at the same pace as reasoning, shown as a collapsible block (like reasoning, collapsed by default), replacing the current static searching label.
- **Remove photo generation**: drop the model capability for photo/image generation (`supports_photo`), while keeping photo/image attachments as an input type.
- Audio recording as an attachment, screenshots (full screen/area), animation amount and visual-effects settings, optional local conversation saving (explicit action, off by default), cross-platform support (macOS/Linux).

Not included (not yet implemented, do not treat as existing):

- images in Markdown answers (CSP forbids external images);
- automated UI/e2e tests, linter, CI.

## 3. Architecture and files

- `src-tauri/src/lib.rs` — Tauri app: commands, events, window, tray, config, `ask` command, mock stream, localization storage/validation/fork/template/editor, theme storage/validation/fork/template/editor.
- `src-tauri/src/providers.rs` — provider presets and protocols, provider/model config structs, catalog cache, model capability resolution and heuristics, catalog parsing, provider/model Tauri commands (`get_providers`, `save_provider`, `refresh_provider_models`, `add_custom_model`, `update_model`, `set_active_model`, `set_provider_options`); unit tests under `#[cfg(test)]`.
- `src-tauri/src/provider_stream.rs` — building requests and parsing SSE/non-streaming responses per protocol, reasoning level mapping, native web search parameters, source extraction (`SearchState`), streaming events (`ping:chunk`, `ping:reasoning`, `ping:search`, `ping:sources`, `ping:status`), UTF-8-safe SSE line buffering; unit tests under `#[cfg(test)]`.
- `src/i18n.js` — shared frontend localization loader (`I18n.load`, `I18n.apply`, `I18n.t`).
- `src/locales/en-US.json`, `src/locales/ru-RU.json` — built-in JSONC dictionaries (language code, native name, grouped `strings`); embedded in Rust via `include_str!`, never copied to the user languages folder.
- `src/themes/*.json` — built-in JSONC themes (`dark`, `light`, `ocean-dark`, `ocean-light`, `violet-dark`, `violet-light`, `amber-dark`, `amber-light`, `mono-dark`, `mono-light`); embedded via `include_str!`; built-in display names localized through `settings.theme.builtin_*` keys.
- `src/theme.js` — shared theme applier (`Theme.load`, `Theme.apply`): CSS color/font/spacing variables, accent gradient/glow/contrast and color scheme.
- `src/main.js` — session state, DOM, stream rendering, web search indicator/source chips, Markdown link chips, voice input, Tauri events, localized UI.
- `src/index.html`, `src/styles.css` — main window markup and styles.
- `src/toast.html`, `src/toast.js` — separate transparent click-through notification window (`toast`).
- `src/settings.html`, `src/settings.js`, `src/settings.css` — settings window: category sidebar, search, all implemented sections including Providers & models.
- `src/vendor/marked.umd.js`, `src/vendor/purify.min.js`, `src/vendor/highlight.min.js` — vendored libraries, not edited.
- `src-tauri/tauri.conf.json` — 640 px window, no decorations, `alwaysOnTop`, `skipTaskbar`, `visible: false`, CSP.
- `src-tauri/capabilities/default.json` — frontend permissions for `main`, `toast` and `settings` windows.
- `%APPDATA%\ping.desktop\config.json` — settings, provider configs/keys and model profiles; `%APPDATA%\ping.desktop\models-cache.json` — cached provider catalogs.

Request flow: JS `invoke('ask', { messages, requestWebSearch? })` → Rust `ask` → `providers::prepare_plan` (validates config, resolves capabilities, builds headers and URLs) → `provider_stream::stream_chat` (or `mock_stream` with `PING_MOCK`) → `ping:*` events → JS updates the DOM and window height.

Future-update constraints:

- providers: keep request building and response/SSE parsing isolated per protocol in `provider_stream.rs` and add presets in `PRESETS` in `providers.rs`; messages stay in OpenAI-compatible `role`/`content` form (future attachments map to content parts per protocol). Never infer the protocol from the domain: protocol + `base_url` are stored.
- search engines (planned): add `web_search_engine` (`auto` | `native` | `parallel` | `exa`, default `auto`) as an optional config field; keep `effective_web_search` as the gate. `native` uses the current protocol-specific behavior; `parallel`/`exa` call an external Search API from Rust using their own stored keys, then feed results into the model request as context (or a future tool loop) and emit the same `ping:search`/`ping:sources` events; `auto` prefers native when the active model supports it and otherwise falls back to a configured external engine (or native-only when none is configured). External search keys must never be sent anywhere except their own API.
- search activity (planned): extend `SearchState`/events with streamed search-log chunks (e.g. `ping:search` payload or a dedicated event) and render them in a collapsible block modeled on the reasoning block in `src/main.js`/`styles.css`: default collapsed, streaming at the same render cadence as reasoning, shimmer header while searching, preserved after completion.
- attachments and quick settings (planned): add an attachments bar/menu and a quick-settings popover to the main input bar per `DESIGN_SYSTEM.md` (compact 36 px controls). Attachments are validated against resolved model capabilities before sending (hard block for unsupported input types) and mapped to each protocol's content parts; images/video get small square previews, other files get name chips. The quick-settings command exposed to the main window must return only non-secret provider/model data (no API keys) and reuse `set_active_model`, `update_model`, `set_provider_options`, `set_input`; main window refreshes on `ping:settings`.
- remove photo generation (planned): remove `supports_photo` from capabilities/overrides/catalog parsing/heuristics/UI/locales/tests; old configs containing `overrides.supports_photo` must remain readable (unknown fields ignored); image/photo attachments remain input and are gated by `supports_images`.
- config: new settings fields remain optional with defaults so existing `config.json` files stay readable and are re-read on the next request like the current config. Unknown fields in provider/model overrides are ignored on deserialization.
- localization: built-in JSONC dictionaries in `src/locales/` and user JSONC files in `%APPDATA%\ping.desktop\languages`. Each file has required top-level `code`, `name` and `strings`; `strings` may be flat dotted keys or nested groups, supports `//` and `/* */` comments, trailing commas and empty/unknown keys. New/changed UI strings must be added to both built-in locales with English and Russian values, keeping key sets identical, and are picked up automatically by the generated template (derived from built-in `en-US`). Missing/empty keys fall back to built-in English. Translation values are rendered only through `textContent`/attributes and sanitized on read. Language IDs are file names inside the languages folder; built-in IDs are `builtin:ru-RU` and `builtin:en-US`. File operations are serialized under a mutex, IDs are safe single components, writes are atomic.
- themes: built-in JSONC themes in `src/themes/`, embedded and listed in `BUILTIN_THEME_FILES`; editable built-in Custom theme in `%APPDATA%\ping.desktop\themes\custom.json`; user themes are JSONC files in the same folder (filename IDs, `custom` reserved). Each theme has required `name` and optional `colors`, `fonts`, `window`, `spacing`; missing fields fall back to default Dark; only hex colors and safe plain font names are accepted, files >256 KiB rejected. Built-in themes are read-only except Custom. Deleting the selected user theme resets to default Dark. Built-in theme names are localized; UI uses existing CSS color tokens, and any new unique color key must be added to all built-in themes, Rust/JS key lists, editor fields and both locales in the same change. Code background equals main background on light themes; `accent_contrast` is light on dark themes and dark on light themes. Theme template/editor derive from default Dark.
- UI effects (planned): animation amount and visual-effects settings on top of existing CSS variables; respect `prefers-reduced-motion`.
- cross-platform (planned): Tauri v2; OS-specific code stays behind `#[cfg(...)]` with a non-Windows fallback.

## 4. Contracts

### Tauri commands (JS → Rust)

Existing window/input/localization/theme commands remain as before:

- `ask(messages: {role, content}[], request_web_search?: boolean)` — validates the active provider/model (key, enabled model, valid base URL, capabilities), starts a new generation; previous generation becomes stale; returns `Ok(())` immediately. Result arrives via events. `request_web_search` defaults to `true` (effective search still requires global and model support).
- `cancel()`, `hide_window()`, `finish_hide(token)`, `set_listening(on)`, `set_protected(on)`, `set_height(height, expanded)`, `show_toast()`, `hide_toast()`.
- `get_settings()` — hotkey, screen, monitor, position, calculator, voice input/language, close protection, `ui_language`, `theme`, autostart, version.
- `set_input(calculator, voice_input, voice_language)`, `set_close_protection(level)`, `set_placement(screen, monitor, position)`, `list_monitors()`, `set_hotkey(hotkey)`, `suspend_hotkey()`, `restore_hotkey()`, `set_autostart(enabled)`.
- language commands: `list_languages`, `get_ui_language`, `set_ui_language(id)`, `language_file_id(filename)`, `add_language(content, filename, overwrite)`, `delete_language(id)`, `fork_language(id)`, `create_language_template()`, `edit_language(id)`, `open_languages_folder()`.
- theme commands: `list_themes`, `get_theme`, `set_theme(id)`, `preview_theme(content)`, `discard_theme_preview()`, `save_theme(id, content)`, `theme_file_id(filename)`, `add_theme(content, filename, overwrite)`, `delete_theme(id)`, `fork_theme(id)`, `create_theme_template()`, `edit_theme(id)`, `open_themes_folder()`.

Provider/model commands:

- `get_providers()` — returns `{ active_provider, active_model, global_web_search, auto_detect, effective_web_search, providers }`. Each provider: `{ id, name, category, builtin, protocol, base_url, default_base_url, auth, auth_header, headers, api_key, requires_key, catalog_updated_at, models }`; each model: `{ id, alias, catalog_name, enabled, visible, is_custom, in_catalog, reasoning_level, overrides, capabilities }`. Only enabled+visible models are intended for the active-model selector; the active model is always shown as visible; a legacy virtual model entry is synthesized when top-level `model` is active but has no profile/catalog entry. API keys are returned only to the trusted settings window for editing.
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
- `ping:search({ active: boolean })` — web-search progress: `true` at request start when `effective_web_search` is true; `false` before the first answer content chunk, on finish, on timeout, on HTTP/network failure before content, or via frontend fallback on cancel/error/done.
- `ping:sources([{ url, title }])` — cumulative deduplicated list (max 20, valid `http`/`https`, title fallback to domain) extracted from provider annotations/tool results/grounding; emitted whenever a new source appears.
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
  "auto_detect_capabilities": true
}
```

- `api_key`, `model` — legacy OpenRouter key/model; still used when OpenRouter is active and the provider entry has no key/model profile; OpenRouter key saves mirror into `api_key`.
- `active_provider`, `active_model` — active provider ID and model ID; empty provider defaults to `openrouter`; empty model on OpenRouter falls back to top-level `model`.
- `providers` — map keyed by provider ID: `{ api_key, base_url, protocol, auth, auth_header, headers, models }`. `models` maps model ID → `{ enabled, visible, alias, is_custom, reasoning_level, overrides }`; `overrides` stores only explicitly set fields among `supports_images`, `supports_files`, `supports_photo`, `supports_video`, `supports_audio`, `supports_reasoning`, `supports_web_search`, `supports_streaming`, `context_window`, `max_output_tokens`. Missing fields use defaults (`enabled=true`, `visible=false`, `reasoning_level="off"`, empty overrides).
- `global_web_search` — global web-search permission (default `false`).
- `auto_detect_capabilities` — capability auto-detection (default `true`).
- `OPENROUTER_API_KEY` and `PING_MODEL` env variables override the OpenRouter key / active model respectively.
- `PING_MOCK` (any value) enables `mock_stream` instead of calling the selected provider.
- `%APPDATA%\ping.desktop\models-cache.json` — `{ providers: { <id>: { updated_at, models: [{ id, name, capabilities?, reasoning_mandatory? }] } } }`; corrupted cache is ignored.
- Existing fields from earlier versions (`screen`, `monitor`, `position`, `calculator`, `voice_input`, `close_protection`) remain as documented in README; new fields are optional with defaults.
- Planned config additions: `web_search_engine` (`auto|native|parallel|exa`) and search engine keys; not present yet.

## 5. Behavior and states

- Startup: window hidden, app lives in tray, global hotkey registered. Tray labels localized: "Настройки"/"Settings", "Autostart" with text checkmark `✓`, "Quit"; labels update when interface language changes.
- Settings window: separate frameless centered 820×560 window, opened lazily; closes with `×` or `Esc`; top bar draggable, search field (`Ctrl+F`); categories as above. Search filters categories and individual settings by localized title, description and keywords, including provider/model names for the providers section. Settings window uses `overflow: clip` on the root and positioned `.switch` elements so focusing hidden toggle inputs never scrolls the whole window.
- Providers & models section:
  - selects the active provider/model (the model list shows only enabled+visible models; automatic selection on provider switch picks the first enabled+visible model or clears the selection); key/base URL changes save on blur/change; custom provider exposes protocol/auth/header name/extra headers;
  - web search switch with always-visible cost warning and effective status (active/global off/model unsupported); capability auto-detect switch with priority hint; model catalog buttons (Load/Reload, Hide/Show, Add custom model), filter, empty states, inline add form (Enter adds, Esc closes);
  - model rows show active state, alias/catalog name/ID, badges (active, custom, not in catalog, disabled), capability chips and reasoning-level chip, eye toggle for visible, chevron expanding an inline editor (enabled/visible switches, alias, reasoning level, capability checkboxes with override markers, context/max-output numeric overrides, Reset overrides); errors/statuses are localized and shown inline;
  - provider switch discards catalog-dependent state; cached catalog is invalidated when base URL/protocol changes.
- Main window:
  - opening and input behavior as before; placeholder idle/follow-up; send button turns stop during generation;
  - while generating, `answerEl` contains (in order) web-search block when relevant, reasoning block, answer body, copy actions;
  - web-search block: shows shimmering "Searching the web…" with spinning orbit/globe icon while `searchActive`; source chips section (header "Sources · N", chips with title/domain) appears when `ping:sources` has entries and persists after completion; once content starts/`active:false` the progress row hides while sources remain; if no search and no sources the block is hidden; no block is created for other answers;
  - Markdown links inside `.answer-body` render as compact chips with external-arrow marker; source chips are anchors validated to `http`/`https`, opened through the system opener; no `innerHTML` with provider data; search state/sources reset per answer, on cancel, error, done and reset;
  - reasoning streaming as before; while waiting for first token, thoughts header shimmers; no separate thinking hint while search is active;
  - calculator, voice, closing behavior, stream cancellation/stale guards as before (including non-streaming responses checking generation before emitting).
- Errors: localized validation errors before sending (missing key, missing/disabled model, invalid URL); provider HTTP errors `{provider} {status}: {err}`; network/timeout/empty responses; non-SSE 200 JSON errors parsed and shown; no stale rendering.
- Capability resolution: manual overrides win; with auto-detect on catalog metadata overrides heuristics, heuristics override safe defaults (`streaming=true`, other booleans false, limits none); with auto-detect off base is text-only + streaming, then manual overrides apply. The active model is presented as visible even if an older profile stored `visible=false`.
- Web search sources: parse OpenAI-compatible `annotations`/`citations`/`search_results` (delta, message, root), Responses `response.output_text.annotation.added` + output `message` annotations, `search_results` items, `web_search_call.action.sources`; Anthropic `web_search_tool_result` blocks, `citations_delta`, non-stream citations; Gemini `groundingMetadata.groundingChunks[].web`; Cohere message/content citations when present. Sources are not emitted for stale generations; frontend defensively drops non-http(s) and duplicate URLs.

## 6. Security and data

- Each API key is stored locally in `config.json` (or environment override) and sent only to its own provider's configured endpoint; custom provider's endpoint is user-defined (`http`/`https` validated). Keys never appear in logs or the repository. Provider settings state returns keys only to the settings webview for editing; future main-window quick settings must not receive keys.
- The CSP from `tauri.conf.json` is not weakened; network requests (chat, catalog, future external search) are made from Rust, not the webview.
- Model response HTML always passes through `DOMPurify`; external links open only via `opener` with `http:`, `https:`, `mailto:` scheme checks. Source chips are built with DOM APIs/`textContent` and only `http`/`https` URLs are accepted/rendered.
- Catalog responses and provider errors are treated as untrusted data: limits on displayed error length, source count (20), title length (200 chars), catalog cache corruption ignored; custom header/URL/alias/level/limit inputs validated before saving.
- System prompts and request payloads are constructed per protocol; OpenAI-compatible messages remain the internal format; no arbitrary frontend-supplied provider paths or headers bypass validation (provider settings commands are the only way to change them).
- Locale files: validation rejects missing required top-level fields, wrong types, invalid codes and oversized files (>512 KiB); translation values are stripped of markup and rendered as plain text; IDs are safe single file names inside the canonical languages folder; symlinks/unsafe names ignored; writes atomic; mutations serialized under a mutex.
- Theme files: only required plain-text name, hex colors and safe plain font names; wrong types/invalid values/>256 KiB rejected; names sanitized/plain text; unknown keys ignored; IDs restricted to canonical themes folder; symlinks ignored; atomic writes; built-in IDs read-only except Custom; mutations serialized; glow/contrast derived only from validated hex.
- Conversation history and search sources live only in JS session memory; reset on window show; never written to disk.
- Build artifacts, `node_modules`, `src-tauri/target`, `src-tauri/gen` are not committed.

## 7. UI / design

Color tokens, Liquid Glass highlights, typography, radii, component states and brand mark are in `DESIGN_SYSTEM.md`. New provider settings, model rows/editor and web-search chips/indicators use existing CSS tokens (`--bg-surface`, `--bg-surface-elevated`, `--bg-code`, `--border-subtle`, `--accent-solid`, `--text-*`); warning text uses the existing amber `#f5be3c` convention. Lightweight CSS animations only; `prefers-reduced-motion` disables the search spinner/shimmer and chip transitions. No heavy blur/shaders by default.

## 8. Definition of done for a change

- Scenarios from section 4/5 are not broken; new behavior is reproducible.
- Command/event/config contracts are synchronized between Rust, JS, README and this file (SPEC edits only on explicit user request).
- Rust passes `cargo check` and `cargo test --manifest-path src-tauri/Cargo.toml`; JS passes `node --check src/main.js` and `node --check src/settings.js`.
- UI behavior is verified in `PING_MOCK=1` and/or with an isolated config + local mock provider where possible; real user config/keys are not modified.
- New/changed UI strings exist in both built-in locales with identical key sets and appear in the generated translation template; new/changed colors use existing tokens or are added to all built-in themes/Rust/JS key lists/editor fields/both locales.
- `npm run build` succeeds, the release binary launches without crashing, and is closed (or the user's previously running release instance is restored if it had to be closed for the build).
- Cancellation, errors and stale generations do not leave the UI hung, do not render stale chunks/sources, and do not leave the search indicator stuck.
- The change does not expand dependencies or add unrequested features.

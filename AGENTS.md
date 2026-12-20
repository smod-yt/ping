# AGENTS.md — Ping

Rules for AI agents in this repository. Read before making changes:

1. `SPEC.md` — what the product does, contracts, and boundaries.
2. `DESIGN_SYSTEM.md` — tokens, components, and visual UI rules.
3. `README.md` — user-facing description and how to run.

Communicate with the user in their language (Russian by default). The interface is localized: built-in `ru-RU` and `en-US` dictionaries live in `src/locales/` as JSONC, user locales are JSONC files in `%APPDATA%\ping.desktop\languages`. Every new or changed user-visible string or error must get a key in BOTH built-in files — with English text in `en-US.json` and Russian text in `ru-RU.json` — in the same change; keep the key sets identical. Render translations as plain text (`textContent`/attributes, never `innerHTML`). The translation template is generated dynamically from the built-in `en-US` keys/values, so new keys automatically appear in it; keep it that way and verify it includes all current keys.

The interface is themed too: colors, fonts, window sizes and spacing come from built-in JSONC themes in `src/themes/`, the editable built-in Custom theme in `%APPDATA%\ping.desktop\themes\custom.json`, and user themes in `%APPDATA%\ping.desktop\themes`. Use existing CSS color tokens from `DESIGN_SYSTEM.md` first; if a new or changed UI element genuinely needs its own unique color not covered by the standard colors, add that color key automatically to ALL built-in themes in `src/themes/` (adapted values for dark and light themes), together with the Rust/JS key lists (`THEME_COLOR_KEYS`, `ThemeColors`, `COLOR_VARS`), theme editor fields and labels in BOTH built-in locale files (`settings.theme.fields.*` and token names), in the same change; keep color key sets identical across all built-in themes. Built-in theme display names are localized in both built-in locale files (and `BUILTIN_THEME_NAME_KEYS` in `src/settings.js`); user theme names are plain text rendered via `textContent`. The theme template is generated dynamically from the default built-in dark theme keys/values, so new color keys automatically appear in it; keep it that way and verify it includes all current keys.

## Project

Ping is a lightweight desktop assistant focused on Windows (macOS/Linux support is postponed until the project gains popularity): global hotkey → input bar → streaming response from a selected provider and model (OpenRouter, OpenAI, Anthropic, Google, DeepSeek, other cloud APIs, local runtimes, or a custom provider). It supports five protocols, a cached model catalog with per-model user profiles/capabilities, reasoning levels, web search (native, Parallel, Exa) with a streamed collapsible search log and source chips, file/photo attachments, main-window quick settings, themes and localization. Stack: Rust + Tauri v2, frontend in vanilla HTML/CSS/JS with no bundler or frameworks.

- `src-tauri/src/lib.rs` — commands, events, window, tray, config, `ask` command, mock stream, localization and theme storage/validation/fork/template. `mod providers; mod provider_stream;`.
- `src-tauri/src/providers.rs` — provider presets/protocols (17 presets + `custom`), provider/model config structs, catalog cache (`%APPDATA%\ping.desktop\models-cache.json`), capability resolution/heuristics/catalog parsing, provider Tauri commands (`get_providers`, `save_provider`, `refresh_provider_models`, `add_custom_model`, `update_model`, `set_active_model`, `set_provider_options`) and unit tests.
- `src-tauri/src/provider_stream.rs` — per-protocol request building and SSE/non-streaming parsing (`openai_compat`, `openai_responses`, `anthropic_native`, `gemini_native`, `cohere_native`), reasoning-level mapping, native web search parameters, external search context injection, attachment validation and per-protocol content-part conversion, source extraction and search log (`SearchState`), events `ping:chunk`, `ping:reasoning`, `ping:search`, `ping:search_log`, `ping:sources`, `ping:status`, UTF-8-safe SSE buffering and unit tests.
- `src-tauri/src/search.rs` — search engine selection (`auto`/`native`/`parallel`/`exa`) and external search clients (Parallel, Exa), unit tests.
- `src/main.js`, `src/settings.js`, `src/toast.js` — UI logic for the main, settings and toast windows. `main.js` renders streaming answers, reasoning, the animated web-search indicator, source chips and Markdown link chips; `settings.js` renders all settings sections including Providers & models.
- `src/i18n.js` — shared frontend localization loader (`I18n.load/apply/t`).
- `src/locales/en-US.json`, `src/locales/ru-RU.json` — built-in JSONC dictionaries; keep both files' key sets in sync.
- `src/theme.js` — shared frontend theme applier (`Theme.load/apply`: CSS variables, accent gradient/glow/contrast, color scheme, fonts, spacing).
- `src/themes/*.json` — built-in JSONC themes (Dark, Light, Ocean/Violet/Amber/Mono Dark/Light); keep all color keys identical across them and their names localized via `settings.theme.builtin_*`.
- `src/index.html`, `src/settings.html`, `src/toast.html`, `src/styles.css`, `src/settings.css` — markup and styles.
- `src/vendor/` — `marked` and `DOMPurify`; do not edit manually.
- `src-tauri/tauri.conf.json`, `capabilities/` — window, CSP, permissions.

Rust unit tests live in `#[cfg(test)]` modules of `providers.rs` and `provider_stream.rs`. There are no JS unit tests, e2e tests, linter or CI yet.

Important current behavior for future tasks:

- The top **Model** selector in settings shows only models with `enabled && visible`; hiding or disabling the active model switches to the next `enabled && visible` model or clears `active_model`. `set_active_model` and adding a custom model set `visible=true`; provider/model views force the active model visible. Do not list hidden models in that selector again.
- `supports_photo` (photo generation) was removed; old `overrides.supports_photo` in config/cache must remain readable (unknown fields ignored, no `deny_unknown_fields`). Images/photo attachments and vision are `supports_images`.
- Capabilities resolution: manual override → catalog metadata → model-ID heuristics → safe text-only default; with auto-detect off only manual overrides + streaming apply.
- Web search: `web_search_engine` (`auto`/`native`/`parallel`/`exa`, default `auto`) resolves in `search::resolve_engine`; `effective_web_search = global_web_search && request_web_search && (resolved native ? model.supports_web_search : true)`. Native engines send protocol search parameters; external engines (Parallel/Exa keys in `search_keys`, config-only) run in Rust and inject numbered sources as a leading system context message without native parameters. `ping:search {active:...}`, `ping:search_log` chunks, `ping:sources`; `request_web_search` is optional on `ask` (defaults true).
- Messages: `content` is a string or an array of parts (`text`, `image`, `file`, `audio`, `video` with `mime`, `name`, `data` base64 data URL). Attachments are validated against resolved capabilities and protocol support before any request (hard error) and converted per protocol in `provider_stream.rs`. History attachments are pruned oldest-first with text notes past the payload budget; `get_quick_settings` never returns keys/base_url/headers.
- Settings window root scroll bug: hidden toggle inputs use `position:absolute`; keep `.switch { position: relative }` and `html, body { overflow: clip }` in `settings.css` so focusing a switch never scrolls the whole settings window.
- Planned but NOT implemented: audio recording as an attachment, screenshots, animation/effects settings, optional local conversation saving. macOS/Linux support is postponed until the project gains popularity; current focus is Windows. See `SPEC.md` §2 Planned and §3 Future-update constraints.

## Commands

```powershell
npm install
cargo check --manifest-path src-tauri/Cargo.toml   # quick Rust check
cargo test --manifest-path src-tauri/Cargo.toml    # Rust unit tests
node --check src/main.js                           # JS syntax (main window)
node --check src/settings.js                       # JS syntax (settings window)
npm run dev                                        # launch the app in dev mode
npm run build                                      # release build + installer (slow)
$env:PING_MOCK="1"; npm run dev                    # dev UI without an API key
$env:PING_MOCK="1"; .\src-tauri\target\release\ping.exe   # run the release build
```

## Running and verifying

During development, launch the app and check the result yourself — don't stop at static checks when behavior changed.

- `npm run dev` and the built app are long-running GUI processes: start them in the background, wait for startup, check logs/process state, and close them when done. Don't leave dev/test instances running.
- The window starts hidden in the tray; the default global hotkey is `Ctrl+Space`. Use `PING_MOCK=1` for UI checks without an API call: `ask` streams the canned `mock_stream` and does not validate the provider config. It still reads the user's real config path unless isolated; do not save provider settings while testing against the real config.
- Don't edit, commit, log or print secrets from `%APPDATA%\ping.desktop\config.json` or `%APPDATA%\ping.desktop\models-cache.json`. The user's real config contains real provider keys. For provider/streaming tests, use a local mock server configured as the Custom provider with an isolated config/cache (not the user's `%APPDATA%\ping.desktop`), or unit tests.
- WebView2 locks its user-data folder: if another Ping/release instance is running, a dev instance may fail to create the webview (HRESULT `0x8007139F`). Set a unique `WEBVIEW2_USER_DATA_FOLDER` for test instances, and only terminate processes that belong to your test instance (match the executable path under `target\debug` or your custom setup).
- The release binary `src-tauri\target\release\ping.exe` is locked while running, so `npm run build` needs it closed. If the user had Ping running in the tray, relaunch the release binary after the build/check to restore it (or state clearly that it was closed).
- For deep UI verification, CDP via `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=...` works; remove any temporary test-only env hooks from code before committing.
- If the GUI can't be interacted with in the agent's environment, verify what's possible (startup logs, process alive, mock mode, unit tests) and explicitly state what wasn't verified live.

Minimum verification after changes:

- changed Rust — `cargo check --manifest-path src-tauri/Cargo.toml` and `cargo test --manifest-path src-tauri/Cargo.toml`;
- changed JS — `node --check src/main.js` and/or `node --check src/settings.js`;
- changed locales — both built-in JSONC files parse and have identical flattened key sets (including `error.*`, `main.*`, `settings.providers.*`); new user-visible strings must be plain text and present in both;
- changed themes — JSONC parses, all built-in themes have the same color keys and no contrast warnings (verify in `PING_MOCK=1` where possible);
- changed UI behavior — verify the scenario in `PING_MOCK=1` and/or with a local mock provider where possible (provider/model settings, search animation/sources require a local mock provider or an isolated config with a real key);
- after finishing any code change — run `npm run build`, confirm it succeeds, then launch `.\src-tauri\target\release\ping.exe`, check it starts without crashing, and close it (restore the user's running release instance if applicable). A failed build blocks the commit.

## How to change

- Make the minimal change within the existing architecture. Don't add a framework, bundler, dependencies, settings, or abstractions without a request.
- Follow the contracts in `SPEC.md`: Tauri command/event names, config format, error texts, and window behavior. When changing a contract, update both sides (Rust and JS), but do not edit `SPEC.md` yourself unless explicitly asked.
- Don't edit `SPEC.md` unless the user explicitly asks to update `SPEC.md` in the current message (for example, in a separate prompt). This applies to ordinary dialogue, ideas, and implementation tasks alike. If a task changes a contract, inform the user in the final response that `SPEC.md` needs an update. If explicitly asked to record an idea, put it only in the `Planned` section (and the matching future-update constraints) and never present plans as existing behavior.
- Providers/protocols: presets live in `PRESETS` (`src-tauri/src/providers.rs`); request building and parsing are isolated per `Protocol` in `src-tauri/src/provider_stream.rs`. Keep `protocol` + `base_url` in config and build paths from the protocol — never guess from the domain. Preserve old configs (optional fields with defaults; unknown override fields ignored). Provider settings must remain backward compatible with legacy top-level OpenRouter `api_key`/`model` and env overrides.
- Streaming and search invariants: check the generation token before emitting content/reasoning/sources for both SSE and non-streaming responses; keep SSE buffering UTF-8-safe (split on raw `\n` bytes); emit `ping:search {active:true}` only when `effective_web_search`; emit `ping:search {active:false}` before the first content chunk and on finish/timeout/pre-content HTTP failure; frontend must reset search state on cancel/error/done/reset and per new answer. Only `http`/`https` source URLs may be shown/opened; sources are deduplicated and capped at 20.
- Search engines, streamed search log, attachments and main-window quick settings are implemented per `SPEC.md`; keep new config fields optional, never leak provider/search keys to the main window (`get_quick_settings` is the only main-window summary command), and reuse `SearchState`/`ping:search`/`ping:search_log`/`ping:sources` and capability-resolution architecture.
- Localization rules: add new/changed strings to both `src/locales/en-US.json` (English) and `src/locales/ru-RU.json` (Russian) as JSONC with the same keys; don't hardcode user-visible text in HTML/JS/Rust (internal logs aside). Missing keys in user files fall back to built-in English; validation allows missing/unknown keys, sanitizes markup while reading, and renders via `textContent`. Never accept arbitrary file paths from the frontend: language IDs are single safe file names inside `%APPDATA%\ping.desktop\languages`. The template command must keep deriving all keys from built-in `en-US` (prefilled values) so new features automatically appear in the template.
- Theme rules: colors/fonts/sizes/spacing come from the built-in themes in `src/themes/` and user JSONC files in `%APPDATA%\ping.desktop\themes`; use existing color tokens before inventing new ones. If an element needs a unique color outside the standard tokens, add it to all built-in themes (Rust/JS key lists + theme editor fields + both locale files) in the same change, keeping built-in theme color key sets identical; never accept arbitrary paths from the frontend (theme IDs are single safe file names inside the themes folder; `custom` is reserved). Built-in theme names must stay localized in both built-in locale files, and the theme template must keep deriving all keys/values from the default built-in dark theme so new color keys automatically appear in it. Built-in themes are read-only except Custom. Don't hardcode theme-specific colors in CSS when a token exists; `accent_contrast` is a theme color token for icons/text on accent controls (light on dark themes, dark on light themes), and glow is derived from the validated accent color.
- Update `README.md` automatically in the same task when user-visible behavior, controls, launch, config fields, or the ready/not-ready feature list change. Describe only what works now, in README style (concise, user-facing, no internal contract details), and don't duplicate plans from `SPEC.md`. Leave README alone for purely internal changes.
- `SPEC.md` §2 lists planned future updates (main-window attachments and quick settings, search engine selection, streamed collapsible search activity, removing photo generation, audio recording, optional local saving). Don't implement them unasked; when implementing one, follow the future-update constraints in `SPEC.md` §3, keep old `config.json` readable (new fields must be optional with defaults), and keep local saving off unless the user explicitly saves.
- When adding UI strings for a feature, write both built-in translations at once (`en-US` and `ru-RU`) and make sure the translation template includes the new keys (it is generated from `en-US` automatically).
- Preserve security: don't log or commit `api_key` or any future provider/search keys (they live only in the user's `%APPDATA%\ping.desktop\config.json` or environment variables). Each provider key is sent only to its own configured endpoint. Don't weaken CSP; sanitize Markdown via `DOMPurify`; build source chips/DOM from provider data with `textContent`/DOM APIs, never `innerHTML` with external strings; open external links only through `opener` and only for `http:`, `https:`, `mailto:`. Provider settings state may return keys to the settings webview only; main-window quick settings must use a non-secret summary command.
- Build UI according to `DESIGN_SYSTEM.md` using existing color tokens (warnings use the existing amber `#f5be3c`). Don't implement sections described as planned (audio recording attachment, screenshots, animation settings, local saving) unless the task asks for it. Keep settings switch fixes in place (`overflow: clip` on root, `position: relative` on `.switch`) and ensure the settings window stays scrollable only in `.settings-main`.
- Don't touch `node_modules/`, `src-tauri/target/`, `src-tauri/gen/`, or others' uncommitted changes.
- Comments — only for "why" when it's not obvious from the code; in the language of the surrounding code.

## Done when

- behavior matches `SPEC.md` and the user's task;
- Rust passes `cargo check` and `cargo test`; JS passes `node --check`; locale key sets still match;
- `npm run build` succeeds and the release app launches without crashing;
- the task was verified by actually running the app where the environment allows (mock mode and/or isolated local mock provider — never the user's real keys/config);
- errors, search state and generation cancellation are handled; stale chunks, sources and search indicators are not rendered or left stuck;
- user-visible changes are reflected in `README.md`; `SPEC.md` is edited only on an explicit user request in the current message;
- new/changed UI strings exist in both built-in locales with English and Russian values and appear in the generated template;
- new/changed UI colors use existing tokens or were added to all built-in themes with dark/light variants, editor fields and both built-in locales, and appear in the generated theme template; built-in theme names are localized and built-in themes have no contrast warnings;
- the final response states what was changed, what was verified, and what remains unverified.

## Git and auto-commits

For change tasks (feature, bugfix, refactoring, documentation), the agent **makes the commit itself** if:

- the task is implemented and checks passed as far as possible in the environment;
- the user didn't ask to "just look", "don't commit", review, plan, or discuss;
- only files changed for this task are staged.

If a check failed or the result is known to be incomplete/broken — don't commit, report the problem instead. For questions, reviews, and experiments without a request for edits, don't commit.

Commit rules:

- stage only specific files: `git add path1 path2`; never `git add -A` or `git add .`;
- don't capture others'/unrelated changes; if they get in the way — leave them in the working tree;
- one logical scope of work — one commit; message in Conventional Commits style, short and to the point: `feat: ...`, `fix: ...`, `docs: ...`, `refactor: ...`, `style: ...`, `chore: ...`; body — only if needed to explain "why";
- don't `push`, `amend`, `rebase`, `reset`, `force`, or switch branches without an explicit request;
- never commit secrets, `config.json` with a key, logs, temporary files, or ignored artifacts;
- if no commit was made — explain why in one line; if made — include the hash and message in the final response.
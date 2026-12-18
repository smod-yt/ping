# AGENTS.md — Ping

Rules for AI agents in this repository. Read before making changes:

1. `SPEC.md` — what the product does, contracts, and boundaries.
2. `DESIGN_SYSTEM.md` — tokens, components, and visual UI rules.
3. `README.md` — user-facing description and how to run.

Communicate with the user in their language (Russian by default). The interface is localized: built-in `ru-RU` and `en-US` dictionaries live in `src/locales/` as JSONC, user locales are JSONC files in `%APPDATA%\ping.desktop\languages`. Every new or changed user-visible string or error must get a key in BOTH built-in files — with English text in `en-US.json` and Russian text in `ru-RU.json` — in the same change; keep the key sets identical. Render translations as plain text (`textContent`/attributes, never `innerHTML`). The translation template is generated dynamically from the built-in `en-US` keys/values, so new keys automatically appear in it; keep it that way and verify it includes all current keys.

The interface is themed too: colors, fonts, window sizes and spacing come from built-in JSONC themes in `src/themes/`, the editable built-in Custom theme in `%APPDATA%\ping.desktop\themes\custom.json`, and user themes in `%APPDATA%\ping.desktop\themes`. Use existing CSS color tokens from `DESIGN_SYSTEM.md` first; if a new or changed UI element genuinely needs its own unique color not covered by the standard colors, add that color key automatically to ALL built-in themes in `src/themes/` (adapted values for dark and light themes), together with the Rust/JS key lists (`THEME_COLOR_KEYS`, `ThemeColors`, `COLOR_VARS`), theme editor fields and labels in BOTH built-in locale files (`settings.theme.fields.*` and token names), in the same change; keep color key sets identical across all built-in themes. Built-in theme display names are localized in both built-in locale files (and `BUILTIN_THEME_NAME_KEYS` in `src/settings.js`); user theme names are plain text rendered via `textContent`. The theme template is generated dynamically from the default built-in dark theme keys/values, so new color keys automatically appear in it; keep it that way and verify it includes all current keys.

## Project

Ping is a lightweight desktop assistant for Windows (cross-platform support is planned): global hotkey → input bar → streaming response from a model provider (currently OpenRouter). Stack: Rust + Tauri v2, frontend in vanilla HTML/CSS/JS with no bundler or frameworks.

- `src-tauri/src/lib.rs` — commands, events, window, tray, config, provider request (currently OpenRouter), SSE stream, localization and theme storage/validation/fork/template.
- `src/main.js`, `src/settings.js`, `src/toast.js` — UI logic for the main, settings and toast windows.
- `src/i18n.js` — shared frontend localization loader (`I18n.load/apply/t`).
- `src/locales/en-US.json`, `src/locales/ru-RU.json` — built-in JSONC dictionaries; keep both files' key sets in sync.
- `src/theme.js` — shared frontend theme applier (`Theme.load/apply`: CSS variables, accent gradient/glow/contrast, color scheme, fonts, spacing).
- `src/themes/*.json` — built-in JSONC themes (Dark, Light, Ocean/Violet/Amber/Mono Dark/Light); keep all color keys identical across them and their names localized via `settings.theme.builtin_*`.
- `src/index.html`, `src/settings.html`, `src/toast.html`, `src/styles.css`, `src/settings.css` — markup and styles.
- `src/vendor/` — `marked` and `DOMPurify`; do not edit manually.
- `src-tauri/tauri.conf.json`, `capabilities/` — window, CSP, permissions.

There are no automated tests, linter, or CI yet. Don't invent test commands; verify with what's available.

## Commands

```powershell
npm install
cargo check --manifest-path src-tauri/Cargo.toml   # quick Rust check
node --check src/main.js                           # JS syntax
npm run dev                                        # launch the app in dev mode
npm run build                                      # release build + installer (slow)
$env:PING_MOCK="1"; npm run dev                    # dev UI without an API key
$env:PING_MOCK="1"; .\src-tauri\target\release\ping.exe   # run the release build
```

## Running and verifying

During development, launch the app and check the result yourself — don't stop at static checks when behavior changed.

- `npm run dev` and the built app are long-running GUI processes: start them in the background, wait for startup, check logs/process state, and close them when done. Don't leave dev servers or app instances running.
- The window starts hidden in the tray; the default global hotkey is `Ctrl+Space`. Use `PING_MOCK=1` for UI checks without an API key and without touching the real OpenRouter config.
- Don't edit or commit the user's `%APPDATA%\ping.desktop\config.json`; override secrets with environment variables when needed.
- If the GUI can't be interacted with in the agent's environment (hotkey, tray, WebView2, real OpenRouter), verify what's possible (startup logs, process alive, mock mode) and explicitly state what wasn't verified live.

Minimum verification after changes:

- changed Rust — `cargo check --manifest-path src-tauri/Cargo.toml`;
- changed JS — `node --check src/main.js`;
- changed themes — JSONC parses, all built-in themes have the same color keys and no contrast warnings (verify in `PING_MOCK=1` where possible);
- changed UI behavior — verify the scenario in `PING_MOCK=1` where possible;
- after finishing any code change — run `npm run build`, confirm it succeeds, then launch `.\src-tauri\target\release\ping.exe`, check it starts without crashing, and close it. A failed build blocks the commit.

## How to change

- Make the minimal change within the existing architecture. Don't add a framework, bundler, dependencies, settings, or abstractions without a request.
- Follow the contracts in `SPEC.md`: Tauri command/event names, config format, error texts, and window behavior. When changing a contract, update both sides (Rust and JS), but do not edit `SPEC.md` yourself unless explicitly asked.
- Don't edit `SPEC.md` unless the user explicitly asks to update `SPEC.md` in the current message (for example, in a separate prompt). This applies to ordinary dialogue, ideas, and implementation tasks alike. If a task changes a contract, inform the user in the final response that `SPEC.md` needs an update. If explicitly asked to record an idea, put it only in the `Planned` section and never present plans as existing behavior.
- Localization rules: add new/changed strings to both `src/locales/en-US.json` (English) and `src/locales/ru-RU.json` (Russian) as JSONC with the same keys; don't hardcode user-visible text in HTML/JS/Rust (internal logs aside). Missing keys in user files fall back to built-in English; validation allows missing/unknown keys, sanitizes markup while reading, and renders via `textContent`. Never accept arbitrary file paths from the frontend: language IDs are single safe file names inside `%APPDATA%\ping.desktop\languages`. The template command must keep deriving all keys from built-in `en-US` (prefilled values) so new features automatically appear in the template.
- Theme rules: colors/fonts/sizes/spacing come from the built-in themes in `src/themes/` and user JSONC files in `%APPDATA%\ping.desktop\themes`; use existing color tokens before inventing new ones. If an element needs a unique color outside the standard tokens, add it to all built-in themes (Rust/JS key lists + theme editor fields + both locale files) in the same change, keeping built-in theme color key sets identical; never accept arbitrary paths from the frontend (theme IDs are single safe file names inside the themes folder; `custom` is reserved). Built-in theme names must stay localized in both built-in locale files, and the theme template must keep deriving all keys/values from the default built-in dark theme so new color keys automatically appear in it. Built-in themes are read-only except Custom. Don't hardcode theme-specific colors in CSS when a token exists; `accent_contrast` is a theme color token for icons/text on accent controls (light on dark themes, dark on light themes), and glow is derived from the validated accent color.
- Update `README.md` automatically in the same task when user-visible behavior, controls, launch, config fields, or the ready/not-ready feature list change. Describe only what works now, in README style (concise, user-facing, no internal contract details), and don't duplicate plans from `SPEC.md`. Leave README alone for purely internal changes.
- `SPEC.md` §2 lists planned future updates (attachments, remaining settings, other providers, optional local saving, cross-platform). Don't implement them unasked; when implementing one, follow the future-update constraints in `SPEC.md` §3, keep old `config.json` readable (new fields must be optional with defaults), and keep local saving off unless the user explicitly saves.
- When adding UI strings for a feature, write both built-in translations at once (`en-US` and `ru-RU`) and make sure the translation template includes the new keys (it is generated from `en-US` automatically).
- Preserve security: don't log or commit `api_key` or any future provider keys (they live only in the user's `%APPDATA%\ping.desktop\config.json` or environment variables), don't weaken CSP, sanitize Markdown via `DOMPurify`, open external links only through `opener` and only for `http:`, `https:`, `mailto:`.
- Build UI according to `DESIGN_SYSTEM.md`. Don't implement sections described there but not yet existing (`+` menu, attachments, audio recording) unless the task asks for it.
- Don't touch `node_modules/`, `src-tauri/target/`, `src-tauri/gen/`, or others' uncommitted changes.
- Comments — only for "why" when it's not obvious from the code; in the language of the surrounding code.

## Done when

- behavior matches `SPEC.md` and the user's task;
- Rust/JS pass the available checks from the section above;
- `npm run build` succeeds and the release app launches without crashing;
- the task was verified by actually running the app where the environment allows;
- errors and generation cancellation are handled, stale streams are not rendered in the UI;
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
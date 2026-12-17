# AGENTS.md — Ping

Rules for AI agents in this repository. Read before making changes:

1. `SPEC.md` — what the product does, contracts, and boundaries.
2. `DESIGN_SYSTEM.md` — tokens, components, and visual UI rules.
3. `README.md` — user-facing description and how to run.

Communicate with the user in their language (Russian by default). Interface text and error messages — Russian for now; localization through JSON dictionaries is planned (see `SPEC.md`), so keep new UI strings easy to extract.

## Project

Ping is a lightweight desktop assistant for Windows (cross-platform support is planned): global hotkey → input bar → streaming response from a model provider (currently OpenRouter). Stack: Rust + Tauri v2, frontend in vanilla HTML/CSS/JS with no bundler or frameworks.

- `src-tauri/src/lib.rs` — commands, events, window, tray, config, provider request (currently OpenRouter), SSE stream.
- `src/main.js` — all UI logic: sending, stream rendering, reasoning, voice input, window animations.
- `src/index.html`, `src/styles.css` — markup and styles.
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
- changed UI behavior — verify the scenario in `PING_MOCK=1` where possible;
- after finishing any code change — run `npm run build`, confirm it succeeds, then launch `.\src-tauri\target\release\ping.exe`, check it starts without crashing, and close it. A failed build blocks the commit.

## How to change

- Make the minimal change within the existing architecture. Don't add a framework, bundler, dependencies, settings, or abstractions without a request.
- Follow the contracts in `SPEC.md`: Tauri command/event names, config format, error texts, and window behavior. When changing a contract, update both sides (Rust and JS), but do not edit `SPEC.md` yourself.
- Don't edit `SPEC.md` unless the user explicitly asks to update `SPEC.md` in the current message (for example, in a separate prompt). This applies to ordinary dialogue, ideas, and implementation tasks alike. If a task changes a contract, inform the user in the final response that `SPEC.md` needs an update. If explicitly asked to record an idea, put it only in the `Planned` section and never present plans as existing behavior.
- Update `README.md` automatically in the same task when user-visible behavior, controls, launch, config fields, or the ready/not-ready feature list change. Describe only what works now, in README style (concise, user-facing, no internal contract details), and don't duplicate plans from `SPEC.md`. Leave README alone for purely internal changes.
- `SPEC.md` §2 lists planned future updates (attachments, settings, localization, other providers, optional local saving, cross-platform). Don't implement them unasked; when implementing one, follow the future-update constraints in `SPEC.md` §3, keep old `config.json` readable (new fields must be optional with defaults), and keep local saving off unless the user explicitly saves.
- Preserve security: don't log or commit `api_key` or any future provider keys (they live only in the user's `%APPDATA%\ping.desktop\config.json` or environment variables), don't weaken CSP, sanitize Markdown via `DOMPurify`, open external links only through `opener` and only for `http:`, `https:`, `mailto:`.
- Build UI according to `DESIGN_SYSTEM.md`. Don't implement sections described there but not yet existing (`+` menu, attachments, settings, audio recording) unless the task asks for it.
- Don't touch `node_modules/`, `src-tauri/target/`, `src-tauri/gen/`, or others' uncommitted changes.
- Comments — only for "why" when it's not obvious from the code; in the language of the surrounding code.

## Done when

- behavior matches `SPEC.md` and the user's task;
- Rust/JS pass the available checks from the section above;
- `npm run build` succeeds and the release app launches without crashing;
- the task was verified by actually running the app where the environment allows;
- errors and generation cancellation are handled, stale streams are not rendered in the UI;
- user-visible changes are reflected in `README.md`; `SPEC.md` is edited only on an explicit user request in the current message;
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
# Ping

**English** · [Russian](README.ru.md)

Ping is a lightweight assistant for Windows: press the global hotkey (Ctrl+Space by default), type or dictate a question, and get an answer from the model and provider you choose — OpenRouter, OpenAI, Anthropic, Google, DeepSeek, other cloud APIs, or a local runtime — right on top of whatever you are doing. The compact window grows as the answer streams; history is not saved between sessions.

![Ping — lightweight desktop assistant in Rust](docs/Ping%20Banner%20EN.png)

![Ping usage example](docs/Ping%20Chat%20EN.png)

## Installation

Release builds are distributed as Windows installers (`Ping_<version>_x64-setup.exe` for NSIS or `Ping_<version>_x64_en-US.msi` for MSI). Run the installer and follow the wizard. Ping is installed for the current user; Windows 10/11 and the WebView2 runtime are required (WebView2 is included in Windows 11).

On first launch Ping opens a short setup wizard with step dots and Back / Next buttons: welcome, interface language (system language when supported, otherwise English), provider with API key and model (plus reasoning level, web search and a **Test connection** button), window and screen (invocation screen, window position, accidental close protection), theme with invocation hotkey and autostart, and a final summary. You can skip the wizard, and reopen it later from **Settings → Other → Setup wizard**; everything can also be changed in settings.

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

The easiest way to configure a provider is **Settings → Providers & models** (see [Providers and models](#providers-and-models)). API keys are not written to `config.json`: they are kept in the Windows credential store (keyring), or encrypted with Windows DPAPI (current user) in `secrets.dpapi.json` if keyring is unavailable. Older configs with a plaintext `api_key` or `search_keys` keep working: on first launch those keys are moved to secure storage and removed from the file. Example config for an OpenRouter model (create a key at [openrouter.ai/keys](https://openrouter.ai/keys) and enter it in settings; model IDs are at [openrouter.ai/models](https://openrouter.ai/models)):

```json
{
  "model": "openai/gpt-4o-mini",
  "hotkey": "Ctrl+Space",
  "voice_hotkey": "Ctrl+Shift+Space",
  "system_prompt": "",
  "screen": "primary",
  "monitor": "",
  "position": "center-below",
  "calculator": true,
  "voice_input": true,
  "voice_language": "",
  "close_protection": 3,
  "ui_language": "",
  "theme": "",
  "active_provider": "openrouter",
  "active_model": "openai/gpt-4o-mini",
  "global_web_search": false,
  "auto_detect_capabilities": true,
  "web_search_engine": "auto"
}
```

- `model` — legacy OpenRouter model ID, still used as the OpenRouter default when the active provider is OpenRouter. Models and per-provider settings live in the `providers` object (see below).
- `active_provider`, `active_model` — the provider ID and model ID selected in **Settings → Providers & models**. Empty means OpenRouter with `model` as a fallback, so old config files remain valid.
- `providers` — per-provider settings: `secret_ref` (the identifier of the stored key, such as `provider:openrouter`), optional `base_url` override, `protocol`, `auth` (`bearer`, `x-api-key` or `custom`), `auth_header`, extra `headers`, and the user model profiles (`enabled`, `visible`, `alias`, `reasoning_level`, `overrides`, `is_custom`). Plaintext `api_key` is accepted only as a legacy field and is migrated immediately.
- `global_web_search` — global permission for web search (off by default). A request searches the web only when global search and the per-request flag are on, and search is available: the model supports native search, or an external engine is used (`effective_web_search`).
- `web_search_engine` — search engine choice: `auto` (default), `native`, `parallel` or `exa`. `auto` uses the provider's native search when the model supports it, otherwise a configured external engine (Parallel first, then Exa). External engines work with any chat model: they search the web themselves and pass numbered sources to the model as context. Parallel and Exa API keys are stored in secure storage (`search:parallel`, `search:exa`), never in `config.json`, and are sent only to the matching search API.
- `auto_detect_capabilities` — automatic capability detection (on by default). Priority: manual overrides → catalog metadata → model ID heuristics → safe text-only default. When off, only manual overrides apply and selecting another model does not change the flags.
- `hotkey` — global combination that shows or hides the window, such as `Ctrl+Space`, `Alt+Space`, `Ctrl+Shift+Space`. Easy to change in **Settings → Input** by pressing the keys; the new combination takes effect immediately. When editing the file, restart Ping; an invalid value falls back to `Ctrl+Space`.
- `voice_hotkey` — global combination that opens the window and starts voice input right away (default `Ctrl+Shift+Space`). If voice input is disabled or unavailable, the window still opens and a notification appears. Configured in **Settings → Input**; when editing the file, restart Ping. Both hotkeys must be different.
- `system_prompt` — optional system message, empty by default and not sent when empty. Can be edited in **Settings → Providers & models → System prompt**; changes are saved automatically.
- `screen` — which monitor opens the window: `primary` (default), `active` (monitor of the active window), `cursor` (under the mouse pointer) or `custom` (a specific monitor).
- `monitor` — identifier of the monitor for `screen: "custom"`; chosen in settings, empty means primary.
- `position` — where the window appears: `center-below` (default, slightly below center), `center-above`, `top-center`, `bottom-center`, `top-left`, `top-right`, `bottom-left`, `bottom-right`. Top positions grow downward with the input bar staying at the top and the chat growing below it; bottom positions grow upward with the input bar staying at the bottom.
- `calculator` — inline calculator mode, `true` by default.
- `voice_input` — microphone button for voice input, `true` by default. It is unavailable if WebView2 doesn't support the Web Speech API.
- `voice_language` — speech recognition language as a BCP 47 code (for example `ru-RU` or `en-US`); empty uses the system language. Can be chosen in **Settings → Localization**.
- `close_protection` — accidental-close protection level from `1` to `4` (default `3`): `1` off, `2` while typing or dictating, `3` also during generation, `4` also while a finished answer is shown. Each level includes the previous ones. Can be changed with the slider in **Settings → Window & screen**.
- `ui_language` — interface language ID: `builtin:ru-RU` or `builtin:en-US` for the built-in languages, or the file name without `.json` for a user language file (for example `de-DE` or `ru-RU-fork`); empty (default) uses the system language, falling back to English if there is no translation for it. Old values with a language code such as `ru-RU` are still recognized. Chosen in **Settings → Localization**.
- `theme` — interface theme ID: `builtin:dark`, `builtin:light`, `builtin:ocean-dark`, `builtin:ocean-light`, `builtin:violet-dark`, `builtin:violet-light`, `builtin:amber-dark`, `builtin:amber-light`, `builtin:mono-dark`, `builtin:mono-light` or `builtin:custom` for the built-in themes, or the file name without `.json` for a user theme file (for example `my-theme`); empty (default) uses the built-in dark theme. Old short values like `dark`, `light`, `custom` and built-in slugs like `ocean-dark` are still recognized. Chosen in **Settings → Appearance**.
- `onboarding_done` — whether the first-launch setup wizard has been completed or skipped; existing configs without this field are treated as already configured and do not show the wizard.
- `OPENROUTER_API_KEY` and `PING_MODEL` environment variables override the corresponding config fields (`OPENROUTER_API_KEY` is the OpenRouter key; `PING_MODEL` overrides the active model).
- `PING_MOCK=1` streams a canned response instead of calling the selected provider, for UI work without a key.

The config is re-read on every request, so no restart is needed after editing (the hotkey can be changed in settings without restarting, or in the file with a restart). API keys are kept only in secure storage (Windows Credential Manager via keyring, with a DPAPI current-user encrypted fallback file), sent only to their own provider's configured endpoint or search API, and all provider and search HTTP requests are made from the Rust backend. After saving, the settings window receives only a boolean and a masked hint (`••••1234`) instead of the raw key; error and network messages redact keys and authorization headers. The cached model catalog is stored separately in `%APPDATA%\ping.desktop\models-cache.json`.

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

Text values are sanitized when read (HTML/script markup is stripped) and always rendered as plain text, so editing a file by hand in the folder is safe. Use **Settings → Localization** to:
- select the interface language (system by default, falling back to English);
- drag and drop a JSONC file onto the drop area — a file with the same name asks for confirmation before replacing, while a different file name with the same `code` is added as a separate variant;
- **Open languages folder** — opens the languages folder;
- **Create translation template** — creates `new-language.json` (or `new-language-2.json` and so on if that name is taken) with all current keys and groups prefilled with the default (English) text, so you only need to replace values with your translation;
- use the actions menu of a language: **Edit** (user files only; on Windows opens the system "Open with" chooser, otherwise the default editor), **Fork** (creates a copy with `fork` appended to the name and code, e.g. `English fork`, `en-US-fork`), **Delete** (user files only, with confirmation).

Built-in languages cannot be deleted or edited directly — fork them first. Deleting the currently selected language switches the interface back to the system language (or English fallback).

### Theme files

Ping ships with read-only built-in themes Dark, Light, Ocean Dark, Ocean Light, Violet Dark, Violet Light, Amber Dark, Amber Light, Mono Dark and Mono Light, plus the editable built-in **Custom** theme stored as `custom.json` in the themes folder (built-in theme names are shown in the interface language):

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

`window` controls the collapsed input width and expanded chat width with their min/max bounds in DIPs (monitor DPI and screen bounds are respected, so the window never overflows a smaller monitor); `max_height_ratio` is the share of monitor height the window may occupy. `fonts.ui` and `fonts.code` are used for regular text and code separately, with fallback stacks appended automatically; built-in themes use common system fonts (Segoe UI for the interface, Consolas for code), and on light themes the code background matches the main window background. `accent_contrast` sets the icon/text color on accent controls such as the microphone button (white on the built-in themes, so icons and switch knobs stay readable on the orange accent). `spacing` adjusts the main content paddings/gap and input bar paddings. If a text color is too close to the background it is used on, the theme gets a yellow warning icon with an explanation in the tooltip (expanding lists the warnings; an exact match says the text will not be visible), and missing fields are listed too.

Use **Settings → Appearance** to select a theme, drag and drop a theme JSONC file (replacement by file name asks for confirmation), open the themes folder, create a template, and edit/fork/delete user themes from the actions menu. **Create theme template** creates `new-theme.json` (or `new-theme-2.json` and so on) prefilled with all current keys and the default Dark theme values. All built-in themes except Custom can be forked but not edited or deleted directly; Custom can be edited in the file or in settings; deleting the selected user theme returns to the default dark theme.

Below the theme list, **Theme settings** provides real-time controls for Custom and user themes: color pickers with hex fields (including `accent_contrast`), interface/code fonts and sizes, collapsed/expanded window widths with their min/max bounds, minimum height, max height ratio and main spacing. Every change is previewed immediately in all Ping windows (including the notification window), theme warnings update during preview, and invalid values are highlighted and are neither previewed nor saved until fixed. An unsaved-changes bar appears with **Save** / **Discard** buttons. Saving writes the theme back to its JSONC file; discarding restores the saved look. Switching to another theme or closing settings with unsaved changes asks to save, discard or cancel. For Custom there is also a **Reset theme** button that returns all fields to the default Dark values (then **Save** applies them or **Discard** restores the previous state). Read-only built-in themes show a message with a hint to fork them.

### Providers and models

Everything is configured in **Settings → Providers & models**; the selection is saved immediately. Settings are grouped into cards: active provider and model, provider connection, models (with capability auto-detection), and collapsible **Web search** and **System prompt** cards. The collapsible cards show a short status summary and open automatically while searching settings.

- **System prompt:** the collapsible **System prompt** card stores your instruction for the model before every request. It is saved automatically; an empty field means no system message is sent.
- **Presets:** OpenAI, Anthropic, Google, DeepSeek, OpenRouter; gateways and hostings Groq, Together AI, Fireworks AI, Hugging Face, Cerebras, Perplexity; direct APIs xAI (Grok), Mistral, Cohere; local runtimes Ollama, LM Studio and vLLM (no API key required); and a **Custom provider** (`base_url`, protocol, authorization format, optional headers and API key).
- **Protocols:** `openai_compat` (`/chat/completions`), `openai_responses` (`/responses`), `anthropic_native` (`/messages`), `gemini_native` and `cohere_native` (`/v2/chat`). The provider config stores the protocol and the API root (`base_url`); Ping appends the protocol-specific paths for requests and `/models` itself, so the format is never guessed from the domain. OpenAI, Perplexity and xAI presets use the Responses API, Anthropic/Google/Cohere use their native protocols, and the rest use OpenAI-compatible endpoints. A custom provider can use any of the five protocols.
- **Authorization:** Bearer, `x-api-key` or a custom header. Presets fill in their own defaults (for example `x-goog-api-key` for Google and the `anthropic-version` header for Anthropic).
- **Model catalog and profile:** **Load list** calls the provider's models endpoint and caches the raw IDs plus any metadata the API returns in `models-cache.json`. **Hide list / Show list** collapses the list, **Add custom model** adds your own ID and display name, the filter finds models by ID or name, and **All / In selector** switches between the full list and only enabled models marked visible; a counter shows how many models are shown and how many are in the selector. Each model has a user profile: enabled, visible, display name/alias, reasoning level and manual overrides. Every model row also has a delete button with confirmation; it removes the profile entry and the model from the current list, and if it came from the provider catalog, **Reload list** brings it back. Only enabled models marked visible are offered in the **Model** selector next to **Provider** and in the main-window quick settings; a newly selected or added model becomes visible automatically, while hiding or disabling the active model switches to the next visible one or clears the selection if there is none. Custom and profile-only entries are never overwritten by a catalog refresh.
- **Capabilities:** images (input/vision, including photo attachments), files, video, audio, reasoning + level (off/low/medium/high), streaming, optional context window and output token limit. Changing a capability checkbox creates a manual override for that model; **Reset overrides** removes them. Unchecking streaming makes Ping send a non-streaming request and show the finished answer at once.
- **Auto-detection:** with the switch on, capabilities come from the priority chain **manual override → catalog metadata → model ID heuristics → safe text-only default**. With the switch off, only manual overrides and streaming are enabled; switching the active model does not rewrite any flags, and validation still runs before sending.
- **Web search:** the collapsible **Web search** card shows in its header whether search is on and which engine is selected; its global switch only permits search, the **Search engine** selector chooses `auto`, `native`, `parallel` or `exa`, and the card stores API keys for Parallel and Exa in secure storage (a status line shows whether the system keyring or the DPAPI fallback is used). Keys are entered as masked fields and are never shown again after saving; every key field (provider, Parallel, Exa) has a **Delete key** button that is enabled when a key is saved and removes it. Native search uses provider-specific parameters only when `effective_web_search` is true: a web plugin for OpenRouter, the `web_search` tool for OpenAI/xAI/Perplexity Responses and Anthropic, `google_search` for Gemini, `deepseek_web_search` for DeepSeek, and `web_search_options` for OpenAI-compatible providers where you enabled search manually. External engines (Parallel Search API or Exa Search API) are called from Rust with their own key, and the numbered results (title, URL, snippet) are added to the request as a system context block without native search parameters. `auto` prefers native search when the model supports it and otherwise uses a configured external engine; if neither is available the request goes without search parameters. The settings page warns when the selected engine has no key, that some providers charge for web search, and when search will not be used.
- **Web search in chat:** while an effective search request is running, the answer shows one collapsible **Web search** block (collapsed by default): a shimmering **Searching the web…** header (same shimmer pace as reasoning), and — when expanded — the streaming search log (query, engine, found sources, source list) together with source chips with title and domain. Links returned by providers (OpenAI-compatible annotations/citations, Responses API annotations and `search_results`, Anthropic web search results and citations, Gemini grounding chunks) and external search results are collected as chips; numeric citation markers like `[1]` or `[2][3]` in the answer become clickable links to the matching source for every search engine, and links inside the Markdown answer are rendered as small chips. All chips open in the system browser.
- **Validation:** before a request is sent, Ping checks that a model is selected and enabled, the provider key is present where required (local runtimes and the custom provider may omit it), the base URL is valid, and attachments are supported by the model and protocol. An unsupported attachment stops the request with a localized error before anything is sent. **Test connection** sends a tiny test request with the selected provider and model and reports the reply time or the error inline; it is available both in the setup wizard and in **Providers & models → Provider and model**.
- **Attachments:** the round `+` button on the left of the input bar opens a separate dropdown window outside the main window with **File**, **Photo**, **Video**, **Audio**, and a visually grouped pair of **Screenshot screen** / **Screenshot selected area** buttons. Types unsupported by the active model are disabled (for example audio or files on a text-only model). The menu appears over the chat next to the `+` button and is clamped to the screen; clicking inside it never closes the input window. Choosing a file opens the system picker (the main window stays open while it is shown); screenshots are captured by Ping itself and added as PNG attachments (screenshots are currently Windows-only; the input window is left out of the captured image without flicker, and selected-area mode shows the frozen screen dimmed with the input window absent while you drag a rectangle, `Esc` cancels). You can also paste a screenshot, photo, video, audio file or document directly into the input field with `Ctrl+V`: the clipboard contents are added as attachments when the active model and protocol support them, otherwise Ping shows a localized error. Images and video appear as small square previews, other files as name/size chips; clicking a photo, video or screenshot preview opens it in the system default viewer, and each attachment can be removed with the centered X button before sending. Sent messages keep the same previews for photos, videos and screenshots (and name chips for other files). Up to 8 attachments per message, 10 MB per file and 20 MB total. Attachments are sent as message content parts converted for each protocol (OpenAI-compatible `image_url`/`input_audio`, Responses `input_image`/`input_file`/`input_audio`/`input_video`, Anthropic image/PDF document blocks, Gemini `inline_data`, Cohere image blocks); OpenRouter requests with attachments automatically use its Responses API, where image, PDF, audio and video inputs are supported. Older heavy attachments in history are replaced with a text note when the session payload grows too large.
- **Quick settings:** the round sliders button next to `+` opens a separate dropdown window with provider, model (only enabled and visible), reasoning level, and settings-style switches for web search, calculator and voice input, all in one column. Reasoning and web search are disabled when the active model does not support them; the default reasoning level is labeled **Model default** because the model keeps its own default reasoning (which may be on), and **Disabled** explicitly asks the provider to turn reasoning off where supported. Changes are saved immediately through the same settings commands as the settings window, and the menu opens as a separate window over the chat next to the input bar, clamped so it is never cut off by the screen edge.

### Choosing a model

- If your key has a `$0` limit, paid models return `403 Key limit exceeded` — use models with the `:free` suffix or `openrouter/free` (the router picks an available free model itself).
- Free models are often queued or rate-limited with 429 at the provider. If the model doesn't respond within 90 seconds, Ping shows an error; if it's silent for more than 4 seconds, a "Thinking…" hint appears.
- Reasoning output is shown in a collapsible block above the answer: `reasoning` / `reasoning_content` / `reasoning_details` chunks on OpenAI-compatible APIs, `thinking` blocks from Anthropic, thought parts from Gemini, and reasoning events from the Responses API.

### Tray menu

Right-click the Ping icon in the system tray:

- **Settings** — opens the settings window with search across categories and individual settings (**Window & screen**, **Input**, **Startup**, **Appearance**, **Localization**, **Providers & models**). In **Window & screen** you can choose the screen on cards with animated diagrams (primary, active, under cursor, or a specific monitor), pick the window position on a screen diagram, and set the accidental-close protection level with a four-point slider. In **Input** you can set the window hotkey and the voice input hotkey (press the keys instead of typing) and toggle calculator mode and voice input; if voice input is not supported, its toggle is disabled with an explanation. In **Providers & models** you can also edit the system prompt that is sent with every request. In **Startup** you can turn autostart with Windows on or off. In **Appearance** you choose a theme (one of the built-in themes such as Dark, Light, Ocean, Violet, Amber or Mono in dark/light variants, or a user JSONC file), drag and drop theme files, open the themes folder, create a theme template, edit/fork/delete custom themes from their actions menu, and see legibility warnings for low-contrast or invisible text. In **Localization** you choose the interface language (system language by default, falling back to English), add localization JSONC files by drag and drop, open the localization folder, create a translation template, edit/fork/delete languages from their actions menu (with confirmation for deletion), and choose the voice input language with a dropdown input: typing filters the languages, and empty or unknown input is not saved (popular languages first, plus many more). In **Providers & models** you select the active provider and model, enter API keys (saved into the system credential store and shown only as a masked hint), base URLs and custom headers, load or hide the provider model catalog, add or delete models, filter models to all or only those in the selector, edit model profiles (visibility, alias, reasoning level, capabilities, context and output limits), switch automatic capability detection and allow web search, and edit the system prompt in collapsible cards; see [Providers and models](#providers-and-models).
- **Autostart** — toggles starting Ping with Windows (a checkmark ✓ means enabled); the same setting is available in **Settings → Startup**.
- **Quit** — fully quits the app.

Ping does not start with a visible window: it lives in the tray and waits for the hotkey.

## Features

- **Global hotkey** — `Ctrl+Space` (configurable in settings) shows or hides the window from anywhere. Each opening starts a new session. A second hotkey, `Ctrl+Shift+Space` by default, opens the window and immediately starts voice input; if voice input is disabled or unavailable, the window opens and a notification explains it.
- **Screen and position** — the window can open on the primary monitor, the monitor with the active window, the monitor under the cursor, or a chosen monitor, and at a chosen position (slightly above/below center, top/bottom center, corners). Top positions grow downward with the input bar staying at the top, bottom positions grow upward with the input bar staying at the bottom; the close confirmation toast appears on the opposite side of the window.
- **Input field** — grows with multi-line text up to 120 px and then scrolls; voice dictation appends to whatever is already typed.
- **Streaming answers** — the window grows with the answer, up to 72% of the monitor height (or the theme's max height ratio), then scrolls internally. The view follows new text only while you are at the bottom; scrolling up stops following until you scroll back to the bottom.
- **Follow-up questions** — within one session the whole conversation is sent with each request. Closing the window resets the session; history is never written to disk.
- **Providers and models** — choose among 17 built-in presets and a custom provider, with per-provider keys stored in the OS credential store (keyring, DPAPI fallback), base URLs, protocols and authorization; load and cache each provider's model list, add or delete models, and keep per-model profiles (enabled/visible flags, alias, reasoning level, capabilities, context and output limits). The **Model** selector next to **Provider** lists only models marked visible. Optional web search is applied only when the global switch, the model capability and the request flag all agree. See [Providers and models](#providers-and-models).
- **Web search in chat** - searching is shown as one collapsible block with a shimmering header, a streamed search log and compact source chips with title and domain (collapsed by default); Markdown links in the answer are styled as small clickable chips. Native provider search and external engines (Parallel, Exa) are supported.
- **Screenshots** - take a full-screen or selected-area screenshot from the attachments menu and send it as a photo. Ping's own windows (including the input window) are excluded from the capture without hiding or flashing the input window; in selected-area mode the screen is frozen without the input window, the input window stays hidden while you choose a rectangle (`Esc` cancels), and the selected area is cut from that frozen image.
- **Attachments and quick settings** — attach photos/images, video, audio and files from the input bar or paste them with `Ctrl+V` (if the active model supports the type), see previews in pending and sent messages, and switch provider, model, reasoning level, web search, calculator and voice input from the quick settings panel in the same bar.
- **Markdown and code** — answers are rendered as GFM (headings, lists, checklists, tables, quotes, links, inline code, code blocks) and sanitized. Code blocks are syntax-highlighted with automatic language detection, show the language name and an icon copy button that expands on hover; the full answer has an icon copy button. Links open in the system browser. Images in Markdown are not displayed (CSP forbids external images).
- **Calculator** — type an arithmetic expression (`2+2*2`, parentheses, `^`, `**`, `%`, also `×`, `÷` and decimal commas) and the result appears inline in orange (`= 6`). `Enter` does not send such input to the model; with the caret in the field and no selection, `Ctrl+C` copies the result. Can be turned off in **Settings → Input** — then expressions are sent as regular text.

  ![Inline calculator](docs/calc.png)

- **Voice input** — microphone button using the Web Speech API (hidden if WebView2 doesn't support it or voice input is turned off in **Settings → Input**; then only the send button remains). The voice input hotkey (default `Ctrl+Shift+Space`, configurable in **Settings → Input**) opens the window and starts dictation right away; when voice input is off or unavailable, the notification says so. The recognition language is chosen in **Settings → Localization** (system language by default; falls back to `ru-RU` if WebView2 reports no language). While recording, `Space` stops recording, `Enter` stops and sends; sending a message or hiding the window also ends recording.
- **Interface localization** — Russian and English are built in; you can add more languages as JSONC files in **Settings → Localization** (drag and drop onto the language area), fork or edit them, create a ready template, and remove added ones with confirmation. Missing keys fall back to English and are shown as a warning. The interface uses the system language by default and falls back to English if no translation exists for it. See [Localization files](#localization-files) for the file format.
- **Interface themes** — Dark, Light, Ocean, Violet, Amber and Mono (each in dark and light variants) are built in, plus an editable built-in Custom theme; built-in names are localized; custom JSONC themes change colors (including `accent_contrast`), UI and code fonts/sizes, collapsed/expanded window widths and main spacing. Custom and user themes can be edited live in **Settings → Appearance** (previewed in all windows with Save/Discard) or directly in their JSONC file; Custom can be reset to the Dark defaults. Switching between light and dark themes smoothly transitions colors (respecting reduced motion). The window adapts to monitor DPI and size, and theme warnings flag low-contrast or invisible text. See [Theme files](#theme-files) for the format.
- **Cancellation** — the send button turns into a stop button during generation; `Esc`, clicking outside, or the hotkey do not cancel generation or hide the window.
- **Autostart** — optionally starts Ping with Windows, hidden in the tray; toggle it in **Settings → Startup** or from the tray menu.
- **Tray** — double-click opens the input window without resetting an already open session; right-click opens the menu with settings, autostart and quit.
- **Lightweight** — native Rust backend, no bundler, no background work while idle.

## Protection against accidental closing

The protection level is chosen with a slider in **Settings → Window & screen** (it can also be controlled with the arrow keys and `Home`/`End` when focused): 1 — off, 2 — while typing or dictating, 3 — also while an answer is being generated (default), 4 — also while a finished answer is shown. Each level includes all previous ones.

When protected, Ping asks for confirmation before closing: the first close attempt (`Esc`, clicking outside, or the hotkey) does not close the window — a small toast **"Repeat the action to close"** appears next to it for a while (above for bottom positions, below for top positions). Repeat any close action during that time (second `Esc`, second click outside, hotkey again) to force close. While voice input is active, clicking outside does not close the window at all.

When calculator mode is enabled, a draft that is only a valid math expression, or an idle window with no text, closes without confirmation. The prompt hides and the confirmation resets when you type, send, start or stop voice input, close, or when the window stops being protected.

## Warning: fullscreen games

When you play a game in **exclusive fullscreen** and switch to another window, the monitor may briefly go black or flicker — the same thing happens when you invoke Ping over such a game, because Ping is an always-on-top window and Windows performs a fullscreen display-mode switch. This is Windows behavior, not something Ping can avoid.

**Workaround:** run the game in **Windowed** or **Borderless Windowed** mode — invoking Ping then appears without the black-screen flicker.

## Resource consumption and stack

Ping is designed to stay out of the way: while hidden in the background it uses near-zero CPU with no polling or network activity. Most of the memory belongs to WebView2: right after launch in the background the processes total about 90 MB of private working set (8 processes: the Rust process and its WebView2 helpers), and about 120–130 MB after the window has been opened and used. The Rust process itself is about 5 MB of private working set (around 30 MB working set). Conversation history lives only in memory.

Stack:

- **Backend:** Rust, Tauri v2 (tray, global shortcut, opener, autostart plugins), `reqwest` with rustls and `tokio` for HTTP/SSE streaming; network requests to the selected provider are made from Rust.
- **Frontend:** vanilla HTML/CSS/JavaScript, no bundler or frameworks; vendored `marked` (GFM), `DOMPurify` (sanitization) and `highlight.js` (syntax highlighting).
- **Platform:** Windows WebView2, config in a plain JSON file under `%APPDATA%`.

## Controls

| Action | Control |
| --- | --- |
| Show/hide window | `Ctrl+Space` (or your configured `hotkey`) |
| Open window and start voice input | `Ctrl+Shift+Space` (or your configured `voice_hotkey`) |
| Send | `Enter` |
| Line break | `Shift+Enter` |
| Stop recording and send | `Enter` while dictating |
| Stop recording | `Space` while dictating |
| Close | `Esc`, click outside, or the hotkey |
| Copy calculator result | `Ctrl+C` with the caret in the field and no selection |
| Open tray menu | Right-click the tray icon |
| Open settings | Right-click the tray icon → **Settings** (search: `Ctrl+F`, close: `Esc`) |
| Change screen, position or close protection | **Settings → Window & screen** |
| Change window/voice hotkeys, calculator or voice input | **Settings → Input** |
| Edit the system prompt | **Settings → Providers & models** → **System prompt** |
| Enable or disable autostart | **Settings → Startup** (or tray → **Autostart**) |
| Change interface language | **Settings → Localization** → **Interface language** |
| Add an interface language | **Settings → Localization** → drag a JSONC file onto the drop area |
| Fork, edit or delete a language | **Settings → Localization** → actions menu (⋮) on the language |
| Create a translation template | **Settings → Localization** → **Create translation template** |
| Change voice input language | **Settings → Localization** → **Voice input language** |
| Change theme | **Settings → Appearance** → **Theme** |
| Add a theme | **Settings → Appearance** → drag a JSONC file onto the drop area |
| Fork, edit or delete a theme | **Settings → Appearance** → actions menu (⋮) on the theme |
| Create a theme template | **Settings → Appearance** → **Create theme template** |
| Edit Custom or a user theme live | **Settings → Appearance** → **Theme settings** → **Save** / **Discard** |
| Reset the Custom theme | **Settings → Appearance** → **Theme settings** → **Reset theme** |
| Choose the provider and model | **Settings → Providers & models** → **Provider** / **Model** |
| Enter a key or change a provider's endpoint | **Settings → Providers & models** → **Provider settings** |
| Test the provider connection | **Settings → Providers & models** → **Test connection** |
| Run the setup wizard again | **Settings → Other** → **Setup wizard** → **Open setup wizard** |
| Load or hide the model list | **Settings → Providers & models** → **Load list** / **Hide list** |
| Add a custom model | **Settings → Providers & models** → **Add custom model** |
| Delete a model from the list | **Settings → Providers & models** → trash button on the model |
| Delete a saved API key | **Settings → Providers & models** → **Delete key** |
| Edit model capabilities, limits or reasoning level | **Settings → Providers & models** → expand a model (chevron) |
| Toggle capability auto-detection or web search | **Settings → Providers & models** → **Capability auto-detection** / **Web search** |
| Choose the search engine or enter Parallel/Exa keys | **Settings → Providers & models** → **Web search** |
| Attach files, photos, video, audio or take a screenshot | `+` button on the left of the input bar |
| Paste a screenshot, photo, video, audio or file | `Ctrl+V` in the input field |
| Open quick settings | Sliders button in the input bar (provider, model, reasoning, search, calculator, voice) |

## Developing the UI without a key

```powershell
$env:PING_MOCK="1"; npm run dev
```

Instead of calling the selected provider, a predefined response is streamed (`mock_stream` in `src-tauri/src/lib.rs`).

## What's not done yet

- Audio recording as an attachment - not implemented; attaching existing image/video/audio/document files works, and screenshots are Windows-only.
- Optional local conversation saving (off by default; history is not saved now).
- Cross-platform support (macOS/Linux); Windows is the primary target.

# DESIGN_SYSTEM.md — Ping

UI and design system specification for **Ping**, a lightweight desktop assistant (primary target: Windows; designed for minimal background CPU/RAM usage in a Rust / Tauri + lightweight web frontend stack).

---

## 1. Principles
- **Lightweight visuals by default:** avoid heavy 3D/shader scenes or expensive real-time backdrop blur in the default look. Use lightweight 2D CSS/SVG animations, subtle top/bottom specular edge highlights ("Liquid Glass" rim) and soft layered shadows to create depth cleanly.
- **Defaults, not hard rules:** the tokens, fonts, geometry and effects below describe the default theme. Themes can override window/spacing/font fields, and animations respect reduced-motion preferences.
- **Tokens first:** use the color tokens below instead of ad-hoc values. Shadows are built from black/white alpha layers (with lighter alphas on light themes); no extra color keys are required.
- **One accent, used sparingly:** warm orange marks primary actions, current selection, links, brand signal and state indicators — not decoration or large fills.
- **Restraint and clarity:** compact task-oriented layout, one icon family, readable labels; no uppercase eyebrow labels or decorative numbering.

---

## 2. Color Tokens

| Token | Value | Usage |
| :--- | :--- | :--- |
| `--bg-canvas` | `#0D0C0B` | Main window and answer canvas background (deep warm graphite) |
| `--bg-surface` | `#161412` | Cards, secondary controls, surfaces |
| `--bg-surface-elevated` | `#1E1B18` | Hover and active states, notifications, popovers |
| `--bg-code` | `#11100E` | Inline code, code block surfaces, inset menu sections, context preview |
| `--accent-gradient` | `linear-gradient(180deg, #FF6B1A 0%, #E6480B 100%)` | Primary brand accent (primary buttons, switches, microphone, slider thumb/fill) |
| `--accent-solid` | `#FF6214` | Solid warm orange fallback, focus highlights, links, icons, signal mark, inline calculation result |
| `--accent-glow` | `rgba(255, 102, 26, 0.25)` | Soft offset glow for active accent states, logo drop shadow and signal pulse |
| `--accent-contrast` | `#ffffff` | Theme token for icons/text on accent controls (white on accent backgrounds in built-in themes; editable per theme) |
| `--glass-highlight-top` | `rgba(255, 255, 255, 0.14)` | Subtle top inner edge specular highlight (Liquid Glass rim) |
| `--glass-highlight-bottom` | `rgba(255, 255, 255, 0.05)` | Subtle bottom inner edge reflection |
| `--border-subtle` | `rgba(255, 255, 255, 0.07)` | Hairline borders and dividers |
| `--text-primary` | `#F5F3F0` | Main text, headings, active labels |
| `--text-secondary` | `#A39E98` | Secondary text, descriptions, inactive controls |
| `--text-muted` | `#69645E` | Placeholders, subtle hints, collapsible reasoning text, metadata |

Model capability icons use theme tokens with light/dark variants: `--cap-images` (blue), `--cap-files` (amber), `--cap-video` (violet), `--cap-audio` (green), `--cap-reasoning` (rose), `--cap-web-search` (cyan); streaming uses `--accent-solid`. Warnings use the existing amber `#f5be3c` convention (`rgba(245, 190, 60, 0.07–0.1)` tint, `0.35` border). Subtle accent tints for selections and automatic-context chips use `color-mix(in srgb, var(--accent-solid) 6–10%, <base surface>)` with `color-mix` borders instead of new color keys.

---

## 3. Liquid Glass Highlights & Elevation
Preserve subtle top and bottom specular highlights across surfaces and accent controls without heavy GPU backdrop blur by default:
- **Surfaces, Cards & Notifications:** combine `1px solid var(--border-subtle)` with `inset 0 1px 0 0 rgba(255, 255, 255, 0.14), inset 0 -1px 0 0 rgba(255, 255, 255, 0.05)` (softer `0.07/0.03–0.05` on inset cards and nested surfaces).
- **Orange Accent Controls:** use `var(--accent-gradient)` paired with a delicate top/bottom inner glass rim (`inset 0 1px 0.5px 0 rgba(255, 255, 255, 0.35), inset 0 -1px 0.5px 0 rgba(255, 200, 160, 0.18)`) and soft warm glow (`0 3px 10px–4px 16px var(--accent-glow)`). Avoid zero-offset accent halos on selected cards/rows; selection uses an accent border plus a subtle tinted background.
- **Floating windows have transparent shadow margins:** main/settings/onboarding windows carry `10px` transparent body padding and render the rounded card inside; menu windows use `16px` padding around a `288px` card; the toast window uses a `360×68` window with `14px` padding. Outer shadows use tight layered black-alpha shadows so they render fully inside the transparent margins:
  - main / settings / onboarding cards: `0 1px 2px rgba(0,0,0,0.30), 0 3px 8px rgba(0,0,0,0.22)` (light theme: `0.08` / `0.10`);
  - menu cards: `0 2px 6px rgba(0,0,0,0.28), 0 8px 16px rgba(0,0,0,0.26)` (light: `0.08` / `0.12`);
  - provider cards / inset cards: `0 1px 2px rgba(0,0,0,0.18), 0 8px 18px rgba(0,0,0,0.14)` (light: `0.05` / `0.06`);
  - toast: `0 2px 5px rgba(0,0,0,0.30), 0 6px 12px rgba(0,0,0,0.26)`;
  - source popover: `0 2px 6px rgba(0,0,0,0.30), 0 8px 18px rgba(0,0,0,0.28)` (light: `0.08` / `0.12`).

---

## 4. Typography, Grid & Radii
- **Spacing Grid:** `4px` base unit (`8px`, `12px`, `16px`, `20px`, `24px`). Main window theme defaults: `content_padding_x: 20`, `content_padding_y: 18`, `content_gap: 14`, `bar_padding_x: 7`, `bar_padding_y: 7`.
- **Default Fonts:**
  - UI & prose: `Segoe UI`, `system-ui`, `-apple-system`, sans-serif.
  - Monospace / code: `Consolas`, `ui-monospace`, monospace.
  - Numeric values / keycaps: `font-variant-numeric: tabular-nums` where numeric.
  - UI remains on the system font stack; brand character comes from the vector signal mark and iconography, not a custom display font.
- **Type Scale & Line Height:**
  - Window/settings headings: `19px–22px`, `font-weight: 600`, tight tracking on large headings only.
  - Section/card titles: `13.5px–14px`, `font-weight: 600`.
  - Message & answer copy: `14.5px–15px`, `line-height: 1.5–1.55`.
  - Controls, menus, keycaps: `12.5px–13px`; quick-settings labels `11px` muted with `13px` values.
  - Hints, captions, metadata: `11px–12.5px`.
  - Inline numeric citation links: `0.82em` relative to body text with `line-height: 1.25`.
- **Border Radii:**
  - Main window: `26px` — collapsed height is `52px` (plus theme spacing), producing a true capsule.
  - Settings window: `18px`; onboarding window: `20px`.
  - Cards, menus, notifications, surfaces: `10px–14px` (provider/onboarding cards `12px–14px`, menu cards `12px`).
  - Inputs, hotkey buttons, segmented buttons: `8px–10px`.
  - Code blocks & inline code: `6px–10px`.
  - Circular controls: `50%`.

---

## 5. Components

### 5.1. Main Window & Input Bar
- **Geometry:** default theme width is `600px` outer (min `340`, max `960`) with `10px` transparent padding → visible panel `580×52px`; `min_height: 52`. The panel uses `--bg-canvas`, `26px` radius, `1px solid var(--border-subtle)` border, Liquid Glass rim and outer drop shadow. Height grows with content; `syncHeight` adds the `20px` transparent margin plus `2px` panel borders.
- **Input bar:** anchored at the bottom (top for top-anchored positions), symmetric `7px` padding on both axes, `6px` gap, `50px` min height; a hairline top border appears only when conversation/attachments are shown (`1px solid var(--border-subtle)`). The `36×36px` circular controls sit concentrically with the capsule ends, giving an even `8px` outer gap on all sides.
- **Input field:** `15px` text in `--text-primary`, `24px` line-height, placeholder in `--text-muted`, caret and inline calculation result in `--accent-solid`.
- **Circular icon controls:** `36×36px`, `50%` radius. Send/secondary controls use `--bg-surface` with Liquid Glass rim and `--bg-surface-elevated` on hover; accent controls (microphone) use `--accent-gradient` with `--accent-glow`. Focus states use a `1px` `--accent-solid` outline with offset.
- **Attachments row:** sits above the input row with `8px` gap and `5px` extra top/left/right padding inside the bar padding (`13px` outer clearance from capsule edges so rectangular chips clear the corners). Regular image/video thumbnails are `46×46px` (`10px` radius); other regular files are `34px`-high chips with an extension badge, name and size.
- **Automatic-context attachments:** subtle accent-tinted, never a double accent ring. Selected-text/active-window context chips are `28px`-high icon-only chips (`14px` accent icon, localized tooltip/aria-label); automatic screenshots are `40×40px` thumbnails with a `6px` accent dot; automatic-context file chips are `28px` chips with a tinted border. Prompt-card context chips are icon-only as well.
- **Streaming indicator:** compact vector Ping signal mark (`16px`, accent) with staggered arc/dot opacity pulse (static under reduced motion).

### 5.2. Conversation, Answer & Sources
- **User message:** right-aligned card on `--bg-surface`, `12px` radius, subtle Liquid Glass edge highlights, `--text-primary`, `14.5px` / `1.5`.
- **Assistant answer:** rendered directly on `--bg-canvas` without a colored container box, `15px` / `1.55`. Headings use `font-weight: 600`; list markers and blockquote borders use `--border-subtle`; inline code and code blocks use `--bg-code`.
- **Code block:** `10px` radius, `--bg-code` surface, header panel on `--bg-surface` with a `12px` `--text-secondary` language label and a copy button (`--bg-surface-elevated` on hover, `--accent-solid` confirmation). Scrollbars use theme-derived `color-mix(var(--text-primary) …)` thumbs so they work on dark and light themes.
- **Reasoning & search blocks:** collapsible headers with muted/secondary `13px` labels, chevron rotation and a shimmer while active; body has a left `2px` hairline border and muted `13px` text. The search log scrolls inside its own `150px` area with no visible inner scrollbar, while sources remain fully visible below it.
- **Search sources:** sources section header is `Sources · N` in normal sentence case (`12px`, secondary, accent-independent count); chips show title + domain, `9px` radius, `--bg-surface`, `12px` text, accent link icon.
- **Source details popover:** `--bg-surface-elevated` card, `10px` radius, `9px 11px` padding, max-width `min(300px, 100vw - 16px)`, soft shadow; full title (`12.5px`, `600`), domain (`11px`), optional 4-line clamped snippet (`11.5px`), and full URL (`10.5px`, muted, separated by a hairline top border). Shown on hover/focus of source chips and citation links, clamped inside the viewport, hidden on leave/blur/scroll/anchor removal.
- **Links in answers:** regular Markdown links are compact inline chips (`--bg-surface`, `6px` radius, accent text, small `↗` marker). Numeric citation links get `.citation-link`: `0.82em`, `0 4px` padding, `5px` radius, `line-height: 1.25`, smaller arrow — they stay within body line height. All open externally through the system opener.
- **Errors:** warm signal color (`#FF7A3C`), `13.5px`, pre-wrap.
- **Transitions:** window show/hide, slider moves and content changes use lightweight opacity/transform/width transitions.

### 5.3. Popup Menus (Attachments & Quick Settings)
- **Window:** separate transparent non-activating popup, `320px` outer width with `16px` transparent padding around a `288px` card; `12px` card radius, `--bg-surface`, Liquid Glass rim and layered shadow. The visible card aligns with the bar-row left; card bottom is `6px` above the bar row for bottom-anchored windows (top edge `6px` below the bar for top-anchored windows), overlaying the chat and staying next to the input bar when the chat is expanded.
- **Attachments menu:** `5px` card padding, `2px` gap; items `7px 8px` padding, `7px` radius, `9px` gap, `13px` text, `16px` icons in `--text-secondary` (accent on hover); screenshot pair inside a grouped `--bg-code` container with `8px` radius and hairline divider.
- **Quick settings:** `8px` card padding; header with `17px` accent brand signal mark and `12px` `600` secondary title; two grouped `--bg-code` sections (`10px` radius, `1px` border, `2px` padding). Field rows use a `28px` icon tile (`--bg-surface`, `8px` radius), `11px` muted label and `13px` `500` value in a borderless select with a custom `12px` chevron; switches use the standard `38×22px` track with `16px` knob, icon + label + switch grid. Hover lightens the row and turns the icon accent; focus rings use `--accent-solid`.

### 5.4. Settings Window
- **Window:** frameless `820×560` with `10px` transparent shadow padding; visible panel `800×540`, `18px` radius, `--bg-canvas`, Liquid Glass rim and outer shadow. Header `54px` with `18px` accent signal mark + `Ping · <title>` (`13px`, `600` brand / secondary rest), `32px` search field with `Ctrl+F` keycap hint, and close button.
- **Layout:** compact sidebar (`220px`) with logo/version foot; main pane `18px 22px 20px`; category header `19px` title + `12.5px` description; setting groups separated by `18px` gap, `7px` internal rhythm.
- **Categories (sidebar order):** «Провайдеры и модели» (default), «Ввод и клавиши», «Окно и запуск», «Интерфейс», «Автоматический контекст», «Прочее». Startup is merged into Window & startup, Localization into Interface; voice language lives in Input & shortcuts.
- **Setting headers:** every group title has a `24px` accent-tinted icon tile (`10%` accent tint, `7px` radius, `15px` icon) so scanning is visual, not just text.
- **Selection states:** accent `1px` border + `8%` accent-tinted elevated background; no zero-offset glow. Focus rings `1px --accent-solid` with offset.
- **Controls:** inputs/selects `34–36px` high, `8px` radius, `--bg-surface`/`--bg-canvas` fills; standard `38×22px` switches with accent-gradient checked track and white knob; hotkeys rendered as `22px` keycap `<kbd>` chips joined by muted `+` separators; screenshot action is a three-segment control (`add`/`replace`/`remove`) with icon + label; provider cards are `12px` radius, `12px 14px` padding, soft shadow (the active provider card uses a subtle accent border/tint).
- **Small demos:** calculator example pill (`12 * 8 + 4 = 100`, accent result), voice input pill with accent mic circle and animated wave bars (static under reduced motion), context contents preview (`--bg-code` panel with `26px` accent-outlined chips that reflect the type switches immediately), theme list with `50×32px` color swatches (canvas/surface/accent/text) and selected accent tint.
- **Automatic context:** warning banner uses amber tint/border; level slider card (`12px` radius) with orange level label, bold name, secondary description, gradient fill, `18px` thumb and labels; screen option cards use `4`-column compact layout with animated SVG monitor art and screenshot overlay; lists in two cards with hairline rows.

### 5.5. Onboarding Window
- **Window:** frameless centered `760×660` with `10px` transparent shadow padding; visible card `740×640`, `20px` radius, `--bg-canvas`, Liquid Glass rim and outer shadow; header with Skip and close; footer with Back / progress dots / primary Next (`--accent-gradient` pill, `10px` radius).
- **Welcome:** `80px` vector Ping signal mark (arcs draw on via `pathLength="1"` stroke-dashoffset, dot pops in; static under reduced motion) with accent glow, `Ping` wordmark (`14–15px`, normal case), `27px` slogan, secondary subtitle (not accent), lead paragraph, and a single `14px` feature-list surface with three rows (icon tile + title + description separated by hairlines) instead of three duplicate cards.
- **Language step:** vertically centered content; language choices are compact cards with radio dot, name, code and built-in badge; selected state uses accent border + subtle tint, no glow.
- **Provider / window / placement / appearance:** cards `14px` radius on `--bg-surface`; screen cards use `4`-column compact SVG art; sliders reuse the settings level-slider styles; theme grid uses `4`-column preview cards (`34px` preview art); animated done check mark draws on when the summary slide becomes active.
- **Reduced motion:** all onboarding slide/dot transitions and signal/check animations are disabled.

### 5.6. Notification
- Transparent click-through `360×68` window with `14px` transparent padding around a `--bg-surface-elevated` card; `12px` radius, `--border-subtle` border, Liquid Glass edge highlights, layered soft shadow (`0 2px 5px`/`0 6px 12px`), `--text-primary`, `12.5px` / `1.4`.
- Shown/hidden with a lightweight opacity/transform transition; placed above/below the main window accounting for the main window's `10px` shadow margin and the toast padding.

All animations respect `prefers-reduced-motion`.

---

## 6. Brand Mark & Iconography
- **Vector Ping signal (source of truth for UI):** `24×24` viewBox; dot at `(3.89, 20.02)` radius `2.77`; inner arc radius `8.34` from top to right, outer arc radius `16.21`, both centered on the dot; round line caps, stroke width `5.53`. Uses `currentColor` (`--accent-solid`), matching the proportions of `src/logo.png` (thick rounded bands, dot diameter equal to stroke width). Used in the onboarding welcome (draw-on/pop), settings header, quick-settings header, streaming indicator and setup-wizard group icon.
- **Motion:** onboarding logo arcs use normalized `pathLength="1"` draw-on with staggered delays, dot and summary check use a small spring pop; streaming indicator animates arc/dot opacity in a staggered loop; the done-mark animation is paused while its slide is inactive.
- **Icon family:** authored inline SVGs, `24×24` viewBox, round caps/joins, one stroke weight family — `1.8` for `15–18px` icons and `2` for small `12–14px` icons (chevrons, badges, copy, source icon); filled dot glyphs are reserved for the "more" category icon and capability dots. Icons are always paired with text labels or localized `title`/`aria-label`.
- **`logo.png`:** retained as the raster brand asset; the UI uses the vector equivalent, with a soft `drop-shadow(0 8px 22px var(--accent-glow))` only on the onboarding welcome mark.

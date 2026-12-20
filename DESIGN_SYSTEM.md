# DESIGN_SYSTEM.md — Ping

UI and design system specification for **Ping**, a lightweight desktop assistant (primary target: Windows; designed for minimal background CPU/RAM usage in a Rust / Tauri + lightweight web frontend stack).

---

## 1. Principles
- **Lightweight visuals by default:** avoid heavy 3D/shader scenes or expensive real-time backdrop blur in the default look. Use lightweight 2D CSS/SVG animations and subtle top/bottom specular edge highlights ("Liquid Glass" rim) to create depth cleanly.
- **Defaults, not hard rules:** the tokens, fonts, and effects below describe the default theme. Planned UI customization may override them, and animations respect reduced-motion preferences.
- **Tokens first:** use the color tokens below instead of ad-hoc values.

---

## 2. Color Tokens

| Token | Value | Usage |
| :--- | :--- | :--- |
| `--bg-canvas` | `#0D0C0B` | Main window and answer canvas background (deep warm graphite) |
| `--bg-surface` | `#161412` | Cards, secondary controls, surfaces |
| `--bg-surface-elevated` | `#1E1B18` | Hover and active states, notifications |
| `--bg-code` | `#11100E` | Inline code and code block surfaces |
| `--accent-gradient` | `linear-gradient(180deg, #FF6B1A 0%, #E6480B 100%)` | Primary brand accent (accent controls, brand mark) |
| `--accent-solid` | `#FF6214` | Solid warm orange fallback, focus highlights, links, signal dot, inline calculation result |
| `--accent-glow` | `rgba(255, 102, 26, 0.25)` | Soft outer glow for active accent state and signal pulse |
| `--accent-contrast` | `#ffffff` | Theme token for icons/text on accent controls (white on accent backgrounds in built-in themes; editable per theme) |
| `--glass-highlight-top` | `rgba(255, 255, 255, 0.14)` | Subtle top inner edge specular highlight (Liquid Glass rim) |
| `--glass-highlight-bottom` | `rgba(255, 255, 255, 0.05)` | Subtle bottom inner edge reflection |
| `--border-subtle` | `rgba(255, 255, 255, 0.07)` | Hairline borders and dividers |
| `--text-primary` | `#F5F3F0` | Main text, headings, active labels |
| `--text-secondary` | `#A39E98` | Secondary text, descriptions, inactive controls |
| `--text-muted` | `#69645E` | Placeholders, subtle hints, collapsible reasoning text |

Model capability icons use theme tokens with light/dark variants: `--cap-images` (blue), `--cap-files` (amber), `--cap-video` (violet), `--cap-audio` (green), `--cap-reasoning` (rose), `--cap-web-search` (cyan); streaming uses `--accent-solid`. Warnings use the existing amber `#f5be3c`.

---

## 3. Liquid Glass Edge Highlights
Preserve subtle top and bottom specular highlights across surfaces and accent controls without heavy GPU backdrop blur by default:
- **Surfaces, Cards & Notifications:** Combine `1px solid rgba(255, 255, 255, 0.07)` with `box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.14), inset 0 -1px 0 0 rgba(255, 255, 255, 0.05)`.
- **Orange Accent Controls:** Use `linear-gradient(180deg, #FF6B1A 0%, #E6480B 100%)` paired with a delicate top/bottom inner glass rim (`inset 0 1px 0.5px 0 rgba(255, 255, 255, 0.35), inset 0 -1px 0.5px 0 rgba(255, 200, 160, 0.18)`) and soft warm glow (`0 4px 16px rgba(255, 98, 20, 0.25)`).

---

## 4. Typography, Grid & Radii
- **Spacing Grid:** `4px` base unit (`8px`, `12px`, `16px`, `20px`, `24px`).
- **Default Fonts:**
  - UI & prose: `Segoe UI`, `system-ui`, `-apple-system`, sans-serif.
  - Monospace / code: `Consolas`, `ui-monospace`, monospace.
  - Numeric values: `font-variant-numeric: tabular-nums`.
- **Type Scale & Line Height:**
  - Section headings: `16px–18px`, `font-weight: 600`.
  - Message & answer copy: `14.5px–15px`, `line-height: 1.5–1.55`.
  - Secondary UI text (reasoning, controls, notifications): `13px–14px`.
  - Hints & captions: `12px`.
- **Border Radii:**
  - Main window: `24px`.
  - Cards, notifications, surfaces: `12px–14px`.
  - Code blocks & inline code: `6px–10px`.
  - Circular controls: `50%`.

---

## 5. Components

### 5.1. Main Window & Input Bar
- Main window: `--bg-canvas` surface, `24px` corners, `1px solid var(--border-subtle)` border, and Liquid Glass top/bottom highlights. Width is fixed per `SPEC.md`.
- Input bar anchored at the bottom of the window, separated from the conversation by a hairline divider when content is shown.
- Input field: `15px` text in `--text-primary`, placeholder in `--text-muted`, caret and inline calculation result in `--accent-solid`.
- Circular icon controls: `36×36px`, `50%` radius. Send/dark controls use `--bg-surface` with Liquid Glass rim and `--bg-surface-elevated` on hover; accent controls (microphone) use `--accent-gradient` with `--accent-glow`.
- Active/listening accent state intensifies the glow/ring; focus states use a `1px` `--accent-solid` outline with offset.

### 5.2. Conversation & Answer Window
- User message: right-aligned card on `--bg-surface`, `12px` radius, subtle Liquid Glass edge highlights, `--text-primary`, `14.5px` / `1.5`.
- Assistant answer: rendered directly on `--bg-canvas` without a colored container box, `15px` / `1.55`. Headings use `font-weight: 600`; list markers and blockquote borders use `--border-subtle`; links use `--accent-solid`; inline code and code blocks use `--bg-code`.
- Code block: `10px` radius, `--bg-code` surface, header panel on `--bg-surface` with a `12px` `--text-secondary` language label and a copy button (`--bg-surface-elevated` on hover, `--accent-solid` confirmation).
- Reasoning: collapsible block with muted text, left hairline border, and subtle shimmer while the model is thinking.
- Streaming indicator: compact `--accent-solid` dot with `--accent-glow` pulse.
- Errors: warm signal color (`#FF7A3C`), `13.5px`, pre-wrap.
- Transitions use lightweight opacity/transform CSS animations.

### 5.3. Notification
- Transparent, click-through notification window above the main window.
- Notification card on `--bg-surface-elevated`, `12px` radius, `--border-subtle` border, Liquid Glass edge highlights, soft shadow, `--text-primary`, `12.5px`.
- Shown/hidden with a lightweight opacity/transform transition.

All animations respect `prefers-reduced-motion`.

---

## 6. Brand Mark (Ping Signal)
- Minimalist signal mark built around a central warm-orange dot and two clean signal arcs/bars extending toward the top-right on a warm-dark surface, using a smooth orange gradient (`#FF6B1A` → `#E6480B`), soft ambient glow, and subtle edge highlights while staying clean and legible at any size.

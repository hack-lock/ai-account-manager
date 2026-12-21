# AI ACCOUNT MANAGER — Visual Design System

> **Purpose:** Centralized commercial brand identity, color tokens, typography, logo specifications, reflection rules, and UI component guidelines.  
> **Scope:** Visual identity & UI presentation only. Zero changes to system architecture, tech stack, security model, or development roadmap.  
> **Inspiration:** Canva's color discipline, visual consistency, clarity, and commercial desktop polish — with an entirely original brand identity.

---

## 1. Audit of Previous Phase 2 UI & Branding

Before applying this design system, the existing Phase 2 UI was audited:

| Area | Previous State | Issue | Fix Applied |
|---|---|---|---|
| Color palette | `indigo-500/600` + `cyan-400/500` gradients | Reads as a generic AI-generated dashboard | Replaced with disciplined Deep Navy + Executive Blue + Refined Teal + Balanced Neutrals |
| Logo | Generic rounded-window silhouette with avatar curve & purple/cyan stroke | Feels generic/AI-template-like | Replaced with original geometric **Aligned Compartments** monogram (organization, isolation, control) + full light/dark/sidebar/compact variant pack |
| Token consistency | Inline Tailwind colors repeated per component | Hard to keep consistent across screens | Centralized CSS custom properties & reusable component classes in `src/styles/tokens.css` |
| Geometry & surfaces | Heavy `rounded-2xl` cards, flat surfaces | Slightly puffy web-card feel | Refined desktop radii (`6–12px`), hairline borders, subtle top-edge reflective surfaces |
| Navigation | Fixed 208px left sidebar | Less flexible on smaller Windows laptops | Added smooth collapsible left rail (`220px` ↔ `64px`) |

---

## 2. Color System (Zero Purple, Zero Neon, Zero Rainbow)

Every color below is defined once as a CSS variable in [tokens.css](file:///c:/Users/Admin/OneDrive/Documents/ai%20multi%20tool%20manager/src/styles/tokens.css). Random ad-hoc colors are prohibited.

### Core Brand Tokens

| Role | Token | Hex / Value | Usage |
|---|---|---|---|
| Primary | `--color-primary` | `#2563EB` | Primary buttons, active borders, focus indicators |
| Primary Hover | `--color-primary-hover` | `#1D4ED8` | Hover state for primary actions |
| Primary Pressed | `--color-primary-active` | `#1E40AF` | Active/pressed state |
| Primary Soft | `--color-primary-soft` | `rgba(37, 99, 235, 0.14)` | Selected nav items, subtle active badges |
| Secondary (Deep Navy) | `--color-secondary` | `#132E50` | Structural accents, brand emblem base, headers |
| Secondary Hover | `--color-secondary-hover` | `#1B3D68` | Hover state on navy structural controls |
| Accent (Refined Teal) | `--color-accent` | `#0D9488` | Control highlights, connectivity dot, subtle active indicator |
| Accent Light (Dark UI) | `--color-accent-text` | `#2CC4B5` | Readable teal icons/labels on dark navy surfaces |
| Accent Soft | `--color-accent-soft` | `rgba(13, 148, 136, 0.14)` | Subtle isolated-profile / active indicator tint |

### Neutral Surfaces & Borders

| Role | Token | Hex | Usage |
|---|---|---|---|
| Background (Canvas) | `--color-bg` | `#0B1220` | Main workspace backdrop |
| Surface (Chrome) | `--color-surface` | `#101929` | Title bar, sidebars, toolbars |
| Surface Elevated | `--color-surface-elevated` | `#152033` | Account cards, task cards, dialogs, dropdowns |
| Surface Hover | `--color-surface-hover` | `#1A2840` | Card/row hover state |
| Surface Inset | `--color-surface-inset` | `#0C1422` | Text inputs, well areas, keyboard chips |
| Border Default | `--color-border` | `#1F2F47` | Hairline structural dividers |
| Border Strong | `--color-border-strong` | `#2F4363` | Hover/focused card borders, modal frames |
| Focus Ring | `--color-focus-ring` | `#3B82F6` | Accessible keyboard focus outline |

### Typography Colors

| Role | Token | Hex | Usage |
|---|---|---|---|
| Text Primary | `--color-text-primary` | `#F4F7FB` | Headings, active labels, button text |
| Text Secondary | `--color-text-secondary` | `#A9B8CC` | Descriptions, body copy, secondary controls |
| Text Muted | `--color-text-muted` | `#7487A1` | Section kickers, helper text, disabled labels |
| Text On Primary | `--color-text-on-primary` | `#FFFFFF` | Text on `#2563EB` or `#0D9488` solid fills |

### Semantic Status Colors

| Role | Solid / Border | Text on Dark | Subtle Background |
|---|---|---|---|
| Success | `#059669` / `rgba(16, 185, 129, 0.30)` | `#6EE7B7` | `rgba(16, 185, 129, 0.12)` |
| Warning | `#D97706` / `rgba(217, 119, 6, 0.32)` | `#FCD34D` | `rgba(217, 119, 6, 0.12)` |
| Error | `#DC2626` / `rgba(220, 38, 38, 0.32)` | `#FCA5A5` | `rgba(220, 38, 38, 0.12)` |
| Info | `#2563EB` / `rgba(59, 130, 246, 0.28)` | `#93C5FD` | `rgba(37, 99, 235, 0.12)` |

### Strictly Prohibited Palette Patterns
- Purple / violet / magenta AI gradients
- Pink-purple-blue transitions
- Rainbow or neon accents
- High-blur glowing box-shadows or flashing states

---

## 3. Logo Direction — "Aligned Compartments"

The original logo represents **structured isolation, multi-account management, precision control, and dependability** using clean architectural geometry:
- Three crisp, balanced horizontal/vertical compartment blocks nested inside a rounded-square deep navy vessel.
- Upper-left **executive blue** anchor block (`#2563EB`) representing the primary controller.
- Upper-right **crisp white / steel-silver** compartment representing independent workspace slots.
- Lower **refined teal** foundation bar (`#0D9488` / `#14B8A6`) communicating connectivity, order, and stability.
- Crisp silhouette tested to remain unmistakable at `16×16`, `32×32`, `128×128`, and `512×512`.

### Logo Asset Inventory (`public/brand/`)

| File | Purpose |
|---|---|
| `public/brand/logo-icon-dark.svg` | Master icon-only emblem (dark theme / Windows icon source) |
| `public/brand/logo-icon-light.svg` | Icon-only emblem tailored for light surfaces / docs |
| `public/brand/logo-main-dark.svg` | Full horizontal lockup (emblem + wordmark) on dark surface |
| `public/brand/logo-main-light.svg` | Full horizontal lockup (emblem + wordmark) on light surface |
| `public/brand/logo-sidebar.svg` | Balanced compact mark for sidebar headers |
| `public/brand/logo-compact.svg` | Ultra-clean minimal mark for small badges / tray contexts |
| `public/app-logo.svg` | Active app icon alias matching `logo-icon-dark.svg` |
| `src-tauri/icons/*` | Generated Windows `.ico` and `.png` application icons |

---

## 4. Mirror & Reflection Guidelines

Reflections are subtle, physical, and strictly restrained — never decorative or blurry:
- **Top-edge specular surface (`.surface-reflective`):** A crisp `1px` inner top highlight (`rgba(255, 255, 255, 0.08)`) paired with a faint downward vertical sheen fading to `0%` within the top 36% of elevated surfaces (primary cards, modals, active rail pill, primary buttons).
- **Controlled emblem reflection (`.brand-reflect`):** Ultra-subtle inverted reflection hint beneath the hero brand container only when displayed at medium/large scale (`opacity: 0.14`, soft fade mask, zero heavy filter cost).
- **Light-weight GPU footprint:** Pure CSS gradients and `box-shadow` hairlines only — **no** multi-layer `backdrop-filter: blur(24px)` stacks on main scrolling lists, keeping frame times snappy on 8 GB RAM laptops.

---

## 5. Typography System (Offline-First Windows Native Stack)

No remote font downloads (respects strict CSP & offline-first requirement).

- **Font stack:** `"Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif`
- **Numeric display:** `font-variant-numeric: tabular-nums` for account counters (`2 / 5`), shortcut chips, and task counts.

| Role | Size | Weight | Line Height | Tracking |
|---|---|---|---|---|
| Page Heading (`H1`) | `22px` | `600` (Semibold) | `1.25` | `-0.02em` |
| Section Heading (`H2`) | `15px` | `600` | `1.35` | `-0.01em` |
| Card Title | `14px` | `600` | `1.35` | `0` |
| Body | `13px` | `400` | `1.5` | `0` |
| Button / Control | `13px` | `500–600` | `1.2` | `0` |
| Label / Kicker | `11px` | `600` | `1.2` | `+0.06em` (uppercase) |
| Micro / Shortcut chip | `10.5px` | `500` | `1.2` | `+0.01em` |

---

## 6. Spacing, Radius, Elevation & Motion Tokens

| Category | Token | Value |
|---|---|---|
| Radius | `--radius-sm` | `6px` (badges, kbd chips, small icon buttons) |
| Radius | `--radius-md` | `8px` (buttons, inputs, task items) |
| Radius | `--radius-lg` | `10px` (account cards, nav items) |
| Radius | `--radius-xl` | `12px` (dialogs, switcher overlay, feature cards) |
| Shadow | `--shadow-surface` | `0 1px 2px rgba(2, 6, 23, 0.35), inset 0 1px 0 rgba(255, 255, 255, 0.05)` |
| Shadow | `--shadow-elevated` | `0 10px 28px rgba(2, 6, 23, 0.48), inset 0 1px 0 rgba(255, 255, 255, 0.07)` |
| Shadow | `--shadow-button` | `0 1px 2px rgba(2, 6, 23, 0.3), inset 0 1px 0 rgba(255, 255, 255, 0.16)` |
| Motion | `--duration-fast` | `120ms` (`cubic-bezier(0.2, 0, 0, 1)`) |
| Motion | `--duration-normal` | `180ms` (`cubic-bezier(0.2, 0, 0, 1)`) |

---

## 7. Reusable Component Classes (`src/styles/tokens.css`)

- `.surface-reflective` — Elevated panel with soft top specular edge
- `.card-panel` / `.card-panel-active` — Consistent account & info cards
- `.btn-primary` / `.btn-secondary` / `.btn-warning-soft` / `.btn-ghost` / `.btn-icon-danger`
- `.input-field` — Consistent focus ring, inset background, hairline border
- `.badge-success` / `.badge-warning` / `.badge-neutral` / `.badge-info`
- `.kbd-chip` — Refined keyboard shortcut pill (`Ctrl+1..9`)

---

## 8. Responsiveness & 8 GB RAM Performance Targets
- Minimum supported window: `900 × 600` px; optimized for `1280 × 720`, `1366 × 768`, and `1920 × 1080`.
- Left AI sidebar collapses smoothly (`220px` ↔ `64px`) to give maximum space on compact laptop displays.
- Task board width scales cleanly (`264px`–`296px`) with smooth independent scrolling.
- Zero continuous background CSS animations or heavy blur layers.

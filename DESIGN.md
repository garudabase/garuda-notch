# DESIGN.md — GarudaNotch Visual & UX Spec

## 1. Notch Geometry
- **Rest state:** Centered at `y = 0`, flush with the top edge of the primary monitor.
- **Shape:** Concave upper-left and upper-right ears (`earRadius: 12–14px`) curving into the top bezel, with rounded bottom corners (`bottomRadius: 14–20px`).
- **Expanded state:** Expands downward seamlessly from `y = 0` (`y` stays locked; never detach from the top edge during open/close).

## 2. Color & Style Modes
| Mode | Notch Surface | Popup Surface | Border |
|---|---|---|---|
| **Black** *(default)* | `#000000` | `#000000` / `#0A0A0C` | None (subtle accent glow on active banner) |
| **Theme** | OS / Wallpaper Surface | 96% Surface | 28% Primary Accent |

- **Text Primary:** `#EAE2D4`
- **Text Muted:** `#9E9689`
- **Warning / Privacy Mic:** `#FAB387`
- **Active / Privacy Cam:** `#A6E3A1`
- **Error / Low Battery:** `#F38BA8`

## 3. Typography & Spacing
- **Font:** Monospace / Geometric (`GeistMono Nerd Font` fallback `ui-monospace, SFMono-Regular, Menlo, monospace`).
- **Card radius:** `10px`, padding `10px`, grid gap `8px`.
- **Tab pills:** Icon-only when inactive; only the active tab expands to show its label.

## 4. Motion & Interaction Rules
- **Timing:** `150ms–220ms` with `cubic-bezier(0.22, 1, 0.36, 1)` (`OutCubic`). No bouncy overshoot on text containers.
- **Tab transitions:** Horizontal carousel slide inside `overflow: hidden` — never overlap two tabs at `x = 0`.
- **Hover safety:** Suppress hover-expand for `2.5s` after Drag & Drop so confirmation banners (`Text Copied!`, `Image Copied!`) remain visible.

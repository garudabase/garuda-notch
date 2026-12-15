# DESIGN.md — GarudaNotch Visual & UX Spec

## 1. Notch Geometry
- **Rest state:** Centered at `y = 0`, flush with the top edge of the primary monitor (`input_shape_combine_region` `280×44` on Linux).
- **Shape:** Concave upper-left and upper-right ears (`earRadius: 14px`) curving into the top bezel, with rounded bottom corners (`bottomRadius: 14–20px`).
- **Expanded state:** Morphs downward symmetrically from `y = 0` inside a fixed `700×320` transparent window (`y` stays locked; zero horizontal jump).

## 2. Color & Style Modes
| Mode | Notch Surface | Popup Surface | Border |
|---|---|---|---|
| **Black** *(default)* | `#000000` | `#000000` / `#0A0A0C` | None (subtle accent glow on active banner) |
| **Theme** | `#141314` | 96% Surface | 25% Primary Accent |

- **Text Primary:** `#EAE2D4`
- **Text Muted:** `#9E9689`
- **Warning / Privacy Mic:** `#FAB387`
- **Active / Privacy Cam:** `#A6E3A1`
- **Error / Low Battery / Power:** `#F38BA8`

## 3. Typography & Spacing
- **Font:** Monospace / Geometric (`ui-monospace, SFMono-Regular, Menlo, monospace`).
- **Card radius:** `10px`, padding `8–10px`, grid gap `7–8px`.
- **Readable spacing:** Always keep spaces around inline separators (` · `, ` • `) and ensure labels never touch card borders.
- **Balanced density:** Subviews (`Timer & Pomodoro`, `Now Playing Focus`, `NetworkPicker`) must distribute space cleanly without large empty gaps in the middle.
- **Tab pills:** Icon-only when inactive; only the active tab expands to show its label (used in both Calendar/Agenda and Right Panel).
- **Header actions:** Minimalist icon-only pills (`Timer`, `Theme`, `Power`); Timer shows countdown text only while active.

## 4. Motion & Interaction Rules
- **Notch morphing:** `requestAnimationFrame` dt-independent exponential easing on `width`, `height`, and `bottomRadius` (`NotchShape.svelte`).
- **Sliders:** Pointer-capture dragging (`60fps`), scroll-wheel accumulator (`22px = 1%`), and hover thumb glow (`Slider.svelte`).
- **Text overflow:** Truncated media titles/artists and CPU names smoothly marquee-scroll on card hover.
- **Loading states:** Shimmer skeleton rows while scanning Wi-Fi, Bluetooth, or clipboard history.
- **Hover safety:** `130ms` hover-enter intent delay (prevents accidental expand during compact scroll) and post-drop cooldown so confirmation banners (`Image Copied!`) remain visible.

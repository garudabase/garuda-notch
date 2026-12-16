# Changelog

All notable changes to **GarudaNotch** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.1.0] - 2026-12-16

### Added
- **Spotlight Launcher (`Super+Space` / `--launcher`):** Multi-mode instant launcher integrated directly into the notch with 5 customizable modes:
  - **Apps:** Fast `.desktop` application search with real XDG icons, Niri focus transfer, 2D keyboard navigation, instant **Calculator** (`25*4`), **Unit & Temperature Converter** (`32 c to f`, `10 km to mi`, `5 gb to mb`), **`!` Quick Actions** (`!lock`, `!sleep`, `!shot`, `!dnd`, `!caffeine`, `!clip`, `!mixer`, `!tools`, `!settings`, `!reboot`, `!poweroff`), **`>` Terminal Runner** with `$PATH` binary autocomplete & configurable terminal emulator, and **Web Search** (`g <query>` / direct URLs).
  - **Emoji Picker:** 340+ categorized emojis across 10 categories (including 65+ country & special **Flags**), Recent history, and descriptive text labels beneath each emoji.
  - **Translate:** 109 Google Translate languages with inline search picker, Auto-detect, `Tab` swap, and persistent source/target language preferences.
  - **Clipboard:** Search and restore text/image clipboard history (`cliphist`) directly from the launcher.
  - **Files:** Fast local file search across `Projects`, `Downloads`, `Documents`, and `Pictures` (`fd`/`find`) with one-click `xdg-open`.
- **Launcher Settings Tab:** Drag-and-drop reorder & `Show`/`Hide` toggles for `Super+Space` modes, plus individual toggles for Calculator/Unit Converter, `!` Quick Actions, `>` Terminal Runner, and Web Search.
- **Keyboard-First Notch Control (`Super+N` / `--toggle`):** Unix domain socket IPC (`$XDG_RUNTIME_DIR/garuda-notch.sock`), Wayland `KEYBOARD_EXCLUSIVE` focus on expand/hover, and native `Tab` / arrow-key navigation across panels.

### Improved
- **Release Binary Size & Idle Efficiency:** Enabled `strip = true`, `lto = "thin"`, `opt-level = "s"`, `codegen-units = 1`, and `panic = "abort"` (shrinking release binary from **13 MB → ~5 MB**), and slowed system stats polling to 6s while collapsed/idle.

## [1.0.0] - 2026-12-16

### Added
- **Living Notch Core:** 60fps spring-interpolated SVG notch supporting both **Docked** (top-edge concave ears) and **Floating** (Dynamic Island pill) placements, Wayland `gtk-layer-shell` pass-through input region, and anti-zoom lock.
- **GarudaBase Brand & Notch Bar Customization:** Official GarudaBase SVG icon on the far left by default, plus full Drag-and-Drop reordering and `Always` / `Auto` / `Off` visibility toggles for compact pill items (`GarudaBase Logo`, `Clock`, `Battery`, `CPU`, `RAM`, `Storage`, `Privacy`, `Media`, `Timer`, `DND`, `Caffeine`, `Notifications`).
- **Customizable Left & Right Tabs:** Drag-and-drop reorder and `Show` / `Hide` toggles for both Left and Right panel tabs with `localStorage` persistence of the last active tab.
- **Bilingual UI (i18n):** Complete English (`en`, default) and Bahasa Indonesia (`id`) translation across all panels, modals, and menus.
- **System Monitor & Process Manager:** Live CPU/RAM/Disk monitor with top processes (sortable by CPU or RAM), partition usage, and 2-click `kill_process`.
- **Unified Audio & Mixer Panel:** Switch default Output devices (`Speaker` / `Headset` / `HDMI`, moving active streams immediately), switch Mic/Input devices, and adjust per-app volume sliders (`pactl`).
- **Categorized Developer Tools (`All` · `Net` · `UI` · `Dev` · `Sec` · `Sys`):**
  - Networking: Local IP, Public IP check, Ping test, and Open Ports (`ss -tlnpH`) with 2-click Kill.
  - Frontend/UI: 2-mode Color Picker (native Niri `pick-color` Screen Eyedropper + inline 2D HSV Color Picker, HEX/RGB, 6 recent colors) and PX→REM converter with custom steppers.
  - Backend/Dev: UUID v4, NanoID, Unix, ISO generators + live Base64/URL/JWT/JSON Encode/Decode.
  - Security: AES-256-GCM Encrypt/Decrypt, Password/Hex/Base64 secret generator, and live SHA-256 hash.
  - Quick Launch: Terminal (`kitty`), `btop`, Files (`nautilus`), and Audio (`pavucontrol`).
- **Calendar, Agenda, Notes & Weather:** Open-Meteo current weather + Hourly/3-Day forecast with OSM city search and optional GPS + timezone sync.
- **Drop Shelf, Clipboard & Notifications:** Persistent Drop Shelf (`shelf.json`) with image thumbnails and real image clipboard copy, `cliphist` history, D-Bus notifications with click-to-focus, Privacy & Niri Scratchpad indicators, and automatic error logging to `~/.config/garuda-notch/garuda-notch.log`.

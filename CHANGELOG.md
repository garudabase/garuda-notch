# Changelog

All notable changes to **GarudaNotch** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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

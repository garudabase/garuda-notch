<div align="center">
  <img src="https://raw.githubusercontent.com/garudabase/garudabase/main/docs/assets/logo.svg" alt="GarudaBase" width="64" />
  <h1>GarudaNotch</h1>
  <p><strong>A living Dynamic Island / top notch for Linux (Wayland / Niri), Windows, and macOS</strong><br />Built with <strong>Tauri v2 · Rust · Svelte 5</strong></p>
  <p>
    <a href="https://github.com/garudabase/garuda-notch/releases/tag/v1.1.0"><img src="https://img.shields.io/badge/release-v1.1.0-89b4fa?style=flat-square" alt="Release v1.1.0" /></a>
    <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-a6e3a1?style=flat-square" alt="MIT License" /></a>
    <a href="https://github.com/garudabase"><img src="https://img.shields.io/badge/org-GarudaBase-f59e0b?style=flat-square" alt="GarudaBase" /></a>
  </p>
</div>

---

## Screenshots

### Compact Pill (Idle — Docked & Floating)
| Docked (Top-Edge Notch) | Floating (Dynamic Island) |
| :---: | :---: |
| ![Compact Pill — Docked](docs/screenshots/compact-docked.png) | ![Compact Pill — Floating](docs/screenshots/compact-floating.png) |

### Calendar + System & Media
![GarudaNotch Dashboard — Calendar & System](docs/screenshots/dashboard-system.png)

### Weather + Developer Tools
![GarudaNotch — Weather & Developer Tools](docs/screenshots/dashboard-tools.png)

### Spotlight Launcher (`Super+Space`) — Apps & Emoji Picker
| Apps, Calc, `!` Actions & `>` Terminal | Emoji Picker (340+ Emojis & Flags) |
| :---: | :---: |
| ![Spotlight Launcher — Apps](docs/screenshots/launcher-apps.png) | ![Spotlight Launcher — Emoji](docs/screenshots/launcher-emoji.png) |

### Drag-and-Drop Notch Bar & Launcher Settings
| Notch Bar Customization | Launcher Mode Cycle & Toggles |
| :---: | :---: |
| ![GarudaNotch Settings — Notch Bar](docs/screenshots/settings-notch-bar.png) | ![GarudaNotch Settings — Launcher](docs/screenshots/settings-launcher.png) |

---

## Features

### Spotlight Launcher (`Super+Space`) & Keyboard Control (`Super+N`)
- **Multi-Mode Spotlight (`--launcher`):** Press `Super+Space` repeatedly to cycle through customizable modes (Drag-and-Drop reorder & Show/Hide in **Settings → Launcher**):
  - **Apps:** `.desktop` app search with real XDG icons, Niri focus transfer, instant **Calculator**, **Unit Converter** (`32 c to f`, `10 km to mi`), **`!` Quick Actions** (`!lock`, `!mixer`, `!clip`, `!shot`, etc.), **`>` Terminal Runner** with `$PATH` autocomplete & configurable terminal app, and **Web Search** (`g <query>`).
  - **Emoji Picker:** 340+ emojis in 10 categories (including **65+ Flags**) with text labels and recent history.
  - **Translate:** **109 Google Translate languages** with searchable inline picker, Auto-detect, and `Tab` swap.
  - **Clipboard & Files:** Instant search over `cliphist` history and local files (`Projects`, `Downloads`, `Documents`, `Pictures`).
- **Keyboard-First Dashboard (`--toggle`):** Press `Super+N` to toggle the notch with automatic Wayland `KEYBOARD_EXCLUSIVE` focus and full `Tab`/arrow navigation.

### Living Notch & Customization
- **Docked & Floating Placement:** Switch between a top-edge **Docked** concave notch (with inverted ears) and a **Floating** Dynamic Island pill with drop shadow.
- **60fps Spring Morphing:** Smooth `requestAnimationFrame` width/height/radius transitions with Wayland `gtk-layer-shell` pass-through input region and anti-zoom lock.
- **Drag-and-Drop Notch Bar Customization:** Reorder compact pill icons (`GarudaBase Logo`, `Clock`, `Battery`, `CPU`, `RAM`, `Storage`, `Privacy`, `Media`, `Timer`, `DND`, `Caffeine`, `Notifications`) and set each item to **Always**, **Auto**, or **Off**.
- **Reorder & Show/Hide Tabs:** Drag-and-drop reorder and toggle visibility for both **Left Tabs** and **Right Tabs** with automatic persistence of the last active tab on both sides.
- **Bilingual UI (i18n):** Full **English (EN, default)** and **Bahasa Indonesia (ID)** localization switchable live from Settings.

### Left Panel (`Calendar` · `Agenda` · `Notes` · `Weather`)
- **Calendar & Agenda:** Interactive monthly calendar with swipe/wheel navigation, daily agenda items, and real-time scheduled reminders (`~/.config/garuda-notch/agenda.json`).
- **Quick Notes:** Auto-saving scratchpad backed by `~/.config/garuda-notch/notes.txt` with quick Save and Open actions.
- **Weather:** Live current conditions, **Hourly** & **3-Day** forecast powered by Open-Meteo, OSM city search, and optional GPS + timezone sync.

### Right Panel (`System & Media` · `Notifications` · `Action Center` · `Privacy` · `Shelf` · `Tools`)
- **System Monitor & Media:** Live CPU (`%`, temp), RAM, Storage, Network RX/TX, Battery, vertical Volume/Brightness sliders, and MPRIS Now Playing with blurred album art, Focus view, & seek bar. Click the CPU/RAM/Disk card to open the full **System Monitor** (top processes sorted by CPU/RAM, partitions, 2-click Kill Process).
- **Audio & Mixer:** Click the Volume `%` badge (or `Mixer` in Action Center) to switch **Output** devices (`Speaker` / `Headset` / `HDMI`, moving active streams immediately), switch **Mic / Input**, and control per-app volume sliders (`pactl`).
- **Wi-Fi & Bluetooth Picker:** Inline network info strip (`Local IP`, `Ping`, `RX/TX`), Wi-Fi scanning & password prompt (`nmcli`), and Bluetooth device toggle (`bluetoothctl`).
- **Notifications & Privacy:** Real-time D-Bus notification listener with app icons, click-to-focus, DND toggle, and per-app mute list; active Mic, Camera, Screen Share, and Niri Scratchpad indicators.
- **Drop Shelf & Clipboard:** Drag-and-drop local files, browser images (with live thumbnails and real image clipboard copy), or text onto the notch; persistent `shelf.json` and `cliphist` history.
- **Categorized Developer Tools (`All` · `Net` · `UI` · `Dev` · `Sec` · `Sys`):**
  - **Networking:** Local IP, Public IP check, Ping test, and **Open Ports** monitor (`ss -tlnpH`) with 2-click Kill.
  - **Frontend / UI:** 2-mode **Color Picker** — native Niri **Screen Eyedropper** (`niri msg -j pick-color`) & built-in inline 2D HSV **Color Picker** (HEX/RGB + 6 recent colors), plus **PX → REM** converter.
  - **Backend / Dev:** `UUID v4`, `NanoID`, `Unix`, `ISO` generators, plus live **Encode / Decode** (`Base64`, `URL`, `JWT` decoder with expiry badge, `JSON` Pretty/Minify).
  - **Security:** **AES-256-GCM** Encrypt/Decrypt, Password & Hex/Base64 secret generator, and live **SHA-256** hash.
  - **System Launch:** Quick launchers for `Terminal` (`kitty`), `btop`, `Files` (`nautilus`), and `Audio` (`pavucontrol`).

---

## Linux Runtime Dependencies

Required / recommended utilities on Arch Linux / Wayland (Niri):

- **Layer shell & compositor:** `gtk-layer-shell`, `niri` (for workspaces, scratchpad, and `pick-color`)
- **Audio & brightness:** `wpctl` (WirePlumber), `pactl` (PipeWire/PulseAudio), `brightnessctl`, `playerctl`
- **Networking & Bluetooth:** `nmcli` (NetworkManager), `bluetoothctl` (BlueZ), `ip`, `ping`, `ss`
- **Clipboard & media:** `wl-copy`, `cliphist`, `grim`, `magick` (ImageMagick), `curl`, `dbus-monitor`

---

## Development

```bash
pnpm install
pnpm dev          # Frontend-only web preview at http://localhost:1420
pnpm tauri dev    # Full desktop Tauri dev mode
```

---

## Build & Install (Linux)

```bash
pnpm tauri build --no-bundle
install -Dm755 src-tauri/target/release/garuda-notch ~/.local/bin/garuda-notch
```

### Autostart & Keybindings on Niri

Add the full binary path and shortcuts to `~/.config/niri/config.kdl` (systemd/Niri startup environments often omit `~/.local/bin` from `PATH`):

```kdl
spawn-at-startup "/home/<your-user>/.local/bin/garuda-notch"

binds {
    Mod+N { spawn "/home/<your-user>/.local/bin/garuda-notch" "--toggle"; }
    Mod+Space { spawn "/home/<your-user>/.local/bin/garuda-notch" "--launcher"; }
}
```

---

## Configuration & Logs

All user data and logs are stored in `~/.config/garuda-notch/`:

| File | Purpose |
| --- | --- |
| `settings.json` | Appearance, placement, language, pill layout, tab order, OSD & weather settings |
| `agenda.json` | Calendar agenda & reminder entries |
| `notes.txt` | Quick notes scratchpad content |
| `shelf.json` | Persisted Drop Shelf items |
| `garuda-notch.log` | Frontend & runtime error log (auto-rotated at 256 KB) |

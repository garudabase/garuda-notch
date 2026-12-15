# GarudaNotch

Cross-platform living notch (Dynamic Island) for **Linux**, **Windows**, and **macOS**, built with **Tauri v2 + Rust + Svelte 5**.

Part of [GarudaBase](https://github.com/garudabase).

## Features
- **Concave Living Notch:** Top-attached SVG notch with 60fps `requestAnimationFrame` morphing and Wayland `gtk-layer-shell` pass-through input region.
- **System & Media:** Live CPU (`%`, temp), RAM, Storage, Network speed, Battery, interactive Volume/Brightness sliders, and MPRIS Now Playing with blurred album art, Focus view, & seek bar.
- **Wi-Fi & Bluetooth Picker:** Scan/join Wi-Fi networks (with inline password prompt) and connect/disconnect paired Bluetooth devices.
- **Calendar, Agenda & Quick Notes:** 3-tab left card (`Calendar` | `Agenda` | `Notes`) with persistent `agenda.json` reminders and `notes.txt` (`Save` / `Open`).
- **Notifications, Privacy & Timer:** Real-time D-Bus notification listener with XDG app icons & click-to-focus, active Mic/Camera detection, Timer/Pomodoro popover, and `DND`/`Caffeine` compact badges.
- **Drag & Drop, Clipboard & Drop Shelf:** Drop text, local files, or browser images (`image/png` via `wl-copy`), `cliphist` history with image thumbnails, and persistent `shelf.json`.
- **Quick Gestures & Shortcuts:** Middle-click pill to play/pause, scroll wheel for volume/track, infinite tab wrap-around, `1–5` / `Space` dashboard shortcuts, and custom right-click menu + native Settings window.

## Linux Runtime Dependencies
`gtk-layer-shell`, `wpctl` (WirePlumber), `pactl`, `brightnessctl`, `playerctl`, `nmcli`, `bluetoothctl`, `wl-copy`, `cliphist`, `grim`, `magick` (ImageMagick), `curl`, `dbus-monitor`.

## Development

```bash
pnpm install
pnpm tauri dev
```

## Build & Install (Linux)

```bash
pnpm tauri build --no-bundle
install -Dm755 src-tauri/target/release/garuda-notch ~/.local/bin/garuda-notch
```

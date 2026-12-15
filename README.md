# GarudaNotch

Cross-platform living notch (Dynamic Island) for **Linux**, **Windows**, and **macOS**, built with **Tauri v2 + Rust + Svelte 5**.

Part of [GarudaBase](https://github.com/garudabase).

## Features
- **Concave Living Notch:** Top-attached SVG notch with 60fps `requestAnimationFrame` morphing and Wayland `gtk-layer-shell` pass-through input region.
- **System & Media:** Live CPU (`%`, temp), RAM, Storage, Network speed, Battery, interactive Volume/Brightness sliders, and MPRIS Now Playing with cached album art & seek bar.
- **Wi-Fi & Bluetooth Picker:** Scan/join Wi-Fi networks (with inline password prompt) and connect/disconnect paired Bluetooth devices.
- **Calendar & Agenda:** Tabbed Calendar & Agenda with horizontal swipe, persistent `agenda.json`, and scheduled reminders.
- **Notifications & Privacy:** Real-time D-Bus notification listener with XDG app icons, plus active Mic & Camera detection and compact pill badges.
- **Drag & Drop to Clipboard:** Drop text, local files, or browser images (auto-converted to `image/png` via `wl-copy`), plus `cliphist` history.
- **Quick Gestures:** Middle-click pill to play/pause, scroll wheel for volume/track, clickable status badges.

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

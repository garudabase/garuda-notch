# PRD — GarudaNotch

## 1. Overview
**GarudaNotch** is a lightweight, cross-platform "living notch" (Dynamic Island) overlay for **Linux**, **Windows**, and **macOS**, built under [GarudaBase](https://github.com/garudabase).

## 2. Goals
- Provide a unified, top-attached notch UI that stays minimal at rest (clock + critical indicators) and morphs smoothly on hover or events.
- Run with minimal idle CPU and memory footprint using Tauri v2 + Rust (`sysinfo` + native OS adapters).
- Support consistent Drag & Drop to Clipboard across Linux, Windows, and macOS.

## 3. Core Features
| Feature | Description | Priority |
|---|---|---|
| **Living Notch** | Top-attached notch with concave upper ears, rounded bottom corners, and 60fps SVG morphing | P0 |
| **Hover Dashboard** | Seamless expansion on hover with Calendar/Agenda, System Stats, Media, Actions, Privacy | P0 |
| **System Monitor** | Live CPU %, temp, RAM, Storage, Battery, Wi-Fi & Bluetooth device picker | P0 |
| **Dynamic Banners** | Morphing OSD banners for Notifications (with app icons), Volume/Brightness bars, Media, Caps Lock, Cam/Mic | P1 |
| **Action Center** | Draggable Volume & Brightness sliders (`≥ 5%`) + Power Profile, Caffeine, Dark/Light, Screenshot, Clip History, DND | P1 |
| **Calendar & Agenda** | Tabbed Calendar & Agenda with horizontal swipe, persistent `agenda.json`, and minute-level reminders | P1 |
| **Quick Gestures** | Compact middle-click play/pause, wheel volume/track, clickable badges, and custom right-click menu *(Phase 5)* | P1 |
| **Privacy Indicators** | Mic & Camera active badges + active app list in Privacy tab | P1 |
| **Drag & Drop Clipboard** | Drop text, URLs, files, or browser images (converted to `image/png`) directly to native clipboard | P1 |
| **Settings Modal** | User-selectable `Black` / `Theme` modes, persisted locally; centered Settings Modal planned in Phase 5 | P2 |

## 4. Non-Goals
- Replacing full desktop environments or window managers.
- Bundling heavy Chromium runtimes (Electron is explicitly avoided).
- Storing telemetry or cloud-syncing user data.

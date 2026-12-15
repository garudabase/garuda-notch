# PRD — GarudaNotch

## 1. Overview
**GarudaNotch** is a lightweight, cross-platform "living notch" (Dynamic Island) overlay for **Linux**, **Windows**, and **macOS**, built under [GarudaBase](https://github.com/garudabase).

## 2. Goals
- Provide a unified, top-attached notch UI that stays minimal at rest (clock + critical indicators) and expands smoothly on hover or events.
- Run with minimal idle CPU and memory footprint using Tauri v2 + Rust (`sysinfo` + native OS adapters).
- Support consistent Drag & Drop to Clipboard across Linux, Windows, and macOS.

## 3. Core Features
| Feature | Description | Priority |
|---|---|---|
| **Living Notch** | Top-attached notch with concave upper ears and rounded bottom corners | P0 |
| **Hover Dashboard** | Seamless expansion on hover with Calendar, System Stats, Media, Actions | P0 |
| **System Monitor** | Live CPU %, temp, RAM, Storage, Battery, Wi-Fi / Network speed | P0 |
| **Dynamic Banners** | Temporary morphing banners for Notifications, Volume, Brightness, Media, Caps Lock | P1 |
| **Action Center** | Full-width Volume & Brightness sliders + Power Profile, Caffeine, Theme, Screenshot, Power | P1 |
| **Privacy Indicators** | Mic & Camera active indicators + active app list in Privacy tab | P1 |
| **Drag & Drop Clipboard** | Drop text, URLs, files, or images onto the notch to copy to system clipboard | P1 |
| **Style Modes** | User-selectable `Black` (OLED notch) and `Theme` (OS accent) | P2 |

## 4. Non-Goals
- Replacing full desktop environments or window managers.
- Bundling heavy Chromium runtimes (Electron is explicitly avoided).
- Storing telemetry or cloud-syncing user data.

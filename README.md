# GarudaNotch

Cross-platform living notch (Dynamic Island) for **Linux**, **Windows**, and **macOS**, built with **Tauri v2 + Rust + Svelte 5**.

Part of [GarudaBase](https://github.com/garudabase).

## Features (Planned & Scaffolded)
- **Concave Living Notch:** Seamless top-attached notch with smooth CSS/SVG animations.
- **Cross-Platform System Monitor:** Native Rust `sysinfo` backend for CPU, RAM, Storage, and Network across Linux, Windows, and macOS.
- **Hover Dashboard:** Calendar, System & Media, Action Center, Privacy indicators, and Notifications.
- **Drag & Drop to Clipboard:** Native Web `DataTransfer` support for text, links, files, and images.
- **Platform Adapters:** `src-tauri/src/platform/` modularized for `linux`, `windows`, and `macos`.

## Development

```bash
pnpm install
pnpm tauri dev
```

## Build

```bash
pnpm tauri build
```

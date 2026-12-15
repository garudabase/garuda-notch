# PLAN.md — GarudaNotch Roadmap

## Phase 1: Foundation & Scaffold ✅
- [x] Initialize Tauri v2 + Svelte 5 + TypeScript project (`garuda-notch`)
- [x] Implement `get_system_stats` in Rust using `sysinfo` (CPU, RAM, Storage, OS)
- [x] Build initial top-attached notch UI, hover expansion, tabs, and text Drag & Drop
- [x] Create `src-tauri/src/platform/{mod,linux,windows,macos}.rs` adapter layout

## Phase 2: Native Windowing & Concave Notch 🚧
- [x] Replace CSS `border-radius` with SVG concave-ear notch path (`NotchShape.svelte`)
- [x] Implement dynamic compact/expanded window resize & top-center positioning (`set_notch_expanded`)
- [x] **Linux:** Wayland `wlr-layer-shell` support (`exclusive_zone`, `top` layer, top-edge anchor)
- [ ] **macOS:** `NSPanel` (`nonactivatingPanel`, `canJoinAllSpaces`, sit above menu bar / physical notch)
- [ ] **Windows:** Win32 `WS_EX_TOPMOST` + `WS_EX_TOOLWINDOW` + optional `SHAppBarMessage`

## Phase 3: System Controls & Privacy Adapters
- [ ] **Audio & Brightness:** PipeWire/PulseAudio + `brightnessctl` (Linux), WASAPI + WMI/MonitorConfig (Windows), CoreAudio + DisplayServices (macOS)
- [ ] **Media (MPRIS / SMTC / MediaRemote):** Now Playing banner + interactive seek bar
- [ ] **Privacy:** Mic & Camera active detection + per-app listing
- [ ] **Notifications:** D-Bus (Linux), Toast listener (Windows), UNUserNotificationCenter/observer (macOS)

## Phase 4: Polish, Drag & Drop, & Release
- [ ] Full image & file Drag & Drop to native clipboard (`tauri-plugin-clipboard-manager` or native Rust)
- [ ] Persistent user settings (`Black` / `Theme` / `Glass`, auto-start, monitor selection)
- [ ] GitHub Actions CI matrix builds (`.AppImage`/`.deb`, `.msi`/`.exe`, `.dmg`) for `garudabase/garuda-notch`

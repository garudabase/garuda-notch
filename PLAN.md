# PLAN.md — GarudaNotch Roadmap

## Phase 1: Foundation & Scaffold ✅
- [x] Initialize Tauri v2 + Svelte 5 + TypeScript project (`garuda-notch`)
- [x] Implement `get_system_stats` in Rust using `sysinfo` (CPU %, temp, RAM, Storage, Network, Battery)
- [x] Build initial top-attached notch UI, hover expansion, tabs, and Drag & Drop
- [x] Create `src-tauri/src/platform/{mod,linux,windows,macos}.rs` adapter layout

## Phase 2: Native Windowing & Concave Notch 🚧
- [x] SVG concave-ear notch path with 60fps `requestAnimationFrame` morphing (`NotchShape.svelte`)
- [x] **Linux:** Wayland `gtk-layer-shell` fixed `700×320` surface with dynamic `input_shape_combine_region` & `on-demand` keyboard mode
- [ ] **macOS:** `NSPanel` (`nonactivatingPanel`, `canJoinAllSpaces`, sit above menu bar / physical notch)
- [ ] **Windows:** Win32 `WS_EX_TOPMOST` + `WS_EX_TOOLWINDOW` + optional `SHAppBarMessage`

## Phase 3: Linux System Controls, Media & Privacy ✅
- [x] **Audio & Brightness:** `wpctl` volume/mute + `brightnessctl` / sysfs (clamped `≥ 5%`) + `300ms` fast OSD triggers (incl. Caps Lock LED)
- [x] **Media (MPRIS):** `playerctl` Now Playing, cached `mpris:artUrl` artwork, compact EQ badge, marquee hover, interactive seek bar
- [x] **Connectivity Picker:** `nmcli` Wi-Fi list/join (with inline password) & `bluetoothctl` paired device connect/disconnect
- [x] **Privacy:** Active Mic (`pactl`) & Camera (`/proc/*/fd` → `/dev/video*`) detection + compact pill badges & alerts
- [x] **Notifications:** Real-time D-Bus `org.freedesktop.Notifications` listener + XDG app icon resolution + pill OSD

## Phase 4: Polish, Agenda, Clipboard & Daily Driver ✅
- [x] **Drag & Drop, Clipboard & Drop Shelf:** Text, files, and browser images (`image/png` via `wl-copy`), `cliphist` history with image thumbnails, and persistent `~/.config/garuda-notch/shelf.json`
- [x] **Calendar, Agenda & Quick Notes:** 3-tab left card (`Calendar` | `Agenda` | `Notes`), `agenda.json` reminders, and `notes.txt` with Save & `xdg-open`
- [x] **Now Playing Focus & Timer:** Blurred album art background, expanded Now Playing Focus card with volume slider, and Timer/Pomodoro popover
- [x] **Quick Gestures, Shortcuts & Badges:** Compact middle-click play/pause, wheel volume/track, infinite tab wrap-around, `1–5`/`Space` dashboard shortcuts, and `DND`/`Caffeine`/`Cam`/`Mic`/`Music` badges
- [x] **Settings Persistence & Autostart:** `~/.config/garuda-notch/settings.json`, release binary in `~/.local/bin/garuda-notch`, Niri `spawn-at-startup`

## Phase 5: Custom Context Menu & Settings Modal ✅
- [x] **Custom Right-Click Menu:** Notch-styled popup menu (`Black`/`Theme`, `DND`, `Settings…`, `Reload UI`, `Quit`)
- [x] **Center Settings Modal:** Second native Tauri window (`settings`, `580×390`, rounded & draggable) with live `notch://settings-updated` sync, monitor selector (`gtk_layer_set_monitor`), custom mute filter, and notification click-to-focus (`niri msg action focus-window`)

## Phase 6: Cross-Platform Parity & Release CI 📋
- [ ] **Windows Adapter (`windows.rs`):** Win32 `WS_EX_TOPMOST`, WASAPI, MonitorConfig brightness, SMTC media, Toast notifications
- [ ] **macOS Adapter (`macos.rs`):** `NSPanel`, CoreAudio, MediaRemote, `UNUserNotificationCenter`
- [ ] **GitHub Actions CI Matrix:** Automated `.AppImage`/`.deb`, `.msi`/`.exe`, and `.dmg` builds on tag release for `garudabase/garuda-notch`

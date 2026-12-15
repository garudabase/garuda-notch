# ARCHITECTURE.md — GarudaNotch

## 1. High-Level Overview
GarudaNotch uses a strict **UI-in-WebView + OS-in-Rust** split via **Tauri v2**:

```text
+-----------------------------------+
|  Frontend (Svelte 5 + TS)         |
|  - SVG morphing notch & dashboard |
|  - Calendar/Agenda, Sliders, Pickers |
+-----------------+-----------------+
                  | Tauri IPC (invoke / events)
+-----------------v-----------------+
|  Backend Core (src-tauri/src/)    |
|  - lib.rs (AppState & IPC cmds)   |
|  - models.rs, settings.rs, agenda |
+-----------------+-----------------+
                  | #[cfg(target_os)]
+-----------------v-----------------+
|  Platform Adapters                |
|  - linux*.rs (layer-shell, D-Bus) |
|  - windows.rs (Win32/WASAPI/SMTC) |
|  - macos.rs (AppKit/NSPanel)      |
+-----------------------------------+
```

## 2. Directory Boundaries
- `src/` — Svelte 5 UI components (`NotchShape`, `CalendarCard`, `SystemTab`, `ActionsTab`, `NetworkPicker`, `PrivacyTab`, `NotificationsPage`, `Slider`) and `lib/ipc.ts`. No direct OS calls or shell commands.
- `src-tauri/src/lib.rs` — Tauri builder, shared `AppState` (`System`, `Networks`, `Components`, `caffeine_child`), and IPC commands.
- `src-tauri/src/models.rs`, `settings.rs`, `agenda.rs` — Typed IPC payloads and XDG JSON persistence (`settings.json`, `agenda.json`).
- `src-tauri/src/platform/` — OS-specific modules behind `#[cfg(target_os = "...")]` (`linux.rs`, `linux_controls.rs`, `linux_notify.rs`, `linux_icons.rs`, `linux_clipboard_power.rs`, `linux_network.rs`).
- `src-tauri/capabilities/` — Tauri v2 least-privilege window permissions.

## 3. State & Concurrency
- Shared system metrics live in `AppState` wrapped in `std::sync::Mutex`; lock acquisition never `.unwrap()`s or `.expect()`s.
- Fast OSD state (`wpctl`, backlight, Caps Lock LED) polls at `300ms`; full snapshot (`sysinfo`, MPRIS, privacy) polls at `2s`; D-Bus notifications stream on a dedicated background thread.

## 4. Security Boundaries
- External/untrusted strings (notifications, media metadata, Wi-Fi SSIDs, clipboard payloads) are never interpolated into shell commands (`Command::new` with explicit `.arg(...)` only) and never rendered with `{@html ...}` in Svelte.

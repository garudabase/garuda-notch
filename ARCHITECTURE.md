# ARCHITECTURE.md — GarudaNotch

## 1. High-Level Overview
GarudaNotch uses a strict **UI-in-WebView + OS-in-Rust** split via **Tauri v2**:

```text
+-----------------------------------+
|  Frontend (Svelte 5 + TS)         |
|  - Concave notch & hover panel    |
|  - Tab carousel & Drag-and-Drop   |
+-----------------+-----------------+
                  | Tauri IPC (invoke / events)
+-----------------v-----------------+
|  Backend Core (src-tauri/src/lib) |
|  - AppState (Mutex<System>)       |
|  - Cross-platform sysinfo stats   |
+-----------------+-----------------+
                  | #[cfg(target_os)]
+-----------------v-----------------+
|  Platform Adapters                |
|  - linux.rs   (Wayland/X11/MPRIS) |
|  - windows.rs (Win32/WASAPI/SMTC) |
|  - macos.rs   (AppKit/NSPanel)    |
+-----------------------------------+
```

## 2. Directory Boundaries
- `src/` — Svelte 5 UI components and stores. No direct OS calls or shell commands.
- `src-tauri/src/lib.rs` — Tauri builder, shared `AppState`, and cross-platform IPC commands.
- `src-tauri/src/platform/` — OS-specific implementations behind `#[cfg(target_os = "...")]`.
- `src-tauri/capabilities/` — Tauri v2 least-privilege window permissions.

## 3. State & Concurrency
- Shared system metrics live in `AppState` wrapped in `std::sync::Mutex`.
- Lock acquisition in commands must never `.unwrap()` or `.expect()`; return `Result<T, String>`.
- Expensive polling (CPU, RAM, Disk, Network) is triggered on a 2s interval from the frontend or dedicated background tasks without blocking the UI thread.

## 4. Security Boundaries
- External/untrusted strings (notifications, media metadata, clipboard payloads) must never be interpolated into shell commands or rendered with `{@html ...}` in Svelte.

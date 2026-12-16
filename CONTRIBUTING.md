# Contributing to GarudaNotch

Thanks for your interest in contributing to **GarudaNotch**!

## Prerequisites
- **Node.js** 20+ and **pnpm**
- **Rust** toolchain (`cargo`, `rustc`)
- On Linux (Wayland/Niri): `gtk-layer-shell`, `webkit2gtk-4.1`, `pactl`, `wpctl`, `nmcli`, `bluetoothctl`, `wl-copy`

## Local Setup

```bash
git clone https://github.com/garudabase/garuda-notch.git
cd garuda-notch
pnpm install
```

### Web Preview Mode (Fast UI/UX Iteration)
```bash
pnpm dev
# Open http://localhost:1420/
```
All Tauri IPC calls gracefully fall back to sample data in browser preview mode via `safeInvoke()` in `src/lib/ipc.ts`.

### Full Desktop Dev Mode
```bash
pnpm tauri dev
```

## Guidelines
1. **Zero Build Warnings:** Ensure `pnpm build` passes with zero Svelte/TypeScript warnings and `cargo check` passes cleanly in `src-tauri/`.
2. **i18n Support:** Add any new user-facing text to both `EN` and `ID` dictionaries in `src/lib/i18n.ts`.
3. **Non-blocking UX:** Never use native OS dialogs (like `<input type="color">`) inside the notch WebView, as focus loss (`blur`) collapses the layer-shell window.
4. **Conventional Commits:** Use clear commit prefixes (`feat:`, `fix:`, `chore:`, `docs:`).

## Submitting a Pull Request
1. Fork the repository and create a feature branch.
2. Test your changes in both web preview (`pnpm dev`) and desktop build (`pnpm tauri build --no-bundle`).
3. Open a Pull Request describing what changed and why.

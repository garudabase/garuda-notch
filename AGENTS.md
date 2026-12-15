# AGENTS.md — GarudaNotch Engineering Rules

## Scope & Architecture
- **Project:** `garudabase/garuda-notch` — Cross-platform living notch (Dynamic Island) built with **Tauri v2 + Rust + Svelte 5**.
- **Target OSes:** Linux (Wayland / X11), Windows (Win32), macOS (AppKit).
- **Strict Separation:**
  - `src/` — Svelte 5 UI only (runes `$state`, `$derived`, `$effect`). Never put OS-specific shell commands or `cfg` logic in frontend code.
  - `src-tauri/src/lib.rs` — Cross-platform Tauri commands & shared state (`sysinfo`, config, IPC).
  - `src-tauri/src/platform/{linux,windows,macos}.rs` — All OS-specific windowing, audio, media, brightness, and privacy APIs MUST live here behind `#[cfg(target_os = "...")]`.

## Code Size & Modularity Limits
1. **Max file length:** Keep `.rs`, `.svelte`, and `.ts` files **≤ 300 LOC**. Split into focused components (`src/lib/components/`, `src-tauri/src/commands/`, `src-tauri/src/platform/`) before a file grows beyond this.
2. **Max function length:** Keep functions/commands **≤ 45 LOC** with shallow nesting (**≤ 3 levels**). Prefer early returns over deep `if/else` chains.
3. **Single responsibility:** Never create monolithic "god files". Keep UI components, state stores, and OS adapters decoupled.

## Security & Reliability Standards
1. **No panics in Rust runtime:** Avoid `.unwrap()` and `.expect()` in command handlers or background loops; propagate `Result` or return safe defaults.
2. **Zero shell injection:** Never interpolate untrusted strings (clipboard text, URLs, notification content) into `sh -c` or `cmd /C`. Always pass arguments directly via `std::process::Command::arg()`.
3. **Privacy & data hygiene:** Never log, cache to disk, or transmit clipboard contents, notification text, or mic/camera usage metadata.
4. **XSS prevention:** Never use `{@html ...}` in Svelte for external/untrusted content (notifications, media titles, clipboard).
5. **Least-privilege Tauri capabilities:** Keep `src-tauri/capabilities/default.json` minimal; only add permissions explicitly required.

## Anti-AI-Slop & Verification Rules
1. **No bloat or placeholder filler:** Do not add fake data, unused dependencies, decorative gradients, or generic SaaS copy.
2. **No duplicated logic:** Extract shared helpers/components instead of copying card markup or polling code.
3. **No overlapping transitions:** Never crossfade two stacked panels at `x = 0` with simultaneous visibility; use non-overlapping horizontal slides (`overflow: hidden`) or instant switches.
4. **Verify before reporting:** Always run `pnpm build` and `cd src-tauri && cargo check` (and `cargo test` when tests exist) after edits.
5. **Minimal commits:** Use Conventional Commits (`feat(...)`, `fix(...)`, `docs(...)`, `refactor(...)`).

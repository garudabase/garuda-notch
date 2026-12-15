# CONTRIBUTING.md — GarudaNotch

Thanks for contributing to **GarudaNotch** (`garudabase/garuda-notch`).

## Prerequisites
- **Rust** (stable toolchain via `rustup` or system package)
- **Node.js** ≥ 20 and **pnpm**
- **OS build dependencies** for Tauri v2 (`webkit2gtk-4.1` / `gtk3` on Linux, WebView2 on Windows, Xcode Command Line Tools on macOS)

## Local Development
```bash
pnpm install
pnpm tauri dev
```

## Required Checks Before Opening a PR
Every PR must pass:
```bash
pnpm build
cd src-tauri && cargo check && cargo test
```

## Engineering & Style Rules
1. Follow [AGENTS.md](AGENTS.md) and [DESIGN.md](DESIGN.md):
   - Keep files **≤ 300 LOC** and functions **≤ 45 LOC**.
   - Place OS-specific code inside `src-tauri/src/platform/{linux,windows,macos}.rs`.
   - Avoid `.unwrap()` / `.expect()` in runtime Rust paths.
2. Use **Conventional Commits**:
   - `feat(scope): ...`
   - `fix(scope): ...`
   - `docs(scope): ...`
   - `refactor(scope): ...`

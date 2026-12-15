# SECURITY.md — GarudaNotch

## Supported Versions
`garuda-notch` is currently in pre-1.0 development (`0.1.x`). Security fixes are applied directly to `main`.

## Threat Model & Privacy Guarantees
GarudaNotch is a desktop overlay that interacts with sensitive local surfaces (clipboard, notifications, system metrics, and mic/camera activity status). By design:
- **Zero telemetry:** No analytics, crash dumps, or user data are sent over the network.
- **No disk logging of sensitive data:** Clipboard contents, notification bodies, and active media titles stay in memory only.
- **No shell injection:** OS adapters must execute system tools via argument arrays (`Command::arg`), never via `sh -c` or `cmd /C` string interpolation.
- **XSS protection:** Frontend components must render untrusted strings as plain text (never `{@html ...}`).
- **Least privilege:** `src-tauri/capabilities/default.json` grants only the minimum permissions needed by the `notch` window.

## Reporting a Vulnerability
If you discover a security issue (e.g., command injection, privilege escalation, or unintended data exposure):
1. **Do not** open a public issue with exploit details.
2. Contact the maintainers privately via [GarudaBase on GitHub](https://github.com/garudabase) (or GitHub Private Vulnerability Reporting once enabled on the repository).
3. Include steps to reproduce, affected OS, and potential impact.

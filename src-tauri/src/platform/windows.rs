use tauri::WebviewWindow;

/// Applies Windows-specific non-activating topmost overlay hints.
pub fn apply_native_hints(window: &WebviewWindow) {
    let _ = window.set_focusable(false);
    #[cfg(target_os = "windows")]
    {
        if let Ok(hwnd) = window.hwnd() {
            // Reserved for Win32 WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE via windows-sys.
            let _ = hwnd;
        }
    }
}

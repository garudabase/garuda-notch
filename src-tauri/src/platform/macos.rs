use tauri::WebviewWindow;

/// Applies macOS-specific NSPanel/NSWindow level hints to sit above the menu bar.
pub fn apply_native_hints(window: &WebviewWindow) {
    let _ = window.set_visible_on_all_workspaces(true);
    #[cfg(target_os = "macos")]
    {
        if let Ok(ns_win) = window.ns_window() {
            // Reserved for NSStatusWindowLevel + NSWindowCollectionBehaviorCanJoinAllSpaces.
            let _ = ns_win;
        }
    }
}

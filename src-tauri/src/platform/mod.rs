#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_clipboard_power;
#[cfg(target_os = "linux")]
mod linux_controls;
#[cfg(target_os = "linux")]
mod linux_events;
#[cfg(target_os = "linux")]
mod linux_icons;
#[cfg(target_os = "linux")]
mod linux_network;
#[cfg(target_os = "linux")]
mod linux_notify;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use crate::models::{AppAudioStream, BtDevice, ClipItem, ConnectivityState, MediaState, PrivacyState, WatchEvent, WifiNetwork, WorkspaceInfo};
#[cfg(not(target_os = "linux"))]
use tauri::{LogicalSize, PhysicalPosition, Size};
use tauri::{AppHandle, WebviewWindow};

pub const COMPACT_WIDTH: f64 = 280.0;
pub const COMPACT_HEIGHT: f64 = 44.0;
pub const EXPANDED_WIDTH: f64 = 700.0;
pub const EXPANDED_HEIGHT: f64 = 320.0;

/// Configures initial always-on-top, top-center placement, and OS-specific window flags.
pub fn configure_notch_window(window: &WebviewWindow) {
    #[cfg(target_os = "linux")]
    linux::apply_native_hints(window);

    #[cfg(target_os = "macos")]
    macos::apply_native_hints(window);

    #[cfg(target_os = "windows")]
    windows::apply_native_hints(window);

    let _ = window.set_always_on_top(true);
    let _ = window.set_skip_taskbar(true);
    #[cfg(target_os = "linux")]
    linux::set_input_expanded(window, false, false);
    #[cfg(not(target_os = "linux"))]
    resize_and_center(window, COMPACT_WIDTH, COMPACT_HEIGHT);
    let _ = window.show();
}

/// Updates expanded/compact window geometry (or input region on Linux layer-shell).
pub fn set_expanded(window: &WebviewWindow, expanded: bool, exclusive: bool) {
    #[cfg(target_os = "linux")]
    linux::set_input_expanded(window, expanded, exclusive);

    #[cfg(not(target_os = "linux"))]
    {
        let _ = exclusive;
        let (w, h) = if expanded {
            (EXPANDED_WIDTH, EXPANDED_HEIGHT)
        } else {
            (COMPACT_WIDTH, COMPACT_HEIGHT)
        };
        resize_and_center(window, w, h);
    }
}

pub fn set_compact_width(window: &WebviewWindow, width: f64) {
    #[cfg(target_os = "linux")]
    linux::set_compact_width(window, width);
    #[cfg(not(target_os = "linux"))]
    let _ = (window, width);
}

/// Resizes the notch window and keeps it centered at y = 0 on the current monitor.
#[cfg(not(target_os = "linux"))]
pub fn resize_and_center(window: &WebviewWindow, width: f64, height: f64) {
    let _ = window.set_size(Size::Logical(LogicalSize::new(width, height)));
    if let Ok(Some(monitor)) = window.current_monitor() {
        let mon_pos = monitor.position();
        let mon_size = monitor.size();
        if let Ok(win_size) = window.outer_size() {
            let x = mon_pos.x + (mon_size.width as i32 - win_size.width as i32) / 2;
            let _ = window.set_position(PhysicalPosition::new(x, mon_pos.y));
        }
    }
}

pub fn get_battery() -> (u32, String) {
    #[cfg(target_os = "linux")]
    return linux_controls::get_battery();
    #[cfg(not(target_os = "linux"))]
    (100, "AC".to_string())
}

pub fn get_brightness() -> u32 {
    #[cfg(target_os = "linux")]
    return linux_controls::get_brightness();
    #[cfg(not(target_os = "linux"))]
    75
}

pub fn get_caps_lock() -> bool {
    #[cfg(target_os = "linux")]
    return linux_controls::get_caps_lock();
    #[cfg(not(target_os = "linux"))]
    false
}

pub fn set_brightness(pct: u32) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::set_brightness(pct);
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn get_audio() -> (u32, bool) {
    #[cfg(target_os = "linux")]
    return linux_controls::get_audio();
    #[cfg(not(target_os = "linux"))]
    (50, false)
}

pub fn set_volume(pct: u32) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::set_volume(pct);
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn toggle_mute() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::toggle_mute();
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn get_connectivity() -> ConnectivityState {
    #[cfg(target_os = "linux")]
    return linux_controls::get_connectivity();
    #[cfg(not(target_os = "linux"))]
    ConnectivityState {
        wifi_ssid: "Connected".to_string(),
        bt_on: false,
        bt_device: String::new(),
        power_profile: "balanced".to_string(),
        dark_mode: true,
    }
}

pub fn toggle_bluetooth(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::toggle_bluetooth(enable);
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn set_power_profile(profile: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::set_power_profile(profile);
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn get_media_state() -> MediaState {
    #[cfg(target_os = "linux")]
    return linux_controls::get_media_state();
    #[cfg(not(target_os = "linux"))]
    MediaState {
        title: "No media playing".to_string(),
        artist: "Media".to_string(),
        art_url: String::new(),
        playing: false,
        progress: 0.0,
        has_player: false,
    }
}

pub fn media_control(action: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::media_control(action);
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn media_seek(ratio: f64) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::media_seek(ratio);
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn get_privacy_state() -> PrivacyState {
    #[cfg(target_os = "linux")]
    return linux_controls::get_privacy_state();
    #[cfg(not(target_os = "linux"))]
    PrivacyState {
        mic_apps: Vec::new(),
        cam_apps: Vec::new(),
        screen_share_apps: Vec::new(),
        scratchpad_count: 0,
    }
}

pub fn take_screenshot() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux_controls::take_screenshot();
    #[cfg(not(target_os = "linux"))]
    Err("Screenshot not implemented for this OS".to_string())
}

pub fn toggle_dark_mode(dark: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_controls::toggle_dark_mode(dark);
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn start_notification_listener(app: AppHandle) {
    #[cfg(target_os = "linux")]
    linux_notify::start_notification_listener(app);
    #[cfg(not(target_os = "linux"))]
    let _ = app;
}

pub fn copy_text(text: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::copy_text(text);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = text;
        Ok("Text Copied!".to_string())
    }
}

pub fn copy_bytes_base64(mime: &str, data_b64: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::copy_bytes_base64(mime, data_b64);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (mime, data_b64);
        Ok("File Copied!".to_string())
    }
}

pub fn copy_file_path(path_or_uri: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::copy_file_path(path_or_uri);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path_or_uri;
        Ok("File Copied!".to_string())
    }
}

pub fn copy_image_url(url: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::copy_image_url(url);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = url;
        Ok("Image Copied!".to_string())
    }
}

pub fn list_clipboard(limit: usize) -> Vec<ClipItem> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::list_clipboard(limit);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = limit;
        Vec::new()
    }
}

pub fn activate_clipboard_item(id: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::activate_clipboard_item(id);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = id;
        Ok(())
    }
}

pub fn clear_clipboard_history() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::clear_clipboard_history();
    #[cfg(not(target_os = "linux"))]
    Ok(())
}

pub fn power_action(action: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::power_action(action);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = action;
        Ok(())
    }
}

pub fn focus_app_window(app_name: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_clipboard_power::focus_app_window(app_name);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app_name;
        Ok(())
    }
}

pub fn list_monitors() -> Vec<String> {
    #[cfg(target_os = "linux")]
    return linux::list_monitors();
    #[cfg(not(target_os = "linux"))]
    vec!["Auto".to_string()]
}

pub fn set_monitor(window: &WebviewWindow, name: &str) {
    #[cfg(target_os = "linux")]
    linux::set_monitor(window, name);
    #[cfg(not(target_os = "linux"))]
    let _ = (window, name);
}

pub fn list_wifi_networks() -> Vec<WifiNetwork> {
    #[cfg(target_os = "linux")]
    return linux_network::list_wifi_networks();
    #[cfg(not(target_os = "linux"))]
    Vec::new()
}

pub fn connect_wifi(ssid: &str, password: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux_network::connect_wifi(ssid, password);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (ssid, password);
        Ok("Connected".to_string())
    }
}

pub fn toggle_wifi_radio(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_network::toggle_wifi_radio(enable);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = enable;
        Ok(())
    }
}

pub fn list_bt_devices() -> Vec<BtDevice> {
    #[cfg(target_os = "linux")]
    return linux_network::list_bt_devices();
    #[cfg(not(target_os = "linux"))]
    Vec::new()
}

pub fn toggle_bt_device(mac: &str, connect: bool) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux_network::toggle_bt_device(mac, connect);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (mac, connect);
        Ok("Bluetooth Updated".to_string())
    }
}

pub fn get_niri_workspaces() -> (u32, Vec<WorkspaceInfo>) {
    #[cfg(target_os = "linux")]
    return linux_events::get_niri_workspaces();
    #[cfg(not(target_os = "linux"))]
    (0, Vec::new())
}

pub fn focus_niri_workspace(idx: u32) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_events::focus_niri_workspace(idx);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = idx;
        Ok(())
    }
}

pub fn get_keyboard_layout() -> String {
    #[cfg(target_os = "linux")]
    return linux_events::get_keyboard_layout();
    #[cfg(not(target_os = "linux"))]
    String::new()
}

pub fn poll_watch_events() -> Vec<WatchEvent> {
    #[cfg(target_os = "linux")]
    return linux_events::poll_watch_events();
    #[cfg(not(target_os = "linux"))]
    Vec::new()
}

pub fn open_local_path(path: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_events::open_local_path(path);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        Ok(())
    }
}

pub fn resolve_app_icon(icon_name: &str) -> String {
    #[cfg(target_os = "linux")]
    return linux_icons::resolve_icon_by_name(icon_name);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = icon_name;
        String::new()
    }
}

pub fn list_app_audio() -> Vec<AppAudioStream> {
    #[cfg(target_os = "linux")]
    return linux_events::list_app_audio();
    #[cfg(not(target_os = "linux"))]
    Vec::new()
}

pub fn set_app_volume(id: &str, volume: u32) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_events::set_app_volume(id, volume);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (id, volume);
        Ok(())
    }
}

pub fn toggle_app_mute(id: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux_events::toggle_app_mute(id);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = id;
        Ok(())
    }
}

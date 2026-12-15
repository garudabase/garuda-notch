use crate::models::{WatchEvent, WorkspaceInfo};
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

#[derive(Default)]
struct WatcherState {
    initialized: bool,
    seen_downloads: HashSet<String>,
    seen_mounts: HashSet<String>,
}

static WATCHER: OnceLock<Mutex<WatcherState>> = OnceLock::new();

pub fn get_niri_workspaces() -> (u32, Vec<WorkspaceInfo>) {
    let Ok(out) = Command::new("niri").args(["msg", "-j", "workspaces"]).output() else {
        return (0, Vec::new());
    };
    if !out.status.success() {
        return (0, Vec::new());
    }
    let Ok(arr) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout) else {
        return (0, Vec::new());
    };
    let mut list: Vec<WorkspaceInfo> = arr
        .into_iter()
        .filter_map(|v| {
            let idx = v.get("idx")?.as_u64()? as u32;
            let name = v
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let is_focused = v
                .get("is_focused")
                .and_then(|f| f.as_bool())
                .unwrap_or(false);
            Some(WorkspaceInfo { idx, name, is_focused })
        })
        .collect();
    list.sort_by_key(|w| w.idx);
    let active = list.iter().find(|w| w.is_focused).map(|w| w.idx).unwrap_or(0);
    (active, list)
}

pub fn focus_niri_workspace(idx: u32) -> Result<(), String> {
    let status = Command::new("niri")
        .args(["msg", "action", "focus-workspace", &idx.to_string()])
        .status()
        .map_err(|e| format!("niri msg failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Failed to switch workspace".to_string())
    }
}

pub fn get_keyboard_layout() -> String {
    let Ok(out) = Command::new("niri").args(["msg", "-j", "keyboard-layouts"]).output() else {
        return String::new();
    };
    if !out.status.success() {
        return String::new();
    }
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return String::new();
    };
    let idx = val.get("current_idx").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    val.get("names")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.get(idx))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn downloads_dir() -> Option<PathBuf> {
    std::env::var("HOME").ok().map(|h| PathBuf::from(h).join("Downloads"))
}

fn mount_roots() -> Vec<PathBuf> {
    let user = std::env::var("USER").unwrap_or_default();
    if user.is_empty() {
        return Vec::new();
    }
    vec![
        PathBuf::from("/run/media").join(&user),
        PathBuf::from("/media").join(&user),
    ]
}

fn is_temp_download(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    name.starts_with('.')
        || lower.ends_with(".part")
        || lower.ends_with(".crdownload")
        || lower.ends_with(".tmp")
        || lower.ends_with(".opdownload")
        || lower.ends_with(".download")
}

pub fn poll_watch_events() -> Vec<WatchEvent> {
    let lock = WATCHER.get_or_init(|| Mutex::new(WatcherState::default()));
    let Ok(mut state) = lock.lock() else {
        return Vec::new();
    };

    let mut current_dl = HashSet::new();
    let mut fresh_dl: Vec<(String, String)> = Vec::new();
    let now = SystemTime::now();

    if let Some(dir) = downloads_dir() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if is_temp_download(name) {
                    continue;
                }
                let path_str = path.to_string_lossy().to_string();
                current_dl.insert(path_str.clone());
                if state.initialized && !state.seen_downloads.contains(&path_str) {
                    let recent = entry
                        .metadata()
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| now.duration_since(t).ok())
                        .map(|d| d < Duration::from_secs(30))
                        .unwrap_or(true);
                    if recent {
                        fresh_dl.push((name.to_string(), path_str));
                    }
                }
            }
        }
    }

    let mut current_mounts = HashSet::new();
    let mut fresh_mounts: Vec<(String, String)> = Vec::new();
    for root in mount_roots() {
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let path_str = path.to_string_lossy().to_string();
                current_mounts.insert(path_str.clone());
                if state.initialized && !state.seen_mounts.contains(&path_str) {
                    fresh_mounts.push((name.to_string(), path_str));
                }
            }
        }
    }

    let mut events = Vec::new();
    if state.initialized {
        for (title, path) in fresh_dl.into_iter().take(2) {
            events.push(WatchEvent { kind: "download".to_string(), title, path });
        }
        for (title, path) in fresh_mounts.into_iter().take(2) {
            events.push(WatchEvent { kind: "usb".to_string(), title, path });
        }
    }

    state.seen_downloads = current_dl;
    state.seen_mounts = current_mounts;
    state.initialized = true;
    events
}

pub fn open_local_path(path: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("xdg-open failed: {e}"))
}

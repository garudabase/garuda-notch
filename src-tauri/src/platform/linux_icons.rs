use super::linux_clipboard_power::encode_data_uri;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static ICON_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn search_icon_by_name(name: &str) -> Option<PathBuf> {
    let clean = name.trim();
    if clean.is_empty() {
        return None;
    }
    let as_path = Path::new(clean.strip_prefix("file://").unwrap_or(clean));
    if as_path.is_file() {
        return Some(as_path.to_path_buf());
    }

    let home = std::env::var("HOME").unwrap_or_default();
    let dirs = [
        "/usr/share/icons/Papirus/48x48/apps".to_string(),
        "/usr/share/icons/Papirus/32x32/apps".to_string(),
        "/usr/share/icons/Papirus/48x48/status".to_string(),
        "/usr/share/icons/hicolor/48x48/apps".to_string(),
        "/usr/share/icons/hicolor/64x64/apps".to_string(),
        "/usr/share/icons/hicolor/128x128/apps".to_string(),
        "/usr/share/icons/hicolor/256x256/apps".to_string(),
        "/usr/share/icons/hicolor/scalable/apps".to_string(),
        "/usr/share/icons/Adwaita/scalable/apps".to_string(),
        "/usr/share/icons/Adwaita/scalable/status".to_string(),
        "/usr/share/pixmaps".to_string(),
        format!("{home}/.local/share/icons/hicolor/48x48/apps"),
        format!("{home}/.local/share/icons/hicolor/128x128/apps"),
        format!("{home}/.local/share/icons/hicolor/scalable/apps"),
    ];

    for dir in &dirs {
        for ext in ["svg", "png"] {
            let candidate = Path::new(dir).join(format!("{clean}.{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn icon_from_desktop_file(path: &Path) -> Option<(String, String)> {
    let raw = fs::read_to_string(path).ok()?;
    let mut name = String::new();
    let mut icon = String::new();
    for line in raw.lines() {
        if name.is_empty() {
            if let Some(v) = line.strip_prefix("Name=") {
                name = v.trim().to_ascii_lowercase();
            }
        }
        if icon.is_empty() {
            if let Some(v) = line.strip_prefix("Icon=") {
                icon = v.trim().to_string();
            }
        }
        if !name.is_empty() && !icon.is_empty() {
            break;
        }
    }
    if icon.is_empty() { None } else { Some((name, icon)) }
}

fn find_desktop_icon(desktop_entry: &str, app_name: &str) -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let app_dirs = [
        PathBuf::from("/usr/share/applications"),
        PathBuf::from(format!("{home}/.local/share/applications")),
    ];

    if !desktop_entry.is_empty() {
        let fname = format!("{}.desktop", desktop_entry.trim_end_matches(".desktop"));
        for dir in &app_dirs {
            let p = dir.join(&fname);
            if let Some((_, icon)) = icon_from_desktop_file(&p) {
                return Some(icon);
            }
        }
    }

    let target = app_name.trim().to_ascii_lowercase();
    if target.is_empty() {
        return None;
    }
    for dir in &app_dirs {
        let Ok(entries) = fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
            if let Some((dname, icon)) = icon_from_desktop_file(&p) {
                if dname == target || stem == target || stem.ends_with(&format!(".{target}")) {
                    return Some(icon);
                }
            }
        }
    }
    None
}

pub fn resolve_icon_by_name(icon_name: &str) -> String {
    let clean = icon_name.trim();
    if clean.is_empty() {
        return String::new();
    }
    let key = format!("app:{clean}");
    let cache = ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(&key) {
            return hit.clone();
        }
    }
    let result = search_icon_by_name(clean)
        .and_then(|p| encode_data_uri(&p))
        .unwrap_or_default();
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, result.clone());
    }
    result
}

pub fn resolve_notif_icon(app_name: &str, app_icon: &str, desktop_entry: &str, image_path: &str) -> String {
    let key = format!("{app_name}|{app_icon}|{desktop_entry}|{image_path}");
    let cache = ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(&key) {
            return hit.clone();
        }
    }

    let slug = app_name.trim().to_ascii_lowercase().replace(' ', "-");
    let desktop_icon = find_desktop_icon(desktop_entry, app_name).unwrap_or_default();
    let candidates = [image_path, app_icon, &desktop_icon, desktop_entry, &slug];

    let mut result = String::new();
    for cand in candidates {
        if let Some(path) = search_icon_by_name(cand) {
            if let Some(uri) = encode_data_uri(&path) {
                result = uri;
                break;
            }
        }
    }

    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, result.clone());
    }
    result
}

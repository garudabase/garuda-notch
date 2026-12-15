use crate::models::UserSettings;
use std::fs;
use std::path::PathBuf;

fn settings_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("garuda-notch").join("settings.json"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return Some(
            PathBuf::from(home)
                .join(".config")
                .join("garuda-notch")
                .join("settings.json"),
        );
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return Some(PathBuf::from(appdata).join("garuda-notch").join("settings.json"));
    }
    None
}

fn sanitize(mut s: UserSettings) -> UserSettings {
    if !matches!(s.notch_style.as_str(), "black" | "theme") {
        s.notch_style = "black".to_string();
    }
    if !matches!(s.anim_speed.as_str(), "snappy" | "balanced" | "smooth") {
        s.anim_speed = "balanced".to_string();
    }
    if !matches!(s.notch_scale.as_str(), "compact" | "standard" | "wide") {
        s.notch_scale = "standard".to_string();
    }
    s.hover_delay_ms = s.hover_delay_ms.min(300);
    s.osd_duration_ms = s.osd_duration_ms.clamp(800, 4000);
    s
}

pub fn load_settings() -> UserSettings {
    let Some(path) = settings_path() else {
        return UserSettings::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return UserSettings::default();
    };
    let parsed: UserSettings = serde_json::from_str(&raw).unwrap_or_default();
    sanitize(parsed)
}

pub fn save_settings(settings: &UserSettings) -> Result<UserSettings, String> {
    let path = settings_path().ok_or_else(|| "cannot resolve config directory".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create config dir: {e}"))?;
    }
    let clean = sanitize(settings.clone());
    let json = serde_json::to_string_pretty(&clean).map_err(|e| format!("serialize error: {e}"))?;
    fs::write(path, json).map_err(|e| format!("write settings failed: {e}"))?;
    Ok(clean)
}

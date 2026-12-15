use crate::models::AgendaItem;
use std::fs;
use std::path::PathBuf;

fn agenda_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("garuda-notch").join("agenda.json"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return Some(
            PathBuf::from(home)
                .join(".config")
                .join("garuda-notch")
                .join("agenda.json"),
        );
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return Some(PathBuf::from(appdata).join("garuda-notch").join("agenda.json"));
    }
    None
}

pub fn load_agenda() -> Vec<AgendaItem> {
    let Some(path) = agenda_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_agenda(items: &[AgendaItem]) -> Result<(), String> {
    let path = agenda_path().ok_or_else(|| "cannot resolve config dir".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(items).map_err(|e| format!("serialize failed: {e}"))?;
    fs::write(path, json).map_err(|e| format!("write agenda failed: {e}"))
}

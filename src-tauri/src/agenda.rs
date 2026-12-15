use crate::models::{AgendaItem, ShelfItem};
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

fn notes_path() -> Option<PathBuf> {
    agenda_path().and_then(|p| p.parent().map(|d| d.join("notes.txt")))
}

pub fn load_notes() -> String {
    notes_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default()
}

pub fn save_notes(content: &str) -> Result<(), String> {
    let path = notes_path().ok_or_else(|| "cannot resolve config dir".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
    }
    fs::write(path, content).map_err(|e| format!("write notes failed: {e}"))
}

pub fn open_notes_file() -> Result<(), String> {
    let path = notes_path().ok_or_else(|| "cannot resolve config dir".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
    }
    if !path.exists() {
        fs::write(&path, "").map_err(|e| format!("create notes failed: {e}"))?;
    }
    #[cfg(target_os = "linux")]
    std::process::Command::new("xdg-open")
        .arg(&path)
        .spawn()
        .map_err(|e| format!("xdg-open failed: {e}"))?;
    Ok(())
}

fn shelf_path() -> Option<PathBuf> {
    agenda_path().and_then(|p| p.parent().map(|d| d.join("shelf.json")))
}

pub fn load_shelf() -> Vec<ShelfItem> {
    let Some(path) = shelf_path() else { return Vec::new() };
    let Ok(raw) = fs::read_to_string(path) else { return Vec::new() };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_shelf(items: &[ShelfItem]) -> Result<(), String> {
    let path = shelf_path().ok_or_else(|| "cannot resolve config dir".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(items).map_err(|e| format!("serialize failed: {e}"))?;
    fs::write(path, json).map_err(|e| format!("write shelf failed: {e}"))
}

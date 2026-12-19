use crate::models::{PluginLauncherItem, PluginManifest, PluginPillState, PluginShelfAction, PluginTabData};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static PILL_CACHE: OnceLock<Mutex<HashMap<String, (u128, PluginPillState)>>> = OnceLock::new();

fn pill_cache() -> &'static Mutex<HashMap<String, (u128, PluginPillState)>> {
    PILL_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn plugins_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("garuda-notch").join("plugins"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return Some(PathBuf::from(home).join(".config").join("garuda-notch").join("plugins"));
    }
    None
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn load_manifest(dir: &Path) -> Option<PluginManifest> {
    let raw = fs::read_to_string(dir.join("manifest.json")).ok()?;
    let mut m: PluginManifest = serde_json::from_str(&raw).ok()?;
    let folder = dir.file_name()?.to_string_lossy().to_string();
    if m.id.trim().is_empty() {
        m.id = folder.clone();
    }
    if m.name.trim().is_empty() {
        m.name = m.id.clone();
    }
    if m.tab_label.trim().is_empty() {
        m.tab_label = m.name.clone();
    }
    if m.tab_side != "left" {
        m.tab_side = "right".to_string();
    }
    if m.icon.trim().is_empty() {
        m.icon = "plugin".to_string();
    }
    if m.exec.trim().is_empty() {
        return None;
    }
    m.interval_ms = m.interval_ms.clamp(1000, 300_000);
    m.dir = dir.to_string_lossy().to_string();
    Some(m)
}

pub fn list_plugins() -> Vec<PluginManifest> {
    let Some(root) = plugins_dir() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut list: Vec<PluginManifest> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| load_manifest(&e.path()))
        .collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

pub fn clear_cache() {
    if let Ok(mut guard) = pill_cache().lock() {
        guard.clear();
    }
}

pub fn toggle_plugin(id: &str, enabled: bool) -> Result<(), String> {
    let target = list_plugins()
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| "Plugin not found".to_string())?;
    let manifest_path = Path::new(&target.dir).join("manifest.json");
    let raw = fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
    let mut val: serde_json::Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if let Some(obj) = val.as_object_mut() {
        obj.insert("enabled".to_string(), serde_json::Value::Bool(enabled));
    }
    let pretty = serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?;
    fs::write(&manifest_path, pretty).map_err(|e| e.to_string())?;
    clear_cache();
    Ok(())
}

fn build_plugin_command(dir: &Path, spec: &str) -> Option<Command> {
    let parts: Vec<&str> = spec.split_whitespace().collect();
    let first = *parts.first()?;
    let candidate = dir.join(first);
    let mut cmd = if candidate.exists() {
        Command::new(candidate)
    } else {
        Command::new(first)
    };
    for arg in &parts[1..] {
        let arg_path = dir.join(arg);
        if !arg.starts_with('-') && arg_path.exists() {
            cmd.arg(arg_path);
        } else {
            cmd.arg(arg);
        }
    }
    cmd.current_dir(dir);
    Some(cmd)
}

fn run_with_timeout(mut cmd: Command, timeout_ms: u64) -> Option<String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let start = Instant::now();
    let limit = Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if start.elapsed() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(_) => return None,
        }
    }
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut out);
    }
    Some(out)
}

fn parse_pill_output(m: &PluginManifest, raw: &str) -> PluginPillState {
    let trimmed = raw.trim();
    let clickable = m.on_click.as_ref().map(|s| !s.trim().is_empty()).unwrap_or(false);
    if trimmed.is_empty() {
        return PluginPillState {
            id: m.id.clone(),
            name: m.name.clone(),
            text: String::new(),
            icon: String::new(),
            color: String::new(),
            tooltip: String::new(),
            visible: false,
            clickable,
        };
    }
    if trimmed.starts_with('{') {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
            let text = v.get("text").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            let visible = v.get("visible").and_then(|x| x.as_bool()).unwrap_or(!text.is_empty());
            return PluginPillState {
                id: m.id.clone(),
                name: m.name.clone(),
                text,
                icon: v.get("icon").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                color: v.get("color").and_then(|x| x.as_str()).unwrap_or("#89b4fa").to_string(),
                tooltip: v.get("tooltip").and_then(|x| x.as_str()).unwrap_or(&m.name).to_string(),
                visible,
                clickable,
            };
        }
    }
    PluginPillState {
        id: m.id.clone(),
        name: m.name.clone(),
        text: trimmed.lines().next().unwrap_or("").to_string(),
        icon: String::new(),
        color: "#89b4fa".to_string(),
        tooltip: m.name.clone(),
        visible: true,
        clickable,
    }
}

pub fn poll_pill_plugins() -> Vec<PluginPillState> {
    let now = now_ms();
    let plugins = list_plugins();
    let mut out = Vec::new();
    for m in plugins {
        if !m.enabled || !matches!(m.plugin_type.as_str(), "pill" | "both") {
            continue;
        }
        let cached = pill_cache()
            .lock()
            .ok()
            .and_then(|g| g.get(&m.id).cloned());
        if let Some((ts, state)) = cached {
            if now.saturating_sub(ts) < m.interval_ms as u128 {
                if state.visible && !state.text.is_empty() {
                    out.push(state);
                }
                continue;
            }
        }
        let dir = Path::new(&m.dir);
        let state = build_plugin_command(dir, &m.exec)
            .and_then(|cmd| run_with_timeout(cmd, 2500))
            .map(|raw| parse_pill_output(&m, &raw))
            .unwrap_or_else(|| parse_pill_output(&m, ""));
        if let Ok(mut guard) = pill_cache().lock() {
            guard.insert(m.id.clone(), (now, state.clone()));
        }
        if state.visible && !state.text.is_empty() {
            out.push(state);
        }
    }
    out
}

pub fn query_launcher_plugin(id: &str, query: &str) -> Vec<PluginLauncherItem> {
    let Some(m) = list_plugins().into_iter().find(|p| p.id == id && p.enabled) else {
        return Vec::new();
    };
    if !matches!(m.plugin_type.as_str(), "launcher" | "both") {
        return Vec::new();
    }
    let dir = Path::new(&m.dir);
    let Some(mut cmd) = build_plugin_command(dir, &m.exec) else {
        return Vec::new();
    };
    cmd.arg(query).env("GARUDA_NOTCH_QUERY", query);
    let Some(raw) = run_with_timeout(cmd, 3000) else {
        return Vec::new();
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.starts_with('[') {
        if let Ok(items) = serde_json::from_str::<Vec<PluginLauncherItem>>(trimmed) {
            return items.into_iter().take(16).collect();
        }
    }
    trimmed
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(16)
        .map(|l| PluginLauncherItem {
            title: l.trim().to_string(),
            copy: l.trim().to_string(),
            badge: "⚡".to_string(),
            color: "#89b4fa".to_string(),
            ..Default::default()
        })
        .collect()
}

pub fn query_tab_plugin(id: &str) -> PluginTabData {
    let Some(m) = list_plugins().into_iter().find(|p| p.id == id && p.enabled) else {
        return PluginTabData::default();
    };
    if m.plugin_type != "tab" {
        return PluginTabData::default();
    }
    let dir = Path::new(&m.dir);
    let Some(mut cmd) = build_plugin_command(dir, &m.exec) else {
        return PluginTabData::default();
    };
    cmd.env("GARUDA_NOTCH_MODE", "tab");
    let Some(raw) = run_with_timeout(cmd, 3000) else {
        return PluginTabData::default();
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return PluginTabData::default();
    }
    if trimmed.starts_with('{') {
        if let Ok(mut data) = serde_json::from_str::<PluginTabData>(trimmed) {
            data.items.truncate(24);
            return data;
        }
    }
    if trimmed.starts_with('[') {
        if let Ok(items) = serde_json::from_str::<Vec<PluginLauncherItem>>(trimmed) {
            return PluginTabData {
                title: m.tab_label,
                subtitle: m.description,
                items: items.into_iter().take(24).collect(),
            };
        }
    }
    let items = trimmed
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(24)
        .map(|l| PluginLauncherItem {
            title: l.trim().to_string(),
            copy: l.trim().to_string(),
            badge: "•".to_string(),
            color: "#89b4fa".to_string(),
            ..Default::default()
        })
        .collect();
    PluginTabData {
        title: m.tab_label,
        subtitle: m.description,
        items,
    }
}

pub fn trigger_plugin_click(id: &str) -> Result<Option<String>, String> {
    let m = list_plugins()
        .into_iter()
        .find(|p| p.id == id && p.enabled)
        .ok_or_else(|| "Plugin not found".to_string())?;
    let dir = Path::new(&m.dir);
    let cmd = if let Some(ref click_spec) = m.on_click {
        build_plugin_command(dir, click_spec).ok_or_else(|| "Invalid on_click".to_string())?
    } else {
        let mut c = build_plugin_command(dir, &m.exec).ok_or_else(|| "Invalid exec".to_string())?;
        c.arg("--click");
        c
    };
    let out = run_with_timeout(cmd, 2500).unwrap_or_default();
    clear_cache();
    let msg = out.trim().to_string();
    Ok(if msg.is_empty() { None } else { Some(msg) })
}

pub fn list_shelf_actions(kind: &str, label: &str, payload: &str) -> Vec<PluginShelfAction> {
    let mut out = Vec::new();
    for m in list_plugins() {
        if !m.enabled || m.plugin_type != "shelf" {
            continue;
        }
        if !m.dynamic_menu {
            out.push(PluginShelfAction {
                plugin_id: m.id.clone(),
                action_id: "default".to_string(),
                label: m.name.clone(),
                color: "#89b4fa".to_string(),
                icon: m.icon.clone(),
            });
            continue;
        }
        let dir = Path::new(&m.dir);
        let Some(mut cmd) = build_plugin_command(dir, &m.exec) else {
            continue;
        };
        cmd.arg("--menu")
            .env("GARUDA_SHELF_KIND", kind)
            .env("GARUDA_SHELF_LABEL", label)
            .env("GARUDA_SHELF_PAYLOAD", payload);
        let Some(raw) = run_with_timeout(cmd, 2500) else {
            continue;
        };
        let trimmed = raw.trim();
        if !trimmed.starts_with('[') {
            continue;
        }
        let Ok(items) = serde_json::from_str::<Vec<PluginShelfAction>>(trimmed) else {
            continue;
        };
        for mut item in items.into_iter().take(12) {
            if item.label.trim().is_empty() {
                continue;
            }
            item.plugin_id = m.id.clone();
            if item.action_id.trim().is_empty() {
                item.action_id = item.label.clone();
            }
            if item.color.trim().is_empty() {
                item.color = "#89b4fa".to_string();
            }
            if item.icon.trim().is_empty() {
                item.icon = m.icon.clone();
            }
            out.push(item);
        }
    }
    out
}

pub fn run_shelf_plugin_action(
    plugin_id: &str,
    action_id: &str,
    kind: &str,
    label: &str,
    payload: &str,
) -> Result<Option<String>, String> {
    let m = list_plugins()
        .into_iter()
        .find(|p| p.id == plugin_id && p.enabled && p.plugin_type == "shelf")
        .ok_or_else(|| "Shelf plugin not found".to_string())?;
    let dir = Path::new(&m.dir);
    let mut cmd = build_plugin_command(dir, &m.exec).ok_or_else(|| "Invalid exec".to_string())?;
    cmd.arg(action_id)
        .arg(payload)
        .env("GARUDA_SHELF_ACTION", action_id)
        .env("GARUDA_SHELF_KIND", kind)
        .env("GARUDA_SHELF_LABEL", label)
        .env("GARUDA_SHELF_PAYLOAD", payload);
    let out = run_with_timeout(cmd, 15000).unwrap_or_default();
    let msg = out.trim().to_string();
    Ok(if msg.is_empty() { None } else { Some(msg) })
}

pub fn install_example_plugins() -> Result<Vec<String>, String> {
    let root = plugins_dir().ok_or_else(|| "Cannot resolve plugins directory".to_string())?;
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut created = Vec::new();

    let pill_dir = root.join("example-uptime-pill");
    if !pill_dir.exists() {
        fs::create_dir_all(&pill_dir).map_err(|e| e.to_string())?;
        let manifest = r#"{
  "id": "example-uptime-pill",
  "name": "Uptime Pill",
  "type": "pill",
  "exec": "./run.sh",
  "interval_ms": 15000,
  "description": "Shows system uptime in the compact notch pill",
  "enabled": true
}"#;
        let script = "#!/usr/bin/env bash\nup=$(uptime -p | sed 's/^up //; s/ hours\\?/h/; s/ minutes\\?/m/; s/,//g')\nprintf '{\"text\":\"%s\",\"icon\":\"timer\",\"color\":\"#94e2d5\",\"tooltip\":\"System Uptime\",\"visible\":true}\\n' \"$up\"\n";
        fs::write(pill_dir.join("manifest.json"), manifest).map_err(|e| e.to_string())?;
        let script_path = pill_dir.join("run.sh");
        fs::write(&script_path, script).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755));
        }
        created.push("example-uptime-pill".to_string());
    }

    let launch_dir = root.join("example-prefix-launcher");
    if !launch_dir.exists() {
        fs::create_dir_all(&launch_dir).map_err(|e| e.to_string())?;
        let manifest = r#"{
  "id": "example-prefix-launcher",
  "name": "Quick Bookmarks (:)",
  "type": "launcher",
  "exec": "python3 ./plugin.py",
  "prefix": ":",
  "description": "Type : in Spotlight Launcher to search bookmarks",
  "enabled": true
}"#;
        let script = r##"#!/usr/bin/env python3
import json, sys
q = (sys.argv[1] if len(sys.argv) > 1 else "").strip().lower()
items = [
    {"title": "GitHub", "subtitle": "https://github.com", "badge": "GH", "color": "#89b4fa", "url": "https://github.com"},
    {"title": "Arch Wiki", "subtitle": "https://wiki.archlinux.org", "badge": "AW", "color": "#94e2d5", "url": "https://wiki.archlinux.org"},
    {"title": "GarudaNotch Plugins", "subtitle": "~/.config/garuda-notch/plugins", "badge": "CFG", "color": "#cba6f7", "copy": "~/.config/garuda-notch/plugins"},
]
if q:
    items = [i for i in items if q in i["title"].lower() or q in i["subtitle"].lower()]
print(json.dumps(items))
"##;
        fs::write(launch_dir.join("manifest.json"), manifest).map_err(|e| e.to_string())?;
        fs::write(launch_dir.join("plugin.py"), script).map_err(|e| e.to_string())?;
        created.push("example-prefix-launcher".to_string());
    }

    clear_cache();
    Ok(created)
}

mod agenda;
mod cli;
mod models;
mod platform;
mod plugins;
mod settings;

use models::{
    AgendaItem, AiChatMessage, AiConversation, AudioBrightnessState, BtDevice, ClipItem,
    FastOsdState, NotchSnapshot, ShelfItem, SnippetItem, SystemStats, SystemThemePalette,
    UserSettings, WifiNetwork,
};
use std::process::{Child, Command};
use std::sync::Mutex;
use sysinfo::{Components, Disks, Networks, System};
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

struct AppState {
    sys: Mutex<System>,
    networks: Mutex<Networks>,
    components: Mutex<Components>,
    caffeine_child: Mutex<Option<Child>>,
}

fn format_kbps(bytes_per_2s: u64) -> String {
    let kbps = bytes_per_2s / 2 / 1024;
    if kbps >= 1024 {
        format!("{:.1}M", kbps as f64 / 1024.0)
    } else {
        format!("{kbps}K")
    }
}

fn collect_system_stats(state: &AppState) -> Result<SystemStats, String> {
    let mut sys = state.sys.lock().map_err(|_| "failed to lock system state".to_string())?;
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let cpu_percent = sys.global_cpu_usage().round() as u32;
    let cpu_name = sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_else(|| "CPU".to_string());
    let total_mem = sys.total_memory() as f64;
    let used_mem = sys.used_memory() as f64;
    let ram_total_gb = total_mem / 1_073_741_824.0;
    let ram_used_gb = used_mem / 1_073_741_824.0;
    let ram_percent = if total_mem > 0.0 { ((used_mem / total_mem) * 100.0).round() as u32 } else { 0 };

    let mut comps = state.components.lock().map_err(|_| "failed to lock components".to_string())?;
    comps.refresh(false);
    let cpu_temp = comps
        .iter()
        .find(|c| {
            let l = c.label().to_lowercase();
            l.contains("tctl") || l.contains("package") || l.contains("cpu") || l.contains("core")
        })
        .or_else(|| comps.first())
        .and_then(|c| c.temperature())
        .map(|t| t.round().clamp(0.0, 120.0) as u32)
        .unwrap_or(0);

    let mut nets = state.networks.lock().map_err(|_| "failed to lock networks".to_string())?;
    nets.refresh(false);
    let (rx, tx) = nets.iter().fold((0u64, 0u64), |(r, t), (name, data)| {
        if name == "lo" { (r, t) } else { (r + data.received(), t + data.transmitted()) }
    });
    let net_speed = format!("↓{} ↑{}", format_kbps(rx), format_kbps(tx));

    let disks = Disks::new_with_refreshed_list();
    let (disk_total_gb, disk_used_gb, disk_percent) = disks
        .iter()
        .find(|d| d.mount_point().to_string_lossy() == "/" || d.mount_point().to_string_lossy() == "C:\\")
        .or_else(|| disks.first())
        .map(|d| {
            let total = d.total_space() as f64;
            let used = (total - d.available_space() as f64).max(0.0);
            let pct = if total > 0.0 { ((used / total) * 100.0).round() as u32 } else { 0 };
            (total / 1_073_741_824.0, used / 1_073_741_824.0, pct)
        })
        .unwrap_or((0.0, 0.0, 0));

    let (battery_percent, battery_status) = platform::get_battery();

    Ok(SystemStats {
        cpu_percent,
        cpu_temp,
        cpu_name,
        ram_used_gb,
        ram_total_gb,
        ram_percent,
        disk_used_gb,
        disk_total_gb,
        disk_percent,
        net_speed,
        battery_percent,
        battery_status,
        os_name: std::env::consts::OS.to_string(),
    })
}

#[tauri::command]
fn get_system_stats(state: State<'_, AppState>) -> Result<SystemStats, String> {
    collect_system_stats(&state)
}

#[tauri::command]
fn get_fast_osd_state() -> FastOsdState {
    let (volume, muted) = platform::get_audio();
    let (active_workspace, workspaces) = platform::get_niri_workspaces();
    FastOsdState {
        volume,
        muted,
        brightness: platform::get_brightness(),
        caps_lock: platform::get_caps_lock(),
        keyboard_layout: platform::get_keyboard_layout(),
        active_workspace,
        workspaces,
    }
}

#[tauri::command]
fn focus_niri_workspace(idx: u32) -> Result<(), String> {
    platform::focus_niri_workspace(idx)
}

#[tauri::command]
fn poll_watch_events() -> Vec<models::WatchEvent> {
    platform::poll_watch_events()
}

#[tauri::command]
fn open_local_path(path: String) -> Result<(), String> {
    platform::open_local_path(&path)
}

#[tauri::command]
fn list_app_audio() -> Vec<models::AppAudioStream> {
    platform::list_app_audio()
}

#[tauri::command]
fn set_app_volume(id: String, volume: u32) -> Result<(), String> {
    platform::set_app_volume(&id, volume)
}

#[tauri::command]
fn list_audio_devices() -> models::AudioDevices {
    let def_sink = Command::new("pactl")
        .arg("get-default-sink")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let def_source = Command::new("pactl")
        .arg("get-default-source")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    let parse_list = |kind: &str, def_name: &str, skip_monitor: bool| -> Vec<models::AudioDevice> {
        let Ok(out) = Command::new("pactl").args(["-f", "json", "list", kind]).output() else {
            return Vec::new();
        };
        let Ok(arr) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout) else {
            return Vec::new();
        };
        arr.into_iter()
            .filter_map(|v| {
                let name = v.get("name")?.as_str()?.to_string();
                let is_monitor = name.ends_with(".monitor")
                    || v.get("monitor_source")
                        .and_then(|m| m.as_str())
                        .map(|s| !s.is_empty())
                        .unwrap_or(false);
                if skip_monitor && is_monitor {
                    return None;
                }
                let description = v
                    .get("description")
                    .and_then(|d| d.as_str())
                    .unwrap_or(&name)
                    .to_string();
                Some(models::AudioDevice {
                    is_default: name == def_name,
                    name,
                    description,
                })
            })
            .collect()
    };

    models::AudioDevices {
        outputs: parse_list("sinks", &def_sink, false),
        inputs: parse_list("sources", &def_source, true),
    }
}

#[tauri::command]
fn set_audio_output(name: String) -> Result<(), String> {
    let status = Command::new("pactl")
        .args(["set-default-sink", &name])
        .status()
        .map_err(|e| format!("pactl failed: {e}"))?;
    if !status.success() {
        return Err("Failed to set default output".to_string());
    }
    if let Ok(out) = Command::new("pactl").args(["list", "short", "sink-inputs"]).output() {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some(id) = line.split_whitespace().next() {
                let _ = Command::new("pactl").args(["move-sink-input", id, &name]).status();
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn set_audio_input(name: String) -> Result<(), String> {
    let status = Command::new("pactl")
        .args(["set-default-source", &name])
        .status()
        .map_err(|e| format!("pactl failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Failed to set default input".to_string())
    }
}

#[tauri::command]
fn toggle_app_mute(id: String) -> Result<(), String> {
    platform::toggle_app_mute(&id)
}

#[tauri::command]
fn get_process_monitor(state: State<'_, AppState>) -> Result<models::ProcessMonitor, String> {
    let mut sys = state.sys.lock().map_err(|_| "failed to lock system state".to_string())?;
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let cores = sys.cpus().len().max(1) as f32;
    let mut procs: Vec<models::ProcInfo> = sys
        .processes()
        .iter()
        .map(|(pid, p)| models::ProcInfo {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu: ((p.cpu_usage() / cores) * 10.0).round() / 10.0,
            ram: ((p.memory() as f64 / 1_073_741_824.0) * 10.0).round() / 10.0,
        })
        .filter(|p| p.ram >= 0.1 || p.cpu >= 0.5)
        .collect();
    procs.sort_by(|a, b| {
        b.cpu
            .partial_cmp(&a.cpu)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.ram.partial_cmp(&a.ram).unwrap_or(std::cmp::Ordering::Equal))
    });
    procs.truncate(16);

    let disks_list = Disks::new_with_refreshed_list();
    let mut seen = std::collections::HashSet::new();
    let mut disks = Vec::new();
    for d in disks_list.iter() {
        let total = d.total_space();
        if total < 100 * 1024 * 1024 {
            continue;
        }
        let mount = d.mount_point().to_string_lossy().to_string();
        if !seen.insert(mount.clone()) {
            continue;
        }
        let used = total.saturating_sub(d.available_space());
        let pct = ((used as f64 / total as f64) * 100.0).round() as u32;
        let label = if total >= 1_073_741_824 {
            format!("{:.0}/{:.0}G", used as f64 / 1_073_741_824.0, total as f64 / 1_073_741_824.0)
        } else {
            format!("{:.0}/{:.0}M", used as f64 / 1_048_576.0, total as f64 / 1_048_576.0)
        };
        disks.push(models::DiskPart { mount, label, pct });
    }
    Ok(models::ProcessMonitor { procs, disks })
}

#[tauri::command]
fn get_local_ip() -> String {
    if let Ok(out) = Command::new("ip").args(["-4", "route", "get", "1.1.1.1"]).output() {
        let s = String::from_utf8_lossy(&out.stdout);
        let tokens: Vec<&str> = s.split_whitespace().collect();
        if let Some(pos) = tokens.iter().position(|&t| t == "src") {
            if let Some(ip) = tokens.get(pos + 1) {
                return (*ip).to_string();
            }
        }
    }
    if let Ok(out) = Command::new("hostname").arg("-I").output() {
        if let Some(ip) = String::from_utf8_lossy(&out.stdout).split_whitespace().next() {
            return ip.to_string();
        }
    }
    "127.0.0.1".to_string()
}

#[tauri::command]
fn ping_host() -> Result<u32, String> {
    let out = Command::new("ping")
        .args(["-c", "1", "-W", "2", "1.1.1.1"])
        .output()
        .map_err(|e| format!("ping failed: {e}"))?;
    if !out.status.success() {
        return Err("timeout".to_string());
    }
    let s = String::from_utf8_lossy(&out.stdout);
    if let Some(idx) = s.find("time=") {
        let rest = &s[idx + 5..];
        let num_str: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if let Ok(ms) = num_str.parse::<f64>() {
            return Ok(ms.round().max(1.0) as u32);
        }
    }
    Err("parse failed".to_string())
}

#[tauri::command]
fn list_open_ports() -> Vec<models::PortEntry> {
    let out = match Command::new("ss").args(["-tlnpH"]).output() {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    let s = String::from_utf8_lossy(&out.stdout);
    let mut seen = std::collections::HashSet::new();
    let mut list = Vec::new();
    for line in s.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 {
            continue;
        }
        let local = cols[3];
        let port: u16 = match local.rsplit(':').next().and_then(|p| p.parse().ok()) {
            Some(p) if p > 0 => p,
            _ => continue,
        };
        let mut process = "unknown".to_string();
        let mut pid: u32 = 0;
        if let Some(u_idx) = line.find("users:((") {
            let sub = &line[u_idx + 8..];
            if let Some(q1) = sub.find('"') {
                let rest = &sub[q1 + 1..];
                if let Some(q2) = rest.find('"') {
                    process = rest[..q2].to_string();
                }
            }
            if let Some(p_idx) = sub.find("pid=") {
                let p_str: String = sub[p_idx + 4..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                pid = p_str.parse().unwrap_or(0);
            }
        }
        if pid == 0 {
            continue;
        }
        if seen.insert((port, pid)) {
            list.push(models::PortEntry { port, pid, process });
        }
    }
    list.sort_by_key(|e| e.port);
    list.truncate(12);
    list
}

#[tauri::command]
fn pick_screen_color() -> Result<String, String> {
    let out = Command::new("niri")
        .args(["msg", "-j", "pick-color"])
        .output()
        .map_err(|e| format!("niri pick-color failed: {e}"))?;
    if !out.status.success() {
        return Err("cancelled".to_string());
    }
    let val: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("invalid json: {e}"))?;
    let rgb = val
        .get("rgb")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "missing rgb".to_string())?;
    if rgb.len() < 3 {
        return Err("incomplete rgb".to_string());
    }
    let to_u8 = |v: &serde_json::Value| -> u8 {
        let f = v.as_f64().unwrap_or(0.0);
        if f <= 1.0 {
            (f * 255.0).round().clamp(0.0, 255.0) as u8
        } else {
            f.round().clamp(0.0, 255.0) as u8
        }
    };
    let r = to_u8(&rgb[0]);
    let g = to_u8(&rgb[1]);
    let b = to_u8(&rgb[2]);
    Ok(format!("#{r:02X}{g:02X}{b:02X}"))
}

#[tauri::command]
fn log_error(source: String, message: String) {
    eprintln!("[{source}] {message}");
    if let Some(home) = std::env::var_os("HOME") {
        let dir = std::path::PathBuf::from(home).join(".config/garuda-notch");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("garuda-notch.log");
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.len() > 256 * 1024 {
                let _ = std::fs::write(&path, "");
            }
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            use std::io::Write;
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = writeln!(f, "[{ts}] [{source}] {message}");
        }
    }
}

#[tauri::command]
async fn list_desktop_apps() -> Vec<models::DesktopApp> {
    tauri::async_runtime::spawn_blocking(list_desktop_apps_sync)
        .await
        .unwrap_or_default()
}

fn list_desktop_apps_sync() -> Vec<models::DesktopApp> {
    let mut dirs = vec![std::path::PathBuf::from("/usr/share/applications")];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(std::path::PathBuf::from(&home).join(".local/share/applications"));
        dirs.push(std::path::PathBuf::from("/var/lib/flatpak/exports/share/applications"));
        dirs.push(std::path::PathBuf::from(home).join(".local/share/flatpak/exports/share/applications"));
    }

    let mut seen = std::collections::HashSet::new();
    let mut apps = Vec::new();

    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(content) = std::fs::read_to_string(&path) else { continue };
            let mut in_entry = false;
            let mut app_type = String::new();
            let mut name = String::new();
            let mut exec = String::new();
            let mut icon_name = String::new();
            let mut comment = String::new();
            let mut keywords = String::new();
            let mut no_display = false;
            let mut hidden = false;

            for line in content.lines() {
                let l = line.trim();
                if l.starts_with('[') {
                    in_entry = l == "[Desktop Entry]";
                    continue;
                }
                if !in_entry || l.is_empty() || l.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = l.split_once('=') {
                    match k {
                        "Type" => app_type = v.to_string(),
                        "Name" if name.is_empty() => name = v.to_string(),
                        "Exec" if exec.is_empty() => exec = v.to_string(),
                        "Icon" if icon_name.is_empty() => icon_name = v.to_string(),
                        "Comment" if comment.is_empty() => comment = v.to_string(),
                        "Keywords" if keywords.is_empty() => keywords = v.to_string(),
                        "NoDisplay" => no_display = v.eq_ignore_ascii_case("true"),
                        "Hidden" => hidden = v.eq_ignore_ascii_case("true"),
                        _ => {}
                    }
                }
            }

            if app_type != "Application" || no_display || hidden || name.is_empty() || exec.is_empty() {
                continue;
            }
            let cleaned_exec: String = exec
                .split_whitespace()
                .filter(|tok| !matches!(*tok, "%u" | "%U" | "%f" | "%F" | "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m"))
                .collect::<Vec<_>>()
                .join(" ");
            if cleaned_exec.is_empty() {
                continue;
            }
            if seen.insert(name.to_lowercase()) {
                let icon = platform::resolve_app_icon(&icon_name);
                apps.push(models::DesktopApp {
                    name,
                    exec: cleaned_exec,
                    icon,
                    comment,
                    keywords,
                });
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

#[tauri::command]
async fn list_path_bins() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        let path_var = std::env::var_os("PATH").unwrap_or_default();
        for dir in std::env::split_paths(&path_var) {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let p = entry.path();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let Ok(meta) = std::fs::metadata(&p) else { continue };
                    if !meta.is_file() || (meta.permissions().mode() & 0o111) == 0 {
                        continue;
                    }
                }
                if let Some(name) = entry.file_name().to_str() {
                    if !name.is_empty() && seen.insert(name.to_string()) {
                        out.push(name.to_string());
                    }
                }
            }
        }
        out.sort_unstable();
        out
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
async fn search_local_files(query: String) -> Vec<models::FileEntry> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(home) = std::env::var_os("HOME") else { return Vec::new() };
        let home_p = std::path::PathBuf::from(home);
        let roots: Vec<String> = ["Projects", "Downloads", "Documents", "Pictures"]
            .iter()
            .map(|d| home_p.join(d))
            .filter(|p| p.is_dir())
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        if roots.is_empty() {
            return Vec::new();
        }
        let q = query.trim().to_string();
        let mut cmd = Command::new("fd");
        cmd.args([
            "--max-depth",
            "4",
            "--max-results",
            "16",
            "--exclude",
            ".git",
            "--exclude",
            "node_modules",
            "--exclude",
            "target",
            "--ignore-case",
        ]);
        if q.is_empty() {
            cmd.arg(".");
        } else {
            cmd.args(["--fixed-strings", &q]);
        }
        for r in &roots {
            cmd.arg(r);
        }
        let out = match cmd.output() {
            Ok(o) if o.status.success() => o.stdout,
            _ => {
                // Fallback to find
                let mut fcmd = Command::new("find");
                for r in &roots {
                    fcmd.arg(r);
                }
                fcmd.args(["-maxdepth", "3"]);
                if !q.is_empty() {
                    fcmd.args(["-iname", &format!("*{q}*")]);
                }
                fcmd.output().map(|o| o.stdout).unwrap_or_default()
            }
        };
        let home_str = home_p.to_string_lossy().to_string();
        String::from_utf8_lossy(&out)
            .lines()
            .filter(|l| !l.is_empty())
            .take(16)
            .map(|line| {
                let p = std::path::Path::new(line);
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| line.to_string());
                let is_dir = p.is_dir();
                let _ = &home_str;
                models::FileEntry {
                    name,
                    path: line.to_string(),
                    is_dir,
                }
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
fn launch_desktop_app(exec: String) -> Result<(), String> {
    let niri_ok = Command::new("niri")
        .args(["msg", "action", "spawn", "--", "sh", "-c", &exec])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if niri_ok {
        return Ok(());
    }
    Command::new("sh")
        .args(["-c", &format!("{exec} >/dev/null 2>&1 &")])
        .spawn()
        .map_err(|e| format!("launch failed: {e}"))?;
    Ok(())
}

#[tauri::command]
fn launch_tool(cmd: String) -> Result<(), String> {
    match cmd.as_str() {
        "kitty" => {
            Command::new("kitty").spawn().map_err(|e| e.to_string())?;
        }
        "btop" => {
            Command::new("kitty")
                .args(["-e", "btop"])
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        "nautilus" => {
            Command::new("nautilus").spawn().map_err(|e| e.to_string())?;
        }
        "pavucontrol" => {
            Command::new("pavucontrol").spawn().map_err(|e| e.to_string())?;
        }
        _ => return Err("Unknown tool".to_string()),
    }
    Ok(())
}

#[tauri::command]
fn kill_process(pid: u32) -> Result<(), String> {
    if pid <= 1 || pid == std::process::id() {
        return Err("Refusing to kill protected process".to_string());
    }
    let status = Command::new("kill")
        .arg(pid.to_string())
        .status()
        .map_err(|e| format!("kill failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Failed to terminate process".to_string())
    }
}

#[tauri::command]
fn get_notch_snapshot(state: State<'_, AppState>) -> Result<NotchSnapshot, String> {
    let stats = collect_system_stats(&state)?;
    let (volume, muted) = platform::get_audio();
    let brightness = platform::get_brightness();
    let connectivity = platform::get_connectivity();
    let media = platform::get_media_state();
    let privacy = platform::get_privacy_state();
    let caffeine = state
        .caffeine_child
        .lock()
        .map(|g| g.is_some())
        .unwrap_or(false);

    Ok(NotchSnapshot {
        stats,
        audio: AudioBrightnessState { volume, muted, brightness },
        connectivity,
        media,
        privacy,
        caffeine,
    })
}

#[tauri::command]
fn set_volume(volume: u32) -> Result<(), String> {
    platform::set_volume(volume)
}

#[tauri::command]
fn toggle_mute() -> Result<(), String> {
    platform::toggle_mute()
}

#[tauri::command]
fn set_brightness(brightness: u32) -> Result<(), String> {
    platform::set_brightness(brightness)
}

#[tauri::command]
fn toggle_bluetooth(enable: bool) -> Result<(), String> {
    platform::toggle_bluetooth(enable)
}

#[tauri::command]
fn cycle_power_profile(current: String) -> Result<String, String> {
    let next = match current.as_str() {
        "balanced" => "performance",
        "performance" => "power-saver",
        _ => "balanced",
    };
    platform::set_power_profile(next)?;
    Ok(next.to_string())
}

#[tauri::command]
fn toggle_caffeine(state: State<'_, AppState>) -> Result<bool, String> {
    let mut guard = state.caffeine_child.lock().map_err(|_| "lock failed".to_string())?;
    if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
        return Ok(false);
    }
    #[cfg(target_os = "linux")]
    {
        let child = Command::new("systemd-inhibit")
            .args(["--what=idle", "--who=GarudaNotch", "--why=Caffeine mode", "sleep", "infinity"])
            .spawn()
            .map_err(|e| format!("failed to start systemd-inhibit: {e}"))?;
        *guard = Some(child);
        return Ok(true);
    }
    #[cfg(not(target_os = "linux"))]
    Ok(false)
}

#[tauri::command]
fn toggle_dark_mode(dark: bool) -> Result<(), String> {
    platform::toggle_dark_mode(dark)
}

#[tauri::command]
fn media_action(action: String) -> Result<(), String> {
    platform::media_control(&action)
}

#[tauri::command]
fn media_seek(ratio: f64) -> Result<(), String> {
    platform::media_seek(ratio)
}

#[tauri::command]
fn take_screenshot() -> Result<String, String> {
    platform::take_screenshot()
}

#[tauri::command]
fn get_settings() -> UserSettings {
    settings::load_settings()
}

#[tauri::command]
fn save_settings(app: tauri::AppHandle, settings: UserSettings) -> Result<(), String> {
    let clean = settings::save_settings(&settings)?;
    if let Some(win) = app.get_webview_window("notch") {
        platform::set_monitor(&win, &clean.target_monitor);
    }
    let _ = app.emit("notch://settings-updated", clean);
    Ok(())
}

#[tauri::command]
fn list_monitors() -> Vec<String> {
    platform::list_monitors()
}

#[tauri::command]
fn open_settings_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.show();
        let _ = win.center();
        let _ = win.set_focus();
        return Ok(());
    }
    let win = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("index.html?window=settings".into()))
        .title("GarudaNotch Settings")
        .inner_size(580.0, 390.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .center()
        .build()
        .map_err(|e| format!("failed to open settings window: {e}"))?;
    let _ = win.set_focus();
    Ok(())
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn focus_app_window(app: String) -> Result<(), String> {
    platform::focus_app_window(&app)
}

#[tauri::command]
fn copy_clipboard_text(text: String) -> Result<String, String> {
    platform::copy_text(&text)
}

#[tauri::command]
fn copy_clipboard_data(mime: String, data_b64: String) -> Result<String, String> {
    platform::copy_bytes_base64(&mime, &data_b64)
}

#[tauri::command]
fn copy_clipboard_path(path: String) -> Result<String, String> {
    platform::copy_file_path(&path)
}

fn b64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

#[tauri::command]
fn read_image_data_url(path: String) -> Option<String> {
    let p = std::path::Path::new(&path);
    let ext = p.extension()?.to_string_lossy().to_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        _ => return None,
    };
    let meta = std::fs::metadata(p).ok()?;
    if meta.len() > 4 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(p).ok()?;
    let b64 = b64_encode(&bytes);
    Some(format!("data:{mime};base64,{b64}"))
}

#[tauri::command]
fn copy_clipboard_image_url(url: String) -> Result<String, String> {
    platform::copy_image_url(&url)
}

#[tauri::command]
async fn list_clipboard() -> Vec<ClipItem> {
    tauri::async_runtime::spawn_blocking(|| platform::list_clipboard(25))
        .await
        .unwrap_or_default()
}

#[tauri::command]
fn activate_clipboard_item(id: String) -> Result<(), String> {
    platform::activate_clipboard_item(&id)
}

#[tauri::command]
fn clear_clipboard_history() -> Result<(), String> {
    platform::clear_clipboard_history()
}

#[tauri::command]
fn power_action(action: String) -> Result<(), String> {
    platform::power_action(&action)
}

#[tauri::command]
fn get_agenda() -> Vec<AgendaItem> {
    agenda::load_agenda()
}

#[tauri::command]
fn save_agenda(items: Vec<AgendaItem>) -> Result<(), String> {
    agenda::save_agenda(&items)
}

#[tauri::command]
fn get_notes() -> String {
    agenda::load_notes()
}

#[tauri::command]
fn save_notes(content: String) -> Result<(), String> {
    agenda::save_notes(&content)
}

#[tauri::command]
fn open_notes_file() -> Result<(), String> {
    agenda::open_notes_file()
}

#[tauri::command]
fn get_shelf() -> Vec<ShelfItem> {
    agenda::load_shelf()
}

#[tauri::command]
fn save_shelf(items: Vec<ShelfItem>) -> Result<(), String> {
    agenda::save_shelf(&items)
}

#[tauri::command]
async fn list_wifi_networks() -> Vec<WifiNetwork> {
    tauri::async_runtime::spawn_blocking(platform::list_wifi_networks)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn connect_wifi(ssid: String, password: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || platform::connect_wifi(&ssid, &password))
        .await
        .map_err(|e| format!("task join error: {e}"))?
}

#[tauri::command]
fn toggle_wifi_radio(enable: bool) -> Result<(), String> {
    platform::toggle_wifi_radio(enable)
}

#[tauri::command]
async fn list_bt_devices() -> Vec<BtDevice> {
    tauri::async_runtime::spawn_blocking(platform::list_bt_devices)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn toggle_bt_device(mac: String, connect: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || platform::toggle_bt_device(&mac, connect))
        .await
        .map_err(|e| format!("task join error: {e}"))?
}

#[tauri::command]
fn set_notch_expanded(app: tauri::AppHandle, expanded: bool, exclusive: Option<bool>) {
    if let Some(window) = app.get_webview_window("notch") {
        let _ = window.set_zoom(1.0);
        platform::set_expanded(&window, expanded, exclusive.unwrap_or(false));
    }
}

#[tauri::command]
fn set_compact_input_width(app: tauri::AppHandle, width: f64) {
    if let Some(window) = app.get_webview_window("notch") {
        platform::set_compact_width(&window, width);
    }
}

#[cfg(unix)]
fn ipc_socket_path() -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") {
        return std::path::PathBuf::from(dir).join("garuda-notch.sock");
    }
    std::path::PathBuf::from("/tmp/garuda-notch.sock")
}

pub fn send_ipc_cmd(cmd: &str) -> bool {
    #[cfg(unix)]
    {
        use std::io::Write;
        if let Ok(mut stream) = std::os::unix::net::UnixStream::connect(ipc_socket_path()) {
            let _ = stream.write_all(format!("{cmd}\n").as_bytes());
            return true;
        }
    }
    #[cfg(not(unix))]
    let _ = cmd;
    false
}

pub fn handle_cli(args: &[String]) -> bool {
    cli::handle_cli_args(args)
}

#[cfg(unix)]
fn start_ipc_listener(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        use std::io::Read;
        let path = ipc_socket_path();
        let _ = std::fs::remove_file(&path);
        if let Ok(listener) = std::os::unix::net::UnixListener::bind(&path) {
            for mut conn in listener.incoming().flatten() {
                let mut buf = String::new();
                let _ = conn.read_to_string(&mut buf);
                let cmd = buf.trim();
                if cmd.starts_with('{') {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(cmd) {
                        match val.get("cmd").and_then(|c| c.as_str()).unwrap_or("") {
                            "osd" => {
                                let _ = app.emit("notch://cli-osd", &val);
                            }
                            "progress" => {
                                let _ = app.emit("notch://cli-progress", &val);
                            }
                            "add-shelf" => {
                                let _ = app.emit("notch://add-shelf", &val);
                            }
                            "add-shelf-text" => {
                                let _ = app.emit("notch://add-shelf-text", &val);
                            }
                            "hide-osd" => {
                                let _ = app.emit("notch://cli-hide-osd", ());
                            }
                            "reload-plugins" => {
                                plugins::clear_cache();
                                let _ = app.emit("notch://plugins-reload", ());
                            }
                            _ => {}
                        }
                    }
                    continue;
                }
                match cmd {
                    "launcher" => {
                        let _ = app.emit("notch://launcher", ());
                    }
                    "clipboard" | "emoji" | "translate" | "files" => {
                        let _ = app.emit("notch://launcher-mode", cmd);
                    }
                    _ => {
                        let _ = app.emit("notch://toggle", ());
                    }
                }
            }
        }
    });
}

#[tauri::command]
fn get_system_theme() -> SystemThemePalette {
    let home = std::env::var("HOME").unwrap_or_default();

    // 1. Noctalia / Matugen JSON (~/.config/noctalia/colors.json)
    let noctalia_path = format!("{home}/.config/noctalia/colors.json");
    if let Ok(raw) = std::fs::read_to_string(&noctalia_path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(primary) = v.get("mPrimary").and_then(|x| x.as_str()) {
                if primary.starts_with('#') {
                    let secondary = v
                        .get("mTertiary")
                        .or_else(|| v.get("mSecondary"))
                        .and_then(|x| x.as_str())
                        .unwrap_or("#cba6f7")
                        .to_string();
                    let surface = v
                        .get("mSurface")
                        .and_then(|x| x.as_str())
                        .unwrap_or("#111217")
                        .to_string();
                    return SystemThemePalette {
                        source: "Noctalia / Matugen".to_string(),
                        primary: primary.to_string(),
                        secondary,
                        surface,
                    };
                }
            }
        }
    }

    // 2. Pywal (~/.cache/wal/colors.json)
    let pywal_path = format!("{home}/.cache/wal/colors.json");
    if let Ok(raw) = std::fs::read_to_string(&pywal_path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(primary) = v
                .get("colors")
                .and_then(|c| c.get("color4").or_else(|| c.get("color6")))
                .and_then(|x| x.as_str())
            {
                if primary.starts_with('#') {
                    let secondary = v
                        .get("colors")
                        .and_then(|c| c.get("color5"))
                        .and_then(|x| x.as_str())
                        .unwrap_or("#cba6f7")
                        .to_string();
                    let surface = v
                        .get("special")
                        .and_then(|s| s.get("background"))
                        .and_then(|x| x.as_str())
                        .unwrap_or("#111217")
                        .to_string();
                    return SystemThemePalette {
                        source: "Pywal".to_string(),
                        primary: primary.to_string(),
                        secondary,
                        surface,
                    };
                }
            }
        }
    }

    // 3. GTK3 Matugen colors.css (~/.config/gtk-3.0/colors.css)
    let gtk_path = format!("{home}/.config/gtk-3.0/colors.css");
    if let Ok(raw) = std::fs::read_to_string(&gtk_path) {
        for key in ["accent_bg_color", "accent_color", "primary"] {
            for line in raw.lines() {
                if line.contains(key) {
                    if let Some(pos) = line.find('#') {
                        let hex: String = line[pos..]
                            .chars()
                            .take_while(|c| *c == '#' || c.is_ascii_hexdigit())
                            .collect();
                        if hex.len() == 7 || hex.len() == 4 {
                            return SystemThemePalette {
                                source: "GTK / Matugen".to_string(),
                                primary: hex,
                                secondary: "#cba6f7".to_string(),
                                surface: "#111217".to_string(),
                            };
                        }
                    }
                }
            }
        }
    }

    SystemThemePalette {
        source: "Default".to_string(),
        primary: "#89b4fa".to_string(),
        secondary: "#cba6f7".to_string(),
        surface: "#111217".to_string(),
    }
}

fn snippets_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(".config/garuda-notch/snippets.json")
}

#[tauri::command]
fn list_snippets() -> Vec<SnippetItem> {
    let p = snippets_path();
    if let Ok(raw) = std::fs::read_to_string(&p) {
        if let Ok(items) = serde_json::from_str::<Vec<SnippetItem>>(&raw) {
            return items;
        }
    }
    vec![
        SnippetItem {
            id: "s1".into(),
            title: "Docker Prune Unused".into(),
            content: "docker system prune -af --volumes".into(),
            tags: "docker clean".into(),
        },
        SnippetItem {
            id: "s2".into(),
            title: "Git Undo Last Commit (Soft)".into(),
            content: "git reset --soft HEAD~1".into(),
            tags: "git undo".into(),
        },
        SnippetItem {
            id: "s3".into(),
            title: "Check Listening TCP Ports".into(),
            content: "ss -tlnp".into(),
            tags: "net port".into(),
        },
        SnippetItem {
            id: "s4".into(),
            title: "Copy Public SSH Key".into(),
            content: "wl-copy < ~/.ssh/id_ed25519.pub".into(),
            tags: "ssh key".into(),
        },
    ]
}

#[tauri::command]
fn save_snippets(items: Vec<SnippetItem>) -> Result<(), String> {
    let p = snippets_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json = serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?;
    std::fs::write(&p, json).map_err(|e| e.to_string())
}

fn ai_history_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(".config/garuda-notch/ai_history.json")
}

#[tauri::command]
fn list_ai_history() -> Vec<AiConversation> {
    let p = ai_history_path();
    if let Ok(raw) = std::fs::read_to_string(&p) {
        if let Ok(items) = serde_json::from_str::<Vec<AiConversation>>(&raw) {
            return items;
        }
    }
    Vec::new()
}

#[tauri::command]
fn save_ai_history(items: Vec<AiConversation>) -> Result<(), String> {
    let p = ai_history_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json = serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?;
    std::fs::write(&p, json).map_err(|e| e.to_string())
}

#[tauri::command]
async fn ask_ai(prompt: String, history: Option<Vec<AiChatMessage>>) -> Result<String, String> {
    let q = prompt.trim().to_string();
    if q.is_empty() {
        return Err("Prompt is empty".to_string());
    }
    let hist = history.unwrap_or_default();
    let cfg = settings::load_settings();
    let provider = cfg.ai_provider.trim().to_lowercase();
    let api_key = cfg.ai_api_key.trim().to_string();
    let model = if cfg.ai_model.trim().is_empty() {
        if provider == "gemini" {
            "gemini-2.5-flash".to_string()
        } else {
            "gpt-4o-mini".to_string()
        }
    } else {
        cfg.ai_model.trim().to_string()
    };
    let base_url = cfg.ai_base_url.trim().trim_end_matches('/').to_string();

    if provider == "gemini" && api_key.is_empty() {
        return Err("Gemini API Key belum diatur di Settings → AI".to_string());
    }

    tauri::async_runtime::spawn_blocking(move || {
        use std::io::Write;
        use std::process::Stdio;

        let (url, body, auth_header) = if provider == "gemini" {
            let u = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
            );
            let mut contents: Vec<serde_json::Value> = hist
                .iter()
                .map(|m| {
                    let role = if m.role == "assistant" || m.role == "model" {
                        "model"
                    } else {
                        "user"
                    };
                    serde_json::json!({
                        "role": role,
                        "parts": [{ "text": m.content }]
                    })
                })
                .collect();
            contents.push(serde_json::json!({
                "role": "user",
                "parts": [{ "text": q }]
            }));
            let b = serde_json::json!({
                "system_instruction": {
                    "parts": [{ "text": "You are a concise, helpful desktop spotlight assistant. Reply briefly and clearly in the user's language (plain text, max ~8 lines unless code is needed)." }]
                },
                "contents": contents
            })
            .to_string();
            (u, b, Some(format!("x-goog-api-key: {api_key}")))
        } else {
            let endpoint = if base_url.is_empty() {
                "https://api.openai.com/v1/chat/completions".to_string()
            } else if base_url.ends_with("/chat/completions") {
                base_url
            } else {
                format!("{base_url}/chat/completions")
            };
            let mut msgs: Vec<serde_json::Value> = vec![serde_json::json!({
                "role": "system",
                "content": "You are a concise, helpful desktop spotlight assistant. Reply briefly and clearly in the user's language."
            })];
            for m in &hist {
                let role = if m.role == "assistant" { "assistant" } else { "user" };
                msgs.push(serde_json::json!({ "role": role, "content": m.content }));
            }
            msgs.push(serde_json::json!({ "role": "user", "content": q }));
            let b = serde_json::json!({
                "model": model,
                "messages": msgs
            })
            .to_string();
            let hdr = if api_key.is_empty() {
                None
            } else {
                Some(format!("Authorization: Bearer {api_key}"))
            };
            (endpoint, b, hdr)
        };

        let mut cmd = Command::new("curl");
        cmd.args([
            "-sS",
            "--max-time",
            "30",
            "-X",
            "POST",
            "-H",
            "Content-Type: application/json",
        ]);
        if let Some(h) = auth_header {
            cmd.args(["-H", &h]);
        }
        cmd.args(["-d", "@-", &url]);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| format!("Failed to run curl: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(body.as_bytes());
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("Request failed: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err.is_empty() {
                "Network error".to_string()
            } else {
                err
            });
        }
        let raw = String::from_utf8_lossy(&out.stdout);
        let json: serde_json::Value =
            serde_json::from_str(&raw).map_err(|_| "Invalid JSON response from AI API".to_string())?;

        if let Some(err_msg) = json
            .get("error")
            .and_then(|e| e.get("message").and_then(|m| m.as_str()).or_else(|| e.as_str()))
        {
            return Err(err_msg.to_string());
        }

        if provider == "gemini" {
            let text = json
                .get("candidates")
                .and_then(|c| c.get(0))
                .and_then(|c| c.get("content"))
                .and_then(|c| c.get("parts"))
                .and_then(|p| p.as_array())
                .map(|parts| {
                    parts
                        .iter()
                        .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            if text.trim().is_empty() {
                return Err("Empty response from Gemini".to_string());
            }
            Ok(text.trim().to_string())
        } else {
            let text = json
                .get("choices")
                .and_then(|c| c.get(0))
                .and_then(|c| c.get("message"))
                .and_then(|m| m.get("content"))
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if text.is_empty() {
                return Err("Empty response from AI provider".to_string());
            }
            Ok(text)
        }
    })
    .await
    .map_err(|e| format!("AI task error: {e}"))?
}

#[tauri::command]
fn get_plugins_dir() -> String {
    plugins::plugins_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "~/.config/garuda-notch/plugins".to_string())
}

#[tauri::command]
async fn list_plugins() -> Vec<models::PluginManifest> {
    tauri::async_runtime::spawn_blocking(plugins::list_plugins)
        .await
        .unwrap_or_default()
}

#[tauri::command]
fn toggle_plugin(app: tauri::AppHandle, id: String, enabled: bool) -> Result<(), String> {
    plugins::toggle_plugin(&id, enabled)?;
    let _ = app.emit("notch://plugins-reload", ());
    Ok(())
}

#[tauri::command]
async fn reload_plugins(app: tauri::AppHandle) -> Vec<models::PluginManifest> {
    plugins::clear_cache();
    let _ = app.emit("notch://plugins-reload", ());
    tauri::async_runtime::spawn_blocking(plugins::list_plugins)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn poll_pill_plugins() -> Vec<models::PluginPillState> {
    tauri::async_runtime::spawn_blocking(plugins::poll_pill_plugins)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn query_launcher_plugin(id: String, query: String) -> Vec<models::PluginLauncherItem> {
    tauri::async_runtime::spawn_blocking(move || plugins::query_launcher_plugin(&id, &query))
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn query_tab_plugin(id: String) -> models::PluginTabData {
    tauri::async_runtime::spawn_blocking(move || plugins::query_tab_plugin(&id))
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn trigger_plugin_click(id: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || plugins::trigger_plugin_click(&id))
        .await
        .map_err(|e| format!("plugin click failed: {e}"))?
}

#[tauri::command]
async fn list_shelf_actions(
    kind: String,
    label: String,
    payload: String,
) -> Vec<models::PluginShelfAction> {
    tauri::async_runtime::spawn_blocking(move || plugins::list_shelf_actions(&kind, &label, &payload))
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn run_shelf_plugin_action(
    plugin_id: String,
    action_id: String,
    kind: String,
    label: String,
    payload: String,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        plugins::run_shelf_plugin_action(&plugin_id, &action_id, &kind, &label, &payload)
    })
    .await
    .map_err(|e| format!("shelf plugin action failed: {e}"))?
}

#[tauri::command]
fn install_example_plugins(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let created = plugins::install_example_plugins()?;
    let _ = app.emit("notch://plugins-reload", ());
    Ok(created)
}

#[tauri::command]
fn open_url_safe(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err("Only http/https URLs are supported".to_string());
    }
    Command::new("xdg-open")
        .arg(trimmed)
        .spawn()
        .map_err(|e| format!("failed to open url: {e}"))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut sys = System::new_all();
    sys.refresh_all();

    tauri::Builder::default()
        .manage(AppState {
            sys: Mutex::new(sys),
            networks: Mutex::new(Networks::new_with_refreshed_list()),
            components: Mutex::new(Components::new_with_refreshed_list()),
            caffeine_child: Mutex::new(None),
        })
        .setup(|app| {
            if let Some(window) = app.get_webview_window("notch") {
                let _ = window.set_zoom(1.0);
                platform::configure_notch_window(&window);
                let saved = settings::load_settings();
                if saved.target_monitor != "Auto" {
                    platform::set_monitor(&window, &saved.target_monitor);
                }
            }
            platform::start_notification_listener(app.handle().clone());
            #[cfg(unix)]
            start_ipc_listener(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_stats,
            get_fast_osd_state,
            get_notch_snapshot,
            set_volume,
            toggle_mute,
            set_brightness,
            toggle_bluetooth,
            cycle_power_profile,
            toggle_caffeine,
            toggle_dark_mode,
            media_action,
            media_seek,
            take_screenshot,
            get_settings,
            save_settings,
            list_monitors,
            open_settings_window,
            quit_app,
            focus_app_window,
            copy_clipboard_text,
            copy_clipboard_data,
            copy_clipboard_path,
            copy_clipboard_image_url,
            read_image_data_url,
            list_clipboard,
            activate_clipboard_item,
            clear_clipboard_history,
            power_action,
            get_agenda,
            save_agenda,
            get_notes,
            save_notes,
            open_notes_file,
            get_shelf,
            save_shelf,
            list_wifi_networks,
            connect_wifi,
            toggle_wifi_radio,
            list_bt_devices,
            toggle_bt_device,
            set_notch_expanded,
            set_compact_input_width,
            focus_niri_workspace,
            poll_watch_events,
            open_local_path,
            list_app_audio,
            set_app_volume,
            toggle_app_mute,
            list_audio_devices,
            set_audio_output,
            set_audio_input,
            get_process_monitor,
            kill_process,
            get_local_ip,
            ping_host,
            list_open_ports,
            pick_screen_color,
            launch_tool,
            list_desktop_apps,
            list_path_bins,
            search_local_files,
            launch_desktop_app,
            get_system_theme,
            list_snippets,
            save_snippets,
            list_ai_history,
            save_ai_history,
            ask_ai,
            log_error,
            get_plugins_dir,
            list_plugins,
            toggle_plugin,
            reload_plugins,
            poll_pill_plugins,
            query_launcher_plugin,
            query_tab_plugin,
            trigger_plugin_click,
            list_shelf_actions,
            run_shelf_plugin_action,
            install_example_plugins,
            open_url_safe
        ])
        .run(tauri::generate_context!())
        .expect("error while running garuda-notch");
}

use crate::models::{ConnectivityState, MediaState, PrivacyState};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn run_cmd(prog: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(prog).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn run_status(prog: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(prog)
        .args(args)
        .status()
        .map_err(|e| format!("failed to run {prog}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{prog} exited with {status}"))
    }
}

pub fn get_battery() -> (u32, String) {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return (100, "AC".to_string());
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }
        let base = entry.path();
        let cap = fs::read_to_string(base.join("capacity"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(100);
        let status = fs::read_to_string(base.join("status"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "Unknown".to_string());
        return (cap, status);
    }
    (100, "AC".to_string())
}

pub fn get_brightness() -> u32 {
    let Ok(entries) = fs::read_dir("/sys/class/backlight") else {
        return 75;
    };
    for entry in entries.flatten() {
        let base = entry.path();
        let cur = fs::read_to_string(base.join("brightness"))
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok());
        let max = fs::read_to_string(base.join("max_brightness"))
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok());
        if let (Some(c), Some(m)) = (cur, max) {
            if m > 0.0 {
                let pct = ((c / m) * 100.0).round().clamp(0.0, 100.0) as u32;
                if pct < 5 {
                    let _ = set_brightness(5);
                    return 5;
                }
                return pct;
            }
        }
    }
    75
}

pub fn get_caps_lock() -> bool {
    let Ok(entries) = fs::read_dir("/sys/class/leds") else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with("::capslock") {
            if let Ok(val) = fs::read_to_string(entry.path().join("brightness")) {
                if val.trim() == "1" {
                    return true;
                }
            }
        }
    }
    false
}

pub fn set_brightness(pct: u32) -> Result<(), String> {
    let clamped = pct.clamp(5, 100);
    run_status("brightnessctl", &["set", &format!("{clamped}%")])
}

pub fn get_audio() -> (u32, bool) {
    let Some(out) = run_cmd("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]) else {
        return (50, false);
    };
    let muted = out.contains("[MUTED]");
    let vol = out
        .split_whitespace()
        .nth(1)
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| (v * 100.0).round().clamp(0.0, 100.0) as u32)
        .unwrap_or(50);
    (vol, muted)
}

pub fn set_volume(pct: u32) -> Result<(), String> {
    let clamped = pct.clamp(0, 100);
    run_status("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{clamped}%")])
}

pub fn toggle_mute() -> Result<(), String> {
    run_status("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
}

pub fn get_connectivity() -> ConnectivityState {
    let wifi_ssid = run_cmd("nmcli", &["-t", "-f", "ACTIVE,SSID", "dev", "wifi"])
        .and_then(|out| {
            out.lines()
                .find(|l| l.starts_with("yes:"))
                .map(|l| l.trim_start_matches("yes:").to_string())
        })
        .filter(|s| !s.is_empty())
        .or_else(|| {
            run_cmd("nmcli", &["-t", "-f", "TYPE,STATE,CONNECTION", "dev", "status"]).and_then(|out| {
                out.lines()
                    .find(|l| l.starts_with("ethernet:connected:"))
                    .map(|l| {
                        let conn = l.trim_start_matches("ethernet:connected:").trim();
                        if conn.is_empty() {
                            "Ethernet (LAN)".to_string()
                        } else {
                            format!("LAN · {conn}")
                        }
                    })
            })
        })
        .unwrap_or_else(|| "Disconnected".to_string());

    let bt_on = run_cmd("bluetoothctl", &["show"])
        .map(|out| out.contains("Powered: yes"))
        .unwrap_or(false);

    let bt_device = if bt_on {
        run_cmd("bluetoothctl", &["devices", "Connected"])
            .and_then(|out| {
                out.lines()
                    .next()
                    .and_then(|l| l.splitn(3, ' ').nth(2))
                    .map(|s| s.to_string())
            })
            .unwrap_or_default()
    } else {
        String::new()
    };

    let power_profile = run_cmd("powerprofilesctl", &["get"])
        .filter(|p| matches!(p.as_str(), "balanced" | "performance" | "power-saver"))
        .unwrap_or_else(|| "balanced".to_string());

    let dark_mode = run_cmd("gsettings", &["get", "org.gnome.desktop.interface", "color-scheme"])
        .map(|s| !s.contains("prefer-light"))
        .unwrap_or(true);

    ConnectivityState {
        wifi_ssid,
        bt_on,
        bt_device,
        power_profile,
        dark_mode,
    }
}

pub fn toggle_bluetooth(enable: bool) -> Result<(), String> {
    run_status("bluetoothctl", &["power", if enable { "on" } else { "off" }])
}

pub fn set_power_profile(profile: &str) -> Result<(), String> {
    if !matches!(profile, "balanced" | "performance" | "power-saver") {
        return Err("invalid power profile".to_string());
    }
    run_status("powerprofilesctl", &["set", profile])
}

pub fn get_media_state() -> MediaState {
    let Some(status) = run_cmd("playerctl", &["status"]) else {
        return MediaState {
            title: "No media playing".to_string(),
            artist: "MPRIS / Media".to_string(),
            art_url: String::new(),
            playing: false,
            progress: 0.0,
            has_player: false,
        };
    };
    let playing = status == "Playing";
    let meta = run_cmd(
        "playerctl",
        &["metadata", "--format", "{{title}}\t{{artist}}\t{{mpris:length}}\t{{position}}\t{{mpris:artUrl}}"],
    )
    .unwrap_or_default();
    let parts: Vec<&str> = meta.split('\t').collect();
    let title = parts.first().copied().filter(|s| !s.is_empty()).unwrap_or("Unknown Track").to_string();
    let artist = parts.get(1).copied().filter(|s| !s.is_empty()).unwrap_or("Unknown Artist").to_string();
    let len_us = parts.get(2).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
    let pos_us = parts.get(3).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
    let art_url = parts
        .get(4)
        .copied()
        .map(super::linux_clipboard_power::resolve_art_url)
        .unwrap_or_default();
    let progress = if len_us > 0.0 { (pos_us / len_us).clamp(0.0, 1.0) } else { 0.0 };

    MediaState {
        title,
        artist,
        art_url,
        playing,
        progress,
        has_player: true,
    }
}

pub fn media_control(action: &str) -> Result<(), String> {
    let cmd = match action {
        "play-pause" => "play-pause",
        "prev" => "previous",
        "next" => "next",
        _ => return Err("invalid media action".to_string()),
    };
    run_status("playerctl", &[cmd])
}

pub fn media_seek(ratio: f64) -> Result<(), String> {
    let len_us = run_cmd("playerctl", &["metadata", "mpris:length"])
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    if len_us <= 0.0 {
        return Ok(());
    }
    let target_sec = ((len_us / 1_000_000.0) * ratio.clamp(0.0, 1.0)).round();
    run_status("playerctl", &["position", &format!("{target_sec:.0}")])
}

pub fn get_privacy_state() -> PrivacyState {
    let mut mic_set = BTreeSet::new();
    if let Some(out) = run_cmd("pactl", &["list", "source-outputs"]) {
        for line in out.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("application.name = ") {
                let app = rest.trim_matches('"').trim();
                if !app.is_empty() && !app.contains("PulseAudio Volume Control") {
                    mic_set.insert(app.to_string());
                }
            }
        }
    }

    let mut cam_set = BTreeSet::new();
    if let Ok(procs) = fs::read_dir("/proc") {
        for entry in procs.flatten() {
            let pid_str = entry.file_name().to_string_lossy().to_string();
            if !pid_str.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let fd_dir = entry.path().join("fd");
            let Ok(fds) = fs::read_dir(fd_dir) else { continue };
            let uses_cam = fds.flatten().any(|fd| {
                fs::read_link(fd.path())
                    .map(|p| p.to_string_lossy().starts_with("/dev/video"))
                    .unwrap_or(false)
            });
            if uses_cam {
                if let Ok(comm) = fs::read_to_string(entry.path().join("comm")) {
                    let name = comm.trim();
                    if !name.is_empty() {
                        cam_set.insert(name.to_string());
                    }
                }
            }
        }
    }

    let (screen_share_apps, scratchpad_count) = super::linux_events::get_screen_share_and_scratchpad();

    PrivacyState {
        mic_apps: mic_set.into_iter().collect(),
        cam_apps: cam_set.into_iter().collect(),
        screen_share_apps,
        scratchpad_count,
    }
}

pub fn take_screenshot() -> Result<String, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
    let dir = PathBuf::from(home).join("Pictures").join("Screenshots");
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir failed: {e}"))?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("garuda-notch-{ts}.png"));
    let path_str = path.to_string_lossy().to_string();
    run_status("grim", &[&path_str])?;
    Ok(path_str)
}

pub fn toggle_dark_mode(dark: bool) -> Result<(), String> {
    let scheme = if dark { "prefer-dark" } else { "prefer-light" };
    run_status("gsettings", &["set", "org.gnome.desktop.interface", "color-scheme", scheme])
}

use crate::models::{BtDevice, WifiNetwork};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

fn run_out(prog: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(prog).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn list_wifi_networks() -> Vec<WifiNetwork> {
    let Some(raw) = run_out("nmcli", &["-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "dev", "wifi", "list", "--rescan", "no"]) else {
        return Vec::new();
    };
    let mut by_ssid: BTreeMap<String, WifiNetwork> = BTreeMap::new();
    for line in raw.lines() {
        if line.len() < 4 {
            continue;
        }
        let active = line.starts_with("*:");
        let rest = if line.starts_with("*:") || line.starts_with(" :") {
            &line[2..]
        } else {
            continue;
        };
        let parts: Vec<&str> = rest.rsplitn(3, ':').collect();
        if parts.len() < 3 {
            continue;
        }
        let security = parts[0].trim();
        let signal = parts[1].trim().parse::<u32>().unwrap_or(0);
        let ssid = parts[2].replace("\\:", ":").trim().to_string();
        if ssid.is_empty() {
            continue;
        }
        let secure = !security.is_empty() && security != "--";
        let entry = WifiNetwork { ssid: ssid.clone(), signal, active, secure };
        match by_ssid.get(&ssid) {
            Some(prev) if prev.active || (!active && prev.signal >= signal) => {}
            _ => {
                by_ssid.insert(ssid, entry);
            }
        }
    }
    let mut list: Vec<WifiNetwork> = by_ssid.into_values().collect();
    list.sort_by(|a, b| b.active.cmp(&a.active).then_with(|| b.signal.cmp(&a.signal)));
    list
}

pub fn connect_wifi(ssid: &str, password: &str) -> Result<String, String> {
    let clean_ssid = ssid.trim();
    if clean_ssid.is_empty() {
        return Err("empty SSID".to_string());
    }
    if password.is_empty() {
        if let Ok(up) = Command::new("nmcli").args(["con", "up", "id", clean_ssid]).output() {
            if up.status.success() {
                return Ok(format!("Connected to {clean_ssid}"));
            }
        }
        let out = Command::new("nmcli")
            .args(["dev", "wifi", "connect", clean_ssid])
            .output()
            .map_err(|e| format!("nmcli failed: {e}"))?;
        if out.status.success() {
            return Ok(format!("Connected to {clean_ssid}"));
        }
        return Err("NEED_PASSWORD".to_string());
    }

    let out = Command::new("nmcli")
        .args(["dev", "wifi", "connect", clean_ssid, "password", password])
        .output()
        .map_err(|e| format!("nmcli failed: {e}"))?;
    if out.status.success() {
        Ok(format!("Connected to {clean_ssid}"))
    } else {
        Err("Wi-Fi authentication failed".to_string())
    }
}

pub fn toggle_wifi_radio(enable: bool) -> Result<(), String> {
    let state = if enable { "on" } else { "off" };
    let status = Command::new("nmcli")
        .args(["radio", "wifi", state])
        .status()
        .map_err(|e| format!("nmcli failed: {e}"))?;
    if status.success() { Ok(()) } else { Err("toggle wifi failed".to_string()) }
}

fn is_valid_mac(mac: &str) -> bool {
    let parts: Vec<&str> = mac.split(':').collect();
    parts.len() == 6 && parts.iter().all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

pub fn list_bt_devices() -> Vec<BtDevice> {
    let connected_macs: BTreeSet<String> = run_out("bluetoothctl", &["devices", "Connected"])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1).map(|s| s.to_string()))
        .collect();

    let Some(raw) = run_out("bluetoothctl", &["devices"]) else {
        return Vec::new();
    };
    let mut out: Vec<BtDevice> = raw
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("Device ")?;
            let (mac, name) = rest.split_once(' ')?;
            let clean_mac = mac.trim();
            if !is_valid_mac(clean_mac) {
                return None;
            }
            Some(BtDevice {
                mac: clean_mac.to_string(),
                name: name.trim().to_string(),
                connected: connected_macs.contains(clean_mac),
            })
        })
        .collect();
    out.sort_by(|a, b| b.connected.cmp(&a.connected).then_with(|| a.name.cmp(&b.name)));
    out
}

pub fn toggle_bt_device(mac: &str, connect: bool) -> Result<String, String> {
    let clean = mac.trim();
    if !is_valid_mac(clean) {
        return Err("invalid bluetooth MAC".to_string());
    }
    let cmd = if connect { "connect" } else { "disconnect" };
    let status = Command::new("bluetoothctl")
        .args([cmd, clean])
        .status()
        .map_err(|e| format!("bluetoothctl failed: {e}"))?;
    if status.success() {
        Ok(if connect { "Bluetooth Connected" } else { "Bluetooth Disconnected" }.to_string())
    } else {
        Err(format!("bluetoothctl {cmd} failed"))
    }
}

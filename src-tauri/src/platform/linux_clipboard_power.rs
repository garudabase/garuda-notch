use crate::models::ClipItem;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let payload = input.split_once(";base64,").map(|(_, b)| b).unwrap_or(input);
    let clean: Vec<u8> = payload
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b'=')
        .collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut vals = [0u8; 4];
        for (i, &c) in chunk.iter().enumerate() {
            vals[i] = b64_val(c).ok_or_else(|| "invalid base64 byte".to_string())?;
        }
        if chunk.len() >= 2 {
            out.push((vals[0] << 2) | (vals[1] >> 4));
        }
        if chunk.len() >= 3 {
            out.push((vals[1] << 4) | (vals[2] >> 2));
        }
        if chunk.len() == 4 {
            out.push((vals[2] << 6) | vals[3]);
        }
    }
    Ok(out)
}

fn wl_copy_bytes(mime: Option<&str>, bytes: &[u8]) -> Result<(), String> {
    let mut cmd = Command::new("wl-copy");
    if let Some(m) = mime {
        if !m.is_empty() {
            cmd.args(["--type", m]);
        }
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("failed to spawn wl-copy: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(bytes).map_err(|e| format!("wl-copy write failed: {e}"))?;
    }
    let status = child.wait().map_err(|e| format!("wl-copy wait failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("wl-copy exited with {status}"))
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn image_mime_for_path(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        "svg" => Some("image/svg+xml"),
        _ => None,
    }
}

pub fn copy_text(text: &str) -> Result<String, String> {
    wl_copy_bytes(Some("text/plain;charset=utf-8"), text.as_bytes())?;
    Ok("Text Copied!".to_string())
}

pub fn copy_bytes_base64(mime: &str, data_b64: &str) -> Result<String, String> {
    let bytes = decode_base64(data_b64)?;
    let clean_mime = if mime.trim().is_empty() { "application/octet-stream" } else { mime.trim() };
    wl_copy_bytes(Some(clean_mime), &bytes)?;
    if clean_mime.starts_with("image/") {
        Ok("Image Copied!".to_string())
    } else {
        Ok("File Copied!".to_string())
    }
}

pub fn copy_file_path(path_or_uri: &str) -> Result<String, String> {
    let first = path_or_uri.lines().find(|l| !l.trim().is_empty() && !l.starts_with('#')).unwrap_or(path_or_uri).trim();
    let raw_path = first
        .strip_prefix("file://localhost")
        .or_else(|| first.strip_prefix("file://"))
        .unwrap_or(first);
    let decoded = percent_decode(raw_path);
    let path = Path::new(&decoded);
    if path.is_file() {
        if let Some(img_mime) = image_mime_for_path(path) {
            let bytes = fs::read(path).map_err(|e| format!("read image failed: {e}"))?;
            wl_copy_bytes(Some(img_mime), &bytes)?;
            return Ok("Image Copied!".to_string());
        }
        let uri = format!("file://{decoded}\r\n");
        wl_copy_bytes(Some("text/uri-list"), uri.as_bytes())?;
        return Ok("File Copied!".to_string());
    }
    copy_text(first)
}

pub fn list_clipboard(limit: usize) -> Vec<ClipItem> {
    let Ok(out) = Command::new("cliphist").arg("list").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .take(limit)
        .filter_map(|line| {
            let (id, preview) = line.split_once('\t')?;
            let clean_id = id.trim();
            if clean_id.is_empty() || !clean_id.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let prev_trimmed = preview.trim().to_string();
            let is_binary = prev_trimmed.starts_with("[[ binary data ");
            Some(ClipItem { id: clean_id.to_string(), preview: prev_trimmed, is_binary })
        })
        .collect()
}

pub fn activate_clipboard_item(id: &str) -> Result<(), String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("invalid clipboard item id".to_string());
    }
    let out = Command::new("cliphist")
        .args(["decode", id])
        .output()
        .map_err(|e| format!("cliphist decode failed: {e}"))?;
    if !out.status.success() {
        return Err("cliphist decode exited non-zero".to_string());
    }
    wl_copy_bytes(None, &out.stdout)
}

pub fn clear_clipboard_history() -> Result<(), String> {
    let status = Command::new("cliphist")
        .arg("wipe")
        .status()
        .map_err(|e| format!("cliphist wipe failed: {e}"))?;
    if status.success() { Ok(()) } else { Err("cliphist wipe failed".to_string()) }
}

pub fn power_action(action: &str) -> Result<(), String> {
    match action {
        "lock" => {
            let ok = Command::new("noctalia")
                .args(["msg", "session", "lock"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok {
                Command::new("loginctl")
                    .arg("lock-session")
                    .status()
                    .map_err(|e| format!("lock failed: {e}"))?;
            }
            Ok(())
        }
        "suspend" => Command::new("systemctl").arg("suspend").status().map(|_| ()).map_err(|e| e.to_string()),
        "reboot" => Command::new("systemctl").arg("reboot").status().map(|_| ()).map_err(|e| e.to_string()),
        "poweroff" => Command::new("systemctl").arg("poweroff").status().map(|_| ()).map_err(|e| e.to_string()),
        _ => Err("invalid power action".to_string()),
    }
}

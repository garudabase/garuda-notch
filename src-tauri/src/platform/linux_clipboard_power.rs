use crate::models::ClipItem;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

static ART_CACHE: OnceLock<Mutex<(String, String)>> = OnceLock::new();
const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((n >> 18) & 63) as usize] as char);
        out.push(B64_CHARS[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { B64_CHARS[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64_CHARS[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn sniff_image_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG") {
        "image/png"
    } else if bytes.starts_with(b"\xFF\xD8\xFF") {
        "image/jpeg"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else {
        "image/png"
    }
}

pub(super) fn encode_data_uri(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    if bytes.is_empty() || bytes.len() > 2_000_000 {
        return None;
    }
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("svg"))
        .unwrap_or(false);
    let mime = if is_svg { "image/svg+xml" } else { sniff_image_mime(&bytes) };
    Some(format!("data:{mime};base64,{}", encode_base64(&bytes)))
}

pub(super) fn resolve_art_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") || trimmed.starts_with("data:image/") {
        return trimmed.to_string();
    }
    let cache = ART_CACHE.get_or_init(|| Mutex::new((String::new(), String::new())));
    if let Ok(guard) = cache.lock() {
        if guard.0 == trimmed {
            return guard.1.clone();
        }
    }
    let path_str = trimmed
        .strip_prefix("file://localhost")
        .or_else(|| trimmed.strip_prefix("file://"))
        .unwrap_or(trimmed);
    let decoded = percent_decode(path_str);
    let Ok(bytes) = fs::read(&decoded) else { return String::new() };
    if bytes.is_empty() || bytes.len() > 5_000_000 {
        return String::new();
    }
    let data_uri = format!("data:{};base64,{}", sniff_image_mime(&bytes), encode_base64(&bytes));
    if let Ok(mut guard) = cache.lock() {
        *guard = (trimmed.to_string(), data_uri.clone());
    }
    data_uri
}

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
        "avif" => Some("image/avif"),
        "bmp" => Some("image/bmp"),
        "svg" => Some("image/svg+xml"),
        _ => None,
    }
}

fn ensure_png_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(bytes.to_vec());
    }
    let mut child = Command::new("magick")
        .args(["-[0]", "png:-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(bytes);
    }
    let out = child.wait_with_output().ok()?;
    if out.status.success() && out.stdout.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(out.stdout)
    } else {
        None
    }
}

fn copy_image_bytes(fallback_mime: &str, bytes: &[u8]) -> Result<String, String> {
    if let Some(png) = ensure_png_bytes(bytes) {
        wl_copy_bytes(Some("image/png"), &png)?;
    } else {
        wl_copy_bytes(Some(fallback_mime), bytes)?;
    }
    Ok("Image Copied!".to_string())
}

pub fn copy_text(text: &str) -> Result<String, String> {
    wl_copy_bytes(Some("text/plain;charset=utf-8"), text.as_bytes())?;
    Ok("Text Copied!".to_string())
}

pub fn copy_bytes_base64(mime: &str, data_b64: &str) -> Result<String, String> {
    let bytes = decode_base64(data_b64)?;
    let clean_mime = if mime.trim().is_empty() { "application/octet-stream" } else { mime.trim() };
    if clean_mime.starts_with("image/") {
        return copy_image_bytes(clean_mime, &bytes);
    }
    wl_copy_bytes(Some(clean_mime), &bytes)?;
    Ok("File Copied!".to_string())
}

pub fn copy_image_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("only http/https image URLs are supported".to_string());
    }
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "--max-filesize",
            "25000000",
            "-A",
            "Mozilla/5.0",
            "--",
            trimmed,
        ])
        .output()
        .map_err(|e| format!("curl failed: {e}"))?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err("failed to download image".to_string());
    }
    let png = ensure_png_bytes(&out.stdout)
        .ok_or_else(|| "downloaded URL is not a valid image".to_string())?;
    wl_copy_bytes(Some("image/png"), &png)?;
    Ok("Image Copied!".to_string())
}

pub fn copy_file_path(path_or_uri: &str) -> Result<String, String> {
    let first = path_or_uri.lines().find(|l| !l.trim().is_empty() && !l.starts_with('#')).unwrap_or(path_or_uri).trim();
    if first.starts_with("https://") || first.starts_with("http://") {
        if let Ok(msg) = copy_image_url(first) {
            return Ok(msg);
        }
        return copy_text(first);
    }
    let raw_path = first
        .strip_prefix("file://localhost")
        .or_else(|| first.strip_prefix("file://"))
        .unwrap_or(first);
    let decoded = percent_decode(raw_path);
    let path = Path::new(&decoded);
    if path.is_file() {
        if let Some(img_mime) = image_mime_for_path(path) {
            let bytes = fs::read(path).map_err(|e| format!("read image failed: {e}"))?;
            return copy_image_bytes(img_mime, &bytes);
        }
        let uri = format!("file://{decoded}\r\n");
        wl_copy_bytes(Some("text/uri-list"), uri.as_bytes())?;
        return Ok("File Copied!".to_string());
    }
    copy_text(first)
}

fn decode_clip_thumb(id: &str) -> String {
    let Ok(out) = Command::new("cliphist").args(["decode", id]).output() else {
        return String::new();
    };
    if !out.status.success() || out.stdout.is_empty() || out.stdout.len() > 8_000_000 {
        return String::new();
    }
    let bytes = &out.stdout;
    let is_img = bytes.starts_with(b"\x89PNG")
        || bytes.starts_with(b"\xFF\xD8\xFF")
        || (bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
        || bytes.starts_with(b"GIF8");
    if !is_img {
        return String::new();
    }
    if bytes.len() <= 64_000 {
        return format!("data:{};base64,{}", sniff_image_mime(bytes), encode_base64(bytes));
    }
    if let Ok(mut child) = Command::new("magick")
        .args(["-[0]", "-thumbnail", "72x72^", "-gravity", "center", "-extent", "72x72", "png:-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(bytes);
        }
        if let Ok(thumb_out) = child.wait_with_output() {
            if thumb_out.status.success() && !thumb_out.stdout.is_empty() {
                return format!("data:image/png;base64,{}", encode_base64(&thumb_out.stdout));
            }
        }
    }
    String::new()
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
            let thumb = if is_binary { decode_clip_thumb(clean_id) } else { String::new() };
            Some(ClipItem { id: clean_id.to_string(), preview: prev_trimmed, is_binary, thumb })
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

pub fn focus_app_window(app_name: &str) -> Result<(), String> {
    let target = app_name.trim().to_ascii_lowercase();
    if target.is_empty() {
        return Ok(());
    }
    let out = Command::new("niri")
        .args(["msg", "-j", "windows"])
        .output()
        .map_err(|e| format!("niri msg failed: {e}"))?;
    if !out.status.success() {
        return Ok(());
    }
    let windows: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).unwrap_or_default();
    let matched = windows.iter().find(|w| {
        let app_id = w.get("app_id").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
        let title = w.get("title").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
        app_id == target || app_id.contains(&target) || target.contains(&app_id) && !app_id.is_empty() || title.contains(&target)
    });
    if let Some(id) = matched.and_then(|w| w.get("id")).and_then(|v| v.as_u64()) {
        let _ = Command::new("niri")
            .args(["msg", "action", "focus-window", "--id", &id.to_string()])
            .status();
    }
    Ok(())
}

use super::linux_icons::resolve_notif_icon;
use crate::models::NotifPayload;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use tauri::{AppHandle, Emitter};

static NEXT_NOTIF_ID: AtomicU64 = AtomicU64::new(100);

#[derive(Default)]
struct NotifyDraft {
    active: bool,
    strings: Vec<String>,
    multiline: Option<String>,
    pending_hint: String,
    desktop_entry: String,
    image_path: String,
}

fn strip_simple_markup(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' && in_tag {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .trim()
        .to_string()
}

fn extract_quoted(s: &str) -> Option<String> {
    let (_, rest) = s.split_once('"')?;
    let val = rest.strip_suffix('"')?;
    Some(val.replace("\\\"", "\""))
}

fn feed_line(draft: &mut NotifyDraft, line: &str) -> Option<NotifPayload> {
    if line.contains("interface=org.freedesktop.Notifications; member=Notify") {
        *draft = NotifyDraft { active: true, ..Default::default() };
        return None;
    }
    if !draft.active {
        return None;
    }

    if let Some(buf) = draft.multiline.as_mut() {
        if let Some(stripped) = line.strip_suffix('"') {
            buf.push('\n');
            buf.push_str(&stripped.replace("\\\"", "\""));
            draft.strings.push(buf.clone());
            draft.multiline = None;
        } else {
            buf.push('\n');
            buf.push_str(line);
        }
        return None;
    }

    if let Some(rest) = line.strip_prefix("   string \"") {
        if draft.strings.len() < 4 {
            if let Some(val) = rest.strip_suffix('"') {
                draft.strings.push(val.replace("\\\"", "\""));
            } else {
                draft.multiline = Some(rest.to_string());
            }
        }
        return None;
    }

    let trimmed = line.trim_start();
    if trimmed.starts_with("string \"") {
        if let Some(k) = extract_quoted(trimmed) {
            draft.pending_hint = k;
        }
    } else if trimmed.starts_with("variant") && trimmed.contains("string \"") {
        if let Some(v) = extract_quoted(trimmed) {
            match draft.pending_hint.as_str() {
                "desktop-entry" => draft.desktop_entry = v,
                "image-path" | "image_path" => draft.image_path = v,
                _ => {}
            }
        }
        draft.pending_hint.clear();
    } else if line.starts_with("   int32 ") {
        draft.active = false;
        if draft.strings.len() < 4 {
            return None;
        }
        let app = if draft.strings[0].trim().is_empty() {
            "System".to_string()
        } else {
            draft.strings[0].trim().to_string()
        };
        let summary = strip_simple_markup(&draft.strings[2]);
        let body = strip_simple_markup(&draft.strings[3]);
        if summary.is_empty() && body.is_empty() {
            return None;
        }
        let icon = resolve_notif_icon(&app, &draft.strings[1], &draft.desktop_entry, &draft.image_path);
        let id = NEXT_NOTIF_ID.fetch_add(1, Ordering::Relaxed);
        return Some(NotifPayload { id, app, icon, summary, body });
    }
    None
}

pub fn start_notification_listener(app: AppHandle) {
    thread::spawn(move || {
        let Ok(mut child) = Command::new("dbus-monitor")
            .args(["--session", "interface='org.freedesktop.Notifications',member='Notify'"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };

        let Some(stdout) = child.stdout.take() else { return };
        let reader = BufReader::new(stdout);
        let mut draft = NotifyDraft::default();

        for line in reader.lines().map_while(Result::ok) {
            if let Some(payload) = feed_line(&mut draft, &line) {
                let _ = app.emit("notch://notification", payload);
            }
        }
    });
}

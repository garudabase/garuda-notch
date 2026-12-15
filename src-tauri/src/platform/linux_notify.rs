use crate::models::NotifPayload;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use tauri::{AppHandle, Emitter};

static NEXT_NOTIF_ID: AtomicU64 = AtomicU64::new(100);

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

fn process_notify_line(
    line: &str,
    collecting: &mut bool,
    strings: &mut Vec<String>,
    multiline: &mut Option<String>,
) -> Option<NotifPayload> {
    if line.contains("interface=org.freedesktop.Notifications; member=Notify") {
        *collecting = true;
        strings.clear();
        *multiline = None;
        return None;
    }
    if !*collecting {
        return None;
    }

    if let Some(buf) = multiline.as_mut() {
        if let Some(stripped) = line.strip_suffix('"') {
            buf.push('\n');
            buf.push_str(&stripped.replace("\\\"", "\""));
            strings.push(buf.clone());
            *multiline = None;
        } else {
            buf.push('\n');
            buf.push_str(line);
        }
    } else {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("string \"") {
            if let Some(val) = rest.strip_suffix('"') {
                strings.push(val.replace("\\\"", "\""));
            } else {
                *multiline = Some(rest.to_string());
            }
        } else if trimmed.starts_with("array [") && strings.len() < 4 {
            *collecting = false;
            return None;
        }
    }

    if strings.len() >= 4 {
        *collecting = false;
        let app = if strings[0].trim().is_empty() {
            "System".to_string()
        } else {
            strings[0].trim().to_string()
        };
        let summary = strip_simple_markup(&strings[2]);
        let body = strip_simple_markup(&strings[3]);
        if summary.is_empty() && body.is_empty() {
            return None;
        }
        let id = NEXT_NOTIF_ID.fetch_add(1, Ordering::Relaxed);
        return Some(NotifPayload { id, app, summary, body });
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
        let mut collecting = false;
        let mut strings = Vec::with_capacity(4);
        let mut multiline: Option<String> = None;

        for line in reader.lines().map_while(Result::ok) {
            if let Some(payload) = process_notify_line(&line, &mut collecting, &mut strings, &mut multiline) {
                let _ = app.emit("notch://notification", payload);
            }
        }
    });
}

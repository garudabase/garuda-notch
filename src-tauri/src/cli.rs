use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "cmd", rename_all = "kebab-case")]
pub enum CliIpcCommand {
    Osd {
        text: String,
        icon: String,
        color: String,
        duration: u32,
        image: String,
    },
    Progress {
        progress: u32,
        label: String,
        icon: String,
        color: String,
        duration: u32,
    },
    AddShelf {
        path: String,
    },
    AddShelfText {
        text: String,
    },
    HideOsd,
    ReloadPlugins,
}

fn next_arg_val(args: &[String], idx: usize) -> Option<String> {
    args.get(idx + 1).cloned()
}

fn print_help() {
    println!(
        "GarudaNotch CLI\n\n\
         USAGE:\n\
         \tgaruda-notch [FLAG]\n\n\
         FLAGS:\n\
         \t--toggle                          Toggle notch dashboard\n\
         \t--launcher                        Open/cycle Spotlight launcher\n\
         \t--clipboard | --emoji | --translate | --files\n\
         \t--osd <TEXT> [--icon <NAME>] [--color <HEX>] [--duration <MS>] [--image <PATH>]\n\
         \t--progress <0-100> [--label <TEXT>] [--icon <NAME>] [--color <HEX>] [--duration <MS>]\n\
         \t--add-shelf <PATH>                Add local file/image to Drop Shelf\n\
         \t--add-shelf-text <TEXT>           Add text snippet to Drop Shelf\n\
         \t--hide-osd                        Dismiss active OSD or progress banner\n\
         \t--reload-plugins                  Reload plugins from ~/.config/garuda-notch/plugins/\n\
         \t-h, --help                        Show this help message"
    );
}

fn parse_osd_or_progress(args: &[String]) -> Option<CliIpcCommand> {
    let mut osd_text: Option<String> = None;
    let mut progress_val: Option<u32> = None;
    let mut label = String::new();
    let mut icon = String::new();
    let mut color = String::new();
    let mut image = String::new();
    let mut duration: Option<u32> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--osd" => {
                osd_text = next_arg_val(args, i);
                i += 2;
            }
            "--progress" => {
                if let Some(v) = next_arg_val(args, i) {
                    if let Ok(n) = v.trim().trim_end_matches('%').parse::<i32>() {
                        progress_val = Some(n.clamp(0, 100) as u32);
                    }
                }
                i += 2;
            }
            "--label" => {
                if let Some(v) = next_arg_val(args, i) {
                    label = v;
                }
                i += 2;
            }
            "--icon" => {
                if let Some(v) = next_arg_val(args, i) {
                    icon = v;
                }
                i += 2;
            }
            "--color" => {
                if let Some(v) = next_arg_val(args, i) {
                    color = v;
                }
                i += 2;
            }
            "--image" => {
                if let Some(v) = next_arg_val(args, i) {
                    image = v;
                }
                i += 2;
            }
            "--add-shelf" => {
                if let Some(v) = next_arg_val(args, i) {
                    return Some(CliIpcCommand::AddShelf { path: v });
                }
                i += 2;
            }
            "--add-shelf-text" => {
                if let Some(v) = next_arg_val(args, i) {
                    return Some(CliIpcCommand::AddShelfText { text: v });
                }
                i += 2;
            }
            "--duration" => {
                if let Some(v) = next_arg_val(args, i) {
                    if let Ok(ms) = v.parse::<u32>() {
                        duration = Some(ms.clamp(400, 30000));
                    }
                }
                i += 2;
            }
            "--hide-osd" => return Some(CliIpcCommand::HideOsd),
            "--reload-plugins" => return Some(CliIpcCommand::ReloadPlugins),
            _ => i += 1,
        }
    }

    if let Some(progress) = progress_val {
        let default_dur = if progress >= 100 { 1800 } else { 8000 };
        return Some(CliIpcCommand::Progress {
            progress,
            label,
            icon: if icon.is_empty() { "download".to_string() } else { icon },
            color: if color.is_empty() { "#89b4fa".to_string() } else { color },
            duration: duration.unwrap_or(default_dur),
        });
    }

    osd_text.map(|text| CliIpcCommand::Osd {
        text,
        icon: if icon.is_empty() { "bell".to_string() } else { icon },
        color: if color.is_empty() { "#a6e3a1".to_string() } else { color },
        duration: duration.unwrap_or(2200),
        image,
    })
}

/// Handles CLI flags if present. Returns `true` if the process should exit immediately.
pub fn handle_cli_args(args: &[String]) -> bool {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return true;
    }

    for (flag, cmd) in [
        ("--launcher", "launcher"),
        ("--clipboard", "clipboard"),
        ("--emoji", "emoji"),
        ("--translate", "translate"),
        ("--files", "files"),
        ("--toggle", "toggle"),
    ] {
        if args.iter().any(|a| a == flag) {
            let _ = crate::send_ipc_cmd(cmd);
            return true;
        }
    }

    if let Some(cmd) = parse_osd_or_progress(args) {
        if let Ok(json) = serde_json::to_string(&cmd) {
            if !crate::send_ipc_cmd(&json) {
                eprintln!("garuda-notch is not running");
            }
        }
        return true;
    }

    false
}

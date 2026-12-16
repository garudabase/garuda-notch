#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    for (flag, cmd) in [
        ("--launcher", "launcher"),
        ("--clipboard", "clipboard"),
        ("--emoji", "emoji"),
        ("--translate", "translate"),
        ("--files", "files"),
        ("--toggle", "toggle"),
    ] {
        if args.iter().any(|a| a == flag) {
            let _ = garuda_notch_lib::send_ipc_cmd(cmd);
            return;
        }
    }
    garuda_notch_lib::run()
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--launcher") {
        let _ = garuda_notch_lib::send_ipc_cmd("launcher");
        return;
    }
    if args.iter().any(|a| a == "--toggle") {
        let _ = garuda_notch_lib::send_ipc_cmd("toggle");
        return;
    }
    garuda_notch_lib::run()
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().any(|a| a == "--toggle") {
        let _ = garuda_notch_lib::send_toggle_ipc();
        return;
    }
    garuda_notch_lib::run()
}

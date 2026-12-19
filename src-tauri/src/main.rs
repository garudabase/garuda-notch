#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if garuda_notch_lib::handle_cli(&args) {
        return;
    }
    garuda_notch_lib::run()
}

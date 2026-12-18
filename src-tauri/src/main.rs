// Shortcut Trainer: a small Rust (Tauri) app that shows the trainer page
// from ../src/index.html in a native Mac window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running Shortcut Trainer");
}

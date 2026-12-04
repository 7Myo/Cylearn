#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod platforms;
mod preferences;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            preferences::preferences_read,
            preferences::preferences_save,
            platforms::open_platform
        ])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer Cylearn");
}

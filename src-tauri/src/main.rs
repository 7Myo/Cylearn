#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod platforms;
mod preferences;
mod sessions;
mod timer;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            preferences::preferences_read,
            preferences::preferences_save,
            platforms::open_platform,
            sessions::session_create,
            sessions::session_list,
            sessions::session_save,
            sessions::timer_checkpoint
        ])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer Cylearn");
}

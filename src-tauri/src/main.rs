#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appearance;
mod assistant;
mod catalog;
mod install;
mod notes;
mod platforms;
mod preferences;
#[cfg(windows)]
mod process_group;
mod profile;
mod rootme;
mod sessions;
mod terminals;
mod timer;
mod updater;
mod vault;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updater::UpdateState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let _ = updater::check(handle).await;
            });
            Ok(())
        })
        .manage(terminals::Terminals::default())
        .manage(install::InstallState::default())
        .manage(rootme::RootMeState::default())
        .manage(assistant::AssistantState::default())
        .on_window_event(|window, event| {
            use tauri::{Emitter, Manager};
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.state::<install::InstallState>().busy()
                    || window.state::<updater::UpdateState>().busy()
                {
                    api.prevent_close();
                    let _ = window.emit("installation-active", ());
                    return;
                }
                if window.state::<terminals::Terminals>().has_terminals() {
                    api.prevent_close();
                    let _ = window.emit("terminal-close-requested", ());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            profile::profile_read,
            profile::profile_refresh,
            updater::update_status,
            updater::update_check,
            updater::update_install,
            updater::update_resume_read,
            updater::update_resume_done,
            appearance::appearance_read,
            appearance::appearance_save,
            assistant::assistant_settings_read,
            assistant::assistant_settings_save,
            assistant::assistant_key_save,
            assistant::assistant_key_present,
            assistant::assistant_key_delete,
            assistant::assistant_prepare,
            assistant::assistant_send,
            install::tool_install_plan,
            install::tool_install,
            catalog::tool_catalog,
            catalog::tool_favorite,
            catalog::tool_open,
            rootme::rootme_preview,
            rootme::rootme_import,
            rootme::rootme_key_present,
            rootme::rootme_key_save,
            rootme::rootme_key_delete,
            notes::note_read,
            notes::note_save,
            preferences::preferences_read,
            preferences::preferences_save,
            platforms::open_platform,
            sessions::session_create,
            sessions::session_list,
            sessions::session_save,
            terminals::terminal_create,
            terminals::terminal_write,
            terminals::terminal_read,
            terminals::terminal_resize,
            terminals::terminal_close,
            terminals::terminal_close_all,
            terminals::terminal_layout_load,
            terminals::terminal_layout_save,
            sessions::timers_tick,
            sessions::timer_checkpoint
        ])
        .build(tauri::generate_context!())
        .expect("impossible de démarrer Cylearn")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                use tauri::Manager;
                let _ = app.state::<terminals::Terminals>().close_all();
            }
        });
}

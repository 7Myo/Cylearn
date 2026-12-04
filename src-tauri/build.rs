fn main() {
    let permissions = tauri_build::AppManifest::new().commands(&[
        "preferences_read",
        "preferences_save",
        "open_platform",
        "session_create",
        "session_list",
        "session_save",
        "timer_checkpoint",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(permissions))
        .expect("impossible de configurer les permissions Cylearn");
}

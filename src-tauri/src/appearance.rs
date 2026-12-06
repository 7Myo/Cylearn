use crate::preferences::{database_path, open};
use tauri::{async_runtime::spawn_blocking, AppHandle};
#[path = "../../shared/appearance.rs"]
pub mod model;
use model::Appearance;
pub(crate) fn read(db: &rusqlite::Connection) -> Result<Appearance, &'static str> {
    use rusqlite::OptionalExtension;
    let raw: Option<String> = db
        .query_row("SELECT value FROM appearance WHERE id=1", [], |r| r.get(0))
        .optional()
        .map_err(|_| "storageUnavailable")?;
    match raw {
        Some(raw) => {
            let settings: Appearance =
                serde_json::from_str(&raw).map_err(|_| "invalidAppearance")?;
            if settings.valid() {
                Ok(settings)
            } else {
                Err("invalidAppearance")
            }
        }
        None => {
            let accent: String = db
                .query_row("SELECT accent FROM preferences WHERE id=1", [], |r| {
                    r.get(0)
                })
                .map_err(|_| "storageUnavailable")?;
            if accent.eq_ignore_ascii_case("#3d9bff") {
                Ok(Appearance::default())
            } else {
                Ok(Appearance {
                    preset: "custom".into(),
                    primary: accent,
                    ..Appearance::default()
                })
            }
        }
    }
}
pub(crate) fn save(db: &rusqlite::Connection, settings: &Appearance) -> Result<(), &'static str> {
    if !settings.valid() {
        return Err("invalidAppearance");
    }
    let raw = serde_json::to_string(settings).map_err(|_| "invalidAppearance")?;
    db.execute("INSERT INTO appearance(id,value) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET value=excluded.value",[raw]).map_err(|_|"storageUnavailable")?;
    Ok(())
}
#[tauri::command]
pub async fn appearance_read(app: AppHandle) -> Result<Appearance, &'static str> {
    spawn_blocking(move || read(&open(&database_path(&app)?).map_err(|_| "storageUnavailable")?))
        .await
        .map_err(|_| "storageUnavailable")?
}
#[tauri::command]
pub async fn appearance_save(app: AppHandle, settings: Appearance) -> Result<(), &'static str> {
    spawn_blocking(move || {
        save(
            &open(&database_path(&app)?).map_err(|_| "storageUnavailable")?,
            &settings,
        )
    })
    .await
    .map_err(|_| "storageUnavailable")?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appearance_validates_persists_and_preserves_old_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("theme.sqlite3");
        let db = open(&path).unwrap();
        let original: String = db
            .query_row("SELECT accent FROM preferences", [], |r| r.get(0))
            .unwrap();
        let settings = Appearance {
            preset: "custom".into(),
            mode: "system".into(),
            primary: "#123456".into(),
            glass: 99,
            radius: 12,
            text_size: "large".into(),
            ..Appearance::default()
        };
        save(&db, &settings).unwrap();
        drop(db);
        let db = open(&path).unwrap();
        assert_eq!(read(&db).unwrap(), settings);
        let mut invalid = settings.clone();
        invalid.tint = "url(remote)".into();
        assert!(save(&db, &invalid).is_err());
        assert_eq!(read(&db).unwrap(), settings);
        assert_eq!(
            db.query_row("SELECT accent FROM preferences", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            original
        );
        let vars = settings.variables(false);
        assert_eq!(vars["--r-window"], "11px");
        assert_eq!(vars["--fs-md"], "15px");
        assert!(!Appearance::default()
            .variables(true)
            .contains_key("--r-window"));
        assert_eq!(model::presets().len(), 8);
    }
}

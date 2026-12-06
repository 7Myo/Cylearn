use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Preferences {
    locale: String,
    accent: String,
    weekly_goal_minutes: u16,
    notifications: bool,
    browser: bool,
}

impl Preferences {
    fn is_valid(&self) -> bool {
        matches!(self.locale.as_str(), "fr" | "en")
            && self.accent.len() == 7
            && self.accent.starts_with('#')
            && self.accent.as_bytes()[1..]
                .iter()
                .all(u8::is_ascii_hexdigit)
            && (15..=10_080).contains(&self.weekly_goal_minutes)
    }
}

pub(crate) fn database_path(app: &AppHandle) -> Result<PathBuf, &'static str> {
    app.path()
        .app_local_data_dir()
        .map(|dir| dir.join("cylearn.sqlite3"))
        .map_err(|_| "storageUnavailable")
}

pub(crate) fn open(path: &Path) -> rusqlite::Result<Connection> {
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(Duration::from_secs(2))?;
    let version: u32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version == 9 {
        return Ok(connection);
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let schema: u32 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match schema {
        0 => transaction.execute_batch(
            "CREATE TABLE preferences (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                locale TEXT NOT NULL CHECK(locale IN ('fr', 'en')),
                accent TEXT NOT NULL CHECK(length(accent) = 7),
                weekly_goal_minutes INTEGER NOT NULL CHECK(weekly_goal_minutes BETWEEN 15 AND 10080),
                notifications INTEGER NOT NULL CHECK(notifications IN (0, 1)),
                browser INTEGER NOT NULL CHECK(browser IN (0, 1))
            );
            INSERT INTO preferences VALUES (1, 'fr', '#3D9BFF', 120, 1, 1);
            PRAGMA user_version = 1;",
        )?,
        1..=9 => {}
        _ => return Err(rusqlite::Error::InvalidQuery),
    }
    if schema < 2 {
        transaction.execute_batch(
            "CREATE TABLE ctf_sessions (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL DEFAULT '',
                target TEXT NOT NULL DEFAULT '',
                objective TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                elapsed_seconds INTEGER NOT NULL DEFAULT 0 CHECK(elapsed_seconds >= 0),
                completed_at INTEGER
            );
            PRAGMA user_version = 2;",
        )?;
    }
    if schema < 3 {
        transaction.execute_batch(
            "ALTER TABLE ctf_sessions ADD COLUMN duration_seconds INTEGER NOT NULL DEFAULT 3600;
             ALTER TABLE ctf_sessions ADD COLUMN running_since INTEGER;
             ALTER TABLE ctf_sessions ADD COLUMN alert_mask INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 3;",
        )?;
    }
    if schema < 4 {
        transaction.execute_batch(
            "CREATE TABLE terminal_layouts (
                session_id INTEGER NOT NULL REFERENCES ctf_sessions(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                x INTEGER NOT NULL,
                y INTEGER NOT NULL,
                width INTEGER NOT NULL,
                height INTEGER NOT NULL,
                PRIMARY KEY(session_id, position)
            );
            PRAGMA user_version = 4;",
        )?;
    }
    if schema < 5 {
        transaction.execute_batch(
            "CREATE TABLE session_notes (
                session_id INTEGER PRIMARY KEY REFERENCES ctf_sessions(id) ON DELETE CASCADE,
                content TEXT NOT NULL DEFAULT '',
                updated_at INTEGER NOT NULL
            );
            PRAGMA user_version = 5;",
        )?;
    }
    if schema < 6 {
        transaction.execute_batch("ALTER TABLE terminal_layouts ADD COLUMN kind TEXT NOT NULL DEFAULT 'system' CHECK(kind IN ('system','powershell','cmd')); PRAGMA user_version = 6;")?;
    }
    if schema < 7 {
        transaction.execute_batch(
            "CREATE TABLE tool_favorites(tool_id TEXT PRIMARY KEY); PRAGMA user_version = 7;",
        )?;
    }
    if schema < 8 {
        transaction.execute_batch("CREATE TABLE assistant_preferences(id INTEGER PRIMARY KEY CHECK(id=1), enabled INTEGER NOT NULL CHECK(enabled IN (0,1)), provider TEXT NOT NULL CHECK(provider IN ('openai','anthropic')), model TEXT NOT NULL CHECK(length(model)<=100), mode TEXT NOT NULL CHECK(mode IN ('direct','pedagogue'))); PRAGMA user_version=8;")?;
    }
    if schema < 9 {
        transaction.execute_batch("CREATE TABLE IF NOT EXISTS appearance(id INTEGER PRIMARY KEY CHECK(id=1), value TEXT NOT NULL); PRAGMA user_version=9;")?;
    }
    if schema < 9 {
        transaction.execute_batch("CREATE TABLE IF NOT EXISTS profile_cache(id INTEGER PRIMARY KEY CHECK(id=1),image BLOB NOT NULL,mime TEXT NOT NULL,updated_at INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS update_resume(id INTEGER PRIMARY KEY CHECK(id=1),value TEXT NOT NULL);")?;
    }
    transaction.commit()?;
    Ok(connection)
}

fn read(connection: &Connection) -> rusqlite::Result<Preferences> {
    connection.query_row(
        "SELECT locale, accent, weekly_goal_minutes, notifications, browser FROM preferences WHERE id = 1",
        [],
        |row| Ok(Preferences {
            locale: row.get(0)?,
            accent: row.get(1)?,
            weekly_goal_minutes: row.get(2)?,
            notifications: row.get(3)?,
            browser: row.get(4)?,
        }),
    )
}

fn write(connection: &Connection, preferences: &Preferences) -> Result<(), &'static str> {
    if !preferences.is_valid() {
        return Err("invalidPreferences");
    }
    connection.execute(
        "UPDATE preferences SET locale = ?1, accent = ?2, weekly_goal_minutes = ?3, notifications = ?4, browser = ?5 WHERE id = 1",
        params![
            preferences.locale,
            preferences.accent,
            preferences.weekly_goal_minutes,
            preferences.notifications,
            preferences.browser,
        ],
    ).map_err(|_| "storageUnavailable")?;
    Ok(())
}

#[tauri::command]
pub async fn preferences_read(app: AppHandle) -> Result<Preferences, &'static str> {
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let directory = path.parent().ok_or("storageUnavailable")?;
        std::fs::create_dir_all(directory).map_err(|_| "storageUnavailable")?;
        let connection = open(&path).map_err(|_| "storageUnavailable")?;
        read(&connection).map_err(|_| "storageUnavailable")
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn preferences_save(
    app: AppHandle,
    mut preferences: Preferences,
) -> Result<Preferences, &'static str> {
    if !preferences.is_valid() {
        return Err("invalidPreferences");
    }
    preferences.accent.make_ascii_uppercase();
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let connection = open(&path).map_err(|_| "storageUnavailable")?;
        write(&connection, &preferences)?;
        Ok(preferences)
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_schema_read_does_not_require_a_writer_lock() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("readers.sqlite3");
        let mut writer = open(&path).unwrap();
        let original = read(&writer).unwrap();
        let transaction = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let reader = open(&path).unwrap();
        assert_eq!(read(&reader).unwrap(), original);
        transaction.rollback().unwrap();
    }

    #[test]
    fn migration_from_seven_preserves_all_existing_tables_and_rejects_future_schema() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("seven.sqlite3");
        let db = open(&path).unwrap();
        db.execute_batch("INSERT INTO ctf_sessions(title,target,objective,created_at,elapsed_seconds,duration_seconds,running_since,alert_mask) VALUES('private title','target','goal',100,31,60,131,9);
            INSERT INTO session_notes VALUES(1,'saved notes',100);
            INSERT INTO terminal_layouts VALUES(1,0,20,20,640,400,'cmd');
            INSERT INTO tool_favorites VALUES('wireshark');
            UPDATE preferences SET accent='#123456';
            DROP TABLE assistant_preferences;
            PRAGMA user_version=7;").unwrap();
        let snapshot = |db: &Connection| {
            [
                "preferences",
                "ctf_sessions",
                "session_notes",
                "terminal_layouts",
                "tool_favorites",
            ]
            .map(|table| {
                let mut query = db
                    .prepare(&format!("SELECT * FROM {table} ORDER BY 1"))
                    .unwrap();
                let columns = query.column_count();
                query
                    .query_map([], |row| {
                        (0..columns)
                            .map(|i| row.get::<_, rusqlite::types::Value>(i))
                            .collect::<Result<Vec<_>, _>>()
                    })
                    .unwrap()
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap()
            })
        };
        let before = snapshot(&db);
        drop(db);
        let db = open(&path).unwrap();
        assert_eq!(snapshot(&db), before);
        assert_eq!(
            db.query_row("SELECT count(*) FROM assistant_preferences", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
        db.pragma_update(None, "user_version", 99).unwrap();
        drop(db);
        assert!(open(&path).is_err());
        let db = Connection::open(&path).unwrap();
        assert_eq!(snapshot(&db), before);
        assert_eq!(
            db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
                .unwrap(),
            99
        );
    }

    #[test]
    fn migrates_existing_preferences_without_losing_them() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("old.sqlite3");
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE preferences (id INTEGER PRIMARY KEY, locale TEXT NOT NULL,
             accent TEXT NOT NULL, weekly_goal_minutes INTEGER NOT NULL,
             notifications INTEGER NOT NULL, browser INTEGER NOT NULL);
             INSERT INTO preferences VALUES (1, 'en', '#123456', 90, 1, 0);
             PRAGMA user_version = 1;",
            )
            .unwrap();
        drop(connection);
        let migrated = open(&path).unwrap();
        assert_eq!(read(&migrated).unwrap().accent, "#123456");
        let version: u32 = migrated
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 9);
        let count: u32 = migrated
            .query_row("SELECT COUNT(*) FROM ctf_sessions", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn reopens_the_same_preferences_from_disk() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("preferences.sqlite3");
        let connection = open(&path).unwrap();
        let mut preferences = read(&connection).unwrap();
        assert_eq!(preferences.locale, "fr");
        assert_eq!(preferences.weekly_goal_minutes, 120);
        preferences.locale = "en".into();
        preferences.accent = "#64E2B8".into();
        preferences.weekly_goal_minutes = 75;
        preferences.browser = false;
        write(&connection, &preferences).unwrap();
        drop(connection);
        assert_eq!(read(&open(&path).unwrap()).unwrap(), preferences);
    }

    #[test]
    fn rejects_invalid_changes_and_preserves_the_saved_row() {
        let temporary = tempfile::tempdir().unwrap();
        let connection = open(&temporary.path().join("preferences.sqlite3")).unwrap();
        let original = read(&connection).unwrap();
        let mut invalid = original.clone();
        invalid.accent = "#1A2;()".into();
        assert_eq!(write(&connection, &invalid), Err("invalidPreferences"));
        invalid.accent = "#FFFFFF".into();
        invalid.weekly_goal_minutes = 0;
        assert_eq!(write(&connection, &invalid), Err("invalidPreferences"));
        assert_eq!(read(&connection).unwrap(), original);
    }
}

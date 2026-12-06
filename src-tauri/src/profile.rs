use crate::preferences::{database_path, open};
use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::OptionalExtension;
use serde::Serialize;
use std::{
    io::Read,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{async_runtime::spawn_blocking, AppHandle};
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    avatar: String,
    updated_at: i64,
}
fn valid(bytes: &[u8], mime: &str) -> bool {
    bytes.len() <= 262144
        && ((mime == "image/png" && bytes.starts_with(b"\x89PNG\r\n\x1a\n"))
            || (mime == "image/jpeg" && bytes.starts_with(b"\xff\xd8\xff")))
}
fn cached(db: &rusqlite::Connection) -> Result<Profile, &'static str> {
    let row: Option<(Vec<u8>, String, i64)> = db
        .query_row(
            "SELECT image,mime,updated_at FROM profile_cache WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(|_| "storageUnavailable")?;
    let (bytes, mime, updated_at) = row.filter(|(b, m, _)| valid(b, m)).unwrap_or_else(|| {
        (
            include_bytes!("../resources/7myo-avatar").to_vec(),
            include_str!("../resources/7myo-avatar-mime.txt")
                .trim()
                .to_owned(),
            0,
        )
    });
    Ok(Profile {
        avatar: format!("data:{mime};base64,{}", STANDARD.encode(bytes)),
        updated_at,
    })
}
fn refreshed(db: &rusqlite::Connection) -> Result<Profile, &'static str> {
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(12))
        .user_agent("Cylearn/0.9.1 public profile")
        .build()
        .map_err(|_| "profileNetworkUnavailable")?;
    let response = client
        .get("https://api.github.com/users/7Myo")
        .send()
        .map_err(|_| "profileNetworkUnavailable")?;
    if !response.status().is_success() {
        return Err("profileNetworkUnavailable");
    }
    let mut body = Vec::new();
    response
        .take(65537)
        .read_to_end(&mut body)
        .map_err(|_| "profileNetworkUnavailable")?;
    if body.len() > 65536 {
        return Err("invalidProfile");
    }
    let value: serde_json::Value = serde_json::from_slice(&body).map_err(|_| "invalidProfile")?;
    if value["login"].as_str() != Some("7Myo") {
        return Err("invalidProfile");
    }
    let mut url = reqwest::Url::parse(value["avatar_url"].as_str().ok_or("invalidProfile")?)
        .map_err(|_| "invalidProfile")?;
    if url.scheme() != "https"
        || url.host_str() != Some("avatars.githubusercontent.com")
        || !url.username().is_empty()
    {
        return Err("invalidProfile");
    }
    url.query_pairs_mut().append_pair("s", "160");
    let response = client
        .get(url)
        .send()
        .map_err(|_| "profileNetworkUnavailable")?;
    if !response.status().is_success() || response.content_length().is_some_and(|s| s > 262144) {
        return Err("invalidProfile");
    }
    let mime = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .to_owned();
    let mut bytes = Vec::new();
    response
        .take(262145)
        .read_to_end(&mut bytes)
        .map_err(|_| "profileNetworkUnavailable")?;
    if !valid(&bytes, &mime) {
        return Err("invalidProfile");
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "profileUnavailable")?
        .as_secs() as i64;
    db.execute("INSERT INTO profile_cache(id,image,mime,updated_at) VALUES(1,?1,?2,?3) ON CONFLICT(id) DO UPDATE SET image=excluded.image,mime=excluded.mime,updated_at=excluded.updated_at",rusqlite::params![bytes,mime,now]).map_err(|_|"storageUnavailable")?;
    cached(db)
}
#[tauri::command]
pub async fn profile_read(app: AppHandle) -> Result<Profile, &'static str> {
    spawn_blocking(move || cached(&open(&database_path(&app)?).map_err(|_| "storageUnavailable")?))
        .await
        .map_err(|_| "profileUnavailable")?
}
#[tauri::command]
pub async fn profile_refresh(app: AppHandle) -> Result<Profile, &'static str> {
    spawn_blocking(move || {
        refreshed(&open(&database_path(&app)?).map_err(|_| "storageUnavailable")?)
    })
    .await
    .map_err(|_| "profileUnavailable")?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_avatar_and_cache_are_persistent_and_bounded() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("profile.sqlite3");
        let db = open(&p).unwrap();
        let fallback = cached(&db).unwrap();
        assert!(fallback.avatar.starts_with("data:image/"));
        db.execute(
            "INSERT INTO profile_cache VALUES(1,?1,?2,12)",
            rusqlite::params![
                include_bytes!("../resources/7myo-avatar").as_slice(),
                include_str!("../resources/7myo-avatar-mime.txt").trim()
            ],
        )
        .unwrap();
        drop(db);
        assert_eq!(cached(&open(&p).unwrap()).unwrap().updated_at, 12);
        assert!(!valid(b"<svg></svg>", "image/svg+xml"));
        assert!(!valid(&vec![0; 262145], "image/png"));
    }
}

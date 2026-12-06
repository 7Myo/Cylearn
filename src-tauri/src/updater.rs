use crate::preferences::{database_path, open};
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Duration,
};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub phase: String,
    pub version: String,
    pub notes: String,
    pub can_install: bool,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub error: String,
}
#[derive(Default)]
pub struct UpdateState {
    status: Mutex<Status>,
    update: Mutex<Option<Update>>,
    busy: AtomicBool,
    checking: AtomicBool,
}
impl UpdateState {
    pub fn busy(&self) -> bool {
        self.busy.load(Ordering::Acquire)
    }
    fn status(&self) -> Result<Status, &'static str> {
        self.status
            .lock()
            .map(|s| s.clone())
            .map_err(|_| "updateUnavailable")
    }
    fn change(&self, f: impl FnOnce(&mut Status)) {
        if let Ok(mut s) = self.status.lock() {
            f(&mut s);
        }
    }
}
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}
fn release(response: reqwest::blocking::Response) -> Result<Release, &'static str> {
    if !response.status().is_success() {
        return Err("updateNetworkUnavailable");
    }
    let mut bytes = Vec::new();
    response
        .take(524289)
        .read_to_end(&mut bytes)
        .map_err(|_| "updateNetworkUnavailable")?;
    if bytes.len() > 524288 {
        return Err("updateInvalidRelease");
    }
    serde_json::from_slice(&bytes).map_err(|_| "updateInvalidRelease")
}
fn newer(release: &Release, current: &str) -> bool {
    if release.draft || release.prerelease {
        return false;
    }
    let Ok(version) = semver::Version::parse(release.tag_name.trim_start_matches('v')) else {
        return false;
    };
    let Ok(current) = semver::Version::parse(current) else {
        return false;
    };
    version.pre.is_empty() && version > current
}
fn official_asset(url: &str, version: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(url) else {
        return false;
    };
    url.scheme() == "https"
        && url.host_str() == Some("github.com")
        && url.username().is_empty()
        && url.password().is_none()
        && url
            .path()
            .starts_with(&format!("/7Myo/Cylearn/releases/download/v{version}/"))
}
pub async fn check(app: AppHandle) -> Result<(), &'static str> {
    let state = app.state::<UpdateState>();
    if state.busy() || state.checking.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    state.change(|s| {
        s.phase = "checking".into();
        s.can_install = false;
        s.error.clear();
    });
    *state.update.lock().map_err(|_| "updateUnavailable")? = None;
    let result = check_inner(app.clone()).await;
    state.checking.store(false, Ordering::Release);
    if let Err(error) = result {
        state.change(|s| {
            s.phase = "error".into();
            s.can_install = false;
            s.error = error.into();
        });
    }
    result
}
async fn check_inner(app: AppHandle) -> Result<(), &'static str> {
    let metadata = spawn_blocking(|| {
        let client = reqwest::blocking::Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15))
            .user_agent("Cylearn/0.9.1 update check")
            .build()
            .map_err(|_| "updateNetworkUnavailable")?;
        release(
            client
                .get("https://api.github.com/repos/7Myo/Cylearn/releases/latest")
                .send()
                .map_err(|_| "updateNetworkUnavailable")?,
        )
    })
    .await
    .map_err(|_| "updateNetworkUnavailable")??;
    let state = app.state::<UpdateState>();
    if !newer(&metadata, &app.package_info().version.to_string()) {
        state.change(|s| {
            *s = Status {
                phase: "current".into(),
                ..Status::default()
            };
        });
        return Ok(());
    }
    let version = metadata.tag_name.trim_start_matches('v').to_owned();
    let notes = metadata.body.unwrap_or_default();
    state.change(|s| {
        *s = Status {
            phase: "available".into(),
            version: version.clone(),
            notes,
            ..Status::default()
        };
    });
    if !cfg!(all(windows, target_arch = "x86_64")) {
        state.change(|s| s.error = "updatePlatformNotValidated".into());
        return Ok(());
    }
    if !metadata
        .assets
        .iter()
        .any(|a| a.name == "latest.json" && official_asset(&a.browser_download_url, &version))
    {
        state.change(|s| s.error = "updateSignedPackageMissing".into());
        return Ok(());
    }
    let update = app
        .updater_builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| "updateUnavailable")?
        .check()
        .await
        .map_err(|_| "updateManifestInvalid")?;
    let Some(update) = update else {
        return Err("updateManifestInvalid");
    };
    if update.version != version
        || update.signature.is_empty()
        || !official_asset(update.download_url.as_str(), &version)
    {
        return Err("updateManifestInvalid");
    }
    *state.update.lock().map_err(|_| "updateUnavailable")? = Some(update);
    state.change(|s| {
        s.can_install = true;
        s.error.clear();
    });
    Ok(())
}
#[tauri::command]
pub fn update_status(app: AppHandle) -> Result<Status, &'static str> {
    app.state::<UpdateState>().status()
}
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<(), &'static str> {
    check(app).await
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    pub selector: String,
    pub value: String,
    pub checked: Option<bool>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Resume {
    pub route: String,
    pub session_id: Option<i64>,
    pub title: Option<String>,
    pub target: Option<String>,
    pub objective: Option<String>,
    pub note: Option<String>,
    pub drafts: Vec<Draft>,
}
pub const SELECTORS: [&str; 6] = [
    ".assistant-question",
    ".assistant-selected-text",
    ".draft-locale",
    ".draft-weekly-goal",
    ".draft-notifications",
    ".draft-browser",
];
fn save_resume(db: &mut rusqlite::Connection, resume: &Resume) -> Result<(), &'static str> {
    if !["accueil", "espaces", "outils", "reglages", "a-propos"].contains(&resume.route.as_str())
        || resume.drafts.len() > 6
        || resume
            .drafts
            .iter()
            .any(|d| !SELECTORS.contains(&d.selector.as_str()) || d.value.len() > 16000)
        || resume.title.as_ref().is_some_and(|s| s.len() > 200)
        || resume.target.as_ref().is_some_and(|s| s.len() > 500)
        || resume.objective.as_ref().is_some_and(|s| s.len() > 10000)
        || resume.note.as_ref().is_some_and(|s| s.len() > 1_000_000)
    {
        return Err("updateInvalidDraft");
    }
    let raw = serde_json::to_string(resume).map_err(|_| "updateInvalidDraft")?;
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|_| "storageUnavailable")?;
    if let Some(id) = resume.session_id {
        if id < 1 {
            return Err("updateInvalidDraft");
        }
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM ctf_sessions WHERE id=?1)",
                [id],
                |r| r.get(0),
            )
            .map_err(|_| "storageUnavailable")?;
        if !exists {
            return Err("updateInvalidDraft");
        }
        if let (Some(title), Some(target), Some(objective)) =
            (&resume.title, &resume.target, &resume.objective)
        {
            let n = tx
                .execute(
                    "UPDATE ctf_sessions SET title=?1,target=?2,objective=?3 WHERE id=?4",
                    rusqlite::params![title, target, objective, id],
                )
                .map_err(|_| "storageUnavailable")?;
            if n != 1 {
                return Err("updateInvalidDraft");
            }
        }
        if let Some(note) = &resume.note {
            tx.execute("INSERT INTO session_notes VALUES(?1,?2,unixepoch()) ON CONFLICT(session_id) DO UPDATE SET content=excluded.content,updated_at=excluded.updated_at",rusqlite::params![id,note]).map_err(|_|"storageUnavailable")?;
        }
    }
    tx.execute(
        "INSERT INTO update_resume VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET value=excluded.value",
        [raw],
    )
    .map_err(|_| "storageUnavailable")?;
    tx.commit().map_err(|_| "storageUnavailable")
}
#[tauri::command]
pub async fn update_resume_read(app: AppHandle) -> Result<Option<Resume>, &'static str> {
    spawn_blocking(move || {
        use rusqlite::OptionalExtension;
        let db = open(&database_path(&app)?).map_err(|_| "storageUnavailable")?;
        let raw: Option<String> = db
            .query_row("SELECT value FROM update_resume WHERE id=1", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|_| "storageUnavailable")?;
        raw.map(|s| serde_json::from_str(&s).map_err(|_| "updateInvalidDraft"))
            .transpose()
    })
    .await
    .map_err(|_| "storageUnavailable")?
}
#[tauri::command]
pub async fn update_resume_done(app: AppHandle) -> Result<(), &'static str> {
    spawn_blocking(move || {
        let db = open(&database_path(&app)?).map_err(|_| "storageUnavailable")?;
        db.execute("DELETE FROM update_resume", [])
            .map_err(|_| "storageUnavailable")?;
        Ok(())
    })
    .await
    .map_err(|_| "storageUnavailable")?
}
#[tauri::command]
pub async fn update_install(app: AppHandle, resume: Resume) -> Result<(), &'static str> {
    let state = app.state::<UpdateState>();
    if app.state::<crate::terminals::Terminals>().has_terminals()
        || app.state::<crate::install::InstallState>().busy()
    {
        return Err("updateWorkActive");
    }
    if state.checking.load(Ordering::Acquire) {
        return Err("updateBusy");
    }
    if state.busy.swap(true, Ordering::AcqRel) {
        return Err("updateBusy");
    }
    let result = install_inner(app.clone(), resume).await;
    state.busy.store(false, Ordering::Release);
    if let Err(error) = result {
        state.change(|s| {
            s.phase = "error".into();
            s.error = error.into();
        });
    }
    result
}
async fn install_inner(app: AppHandle, resume: Resume) -> Result<(), &'static str> {
    let state = app.state::<UpdateState>();
    if !state.status()?.can_install {
        return Err("updateSignedPackageMissing");
    }
    let update = state
        .update
        .lock()
        .map_err(|_| "updateUnavailable")?
        .clone()
        .ok_or("updateSignedPackageMissing")?;
    let handle = app.clone();
    spawn_blocking(move || {
        save_resume(
            &mut open(&database_path(&handle)?).map_err(|_| "storageUnavailable")?,
            &resume,
        )
    })
    .await
    .map_err(|_| "storageUnavailable")??;
    state.change(|s| {
        s.phase = "downloading".into();
        s.downloaded = 0;
        s.total = None;
        s.error.clear();
    });
    let progress = app.clone();
    let finished = app.clone();
    let bytes = update
        .download(
            move |chunk, total| {
                progress.state::<UpdateState>().change(|s| {
                    s.downloaded = s.downloaded.saturating_add(chunk as u64);
                    s.total = total;
                });
            },
            move || {
                finished
                    .state::<UpdateState>()
                    .change(|s| s.phase = "verifying".into());
            },
        )
        .await
        .map_err(|_| "updateDownloadOrSignatureFailed")?;
    if app.state::<crate::terminals::Terminals>().has_terminals()
        || app.state::<crate::install::InstallState>().busy()
    {
        return Err("updateWorkActive");
    }
    state.change(|s| s.phase = "installing".into());
    let handle = app.clone();
    spawn_blocking(move || {
        update.install(&bytes).map_err(|_| "updateInstallFailed")?;
        handle.restart();
        #[allow(unreachable_code)]
        Ok::<(), &'static str>(())
    })
    .await
    .map_err(|_| "updateInstallFailed")?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires the actual built release installer and signature paths"]
    fn release_installer_signature_verifies_before_publication() {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let path = std::env::var("CYLEARN_UPDATER_INSTALLER").expect("installer path");
        let version = std::env::var("CYLEARN_UPDATER_VERSION").expect("signed version");
        let bytes = std::fs::read(&path).unwrap();
        let signature = std::fs::read_to_string(format!("{path}.sig")).unwrap();
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let key = String::from_utf8(
            STANDARD
                .decode(config["plugins"]["updater"]["pubkey"].as_str().unwrap())
                .unwrap(),
        )
        .unwrap();
        let raw = String::from_utf8(STANDARD.decode(signature.trim()).unwrap()).unwrap();
        assert!(raw.contains(&format!("\tversion:{version}\n")));
        let signature = minisign_verify::Signature::decode(&raw).unwrap();
        let key = minisign_verify::PublicKey::decode(&key).unwrap();
        assert!(key.verify(&bytes, &signature, true).is_ok());
        let mut tampered = bytes;
        tampered[0] ^= 1;
        assert!(key.verify(&tampered, &signature, true).is_err());
    }
    #[test]
    fn signed_payload_accepts_original_and_rejects_tampering() {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let key = String::from_utf8(
            STANDARD
                .decode(config["plugins"]["updater"]["pubkey"].as_str().unwrap())
                .unwrap(),
        )
        .unwrap();
        let signature = String::from_utf8(
            STANDARD
                .decode(include_str!("../../tests/fixtures/update-payload.txt.sig").trim())
                .unwrap(),
        )
        .unwrap();
        let key = minisign_verify::PublicKey::decode(&key).unwrap();
        let signature = minisign_verify::Signature::decode(&signature).unwrap();
        assert!(key
            .verify(
                include_bytes!("../../tests/fixtures/update-payload.txt"),
                &signature,
                true
            )
            .is_ok());
        assert!(key.verify(b"altered payload", &signature, true).is_err());
        assert!(minisign_verify::Signature::decode("invalid signature").is_err());
    }
    #[test]
    fn stable_versions_and_assets_are_strict() {
        let mut r = Release {
            tag_name: "v0.9.1".into(),
            body: None,
            draft: false,
            prerelease: false,
            assets: vec![],
        };
        assert!(newer(&r, "0.9.0"));
        assert!(!newer(&r, "0.9.1"));
        r.prerelease = true;
        assert!(!newer(&r, "0.9.0"));
        r.prerelease = false;
        r.tag_name = "v0.9.2-rc.1".into();
        assert!(!newer(&r, "0.9.0"));
        assert!(official_asset(
            "https://github.com/7Myo/Cylearn/releases/download/v0.9.1/a.exe",
            "0.9.1"
        ));
        assert!(!official_asset(
            "https://github.com/other/Cylearn/releases/download/v0.9.1/a.exe",
            "0.9.1"
        ));
        assert!(!official_asset(
            "http://github.com/7Myo/Cylearn/releases/download/v0.9.1/a.exe",
            "0.9.1"
        ));
    }
    #[test]
    fn resume_saves_drafts_atomically_and_rejects_secret_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("resume.sqlite3");
        let mut db = open(&path).unwrap();
        db.execute("INSERT INTO ctf_sessions(created_at) VALUES(1)", [])
            .unwrap();
        let mut r = Resume {
            route: "espaces".into(),
            session_id: Some(1),
            title: Some("unsaved title".into()),
            target: Some("lab".into()),
            objective: Some("learn".into()),
            note: Some("unsaved note".into()),
            drafts: vec![],
        };
        save_resume(&mut db, &r).unwrap();
        drop(db);
        let mut db = open(&path).unwrap();
        assert_eq!(
            db.query_row("SELECT content FROM session_notes", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "unsaved note"
        );
        r.drafts.push(Draft {
            selector: ".assistant-key".into(),
            value: "never persist".into(),
            checked: None,
        });
        assert!(save_resume(&mut db, &r).is_err());
        assert_eq!(
            db.query_row("SELECT title FROM ctf_sessions", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "unsaved title"
        );
    }
}

use crate::preferences::{database_path, open};
use tauri::{async_runtime::spawn_blocking, AppHandle};
#[path = "../../shared/catalog.rs"]
mod model;
use model::Tool;
fn tools() -> Vec<Tool> {
    let mut tools = model::embedded();
    for t in &mut tools {
        t.search_index = t.index();
    }
    tools
}

#[tauri::command]
pub async fn tool_catalog(
    app: AppHandle,
    english: Option<bool>,
) -> Result<Vec<Tool>, &'static str> {
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        let mut tools = tools();
        for tool in &mut tools {
            if english.unwrap_or(false) {
                let translated = match tool.id.as_str() {
                    "wireshark" => Some((
                        "Inspect packet captures and learn network protocols.",
                        "Reads ten packets from a local file; no capture starts.",
                    )),
                    "sysinternals" => Some((
                        "Inspect local processes and Windows diagnostics.",
                        "Lists handles owned by the selected process.",
                    )),
                    "cyberchef" => Some((
                        "Local recipes for encodings, hashes and data transformations.",
                        "Example recipe on test data; no command is executed.",
                    )),
                    "powershell" => Some((
                        "Inspect local files and learn the Windows environment.",
                        "Computes a local file digest.",
                    )),
                    _ => None,
                };
                if let Some((description, explanation)) = translated {
                    tool.description = description.into();
                    tool.explanation = explanation.into();
                    tool.search_index = tool.index();
                }
            }
            tool.favorite = db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM tool_favorites WHERE tool_id=?1)",
                    [&tool.id],
                    |row| row.get(0),
                )
                .map_err(|_| "storageUnavailable")?;
        }
        Ok(tools)
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn tool_favorite(app: AppHandle, id: String, favorite: bool) -> Result<(), &'static str> {
    if !tools().iter().any(|tool| tool.id == id) {
        return Err("invalidTool");
    }
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        if favorite {
            db.execute(
                "INSERT OR IGNORE INTO tool_favorites(tool_id) VALUES(?1)",
                [id],
            )
        } else {
            db.execute("DELETE FROM tool_favorites WHERE tool_id=?1", [id])
        }
        .map_err(|_| "storageUnavailable")?;
        Ok(())
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn tool_open(id: String, link: Option<String>) -> Result<(), &'static str> {
    let tools = tools();
    let tool = tools.iter().find(|t| t.id == id).ok_or("invalidTool")?;
    let url = tool
        .link(link.as_deref().unwrap_or("site"))
        .ok_or("invalidToolLink")?
        .to_owned();
    spawn_blocking(move || open::that_detached(url))
        .await
        .map_err(|_| "platformUnavailable")?
        .map_err(|_| "platformUnavailable")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_has_unique_identifiers_and_https_sources() {
        let tools = tools();
        let ids: std::collections::HashSet<_> = tools.iter().map(|tool| &tool.id).collect();
        assert_eq!(ids.len(), tools.len());
        assert!(tools.len() >= 25);
        for tool in &tools {
            for key in ["site", "documentation", "license"]
                .into_iter()
                .map(str::to_owned)
                .chain((0..tool.manual.len()).map(|i| format!("manual-{i}")))
                .chain((0..tool.guides.len()).map(|i| format!("guide-{i}")))
            {
                let url = reqwest::Url::parse(tool.link(&key).unwrap()).unwrap();
                assert_eq!(url.scheme(), "https");
                assert!(url.host_str().is_some());
                assert!(url.username().is_empty());
            }
        }
        assert_eq!(model::normalize("MÉTADONNÉES"), "metadonnees");
        assert!(tools
            .iter()
            .find(|t| t.id == "exiftool")
            .unwrap()
            .search_index
            .contains("metadonnees"));

        assert!(tools.iter().all(|tool| tool.url.starts_with("https://")
            && !tool.license.is_empty()
            && !tool.manual.is_empty()));
    }
}

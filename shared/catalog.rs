use serde::{Deserialize, Serialize};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
#[derive(Clone, Deserialize, Serialize)]
pub struct Manual {
    pub os: String,
    pub method: String,
    pub url: String,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub example: String,
    pub explanation: String,
    pub url: String,
    pub documentation: String,
    pub repository: String,
    pub license: String,
    pub license_url: String,
    pub platforms: String,
    pub maintenance: String,
    pub verified: String,
    pub manual: Vec<Manual>,
    pub guides: Vec<Link>,
    pub logo: String,
    pub favorite: bool,
    pub search_index: String,
}
pub fn normalize(s: &str) -> String {
    s.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn embedded() -> Vec<Tool> {
    serde_json::from_str(include_str!("../src-tauri/resources/tool-catalog.json"))
        .expect("embedded catalog")
}
impl Tool {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn index(&self) -> String {
        normalize(&format!(
            "{} {} {} {} {}",
            self.name, self.category, self.description, self.platforms, self.id
        ))
    }
    pub fn link(&self, key: &str) -> Option<&str> {
        match key {
            "site" => Some(self.url.as_str()),
            "documentation" => Some(self.documentation.as_str()),
            "repository" => (!self.repository.is_empty()).then_some(self.repository.as_str()),
            "license" => Some(self.license_url.as_str()),
            _ => key
                .strip_prefix("manual-")
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| self.manual.get(i))
                .map(|m| m.url.as_str())
                .or_else(|| {
                    key.strip_prefix("guide-")
                        .and_then(|i| i.parse::<usize>().ok())
                        .and_then(|i| self.guides.get(i))
                        .map(|l| l.url.as_str())
                }),
        }
    }
}

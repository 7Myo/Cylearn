use super::{element, invoke};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::Element;
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    avatar: String,
    updated_at: i64,
}
#[wasm_bindgen]
pub struct GithubProfile {
    root: Element,
    button: Element,
    handler: Closure<dyn FnMut(web_sys::Event)>,
    alive: Rc<Cell<bool>>,
}
#[wasm_bindgen]
impl GithubProfile {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element) -> Result<Self, JsValue> {
        root.set_class_name("about pane github-profile");
        let image = element(&root, "img", "profile-avatar", "")?;
        image.set_attribute("alt", "Avatar GitHub de 7Myo")?;
        image.set_attribute("width", "112")?;
        image.set_attribute("height", "112")?;
        element(&root, "h2", "", "7Myo")?;
        let button = element(&root, "button", "profile-link", "https://github.com/7Myo")?;
        button.set_attribute("type", "button")?;
        let handler = Closure::new(move |_| {
            spawn_local(async {
                let _ = JsFuture::from(invoke(
                    "open_platform",
                    super::assistant::object(&[("platform", "github".into())]),
                ))
                .await;
            });
        });
        button.add_event_listener_with_callback("click", handler.as_ref().unchecked_ref())?;
        let status = element(&root, "p", "profile-status", "")?;
        status.set_attribute("role", "status")?;
        let alive = Rc::new(Cell::new(true));
        let live = alive.clone();
        spawn_local(async move {
            for command in ["profile_read", "profile_refresh"] {
                let result = JsFuture::from(invoke(command, JsValue::NULL)).await;
                if !live.get() {
                    return;
                }
                match result
                    .and_then(|v| serde_wasm_bindgen::from_value::<Profile>(v).map_err(Into::into))
                {
                    Ok(profile) => {
                        let _ = image.set_attribute("src", &profile.avatar);
                        let _ =
                            image.set_attribute("data-updated-at", &profile.updated_at.to_string());
                        status.set_text_content(Some(if command == "profile_refresh" {
                            "Profil actualisé."
                        } else {
                            "Dernière image disponible."
                        }));
                    }
                    Err(_) => {
                        status.set_text_content(Some("Hors ligne : dernière image conservée."));
                    }
                }
            }
        });
        Ok(Self {
            root,
            button,
            handler,
            alive,
        })
    }
}
impl Drop for GithubProfile {
    fn drop(&mut self) {
        self.alive.set(false);
        let _ = self
            .button
            .remove_event_listener_with_callback("click", self.handler.as_ref().unchecked_ref());
        self.root.set_text_content(None);
    }
}

use super::{assistant::object, catalog::listen, element, invoke, Listener};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Element, HtmlDialogElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement,
};
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    phase: String,
    version: String,
    notes: String,
    can_install: bool,
    downloaded: u64,
    total: Option<u64>,
    error: String,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Draft {
    selector: String,
    value: String,
    checked: Option<bool>,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Resume {
    route: String,
    session_id: Option<i64>,
    title: Option<String>,
    target: Option<String>,
    objective: Option<String>,
    note: Option<String>,
    drafts: Vec<Draft>,
}
fn message(code: &str) -> &str {
    match code{
 "updateWorkActive"=>"Termine les opérations et ferme les terminaux avant la mise à jour. Ton travail reste disponible.",
 "updateSignedPackageMissing"=>"Aucun paquet signé compatible disponible. Installation intégrée indisponible.",
 "updatePlatformNotValidated"=>"Mise à jour intégrée non validée sur cette plateforme.",
 "updateNetworkUnavailable"=>"Vérification indisponible : vérifie la connexion et réessaie.",
 "updateManifestInvalid"|"updateInvalidRelease"=>"Les informations ou la signature de mise à jour sont invalides. Rien n’a été installé.",
 "updateDownloadOrSignatureFailed"=>"Téléchargement ou vérification de signature échoué. La version actuelle reste utilisable.",
 "updateInvalidDraft"=>"Le travail en cours contient une valeur trop longue ou invalide. Corrige-la avant de réessayer.",
 "appearanceSavePending"|"storageUnavailable"=>"La sauvegarde n’est pas terminée. Rien n’a été installé ; réessaie après l’enregistrement.",
 "updateInstallFailed"=>"Le lancement de l’installation a échoué. La version actuelle reste disponible.",
 _=>"Mise à jour indisponible. Réessaie plus tard.",
}
}
fn value(selector: &str) -> Option<String> {
    let document = web_sys::window()?.document()?;
    let e = document.query_selector(selector).ok()??;
    if let Some(i) = e.dyn_ref::<HtmlInputElement>() {
        Some(i.value())
    } else if let Some(t) = e.dyn_ref::<HtmlTextAreaElement>() {
        (!t.disabled()).then(|| t.value())
    } else {
        e.dyn_ref::<HtmlSelectElement>().map(|s| s.value())
    }
}
fn snapshot() -> Result<Resume, JsValue> {
    let document = web_sys::window()
        .and_then(|w| w.document())
        .ok_or("documentMissing")?;
    let session_id = document
        .query_selector(".session-details")?
        .and_then(|s| s.get_attribute("data-session-id"))
        .and_then(|s| s.parse().ok());
    let mut drafts = Vec::new();
    for selector in [
        ".assistant-question",
        ".assistant-selected-text",
        ".draft-locale",
        ".draft-weekly-goal",
        ".draft-notifications",
        ".draft-browser",
    ] {
        if let Some(v) = value(selector) {
            let checked = document
                .query_selector(selector)?
                .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
                .filter(|i| i.type_() == "checkbox")
                .map(|i| i.checked());
            drafts.push(Draft {
                selector: selector.into(),
                value: v,
                checked,
            });
        }
    }
    let route = web_sys::window()
        .ok_or("windowMissing")?
        .location()
        .hash()?
        .trim_start_matches('#')
        .to_owned();
    Ok(Resume {
        route: if route.is_empty() {
            "accueil".into()
        } else {
            route
        },
        session_id,
        title: value(".session-fields label:nth-child(1) input"),
        target: value(".session-fields label:nth-child(2) input"),
        objective: value(".session-fields textarea"),
        note: value(".note-content"),
        drafts,
    })
}
async fn restore(alive: Rc<Cell<bool>>) {
    let Ok(value) = JsFuture::from(invoke("update_resume_read", JsValue::NULL)).await else {
        return;
    };
    let Ok(Some(resume)) = serde_wasm_bindgen::from_value::<Option<Resume>>(value) else {
        return;
    };
    if !alive.get() {
        return;
    }
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_hash(&resume.route);
        if let Some(id) = resume.session_id {
            let init = web_sys::CustomEventInit::new();
            init.set_detail(&JsValue::from_f64(id as f64));
            if let Ok(event) =
                web_sys::CustomEvent::new_with_event_init_dict("cylearn-session-created", &init)
            {
                let _ = window.dispatch_event(&event);
            }
        }
        for _ in 0..60 {
            let ready = window.document().is_some_and(|d| {
                resume
                    .drafts
                    .iter()
                    .all(|draft| d.query_selector(&draft.selector).ok().flatten().is_some())
            });
            if ready {
                break;
            }
            let p = js_sys::Promise::new(&mut |resolve, _| {
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 100);
            });
            let _ = JsFuture::from(p).await;
        }
        if let Some(document) = window.document() {
            for draft in resume.drafts {
                if let Ok(Some(e)) = document.query_selector(&draft.selector) {
                    let _ = restore_field(&e, &draft);
                }
            }
        }
        let _ = JsFuture::from(invoke("update_resume_done", JsValue::NULL)).await;
    }
}
#[wasm_bindgen]
pub struct UpdatePanel {
    root: Element,
    listeners: Rc<RefCell<Vec<(String, Listener)>>>,
    interval: i32,
    poll: Closure<dyn FnMut()>,
    alive: Rc<Cell<bool>>,
}
#[wasm_bindgen]
impl UpdatePanel {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element) -> Result<Self, JsValue> {
        let listeners = Rc::new(RefCell::new(Vec::new()));
        let alive = Rc::new(Cell::new(true));
        let busy = Rc::new(Cell::new(false));
        let polling = Rc::new(Cell::new(false));
        let button = element(&root, "button", "update-indicator", "")?;
        button.set_attribute("aria-label", "Mise à jour Cylearn disponible")?;
        button.set_attribute("hidden", "")?;
        element(&button, "span", "update-symbol", "↓")?;
        element(&button, "span", "", "Mise à jour")?;
        let dialog: HtmlDialogElement =
            element(&root, "dialog", "pane update-dialog", "")?.dyn_into()?;
        dialog.set_attribute("aria-label", "Mise à jour de Cylearn")?;
        let heading = element(&dialog, "h2", "", "Mise à jour Cylearn")?;
        let notes = element(&dialog, "pre", "update-notes", "")?;
        element(&dialog,"p","","Installer confirme le téléchargement, la sauvegarde du travail, l’installation et la relance. Aucun envoi de tes notes. Ferme les terminaux et termine toute installation d’outil avant de continuer.")?;
        let progress = element(&dialog, "progress", "update-progress", "")?;
        progress.set_attribute("hidden", "")?;
        progress.set_attribute("aria-label", "Téléchargement de la mise à jour")?;
        let status = element(&dialog, "p", "update-status", "")?;
        status.set_attribute("role", "status")?;
        let error = element(&dialog, "p", "update-error", "")?;
        error.set_attribute("role", "alert")?;
        let install = element(&dialog, "button", "primary update-install", "Installer")?;
        install.set_attribute("hidden", "")?;
        let retry = element(
            &dialog,
            "button",
            "secondary update-check",
            "Vérifier à nouveau",
        )?;
        let close = element(&dialog, "button", "secondary update-close", "Fermer")?;
        let d = dialog.clone();
        listen(
            &button,
            "click",
            Closure::new(move |_| {
                let _ = d.show_modal();
            }),
            &listeners,
        )?;
        let d = dialog.clone();
        let b = busy.clone();
        listen(
            &close,
            "click",
            Closure::new(move |_| {
                if !b.get() {
                    d.close();
                }
            }),
            &listeners,
        )?;
        let b = busy.clone();
        listen(
            &dialog,
            "cancel",
            Closure::new(move |event: web_sys::Event| {
                if b.get() {
                    event.prevent_default();
                }
            }),
            &listeners,
        )?;
        let e = error.clone();
        listen(
            &retry,
            "click",
            Closure::new(move |_| {
                let e = e.clone();
                spawn_local(async move {
                    if let Err(error) = JsFuture::from(invoke("update_check", JsValue::NULL)).await
                    {
                        e.set_text_content(Some(message(&error.as_string().unwrap_or_default())));
                    }
                });
            }),
            &listeners,
        )?;
        let e = error.clone();
        let b = busy.clone();
        let i = install.clone();
        let bar = progress.clone();
        let preparation = status.clone();
        listen(
            &install,
            "click",
            Closure::new(move |_| {
                if b.replace(true) {
                    return;
                }
                let e = e.clone();
                let b = b.clone();
                let i = i.clone();
                let _ = i.set_attribute("disabled", "");
                e.set_text_content(None);
                let _ = bar.remove_attribute("hidden");
                let _ = bar.remove_attribute("value");
                preparation.set_text_content(Some("Sauvegarde du travail et préparation…"));
                spawn_local(async move {
                    let result = async {
                        super::appearance::flush().await?;
                        let resume = snapshot()?;
                        let args = serde_wasm_bindgen::to_value(&resume)?;
                        JsFuture::from(invoke("update_install", object(&[("resume", args)]))).await
                    }
                    .await;
                    b.set(false);
                    let _ = i.remove_attribute("disabled");
                    if let Err(error) = result {
                        e.set_text_content(Some(message(&error.as_string().unwrap_or_default())));
                    }
                });
            }),
            &listeners,
        )?;
        let live = alive.clone();
        let pending = polling;
        let b = busy;
        let i = install;
        let close_button = close;
        let retry_button = retry;
        let error_node = error;
        let poll = Closure::new(move || {
            if pending.replace(true) {
                return;
            }
            let pending = pending.clone();
            let live = live.clone();
            let button = button.clone();
            let heading = heading.clone();
            let notes = notes.clone();
            let progress = progress.clone();
            let status = status.clone();
            let i = i.clone();
            let b = b.clone();
            let close = close_button.clone();
            let retry = retry_button.clone();
            let error = error_node.clone();
            spawn_local(async move {
                let result = JsFuture::from(invoke("update_status", JsValue::NULL)).await;
                pending.set(false);
                if !live.get() {
                    return;
                }
                if let Ok(value) = result {
                    if let Ok(state) = serde_wasm_bindgen::from_value::<Status>(value) {
                        if !state.version.is_empty() {
                            let _ = button.remove_attribute("hidden");
                            heading.set_text_content(Some(&format!("Cylearn {}", state.version)));
                            notes.set_text_content(Some(&state.notes));
                        }
                        if state.can_install {
                            let _ = i.remove_attribute("hidden");
                        } else {
                            let _ = i.set_attribute("hidden", "");
                        }
                        let working = matches!(
                            state.phase.as_str(),
                            "downloading" | "verifying" | "installing"
                        );
                        if working || b.get() {
                            let _ = close.set_attribute("disabled", "");
                            let _ = retry.set_attribute("disabled", "");
                            let _ = i.set_attribute("disabled", "");
                        } else {
                            let _ = close.remove_attribute("disabled");
                            let _ = retry.remove_attribute("disabled");
                            let _ = i.remove_attribute("disabled");
                        }
                        if working {
                            let _ = progress.remove_attribute("hidden");
                            if let Some(total) = state.total {
                                let _ = progress.set_attribute("max", &total.to_string());
                                let _ =
                                    progress.set_attribute("value", &state.downloaded.to_string());
                            } else {
                                let _ = progress.remove_attribute("value");
                            }
                        }
                        status.set_text_content(Some(match state.phase.as_str() {
                            "downloading" => "Téléchargement du paquet officiel…",
                            "verifying" => "Vérification de la signature…",
                            "installing" => "Installation et relance…",
                            "checking" => "Vérification des releases stables…",
                            "current" => "Cylearn est à jour.",
                            _ => "",
                        }));
                        if !state.error.is_empty() {
                            error.set_text_content(Some(message(&state.error)));
                        }
                    }
                }
            });
        });
        poll.as_ref()
            .unchecked_ref::<js_sys::Function>()
            .call0(&JsValue::NULL)?;
        let interval = web_sys::window()
            .ok_or("windowMissing")?
            .set_interval_with_callback_and_timeout_and_arguments_0(
                poll.as_ref().unchecked_ref(),
                1000,
            )?;
        spawn_local(restore(alive.clone()));
        Ok(Self {
            root,
            listeners,
            interval,
            poll,
            alive,
        })
    }
}
impl Drop for UpdatePanel {
    fn drop(&mut self) {
        self.alive.set(false);
        if let Some(w) = web_sys::window() {
            w.clear_interval_with_handle(self.interval);
        }
        for (event, (node, handler)) in self.listeners.borrow().iter() {
            let _ =
                node.remove_event_listener_with_callback(event, handler.as_ref().unchecked_ref());
        }
        self.root.set_text_content(None);
        let _ = &self.poll;
    }
}

fn restore_field(element: &Element, draft: &Draft) -> Result<(), JsValue> {
    if let Some(checked) = draft.checked {
        if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
            if input.checked() != checked {
                input.click();
            }
        }
    } else {
        let constructor = if element.dyn_ref::<HtmlInputElement>().is_some() {
            "HTMLInputElement"
        } else if element.dyn_ref::<HtmlTextAreaElement>().is_some() {
            "HTMLTextAreaElement"
        } else {
            "HTMLSelectElement"
        };
        let ctor = js_sys::Reflect::get(&js_sys::global(), &constructor.into())?;
        let proto = js_sys::Reflect::get(&ctor, &"prototype".into())?;
        let descriptor =
            js_sys::Object::get_own_property_descriptor(proto.unchecked_ref(), &"value".into());
        let setter =
            js_sys::Reflect::get(&descriptor, &"set".into())?.dyn_into::<js_sys::Function>()?;
        setter.call1(element.as_ref(), &draft.value.clone().into())?;
    }
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    for name in ["input", "change"] {
        element.dispatch_event(&web_sys::Event::new_with_event_init_dict(name, &init)?)?;
    }
    Ok(())
}

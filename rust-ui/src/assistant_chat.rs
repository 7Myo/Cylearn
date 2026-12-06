use super::{
    assistant::{failure, object},
    catalog::listen,
    element, invoke, Listener,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlInputElement, HtmlTextAreaElement};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Selection {
    session_id: Option<i64>,
    information: bool,
    notes: bool,
    selected_text: String,
}
#[derive(serde::Deserialize)]
struct Preview {
    id: u64,
    provider: String,
    model: String,
    mode: String,
    text: String,
}

#[wasm_bindgen]
pub struct AssistantChat {
    root: Element,
    alive: Rc<Cell<bool>>,
    listeners: Rc<RefCell<Vec<(String, Listener)>>>,
}

#[wasm_bindgen]
impl AssistantChat {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element, english: bool, session_id: i64) -> Result<AssistantChat, JsValue> {
        let drawer = element(&root, "details", "assistant-drawer pane", "")?;
        element(
            &drawer,
            "summary",
            "",
            if english {
                "Assistant · advice"
            } else {
                "Assistant · conseils"
            },
        )?;
        let body = element(&drawer, "div", "assistant-body", "")?;
        element(
            &body,
            "p",
            "",
            if english {
                "Configure the optional assistant in Settings. API requests may be charged. Only the preview you confirm is sent. No terminal execution."
            } else {
                "Configure l’assistant facultatif dans Réglages. Les requêtes API peuvent être facturées. Seul l’aperçu confirmé est envoyé. Aucune exécution dans les terminaux."
            },
        )?;
        let label = element(&body, "label", "field", "Question")?;
        let question: HtmlTextAreaElement =
            element(&label, "textarea", "assistant-question", "")?.dyn_into()?;
        question.set_max_length(12000);
        let label = element(
            &body,
            "label",
            "check",
            if english {
                "Include session title, target and objective"
            } else {
                "Joindre le titre, la cible et l’objectif de la session"
            },
        )?;
        let information: HtmlInputElement =
            element(&label, "input", "assistant-include-info", "")?.dyn_into()?;
        information.set_type("checkbox");
        let label = element(
            &body,
            "label",
            "check",
            if english {
                "Include saved session notes"
            } else {
                "Joindre les notes enregistrées de la session"
            },
        )?;
        let notes: HtmlInputElement =
            element(&label, "input", "assistant-include-notes", "")?.dyn_into()?;
        notes.set_type("checkbox");
        let label = element(
            &body,
            "label",
            "field",
            if english {
                "Optional text to share manually"
            } else {
                "Texte à joindre manuellement, facultatif"
            },
        )?;
        let selected: HtmlTextAreaElement =
            element(&label, "textarea", "assistant-selected-text", "")?.dyn_into()?;
        selected.set_max_length(16000);
        let prepare = element(
            &body,
            "button",
            "secondary assistant-prepare",
            if english {
                "Preview selected context"
            } else {
                "Prévisualiser le contexte sélectionné"
            },
        )?;
        let status = element(&body, "p", "assistant-chat-status", "")?;
        status.set_attribute("role", "status")?;
        let preview = element(&body, "pre", "tool-example assistant-context-preview", "")?;
        let send = element(
            &body,
            "button",
            "primary assistant-send",
            if english {
                "Confirm and send this preview"
            } else {
                "Confirmer et envoyer cet aperçu"
            },
        )?;
        send.set_attribute("disabled", "")?;
        let reply = element(&body, "pre", "tool-example assistant-reply", "")?;
        reply.set_attribute("aria-live", "polite")?;
        let alive = Rc::new(Cell::new(true));
        let busy = Rc::new(Cell::new(false));
        let generation = Rc::new(Cell::new(0_u64));
        let preview_id = Rc::new(Cell::new(None::<u64>));
        let listeners = Rc::new(RefCell::new(Vec::new()));
        for node in [
            question.clone().unchecked_into::<Element>(),
            information.clone().unchecked_into(),
            notes.clone().unchecked_into(),
            selected.clone().unchecked_into(),
        ] {
            let g = generation.clone();
            let id = preview_id.clone();
            let button = send.clone();
            let area = preview.clone();
            listen(
                &node,
                "input",
                Closure::new(move |_| {
                    g.set(g.get().wrapping_add(1));
                    id.set(None);
                    let _ = button.set_attribute("disabled", "");
                    area.set_text_content(None);
                }),
                &listeners,
            )?;
        }
        let live = alive.clone();
        let working = busy.clone();
        let g = generation.clone();
        let id = preview_id.clone();
        let send_copy = send.clone();
        let s = status.clone();
        listen(
            &prepare,
            "click",
            Closure::new(move |_| {
                if working.replace(true) {
                    return;
                }
                id.set(None);
                let _ = send_copy.set_attribute("disabled", "");
                preview.set_text_content(None);
                reply.set_text_content(None);
                let selection = Selection {
                    session_id: if session_id > 0 {
                        Some(session_id)
                    } else {
                        None
                    },
                    information: information.checked(),
                    notes: notes.checked(),
                    selected_text: selected.value(),
                };
                let selection = match serde_wasm_bindgen::to_value(&selection) {
                    Ok(value) => value,
                    Err(error) => {
                        working.set(false);
                        failure(&s, error.into(), english);
                        return;
                    }
                };
                let payload = object(&[
                    ("question", question.value().into()),
                    ("selection", selection),
                ]);
                let live = live.clone();
                let working = working.clone();
                let current = g.get();
                let g = g.clone();
                let id = id.clone();
                let send = send_copy.clone();
                let status = s.clone();
                let preview = preview.clone();
                spawn_local(async move {
                    let result = async {
                        let value = JsFuture::from(invoke("assistant_prepare", payload)).await?;
                        serde_wasm_bindgen::from_value::<Preview>(value).map_err(JsValue::from)
                    }
                    .await;
                    working.set(false);
                    if !live.get() {
                        return;
                    }
                    if g.get() != current {
                        status.set_text_content(Some(if english {
                            "Text changed. Prepare another preview."
                        } else {
                            "Texte modifié. Prépare un nouvel aperçu."
                        }));
                        return;
                    }
                    match result {
                        Ok(value) => {
                            id.set(Some(value.id));
                            preview.set_text_content(Some(&format!(
                                "{} · {} · {}\n\n{}",
                                value.provider, value.model, value.mode, value.text
                            )));
                            let _ = send.remove_attribute("disabled");
                            status.set_text_content(Some(if english {
                                "Local preview only. Nothing sent yet."
                            } else {
                                "Aperçu local uniquement. Rien n’a encore été envoyé."
                            }));
                        }
                        Err(error) => failure(&status, error, english),
                    }
                });
            }),
            &listeners,
        )?;
        let live = alive.clone();
        let status_copy = status;
        let button = send.clone();
        listen(
            &send,
            "click",
            Closure::new(move |_| {
                let Some(id) = preview_id.get() else {
                    return;
                };
                if busy.replace(true) {
                    return;
                }
                preview_id.set(None);
                let _ = button.set_attribute("disabled", "");
                status_copy.set_text_content(Some(if english {
                    "Sending the confirmed preview…"
                } else {
                    "Envoi de l’aperçu confirmé…"
                }));
                let payload = object(&[
                    ("id", JsValue::from_f64(id as f64)),
                    ("confirmed", true.into()),
                ]);
                let live = live.clone();
                let busy = busy.clone();
                let status = status_copy.clone();
                let reply = body.query_selector(".assistant-reply").ok().flatten();
                spawn_local(async move {
                    let result = JsFuture::from(invoke("assistant_send", payload)).await;
                    busy.set(false);
                    if !live.get() {
                        return;
                    }
                    match result {
                        Ok(value) => {
                            if let Some(reply) = reply {
                                reply.set_text_content(value.as_string().as_deref());
                            }
                            status.set_text_content(Some(if english {
                                "Advisory response received. No command executed."
                            } else {
                                "Réponse de conseil reçue. Aucune commande exécutée."
                            }));
                        }
                        Err(error) => failure(&status, error, english),
                    }
                });
            }),
            &listeners,
        )?;
        Ok(AssistantChat {
            root,
            alive,
            listeners,
        })
    }
}
impl Drop for AssistantChat {
    fn drop(&mut self) {
        self.alive.set(false);
        for (event, (node, handler)) in self.listeners.borrow().iter() {
            let _ =
                node.remove_event_listener_with_callback(event, handler.as_ref().unchecked_ref());
        }
        self.root.set_text_content(None);
    }
}

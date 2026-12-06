use super::{catalog::listen, element, invoke, Listener};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlInputElement, HtmlSelectElement};

#[derive(serde::Serialize, serde::Deserialize)]
struct Settings {
    enabled: bool,
    provider: String,
    model: String,
    mode: String,
}

pub(super) fn object(values: &[(&str, JsValue)]) -> JsValue {
    let args = js_sys::Object::new();
    for (name, value) in values {
        let _ = js_sys::Reflect::set(&args, &(*name).into(), value);
    }
    args.into()
}

pub(super) fn failure(status: &Element, error: JsValue, english: bool) {
    let code = error.as_string().unwrap_or_default();
    let (fr, en) = match code.as_str() {
        "assistantDisabled" => (
            "Active l’assistant dans Réglages.",
            "Enable the assistant in Settings.",
        ),
        "assistantKeyMissing" => (
            "Ajoute la clé API du fournisseur dans Réglages.",
            "Add the provider API key in Settings.",
        ),
        "invalidAssistantSettings" => (
            "Vérifie le fournisseur, le modèle et le mode.",
            "Check the provider, model and mode.",
        ),
        "assistantPreviewExpired" => (
            "Aperçu expiré ou réglages modifiés. Prépare un nouvel aperçu.",
            "Preview expired or settings changed. Prepare a new preview.",
        ),
        "assistantRateLimited" => (
            "Limite du fournisseur atteinte. Réessaie plus tard.",
            "Provider rate limit reached. Try again later.",
        ),
        "assistantAuthenticationFailed" => (
            "Clé refusée par le fournisseur. Vérifie-la dans Réglages.",
            "Provider rejected the key. Check it in Settings.",
        ),
        "assistantModelOrRequestRejected" => (
            "Requête refusée. Vérifie le modèle et tes droits d’accès.",
            "Request rejected. Check the model and your access.",
        ),
        "assistantNetworkUnavailable" => (
            "Connexion indisponible. Aucun nouvel essai automatique.",
            "Connection unavailable. No automatic retry.",
        ),
        "assistantInvalidResponse" => (
            "Réponse du fournisseur invalide ou trop volumineuse.",
            "Invalid or oversized provider response.",
        ),
        "invalidApiKey" => (
            "Clé API invalide. Vérifie son format.",
            "Invalid API key. Check its format.",
        ),
        "invalidAssistantContext" | "assistantContextTooLarge" => (
            "Question ou contexte invalide ou trop volumineux.",
            "Invalid or oversized question or context.",
        ),
        _ if code.starts_with("vault") => (
            "Coffre système indisponible. Aucune clé enregistrée en clair.",
            "System vault unavailable. No plaintext key storage.",
        ),
        _ => (
            "Assistant indisponible. Prépare un nouvel aperçu avant de réessayer.",
            "Assistant unavailable. Prepare a new preview before retrying.",
        ),
    };
    status.set_text_content(Some(if english { en } else { fr }));
}

#[wasm_bindgen]
pub struct AssistantSettings {
    root: Element,
    alive: Rc<Cell<bool>>,
    listeners: Rc<RefCell<Vec<(String, Listener)>>>,
}

#[wasm_bindgen]
impl AssistantSettings {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element, english: bool) -> Result<AssistantSettings, JsValue> {
        root.set_class_name("about pane assistant-settings");
        element(
            &root,
            "h2",
            "",
            if english {
                "Advisory assistant"
            } else {
                "Assistant de conseil"
            },
        )?;
        element(
            &root,
            "p",
            "",
            if english {
                "Optional. No terminal execution. Your provider may charge for API requests. Each send requires a selected-context preview and confirmation."
            } else {
                "Facultatif. Aucune exécution dans les terminaux. Les requêtes API peuvent être facturées par le fournisseur. Chaque envoi exige un aperçu du contexte sélectionné et une confirmation."
            },
        )?;
        let label = element(
            &root,
            "label",
            "check",
            if english {
                "Enable the assistant"
            } else {
                "Activer l’assistant"
            },
        )?;
        let enabled: HtmlInputElement =
            element(&label, "input", "assistant-enabled", "")?.dyn_into()?;
        enabled.set_type("checkbox");
        let label = element(
            &root,
            "label",
            "field",
            if english { "Provider" } else { "Fournisseur" },
        )?;
        let provider: HtmlSelectElement =
            element(&label, "select", "assistant-provider", "")?.dyn_into()?;
        for (value, name) in [("openai", "OpenAI"), ("anthropic", "Anthropic")] {
            element(&provider, "option", "", name)?.set_attribute("value", value)?;
        }
        let label = element(
            &root,
            "label",
            "field",
            if english {
                "Model ID from your provider"
            } else {
                "Identifiant du modèle chez ton fournisseur"
            },
        )?;
        let model: HtmlInputElement =
            element(&label, "input", "assistant-model", "")?.dyn_into()?;
        model.set_max_length(100);
        let label = element(&root, "label", "field", "Mode")?;
        let mode: HtmlSelectElement =
            element(&label, "select", "assistant-mode", "")?.dyn_into()?;
        for (value, name) in [
            ("direct", "Direct"),
            (
                "pedagogue",
                if english {
                    "Progressive hints"
                } else {
                    "Pédagogue"
                },
            ),
        ] {
            element(&mode, "option", "", name)?.set_attribute("value", value)?;
        }
        let save = element(
            &root,
            "button",
            "secondary assistant-save",
            if english {
                "Save assistant settings"
            } else {
                "Enregistrer les réglages IA"
            },
        )?;
        let label = element(
            &root,
            "label",
            "field",
            if english {
                "API key — system vault"
            } else {
                "Clé API — coffre système"
            },
        )?;
        let key: HtmlInputElement = element(&label, "input", "assistant-key", "")?.dyn_into()?;
        key.set_type("password");
        key.set_autocomplete("new-password");
        key.set_max_length(2048);
        let actions = element(&root, "div", "platforms", "")?;
        let key_save = element(
            &actions,
            "button",
            "secondary assistant-key-save",
            if english {
                "Save key"
            } else {
                "Enregistrer la clé"
            },
        )?;
        let key_delete = element(
            &actions,
            "button",
            "secondary assistant-key-delete",
            if english {
                "Remove key"
            } else {
                "Supprimer la clé"
            },
        )?;
        let status = element(
            &root,
            "p",
            "assistant-settings-status",
            if english {
                "Loading…"
            } else {
                "Chargement…"
            },
        )?;
        status.set_attribute("role", "status")?;
        let alive = Rc::new(Cell::new(true));
        let busy = Rc::new(Cell::new(true));
        let listeners = Rc::new(RefCell::new(Vec::new()));
        let live = alive.clone();
        let working = busy.clone();
        let e = enabled.clone();
        let p = provider.clone();
        let m = model.clone();
        let mo = mode.clone();
        let s = status.clone();
        spawn_local(async move {
            let result = async {
                let value =
                    JsFuture::from(invoke("assistant_settings_read", JsValue::NULL)).await?;
                serde_wasm_bindgen::from_value::<Settings>(value).map_err(JsValue::from)
            }
            .await;
            working.set(false);
            if !live.get() {
                return;
            }
            match result {
                Ok(settings) => {
                    e.set_checked(settings.enabled);
                    p.set_value(&settings.provider);
                    m.set_value(&settings.model);
                    mo.set_value(&settings.mode);
                    s.set_text_content(Some(if english {
                        "Settings loaded. Keys are never displayed."
                    } else {
                        "Réglages chargés. Les clés ne sont jamais affichées."
                    }));
                }
                Err(error) => failure(&s, error, english),
            }
        });
        let live = alive.clone();
        let working = busy.clone();
        let e = enabled.clone();
        let p = provider.clone();
        let m = model;
        let mo = mode;
        let s = status.clone();
        listen(
            &save,
            "click",
            Closure::new(move |_| {
                if working.replace(true) {
                    return;
                }
                let settings = Settings {
                    enabled: e.checked(),
                    provider: p.value(),
                    model: m.value(),
                    mode: mo.value(),
                };
                let payload = match serde_wasm_bindgen::to_value(&settings) {
                    Ok(value) => object(&[("settings", value)]),
                    Err(error) => {
                        working.set(false);
                        failure(&s, error.into(), english);
                        return;
                    }
                };
                let working = working.clone();
                let live = live.clone();
                let s = s.clone();
                spawn_local(async move {
                    let result = JsFuture::from(invoke("assistant_settings_save", payload)).await;
                    working.set(false);
                    if !live.get() {
                        return;
                    }
                    match result {
                        Ok(_) => s.set_text_content(Some(if english {
                            "Assistant settings saved."
                        } else {
                            "Réglages IA enregistrés."
                        })),
                        Err(error) => failure(&s, error, english),
                    }
                });
            }),
            &listeners,
        )?;
        let confirmed = Rc::new(Cell::new(false));
        let confirm = confirmed.clone();
        let delete = key_delete.clone();
        listen(
            &provider.clone(),
            "change",
            Closure::new(move |_| {
                confirm.set(false);
                delete.set_text_content(Some(if english {
                    "Remove key"
                } else {
                    "Supprimer la clé"
                }));
            }),
            &listeners,
        )?;
        for (button, command) in [
            (&key_save, "assistant_key_save"),
            (&key_delete, "assistant_key_delete"),
        ] {
            let live = alive.clone();
            let working = busy.clone();
            let p = provider.clone();
            let k = key.clone();
            let s = status.clone();
            let confirm = confirmed.clone();
            let b = button.clone();
            listen(
                button,
                "click",
                Closure::new(move |_| {
                    if working.get() {
                        return;
                    }
                    if command == "assistant_key_delete" && !confirm.replace(true) {
                        b.set_text_content(Some(if english {
                            "Confirm key removal"
                        } else {
                            "Confirmer la suppression"
                        }));
                        return;
                    }
                    confirm.set(false);
                    if command == "assistant_key_delete" {
                        b.set_text_content(Some(if english {
                            "Remove key"
                        } else {
                            "Supprimer la clé"
                        }));
                    }
                    working.set(true);
                    let payload = if command == "assistant_key_save" {
                        object(&[("provider", p.value().into()), ("key", k.value().into())])
                    } else {
                        object(&[("provider", p.value().into())])
                    };
                    k.set_value("");
                    let live = live.clone();
                    let working = working.clone();
                    let s = s.clone();
                    spawn_local(async move {
                        let result = JsFuture::from(invoke(command, payload)).await;
                        working.set(false);
                        if !live.get() {
                            return;
                        }
                        match result {
                            Ok(_) => s.set_text_content(Some(if english {
                                "Vault updated."
                            } else {
                                "Coffre mis à jour."
                            })),
                            Err(error) => failure(&s, error, english),
                        }
                    });
                }),
                &listeners,
            )?;
        }
        Ok(AssistantSettings {
            root,
            alive,
            listeners,
        })
    }
}

impl Drop for AssistantSettings {
    fn drop(&mut self) {
        self.alive.set(false);
        for (event, (node, handler)) in self.listeners.borrow().iter() {
            let _ =
                node.remove_event_listener_with_callback(event, handler.as_ref().unchecked_ref());
        }
        if let Ok(Some(key)) = self.root.query_selector(".assistant-key") {
            if let Ok(key) = key.dyn_into::<HtmlInputElement>() {
                key.set_value("");
            }
        }
        self.root.set_text_content(None);
    }
}

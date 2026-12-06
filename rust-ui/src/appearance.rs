use super::{assistant::object, catalog::listen, element, invoke, Listener};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlInputElement, HtmlSelectElement};
#[path = "../../shared/appearance.rs"]
mod model;
use model::Appearance;
thread_local! {
    static CURRENT: RefCell<Appearance> = RefCell::new(Appearance::default());
    static PENDING: RefCell<Option<Appearance>> = const { RefCell::new(None) };
    static READY: Cell<bool> = const {Cell::new(false)};
    static LAST_ERROR: Cell<bool> = const {Cell::new(false)};
    static SAVING: Cell<bool> = const {Cell::new(false)};
    static GENERATION: Cell<u32> = const {Cell::new(0)};
}
fn apply(settings: &Appearance) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("windowMissing")?;
    let root = window
        .document()
        .and_then(|d| d.document_element())
        .ok_or("documentMissing")?;
    let light = settings.mode == "light"
        || (settings.mode == "system"
            && !window
                .match_media("(prefers-color-scheme: dark)")?
                .is_some_and(|m| m.matches()));
    let style = root.clone().dyn_into::<web_sys::HtmlElement>()?.style();
    let names = Appearance {
        preset: "custom".into(),
        text_size: "large".into(),
        ..Appearance::default()
    }
    .variables(false);
    for name in names.keys() {
        style.remove_property(name)?;
    }
    for (name, value) in settings.variables(light) {
        style.set_property(&name, &value)?;
    }
    if let Some(document) = window.document() {
        for p in model::presets() {
            if let Some(preview) = document.query_selector(&format!(
                ".theme-card[data-preset={}] .theme-card__preview",
                p.id
            ))? {
                let palette = if light { p.light } else { p.dark };
                let style = preview.dyn_into::<web_sys::HtmlElement>()?.style();
                style.set_property("--preview-canvas", &palette.canvas)?;
                style.set_property("--preview-primary", &palette.primary)?;
                style.set_property("--preview-secondary", &palette.secondary)?;
            }
        }
    }
    root.set_attribute("data-theme", if light { "light" } else { "dark" })?;
    root.set_attribute("data-app-theme", &settings.preset)?;
    CURRENT.with(|s| *s.borrow_mut() = settings.clone());
    READY.with(|s| s.set(true));
    Ok(())
}

pub async fn flush() -> Result<(), JsValue> {
    if !READY.with(Cell::get) {
        return Ok(());
    }
    GENERATION.with(|g| g.set(g.get().wrapping_add(1)));
    persist(CURRENT.with(|s| s.borrow().clone()));
    for _ in 0..100 {
        if !SAVING.with(Cell::get) {
            return if LAST_ERROR.with(Cell::get) {
                Err("storageUnavailable".into())
            } else {
                Ok(())
            };
        }
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            if let Some(window) = web_sys::window() {
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 50);
            }
        });
        JsFuture::from(promise).await?;
    }
    Err("appearanceSavePending".into())
}
fn persist(settings: Appearance) {
    PENDING.with(|p| *p.borrow_mut() = Some(settings));
    if SAVING.with(|s| s.replace(true)) {
        return;
    }
    spawn_local(async {
        loop {
            let next = PENDING.with(|p| p.borrow_mut().take());
            let Some(settings) = next else {
                SAVING.with(|s| s.set(false));
                break;
            };
            let result =
                serde_wasm_bindgen::to_value(&settings).map(|s| object(&[("settings", s)]));
            let result = match result {
                Ok(args) => JsFuture::from(invoke("appearance_save", args)).await,
                Err(e) => Err(e.into()),
            };
            LAST_ERROR.with(|s| s.set(result.is_err()));
            if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                if let Ok(Some(status)) = document.query_selector(".appearance-status") {
                    status.set_text_content(Some(if result.is_ok() {
                        "Apparence enregistrée."
                    } else {
                        "Enregistrement impossible. Réessaie avant de fermer."
                    }));
                    let _ = status
                        .set_attribute("data-saved", if result.is_ok() { "true" } else { "false" });
                }
            }
        }
    });
}
fn changed(settings: Appearance, status: &Element) {
    if !settings.valid() {
        status.set_text_content(Some("Couleur ou valeur invalide."));
        return;
    }
    let _ = apply(&settings);
    status.set_text_content(Some("Aperçu · enregistrement…"));
    let _ = status.set_attribute("data-saved", "false");
    let generation = GENERATION.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    let callback = Closure::once_into_js(move || {
        if GENERATION.with(|g| g.get()) == generation {
            persist(settings)
        }
    });
    if let Some(w) = web_sys::window() {
        let _ =
            w.set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), 300);
    }
}
#[wasm_bindgen]
pub struct AppearanceController {
    media: web_sys::MediaQueryList,
    handler: Closure<dyn FnMut(web_sys::Event)>,
}
#[wasm_bindgen]
impl AppearanceController {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Self, JsValue> {
        let media = web_sys::window()
            .ok_or("windowMissing")?
            .match_media("(prefers-color-scheme: dark)")?
            .ok_or("mediaMissing")?;
        let handler = Closure::new(move |_| {
            CURRENT.with(|s| {
                let settings = s.borrow().clone();
                if settings.mode == "system" {
                    let _ = apply(&settings);
                }
            });
        });
        media.add_event_listener_with_callback("change", handler.as_ref().unchecked_ref())?;
        spawn_local(async {
            if let Ok(value) = JsFuture::from(invoke("appearance_read", JsValue::NULL)).await {
                if let Ok(settings) = serde_wasm_bindgen::from_value::<Appearance>(value) {
                    let _ = apply(&settings);
                }
            }
        });
        Ok(Self { media, handler })
    }
}
impl Drop for AppearanceController {
    fn drop(&mut self) {
        let _ = self
            .media
            .remove_event_listener_with_callback("change", self.handler.as_ref().unchecked_ref());
    }
}
#[wasm_bindgen]
pub struct AppearanceSettings {
    root: Element,
    listeners: Rc<RefCell<Vec<(String, Listener)>>>,
}
#[wasm_bindgen]
impl AppearanceSettings {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element) -> Result<Self, JsValue> {
        root.set_class_name("about pane appearance-settings");
        element(&root, "h2", "", "Apparence")?;
        element(&root,"p","","Choisis une palette ou personnalise les couleurs. L’aperçu est immédiat et les changements sont enregistrés automatiquement.")?;
        let listeners = Rc::new(RefCell::new(Vec::new()));
        let state = CURRENT.with(|s| s.borrow().clone());
        let status = element(&root, "p", "appearance-status", "")?;
        status.set_attribute("role", "status")?;
        let mode = element(
            &element(&root, "label", "field", "Mode")?,
            "select",
            "appearance-mode",
            "",
        )?;
        for (id, label) in [
            ("dark", "Sombre"),
            ("light", "Clair"),
            ("system", "Système"),
        ] {
            element(&mode, "option", "", label)?.set_attribute("value", id)?;
        }
        mode.clone()
            .dyn_into::<HtmlSelectElement>()?
            .set_value(&state.mode);
        let s = status.clone();
        let m = mode.clone();
        listen(
            &mode,
            "change",
            Closure::new(move |_| {
                if let Ok(m) = m.clone().dyn_into::<HtmlSelectElement>() {
                    let mut a = CURRENT.with(|a| a.borrow().clone());
                    a.mode = m.value();
                    changed(a, &s);
                }
            }),
            &listeners,
        )?;
        let gallery = element(&root, "div", "theme-gallery", "")?;
        for preset in model::presets() {
            let card = element(&gallery, "button", "theme-card", "")?;
            card.set_attribute("type", "button")?;
            card.set_attribute("data-preset", &preset.id)?;
            card.set_attribute(
                "aria-pressed",
                if state.preset == preset.id {
                    "true"
                } else {
                    "false"
                },
            )?;
            let preview = element(&card, "span", "theme-card__preview", "")?;
            let style = preview.clone().dyn_into::<web_sys::HtmlElement>()?.style();
            style.set_property("--preview-canvas", &preset.dark.canvas)?;
            style.set_property("--preview-primary", &preset.dark.primary)?;
            style.set_property("--preview-secondary", &preset.dark.secondary)?;
            element(&preview, "span", "theme-card__side", "")?;
            let stage = element(&preview, "span", "theme-card__stage", "")?;
            element(&stage, "span", "theme-card__line", "")?;
            element(&stage, "span", "theme-card__accent", "")?;
            element(&card, "span", "", &preset.name)?;
            let s = status.clone();
            let r = root.clone();
            let id = preset.id;
            listen(
                &card,
                "click",
                Closure::new(move |_| {
                    let mut a = CURRENT.with(|a| a.borrow().clone());
                    a.preset = id.clone();
                    changed(a, &s);
                    mark(&r, &id);
                }),
                &listeners,
            )?;
        }
        let custom = element(&root, "details", "theme-custom", "")?;
        element(&custom, "summary", "", "Personnaliser")?;
        for (name, label, value) in [
            ("primary", "Couleur principale", state.primary.as_str()),
            ("secondary", "Couleur secondaire", state.secondary.as_str()),
            ("tint", "Teinte de fond", state.tint.as_str()),
        ] {
            let input = element(
                &element(&custom, "label", "field", label)?,
                "input",
                &format!("appearance-{name}"),
                "",
            )?;
            input.set_attribute("type", "color")?;
            input
                .clone()
                .dyn_into::<HtmlInputElement>()?
                .set_value(value);
            let i = input.clone();
            let s = status.clone();
            let r = root.clone();
            listen(
                &input,
                "input",
                Closure::new(move |_| {
                    if let Ok(i) = i.clone().dyn_into::<HtmlInputElement>() {
                        let mut a = CURRENT.with(|a| a.borrow().clone());
                        match name {
                            "primary" => a.primary = i.value(),
                            "secondary" => a.secondary = i.value(),
                            _ => a.tint = i.value(),
                        };
                        a.preset = "custom".into();
                        changed(a, &s);
                        mark(&r, "custom");
                    }
                }),
                &listeners,
            )?;
        }
        for (name, label, value) in [
            ("glass", "Verre", state.glass),
            ("radius", "Arrondis", state.radius),
        ] {
            let input = element(
                &element(&custom, "label", "field", label)?,
                "input",
                &format!("appearance-{name}"),
                "",
            )?;
            input.set_attribute("type", "range")?;
            input.set_attribute("min", "0")?;
            input.set_attribute("max", "100")?;
            input
                .clone()
                .dyn_into::<HtmlInputElement>()?
                .set_value(&value.to_string());
            let i = input.clone();
            let s = status.clone();
            let r = root.clone();
            listen(
                &input,
                "input",
                Closure::new(move |_| {
                    if let Ok(i) = i.clone().dyn_into::<HtmlInputElement>() {
                        let mut a = CURRENT.with(|a| a.borrow().clone());
                        if let Ok(value) = i.value().parse() {
                            if name == "glass" {
                                a.glass = value
                            } else {
                                a.radius = value
                            }
                            a.preset = "custom".into();
                            changed(a, &s);
                            mark(&r, "custom");
                        }
                    }
                }),
                &listeners,
            )?;
        }
        let size = element(
            &element(&custom, "label", "field", "Taille du texte")?,
            "select",
            "appearance-text-size",
            "",
        )?;
        for (id, label) in [
            ("compact", "Compact"),
            ("normal", "Normal"),
            ("large", "Grand"),
        ] {
            element(&size, "option", "", label)?.set_attribute("value", id)?;
        }
        size.clone()
            .dyn_into::<HtmlSelectElement>()?
            .set_value(&state.text_size);
        let i = size.clone();
        let s = status.clone();
        let r = root.clone();
        listen(
            &size,
            "change",
            Closure::new(move |_| {
                if let Ok(i) = i.clone().dyn_into::<HtmlSelectElement>() {
                    let mut a = CURRENT.with(|a| a.borrow().clone());
                    a.text_size = i.value();
                    a.preset = "custom".into();
                    changed(a, &s);
                    mark(&r, "custom");
                }
            }),
            &listeners,
        )?;
        let base = element(&custom, "select", "appearance-base", "")?;
        base.set_attribute("aria-label", "Partir d’une palette")?;
        for p in model::presets() {
            element(&base, "option", "", &p.name)?.set_attribute("value", &p.id)?;
        }
        let from = element(
            &custom,
            "button",
            "secondary appearance-from-preset",
            "Partir de cette palette",
        )?;
        from.set_attribute("type", "button")?;
        let b = base;
        let s = status.clone();
        let r = root.clone();
        listen(
            &from,
            "click",
            Closure::new(move |_| {
                if let Ok(b) = b.clone().dyn_into::<HtmlSelectElement>() {
                    if let Some(p) = model::presets().into_iter().find(|p| p.id == b.value()) {
                        let mut a = CURRENT.with(|a| a.borrow().clone());
                        let p = if a.mode == "light" { p.light } else { p.dark };
                        a.primary = p.primary;
                        a.secondary = p.secondary;
                        a.tint = p.sky;
                        a.preset = "custom".into();
                        sync(&r, &a);
                        changed(a, &s);
                        mark(&r, "custom");
                    }
                }
            }),
            &listeners,
        )?;
        let reset = element(
            &custom,
            "button",
            "secondary appearance-reset",
            "Réinitialiser la personnalisation",
        )?;
        reset.set_attribute("type", "button")?;
        let s = status;
        let r = root.clone();
        listen(
            &reset,
            "click",
            Closure::new(move |_| {
                let mode = CURRENT.with(|a| a.borrow().mode.clone());
                let a = Appearance {
                    preset: "custom".into(),
                    mode,
                    ..Appearance::default()
                };
                sync(&r, &a);
                changed(a, &s);
                mark(&r, "custom");
            }),
            &listeners,
        )?;
        let _ = apply(&state);
        Ok(Self { root, listeners })
    }
}
fn mark(root: &Element, id: &str) {
    if let Ok(rows) = root.query_selector_all("[data-preset]") {
        for i in 0..rows.length() {
            if let Some(row) = rows.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                let _ = row.set_attribute(
                    "aria-pressed",
                    if row.get_attribute("data-preset").as_deref() == Some(id) {
                        "true"
                    } else {
                        "false"
                    },
                );
            }
        }
    }
}
fn sync(root: &Element, a: &Appearance) {
    for (name, value) in [
        ("primary", a.primary.clone()),
        ("secondary", a.secondary.clone()),
        ("tint", a.tint.clone()),
        ("glass", a.glass.to_string()),
        ("radius", a.radius.to_string()),
    ] {
        if let Ok(Some(i)) = root.query_selector(&format!(".appearance-{name}")) {
            if let Ok(i) = i.dyn_into::<HtmlInputElement>() {
                i.set_value(&value);
            }
        }
    }
    if let Ok(Some(i)) = root.query_selector(".appearance-text-size") {
        if let Ok(i) = i.dyn_into::<HtmlSelectElement>() {
            i.set_value(&a.text_size);
        }
    }
}
impl Drop for AppearanceSettings {
    fn drop(&mut self) {
        for (event, (node, handler)) in self.listeners.borrow().iter() {
            let _ =
                node.remove_event_listener_with_callback(event, handler.as_ref().unchecked_ref());
        }
        self.root.set_text_content(None);
    }
}

#[wasm_bindgen(js_name=flushAppearance)]
pub async fn flush_appearance() -> Result<(), JsValue> {
    flush().await
}

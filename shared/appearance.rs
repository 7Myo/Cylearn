use serde::{Deserialize, Serialize};
#[cfg(any(target_arch = "wasm32", test))]
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Appearance {
    pub preset: String,
    pub mode: String,
    pub primary: String,
    pub secondary: String,
    pub tint: String,
    pub glass: u8,
    pub radius: u8,
    pub text_size: String,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            preset: "graphite".into(),
            mode: "dark".into(),
            primary: "#7a5bd6".into(),
            secondary: "#1f8a9c".into(),
            tint: "#8a94a8".into(),
            glass: 50,
            radius: 50,
            text_size: "normal".into(),
        }
    }
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Palette {
    pub primary: String,
    pub secondary: String,
    pub canvas: String,
    pub glow: String,
    pub cool: String,
    pub sky: String,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub light: Palette,
    pub dark: Palette,
}
pub fn presets() -> Vec<Preset> {
    serde_json::from_str(include_str!("../src-tauri/resources/theme-presets.json"))
        .expect("embedded palettes")
}
pub fn hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}
impl Appearance {
    pub fn valid(&self) -> bool {
        (self.preset == "custom" || presets().iter().any(|p| p.id == self.preset))
            && matches!(self.mode.as_str(), "light" | "dark" | "system")
            && [&self.primary, &self.secondary, &self.tint]
                .iter()
                .all(|c| hex(c))
            && self.glass <= 100
            && self.radius <= 100
            && matches!(self.text_size.as_str(), "compact" | "normal" | "large")
    }
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn palette(&self, light: bool) -> Palette {
        if self.preset != "custom" {
            let p = presets()
                .into_iter()
                .find(|p| p.id == self.preset)
                .unwrap_or_else(|| presets().remove(0));
            return if light { p.light } else { p.dark };
        }
        Palette {
            primary: self.primary.clone(),
            secondary: self.secondary.clone(),
            canvas: mix(
                &self.tint,
                if light { "#ffffff" } else { "#000000" },
                if light { 0.84 } else { 0.88 },
            ),
            glow: self.primary.clone(),
            cool: self.secondary.clone(),
            sky: self.tint.clone(),
        }
    }
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn variables(&self, light: bool) -> BTreeMap<String, String> {
        let p = self.palette(light);
        let mut v = BTreeMap::new();
        for (k, value) in [
            ("--ember", p.primary.clone()),
            (
                "--ember-ink",
                mix(
                    &p.primary,
                    if light { "#000000" } else { "#ffffff" },
                    if light { 0.32 } else { 0.3 },
                ),
            ),
            ("--ember-soft", rgba(&p.primary, 0.14)),
            ("--lagoon", p.secondary.clone()),
            (
                "--lagoon-soft",
                rgba(&p.secondary, if light { 0.12 } else { 0.13 }),
            ),
            (
                "--selected",
                rgba(&p.secondary, if light { 0.12 } else { 0.16 }),
            ),
            ("--canvas", p.canvas.clone()),
            (
                "--canvas-2",
                mix(&p.canvas, if light { "#000000" } else { "#ffffff" }, 0.03),
            ),
            (
                "--horizon-glow",
                rgba(&p.glow, if light { 0.28 } else { 0.2 }),
            ),
            (
                "--horizon-cool",
                rgba(&p.cool, if light { 0.18 } else { 0.14 }),
            ),
            (
                "--horizon-sky",
                rgba(&p.sky, if light { 0.08 } else { 0.1 }),
            ),
            ("--accent", p.primary.clone()),
            (
                "--accent-text",
                mix(
                    &p.primary,
                    if light { "#000000" } else { "#ffffff" },
                    if light { 0.32 } else { 0.3 },
                ),
            ),
            (
                "--accent-ink",
                if luminance(&p.primary) > 0.179 {
                    "#101117".into()
                } else {
                    "#ffffff".into()
                },
            ),
        ] {
            v.insert(k.into(), value);
        }
        if self.preset == "custom" {
            let base = if light { "#ffffff" } else { "#1e232e" };
            for (name, start, scale) in [
                ("--glass-thin", 0.2, 0.0045),
                ("--glass-regular", 0.4, 0.0045),
                ("--glass-thick", 0.58, 0.0044),
            ] {
                v.insert(
                    name.into(),
                    rgba(
                        base,
                        ((start + scale * self.glass as f64).min(1.0) * 100.0).round() / 100.0,
                    ),
                );
            }
            for (name, start, scale) in [
                ("--r-window", 8.0, 0.24),
                ("--r-panel", 6.0, 0.2),
                ("--r-card", 4.0, 0.16),
                ("--r-control", 3.0, 0.12),
            ] {
                v.insert(
                    name.into(),
                    format!("{}px", (start + scale * self.radius as f64).round()),
                );
            }
            let scale: f64 = match self.text_size.as_str() {
                "large" => 15.0 / 14.0,
                "compact" => 13.0 / 14.0,
                _ => 1.0,
            };
            for (name, size) in [
                ("xs", 12.0),
                ("sm", 13.0),
                ("md", 14.0),
                ("lg", 16.0),
                ("xl", 20.0),
                ("2xl", 24.0),
                ("3xl", 34.0),
                ("4xl", 46.0),
            ] {
                v.insert(
                    format!("--fs-{name}"),
                    format!("{}px", (size * scale).round()),
                );
            }
        }
        v
    }
}
#[cfg(any(target_arch = "wasm32", test))]
fn rgb(s: &str) -> [u8; 3] {
    let n = u32::from_str_radix(&s[1..], 16).unwrap_or(0);
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}
#[cfg(any(target_arch = "wasm32", test))]
#[cfg(any(target_arch = "wasm32", test))]
fn rgba(s: &str, a: f64) -> String {
    let [r, g, b] = rgb(s);
    format!("rgba({r}, {g}, {b}, {a})")
}
#[cfg(any(target_arch = "wasm32", test))]
fn mix(a: &str, b: &str, t: f64) -> String {
    let a = rgb(a);
    let b = rgb(b);
    let c: [u8; 3] =
        std::array::from_fn(|i| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * t).round() as u8);
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
#[cfg(any(target_arch = "wasm32", test))]
fn luminance(c: &str) -> f64 {
    let c = rgb(c).map(|v| {
        let s = v as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    });
    c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722
}

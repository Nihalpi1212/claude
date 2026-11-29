//! Pigment: the Blur Gallery dialogs' Effects, Motion Effects and Noise sections (PORTS-B row 23, package B10).
//!
//! The effect rows are the commands' own notation keys (`photocraft_engine::gallery_fx_params`), so each is a
//! remembered row that `ui.dialog.set` reaches. [`arrange`] moves them after the blur's pins row, under Photoshop's
//! section headers, with Photoshop's labels: Effects (Light Bokeh, Bokeh Color, Light Range) for Field, Iris and
//! Tilt-Shift; Motion Effects (Strobe Strength, Strobe Flashes, Strobe Flash Duration) for Spin and Path; Noise for
//! all five. Size and Roughness take input only with the Grain type, as Photoshop greys them for Uniform and Gaussian.

use craft::ui::patterns::form_dialogs::{Param, ParamKind};
use craft::ui::runtime::env::{Label, UnitKind};
use serde_json::{Value, json};

#[cfg(test)]
mod tests;

/// The Blur Gallery commands with effect rows.
pub(crate) fn handles(command: &str) -> bool {
    photocraft_engine::gallery_fx_params::IDS.contains(&command)
}

/// Whether `command` has the Effects panel (Light Bokeh).
fn has_bokeh(command: &str) -> bool {
    matches!(command, "filter.blurGallery.tiltShift" | "filter.blurGallery.irisBlur" | "filter.blurGallery.fieldBlur")
}

/// The row keys after which the effect sections go: the blur's own canvas row (pins; Path Blur's paths and its
/// Centered Blur and Flash rows after them, package B11).
const ANCHORS: [&str; 4] = ["pins", "paths", "centered", "mode"];

/// One effect row: its key, its label and its unit.
struct Row {
    key: &'static str,
    label: Label,
    unit: Option<UnitKind>,
}

fn row(key: &'static str, label: &str, unit: Option<UnitKind>) -> Row {
    Row { key, label: Label::from(label.to_owned()), unit }
}

/// The sections `command` shows, in order: a heading and its rows.
fn sections(command: &str) -> Vec<(Label, Vec<Row>)> {
    let pct = Some(UnitKind::Percent);
    let mut out = Vec::new();
    if has_bokeh(command) {
        out.push((
            Label::from(tl!("Effects")),
            vec![
                row("bokehLight", tl!("Light Bokeh"), pct),
                row("bokehColor", tl!("Bokeh Color"), pct),
                row("lightRangeLow", tl!("Light Range Low"), None),
                row("lightRangeHigh", tl!("Light Range High"), None),
            ],
        ));
    } else {
        out.push((
            Label::from(tl!("Motion Effects")),
            vec![
                row("strobeStrength", tl!("Strobe Strength"), pct),
                row("strobeFlashes", tl!("Strobe Flashes"), None),
                row("strobeDuration", tl!("Strobe Flash Duration"), Some(UnitKind::Degrees)),
            ],
        ));
    }
    out.push((
        Label::from(tl!("Noise")),
        vec![
            row("noiseType", tl!("Type"), None),
            row("noiseAmount", tl!("Amount"), pct),
            row("noiseSize", tl!("Size"), None),
            row("noiseRoughness", tl!("Roughness"), pct),
            row("noiseColor", tl!("Color"), pct),
            row("noiseHighlights", tl!("Highlights"), pct),
            row("monochromatic", tl!("Monochromatic"), None),
            row("seed", tl!("Seed"), None),
        ],
    ));
    out
}

/// Moves the effect rows of a Blur Gallery `command` after its canvas row, under their section headings, relabelled
/// with Photoshop's words. Other commands' rows are left alone.
pub(crate) fn arrange(command: &str, params: &mut Vec<Param>) {
    if !handles(command) {
        return;
    }
    let mut moved = Vec::new();
    for (heading, rows) in sections(command) {
        let mut section = Vec::new();
        for r in rows {
            let Some(at) = params.iter().position(|p| p.key == r.key) else { continue };
            let mut p = params.remove(at);
            p.label = r.label;
            if let Some(unit) = r.unit {
                p = p.unit(unit);
            }
            if let ParamKind::Choice { options, .. } = &mut p.kind {
                for (id, label) in options.iter_mut() {
                    *label = Label::from(noise_type_label(id));
                }
            }
            if matches!(r.key, "noiseSize" | "noiseRoughness") {
                p = p.enabled_when("noiseType", "grain");
            }
            section.push(p);
        }
        if !section.is_empty() {
            moved.push(Param::section(heading));
            moved.extend(section);
        }
    }
    let at = params.iter().rposition(|p| ANCHORS.contains(&p.key.as_str())).map_or(params.len(), |i| i + 1);
    params.splice(at..at, moved);
}

/// The Noise type menu's entry for `id`.
fn noise_type_label(id: &str) -> String {
    match id {
        "uniform" => tl!("Uniform").to_string(),
        "gaussian" => tl!("Gaussian").to_string(),
        "grain" => tl!("Grain").to_string(),
        other => other.to_owned(),
    }
}

/// Preview proxies run at 1/`k` of the document: the grain's size is in document pixels, so it scales with them, as
/// the blur amounts do (`blur_pins::scale_for_proxy`).
pub(crate) fn scale_for_proxy(command: &str, params: &mut Value, k: u32) {
    if k <= 1 || !handles(command) {
        return;
    }
    if let Some(size) = params.get("noiseSize").and_then(Value::as_f64) {
        params["noiseSize"] = json!(size / f64::from(k));
    }
}

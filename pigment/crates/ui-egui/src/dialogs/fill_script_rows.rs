//! Pigment: the Fill dialog's Scripted Patterns rows (PORTS-B row 37, B18).
//!
//! Under Contents › Pattern, Photoshop's Script menu (None, Brick Fill, Cross Weave, Place Along
//! Path, Random Fill, Spiral, Symmetry Fill) and each script's options, ported from the
//! JavaScript Pigment's `SCRIPTS` field table (`lib/scripted-patterns.js`). The JavaScript app
//! asked for a script's options in a second dialog, as Photoshop does; the framework's form
//! dialog shows them in the Fill dialog itself, under the Script menu.
//!
//! - The rows every script shares (Pattern Scale, Spacing, Color and Brightness Randomness) show
//!   under Pattern and take input for the scripts that have them.
//! - Each script's own rows show while it is chosen. Options that several scripts have under
//!   different names or ranges (Scale Progression, the angle, Rotate Pattern) are one row per
//!   script, each with its own key.
//! - Place Along Path is greyed when the document has no path to follow; OK sends the path the
//!   Paths panel would use (the selected one, else the work path, else the layer's).
//! - OK sends no seed: `edit.fill` draws one and journals it, so every OK places new copies and a
//!   recorded Fill replays the same ones.

use craft::ui::patterns::form_dialogs::{DialogFields, Param, ParamKind};
use craft::ui::runtime::env::{Label, UnitKind};
use craft::ui::value_drag::SliderScale;
use photocraft_algo::scripted_patterns::{Script, Symmetry};
use serde_json::{Map, Value, json};

/// The Script menu's "None": the plain tiled pattern.
pub const NONE: &str = "none";

/// The dialog field of the Script menu.
pub const SCRIPT: &str = "script";

/// One option row: the dialog key, the `script` key it sends, the scripts that have it.
struct Row {
    key: &'static str,
    param: &'static str,
    scripts: &'static [Script],
}

const ALL: &[Script] = &Script::ALL;
const SCALED: &[Script] = &[Script::BrickFill, Script::CrossWeave, Script::PlaceAlongPath, Script::Spiral, Script::SymmetryFill];
const SPACED: &[Script] = &[Script::BrickFill, Script::CrossWeave, Script::PlaceAlongPath, Script::Spiral];

/// Every option row, in the dialog's order.
const ROWS: [Row; 21] = [
    Row { key: "scriptScale", param: "scale", scripts: SCALED },
    Row { key: "scriptSpacing", param: "spacing", scripts: SPACED },
    Row { key: "scriptOffset", param: "offset", scripts: &[Script::BrickFill] },
    Row { key: "scriptAlignment", param: "alignment", scripts: &[Script::PlaceAlongPath] },
    Row { key: "pathProgression", param: "progression", scripts: &[Script::PlaceAlongPath] },
    Row { key: "scriptDistance", param: "distance", scripts: &[Script::PlaceAlongPath] },
    Row { key: "pathAngle", param: "angle", scripts: &[Script::PlaceAlongPath] },
    Row { key: "scriptFit", param: "fit", scripts: &[Script::PlaceAlongPath] },
    Row { key: "scriptDensity", param: "density", scripts: &[Script::RandomFill] },
    Row { key: "scriptMinScale", param: "minScale", scripts: &[Script::RandomFill] },
    Row { key: "scriptMaxScale", param: "maxScale", scripts: &[Script::RandomFill] },
    Row { key: "randomRotate", param: "rotate", scripts: &[Script::RandomFill] },
    Row { key: "spiralAngle", param: "angle", scripts: &[Script::Spiral] },
    Row { key: "spiralProgression", param: "progression", scripts: &[Script::Spiral] },
    Row { key: "spiralRotate", param: "rotate", scripts: &[Script::Spiral] },
    Row { key: "scriptSymmetry", param: "symmetry", scripts: &[Script::SymmetryFill] },
    Row { key: "scriptTranslateX", param: "translateX", scripts: &[Script::SymmetryFill] },
    Row { key: "scriptTranslateY", param: "translateY", scripts: &[Script::SymmetryFill] },
    Row { key: "symmetryAngle", param: "angle", scripts: &[Script::SymmetryFill] },
    Row { key: "scriptColorRandom", param: "colorRandom", scripts: ALL },
    Row { key: "scriptBrightRandom", param: "brightRandom", scripts: ALL },
];

fn slider(min: f64, max: f64, default: f64) -> ParamKind {
    ParamKind::range(min, max, default, SliderScale::Linear)
}

/// The control, label and unit of the row `key`.
fn row_param(key: &str) -> Option<Param> {
    let (label, kind, unit) = match key {
        "scriptScale" => (tl!("Pattern Scale:"), slider(10.0, 1000.0, 100.0), Some(UnitKind::Percent)),
        "scriptSpacing" => (tl!("Spacing:"), slider(-200.0, 400.0, 0.0), Some(UnitKind::Pixels)),
        "scriptOffset" => (tl!("Offset between Rows:"), slider(0.0, 100.0, 50.0), Some(UnitKind::Percent)),
        "scriptAlignment" => {
            let options = vec![("along".to_string(), Label::from(tl!("Along the Path"))), ("alternate".to_string(), Label::from(tl!("Alternate Sides")))];
            (tl!("Alignment:"), ParamKind::choice(options, Some("along".into())), None)
        }
        "pathProgression" => (tl!("Scale Progression:"), slider(80.0, 120.0, 100.0), Some(UnitKind::Percent)),
        "scriptDistance" => (tl!("Distance from Path:"), slider(-400.0, 400.0, 0.0), Some(UnitKind::Pixels)),
        "pathAngle" => (tl!("Rotate Angle:"), slider(-180.0, 180.0, 0.0), Some(UnitKind::Degrees)),
        "scriptFit" => (tl!("Adjust Spacing to Fit"), ParamKind::bool(true), None),
        "scriptDensity" => (tl!("Density:"), slider(0.1, 10.0, 3.0), None),
        "scriptMinScale" => (tl!("Minimum Scale:"), slider(10.0, 1000.0, 50.0), Some(UnitKind::Percent)),
        "scriptMaxScale" => (tl!("Maximum Scale:"), slider(10.0, 1000.0, 150.0), Some(UnitKind::Percent)),
        "randomRotate" | "spiralRotate" => (tl!("Rotate Pattern"), ParamKind::bool(true), None),
        "spiralAngle" => (tl!("Starting Angle:"), slider(-180.0, 180.0, 0.0), Some(UnitKind::Degrees)),
        "spiralProgression" => (tl!("Scale Progression:"), slider(50.0, 200.0, 100.0), Some(UnitKind::Percent)),
        "scriptSymmetry" => {
            let options = Symmetry::ALL.iter().map(|s| (s.id().to_string(), Label::from(symmetry_label(*s)))).collect();
            (tl!("Symmetry Type:"), ParamKind::choice(options, Some(Symmetry::Rotate90.id().into())), None)
        }
        "scriptTranslateX" => (tl!("Pattern Translation X:"), slider(-100.0, 100.0, 0.0), Some(UnitKind::Percent)),
        "scriptTranslateY" => (tl!("Pattern Translation Y:"), slider(-100.0, 100.0, 0.0), Some(UnitKind::Percent)),
        "symmetryAngle" => (tl!("Pattern Rotate Angle:"), slider(-180.0, 180.0, 0.0), Some(UnitKind::Degrees)),
        "scriptColorRandom" => (tl!("Color Randomness:"), slider(0.0, 100.0, 0.0), Some(UnitKind::Percent)),
        "scriptBrightRandom" => (tl!("Brightness Randomness:"), slider(0.0, 100.0, 0.0), Some(UnitKind::Percent)),
        _ => return None,
    };
    let p = Param::new(key, label, kind);
    let p = if key == "scriptDensity" {
        p.decimals(1)
    } else if matches!(key, "scriptAlignment" | "scriptSymmetry" | "scriptFit" | "randomRotate" | "spiralRotate") {
        p
    } else {
        p.decimals(0)
    };
    Some(match unit {
        Some(u) => p.unit(u),
        None => p,
    })
}

fn script_label(s: Script) -> &'static str {
    match s {
        Script::BrickFill => tl!("Brick Fill"),
        Script::CrossWeave => tl!("Cross Weave"),
        Script::PlaceAlongPath => tl!("Place Along Path"),
        Script::RandomFill => tl!("Random Fill"),
        Script::Spiral => tl!("Spiral"),
        Script::SymmetryFill => tl!("Symmetry Fill"),
    }
}

fn symmetry_label(s: Symmetry) -> &'static str {
    match s {
        Symmetry::Translation => tl!("Translation"),
        Symmetry::Mirror => tl!("Mirror"),
        Symmetry::MirrorBoth => tl!("Mirror Both Ways"),
        Symmetry::Glide => tl!("Glide Reflection"),
        Symmetry::Rotate180 => tl!("2-fold Rotation"),
        Symmetry::Rotate120 => tl!("3-fold Rotation"),
        Symmetry::Rotate90 => tl!("4-fold Rotation"),
        Symmetry::Rotate60 => tl!("6-fold Rotation"),
        Symmetry::Kaleidoscope => tl!("4-fold Rotation with Mirrors"),
    }
}

/// The Script menu and every script's rows. `has_path`: whether Place Along Path has a path.
pub fn rows(has_path: bool) -> Vec<Param> {
    let mut options = vec![(NONE.to_string(), Label::from(tl!("None")))];
    options.extend(Script::ALL.iter().map(|s| (s.id().to_string(), Label::from(script_label(*s)))));
    let mut menu = Param::new(SCRIPT, tl!("Script:"), ParamKind::choice(options, Some(NONE.into()))).visible_when("contents", "pattern");
    if !has_path {
        menu = menu.disabled_options([Script::PlaceAlongPath.id()]);
    }
    let mut out = vec![menu];
    for row in &ROWS {
        let Some(p) = row_param(row.key) else { continue };
        let p = match row.scripts {
            // Shared rows show under Pattern and take input for the scripts that have them.
            [_, _, ..] => p.visible_when("contents", "pattern").enabled_when_in(SCRIPT, row.scripts.iter().map(|s| s.id())),
            [one] => p.visible_when(SCRIPT, one.id()),
            [] => p,
        };
        out.push(p);
    }
    out
}

/// Whether the active document has a path Place Along Path can follow: the Paths panel's (selected, else the work
/// path shown, else the active layer's), or the work path.
pub(crate) fn has_path(app: &crate::PhotocraftApp) -> bool {
    crate::tools::vector_ui::active_path_name(app).is_some() || app.session.active().is_some_and(|st| st.doc.work_path.is_some())
}

/// OK is held while the Script is Place Along Path and the document has no path (a remembered choice from a
/// document that had one): Photoshop greys it, and the fill would only fail.
pub(crate) fn check(app: &crate::PhotocraftApp, f: &DialogFields) -> Result<(), Label> {
    if f.text("contents") == Some("pattern") && f.text(SCRIPT) == Some(Script::PlaceAlongPath.id()) && !has_path(app) {
        return Err(Label::from(tl!("Place Along Path needs a path: draw one with the Pen tool or select one in the Paths panel")));
    }
    Ok(())
}

/// The Script menu's default (None) in Fill's defaults.
pub fn defaults(f: &mut DialogFields) {
    f.set(SCRIPT, NONE);
}

/// The `script` object of the dialog's fields, or `None` when Script is None (or unknown).
/// `path` is the path Place Along Path follows.
pub fn script(f: &DialogFields, path: Option<&str>) -> Option<Value> {
    let script = Script::from_id(f.text(SCRIPT)?)?;
    let mut o = Map::new();
    o.insert("id".into(), json!(script.id()));
    for row in ROWS.iter().filter(|r| r.scripts.contains(&script)) {
        let value = match f.get(row.key) {
            None => continue,
            Some(_) if matches!(row.param, "alignment" | "symmetry") => f.text(row.key).map(|t| json!(t)),
            Some(_) if matches!(row.param, "fit" | "rotate") => f.bool(row.key).map(|b| json!(b)),
            Some(_) => f.number(row.key).map(|n| json!(n)),
        };
        if let Some(v) = value {
            o.insert(row.param.into(), v);
        }
    }
    if script == Script::PlaceAlongPath
        && let Some(path) = path
    {
        o.insert("path".into(), json!(path));
    }
    Some(Value::Object(o))
}

#[cfg(test)]
pub(crate) mod testing {
    /// Every option row's dialog key.
    pub(crate) fn keys() -> Vec<&'static str> {
        super::ROWS.iter().map(|r| r.key).collect()
    }
}

#[cfg(test)]
mod tests;

//! Pigment (PORTS-B B6, row 13): the Type tools' "Paragraph Text Size" dialog. An ⌥-click (Alt-click) or ⌥-drag with
//! a Type or Type Mask tool asks for the paragraph box's Width and Height, in the type unit (Preferences › Units &
//! Rulers › Type), before making it: OK makes the box at the click (a drag: at its top-left corner) with the same
//! `type.create` a drag makes, Cancel makes nothing.
//!
//! The fields open with the drag's size; a click opens them with the JavaScript Pigment's default box, 200 × 100 px
//! (`type/editor.js boxSizeDialog`; the spec's "JS used the last size" is not what that code does).

use craft::ui::contract::Bind;
use craft::ui::dialog::DialogId;
use craft::ui::patterns::form_dialogs::{DialogFields, Param, ParamDialog, ParamResult};
use craft::ui::runtime::env::{Label, UnitKind};
use serde_json::{Value, json};

use crate::PhotocraftApp;
use crate::dialogs::params::{self, ParamFamily};

/// The dialog's key.
pub const KIND: &str = "paragraphTextSize";

/// The box a click asks for, in pixels (the JavaScript Pigment's default).
pub const CLICK_BOX_PX: [f64; 2] = [200.0, 100.0];

/// The largest box the dialog takes, in pixels (the JavaScript Pigment's limit).
const MAX_PX: f64 = 30_000.0;

fn owns(key: &str) -> bool {
    key == KIND
}

/// Pixels per unit of `kind` at `dpi`.
fn px_per_unit(kind: UnitKind, dpi: f64) -> f64 {
    match kind {
        UnitKind::Pixels => 1.0,
        UnitKind::Millimetres => dpi / 25.4,
        _ => dpi / 72.0,
    }
}

/// Opens the dialog for a Type tool press at `start` released at `end` (document units). Nothing without a document.
pub(crate) fn open(app: &mut PhotocraftApp, start: [f64; 2], end: [f64; 2]) -> Option<DialogId> {
    let dpi = f64::from(app.session.active()?.doc.resolution_dpi.max(1.0));
    let unit = crate::type_tool::doc_unit(app);
    let (w, h) = ((end[0] - start[0]).abs(), (end[1] - start[1]).abs());
    let dragged = crate::type_tool::makes_box(app, start, end);
    let (at, size) = if dragged { ([start[0].min(end[0]), start[1].min(end[1])], [w, h]) } else { (start, CLICK_BOX_PX) };
    let per = px_per_unit(unit.kind, dpi);
    let captured = json!({
        // The document activation that opened it: the point means something only there.
        "gen": app.session.active_generation(),
        "at": at,
        "pxPerUnit": per,
    });
    let (min, max) = (1.0 / per, MAX_PX / per);
    let row =
        |key: &str, label: Label, px: f64| Param::number(key, label, (px / per * 100.0).round() / 100.0, 1.0, 2).bounds(Some(min), Some(max)).unit(unit.kind);
    let rows = vec![row("width", Label::from(tl!("Width:")), size[0]), row("height", Label::from(tl!("Height:")), size[1])];
    Some(params::open_param_unsaved(app, KIND, DialogFields::new(), captured, move |fields: &mut DialogFields| {
        ParamDialog::command(KIND, tl!("Paragraph Text Size"), rows.clone()).values(Bind::bound(fields))
    }))
}

/// The box OK makes, `[x, y, width, height]` in pixels, from the captured point and the fields.
fn box_of(captured: &Value, fields: &DialogFields) -> Option<[f64; 4]> {
    let per = captured.get("pxPerUnit").and_then(Value::as_f64)?;
    let at = captured.get("at").and_then(Value::as_array)?;
    let (x, y) = (at.first()?.as_f64()?, at.get(1)?.as_f64()?);
    let (w, h) = (fields.number("width")? * per, fields.number("height")? * per);
    [x, y, w, h].iter().all(|v| v.is_finite()).then_some(())?;
    (w > 0.0 && h > 0.0 && w <= MAX_PX + 0.5 && h <= MAX_PX + 0.5).then_some([x, y, w, h])
}

/// Refuses OK after a switch to another document, and a size that is no box.
fn check(app: &mut PhotocraftApp, result: &ParamResult) -> Result<(), Label> {
    let captured = params::captured(app, &result.key);
    if captured.get("gen").and_then(Value::as_u64) != Some(app.session.active_generation()) {
        return Err(Label::from(tl!("The document changed. Click with the Type tool again.")));
    }
    if box_of(&captured, &result.fields).is_none() {
        return Err(Label::from(tl!("Enter a width and a height greater than zero.")));
    }
    Ok(())
}

/// OK: the paragraph box, made as a drag makes it.
fn run(app: &mut PhotocraftApp, ctx: &egui::Context, result: ParamResult) {
    let captured = params::captured(app, &result.key);
    if let Some(b) = box_of(&captured, &result.fields) {
        crate::type_tool::create_box(app, ctx, b);
    }
}

/// The dialog's result handler (`dialogs::params::PARAM_FAMILIES`).
pub(crate) const FAMILY: ParamFamily = ParamFamily { check: Some(check), ..ParamFamily::new(owns, run) };

#[cfg(test)]
#[path = "paragraph_size_ui_tests.rs"]
mod tests;

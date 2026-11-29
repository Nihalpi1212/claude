//! Pigment (B17): the Adjustment Brush tool (Photoshop 2025's; the JavaScript Pigment's
//! `lib/tools/adjustment-brush.js`). It paints an adjustment onto the image:
//! - the first stroke makes a new adjustment layer of the kind the options bar names, with a mask
//!   that hides everything (`layer.newAdjustmentLayer.<kind>` then `layer.layerMask.hideAll`), and
//!   paints that mask white along the stroke;
//! - while the active layer is an adjustment layer of that kind with a mask, a stroke paints its mask;
//! - Subtract (or ⌥ held at the press) paints the mask black; with no such layer it is refused, as the
//!   JavaScript app refused it;
//! - the layer's creation and its first stroke share one History state (`"coalesce"`), labelled as
//!   the creation is;
//! - Properties opens after the first stroke, for the adjustment's settings.
//!
//! The stroke is the Brush's own `paint.stroke` (live preview and commit), with `"target": "mask"`
//! and an explicit `"color"`, so the swatches never change. An active selection still limits the
//! paint: a new adjustment layer takes the selection as its mask and drops it, so the brush loads
//! it back (`select.loadSelection` from the mask) before hiding the mask, in the same state.

use craft::behavior::PointerButton;
use craft::ui::canvas::ToolPointer;
use craft::ui::choice::Segmented;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::Divider;
use craft::ui::form::Field;
use craft::ui::pickers::Select;
use craft::ui::text::RangeAlert;
use photocraft_doc::LayerContent;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::PhotocraftApp;
use crate::state::Tool;
use crate::tools::option_cells::number;

/// The prefix of the commands that make an adjustment layer; the rest of the id is the kind.
const NEW_LAYER: &str = "layer.newAdjustmentLayer.";

/// The kind a fresh tool makes (Photoshop's and the JavaScript app's default).
pub(crate) fn default_kind() -> String {
    "brightnessContrast".into()
}

/// Add paints the mask white (shows the adjustment), Subtract paints it black.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BrushMode {
    #[default]
    Add,
    Subtract,
}

/// The stroke the Adjustment Brush is drawing, from its press to its release.
#[derive(Clone, Debug, PartialEq)]
struct Stroke {
    /// The history key the layer's creation and this stroke share; `None` when the stroke paints a
    /// layer that already existed (a History state of its own).
    coalesce: Option<String>,
    /// Paints black.
    subtract: bool,
}

/// The Adjustment Brush's state on the app (`PhotocraftApp::adjustment_brush`).
#[derive(Debug, Default)]
pub(crate) struct State {
    stroke: Option<Stroke>,
    /// Counts the layers made, so each creation has a history key of its own.
    made: u64,
}

/// The adjustment kinds the brush can make, `(kind, label)`, in the command registry's order: every
/// `layer.newAdjustmentLayer.<kind>` command, its label without the ellipsis.
pub(crate) fn kinds() -> &'static [(String, String)] {
    static KINDS: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    KINDS.get_or_init(|| {
        photocraft_engine::command_specs()
            .iter()
            .filter_map(|spec| Some((spec.id.strip_prefix(NEW_LAYER)?.to_string(), spec.label.trim_end_matches(['…', '.']).trim().to_string())))
            .collect()
    })
}

/// The kind the next stroke makes: the options bar's, or the default when the stored one names no
/// adjustment (an old or hand-edited preset).
pub(crate) fn kind(app: &PhotocraftApp) -> String {
    let k = &app.ui.tool_options.adjustment_brush_kind;
    if kinds().iter().any(|(id, _)| id == k) { k.clone() } else { default_kind() }
}

/// Is the active layer one the brush paints: an adjustment layer of the bar's kind with a layer mask?
pub(crate) fn targets_active(app: &PhotocraftApp) -> bool {
    let want = kind(app);
    app.session
        .active()
        .and_then(|st| st.doc.layer(st.active_layer?))
        .is_some_and(|l| l.mask.is_some() && matches!(&l.content, LayerContent::Adjustment(a) if photocraft_engine::commands::adjustment_kind(a) == want))
}

/// Does a press with `alt` held subtract?
fn subtracts(app: &PhotocraftApp, alt: bool) -> bool {
    alt || app.ui.tool_options.adjustment_brush_mode == BrushMode::Subtract
}

fn refuse(app: &mut PhotocraftApp, message: String) {
    app.ui.status = message;
    app.ui.status_error = true;
}

/// The press refusals of the Adjustment Brush (`canvas::tools`' preflight): `None` for another tool,
/// or when the stroke paints the active adjustment layer's mask (the painting tools' refusals then
/// apply, as for any mask stroke). Otherwise the stroke makes a new layer, so the active layer's
/// lock, visibility or kind does not refuse it: `Some(false)`, or `Some(true)` for a Subtract press,
/// which has no mask to subtract from.
pub(crate) fn preflight(app: &mut PhotocraftApp, tool: Tool, pointer: &ToolPointer) -> Option<bool> {
    // A secondary press (the HUD, the context menu) and the brush-resize chord paint nothing.
    let chord = crate::brush_resize::PaintResize::chord(tool, pointer.button, pointer.mods);
    if tool != Tool::AdjustmentBrush || pointer.button != PointerButton::Primary || chord || app.session.active().is_none() || targets_active(app) {
        return None;
    }
    if subtracts(app, pointer.mods.alt) {
        refuse(app, tl!("Select an adjustment layer made with this brush to subtract from it").to_string());
        return Some(true);
    }
    Some(false)
}

/// Called at the press of an Adjustment Brush stroke, before its live preview begins. Makes the
/// layer when the active one isn't a target. False when the stroke must not start (the reason is in
/// the status bar).
pub(crate) fn before_stroke(app: &mut PhotocraftApp, alt: bool) -> bool {
    app.adjustment_brush.stroke = None;
    let subtract = subtracts(app, alt);
    if targets_active(app) {
        app.adjustment_brush.stroke = Some(Stroke { coalesce: None, subtract });
        return true;
    }
    if subtract {
        refuse(app, tl!("Select an adjustment layer made with this brush to subtract from it").to_string());
        return false;
    }
    let Some(st) = app.session.active() else { return false };
    let selection = st.doc.selection.is_some();
    app.adjustment_brush.made += 1;
    let key = format!("adjustmentBrush:{}:{}", st.doc.id.0, app.adjustment_brush.made);
    let coalesce = json!({ "coalesce": key });
    if app.run(&format!("{NEW_LAYER}{}", kind(app)), coalesce.clone()).is_err() {
        return false;
    }
    // The new layer took the selection as its mask and dropped it: load it back so it limits the
    // paint, then hide everything.
    if selection && app.run("select.loadSelection", json!({ "channel": "mask", "coalesce": key })).is_err() {
        return false;
    }
    if app.run("layer.layerMask.hideAll", coalesce).is_err() {
        return false;
    }
    app.adjustment_brush.stroke = Some(Stroke { coalesce: Some(key), subtract: false });
    true
}

/// The Adjustment Brush's part of a stroke's `paint.stroke` params (`canvas::strokes::stroke_params`,
/// so the live preview and the commit carry the same keys): the mask, white or black, and the
/// creation's history key. Leaves other tools' params alone.
pub(crate) fn stroke_params(app: &PhotocraftApp, tool: Tool, p: &mut Value) {
    if tool != Tool::AdjustmentBrush {
        return;
    }
    let stroke = app.adjustment_brush.stroke.clone();
    let subtract = stroke.as_ref().map_or_else(|| subtracts(app, false), |s| s.subtract);
    let Some(o) = p.as_object_mut() else { return };
    o.insert("target".into(), json!("mask"));
    o.insert("color".into(), json!(if subtract { "#000000" } else { "#ffffff" }));
    o.insert("erase".into(), json!(false));
    o.remove("mode");
    if let Some(key) = stroke.and_then(|s| s.coalesce) {
        o.insert("coalesce".into(), json!(key));
    }
}

/// Called when a stroke of `tool` ends: after the stroke that made its layer, the Adjustment Brush
/// shows Properties for the adjustment's settings.
pub(crate) fn after_stroke(app: &mut PhotocraftApp, tool: Tool) {
    if tool != Tool::AdjustmentBrush {
        return;
    }
    let made = app.adjustment_brush.stroke.take().is_some_and(|s| s.coalesce.is_some());
    if made && let Err(e) = crate::panels::panel_docking::show_panel(app, "properties", Some(true)) {
        refuse(app, e);
    }
}

/// Ends a stroke without a commit (Escape, a tool change): the layer a press made stays, as one
/// History state, as in the JavaScript app.
pub(crate) fn cancel(app: &mut PhotocraftApp) {
    app.adjustment_brush.stroke = None;
}

/// The Adjustment Brush's options bar members after the brush picker: Adjustment, Mode (Add or
/// Subtract), Opacity and Flow.
pub(crate) fn bar(ui: &mut egui::Ui, app: &mut PhotocraftApp) -> Option<RangeAlert> {
    let kinds: Vec<Entry<String>> = kinds().iter().map(|(id, label)| Entry::new(id.clone(), tl!(label.as_str()).to_string())).collect();
    let current = kind(app);
    let picked = Field::new(tl!("Adjustment"))
        .show(ui, |ui, _| {
            Select::new(tl!("Adjustment"), Bind::given(current.clone()), &kinds).tooltip(tl!("The adjustment the brush paints")).show(ui).value().cloned()
        })
        .inner
        .flatten();
    if let Some(k) = picked {
        app.ui.tool_options.adjustment_brush_kind = k;
    }
    let modes = [Entry::new(BrushMode::Add, tl!("Add").to_string()), Entry::new(BrushMode::Subtract, tl!("Subtract").to_string())];
    let mode = app.ui.tool_options.adjustment_brush_mode;
    if let Some(m) = Segmented::new(tl!("Mode"), Bind::given(mode), &modes).show(ui).value().copied() {
        app.ui.tool_options.adjustment_brush_mode = m;
    }
    Divider::vertical().show(ui);
    let before = app.session.tools.brush.clone();
    let (mut opacity, mut flow) = (before.opacity * 100.0, before.flow * 100.0);
    let a = number(tl!("Opacity"), &mut opacity, 1.0..=100.0).whole().unit("%").popup_slider().tooltip(tl!("Set opacity for stroke")).show(ui).out_of_range;
    let b = number(tl!("Flow"), &mut flow, 1.0..=100.0).whole().unit("%").popup_slider().tooltip(tl!("Set flow rate for stroke")).show(ui).out_of_range;
    let mut after = before.clone();
    after.opacity = (opacity / 100.0).clamp(0.01, 1.0);
    after.flow = (flow / 100.0).clamp(0.01, 1.0);
    if after != before {
        crate::brush_panel::commit_keyed(app, &before, &after, None);
    }
    a.or(b)
}

#[cfg(test)]
#[path = "adjustment_brush_tests.rs"]
mod tests;

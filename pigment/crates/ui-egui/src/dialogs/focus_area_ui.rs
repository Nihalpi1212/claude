//! Pigment: Select › Focus Area… (PORTS-B rows 29 and 30, REBASE-BR2 "B14"): Photoshop's dialog in front of
//! `select.focusArea`, in place of the generic parameter form.
//!
//! - **View** shows the focus area on the canvas behind the dialog, in Photoshop's list: Marching Ants, Overlay, On
//!   Black, On White, Black & White, On Layers and Reveal Layer. The views are the framework's `MaskViewMode` recipes
//!   (Select and Mask's), built by `select_mask_view::show_coverage`; Reveal Layer is the recipe with `hidden` set
//!   (the image without a view, as X held shows it in Select and Mask): Pigment cannot add a `MaskViewMode` variant.
//! - **Parameters:** In-Focus Range with Auto; **Advanced:** Image Noise Level with Auto. While Auto is on its slider
//!   is greyed and shows the value Auto picked, as in Photoshop.
//! - **Output:** Soften Edge and Output To (Selection, Layer Mask, New Layer, New Layer with Layer Mask, New Document,
//!   New Document with Layer Mask).
//! - **Select and Mask…** (a footer button) makes the focus selection, closes the dialog and opens Select and Mask.
//!
//! The preview runs the same engine command as OK, on a reduced copy above 5 MP (`proxy::factor`), its selection
//! scaled back to the document's size. OK is one `select.focusArea` step, journaled with the dialog's values; Cancel
//! leaves the document as it was. The menu opens the dialog when the command comes with no params; with params
//! (scripts, MCP, Actions) the command runs as before, with no dialog.

use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use craft::imaging::ui::SelectionOverlay;
use craft::imaging::ui::mask_view::{MaskViewChange, MaskViewMode, MaskViewRecipe, MaskViewState};
use craft::ui::contract::Bind;
use craft::ui::dialog::DialogId;
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamResult};
use craft::ui::runtime::env::Label;
use craft::ui::value_drag::SliderScale;
use photocraft_color::PixelFormat;
use photocraft_doc::{DocId, Document, Layer, LayerId};
use photocraft_geom::Rect;
use photocraft_raster::Surface;
use serde_json::{Value, json};

use super::params::{ParamFamily, captured, open_param};
use crate::PhotocraftApp;

/// The command of the dialog, which is also its dialog key.
pub const COMMAND: &str = "select.focusArea";
/// The footer button that hands the focus selection to Select and Mask.
pub const SELECT_AND_MASK: &str = "selectAndMask";

/// The View menu: (field value, label), Photoshop's list (Select and Mask's views without Onion Skin, with Reveal
/// Layer).
pub const VIEWS: [(&str, &str); 7] = [
    ("marchingAnts", "Marching Ants"),
    ("overlay", "Overlay"),
    ("onBlack", "On Black"),
    ("onWhite", "On White"),
    ("blackWhite", "Black & White"),
    ("onLayers", "On Layers"),
    ("revealLayer", "Reveal Layer"),
];

/// The Output To menu: (engine output, label), as Select and Mask names them.
pub const OUTPUTS: [(&str, &str); 6] = [
    ("selection", "Selection"),
    ("layerMask", "Layer Mask"),
    ("newLayer", "New Layer"),
    ("newLayerWithMask", "New Layer with Layer Mask"),
    ("newDocument", "New Document"),
    ("newDocumentWithMask", "New Document with Layer Mask"),
];

/// The view Focus Area opens with (the JavaScript Pigment's default).
const DEFAULT_VIEW: &str = "overlay";

/// The open dialog (`PhotocraftApp::focus_area`).
pub(crate) struct State {
    dialog: DialogId,
    document: DocId,
    layer: Option<LayerId>,
    /// The footer's line (what the preview found), shared with the dialog's builder.
    note: Arc<Mutex<Option<String>>>,
    preview: Option<Preview>,
    shown: Option<Shown>,
}

/// The focus area of the current values over the document, full size.
struct Preview {
    key: u64,
    coverage: Option<Arc<Surface>>,
    range: f64,
    noise: f64,
}

/// The document as the chosen view shows it.
struct Shown {
    key: u64,
    doc: Arc<Document>,
}

/// The dialog's rows. `outputs` are the Output To values the active layer allows.
fn rows(outputs: &[&str]) -> Vec<Param> {
    fn choice(items: &'static [(&'static str, &'static str)]) -> Vec<(String, Label)> {
        items.iter().map(|(k, l)| (k.to_string(), Label::from(tl!(l)))).collect()
    }
    let disabled: Vec<&str> = OUTPUTS.iter().map(|(k, _)| *k).filter(|k| !outputs.contains(k)).collect();
    vec![
        Param::new("view", tl!("View:"), ParamKind::choice(choice(&VIEWS), Some(DEFAULT_VIEW.into()))),
        Param::section(tl!("Parameters")),
        Param::new("range", tl!("In-Focus Range:"), ParamKind::range(0.0, 100.0, 50.0, SliderScale::Linear)).decimals(2).enabled_when("autoRange", false),
        Param::new("autoRange", tl!("Auto"), ParamKind::bool(true)),
        Param::section(tl!("Advanced")),
        Param::new("noise", tl!("Image Noise Level:"), ParamKind::range(0.0, 100.0, 0.0, SliderScale::Linear)).decimals(2).enabled_when("autoNoise", false),
        Param::new("autoNoise", tl!("Auto"), ParamKind::bool(true)),
        Param::section(tl!("Output")),
        Param::new("softenEdge", tl!("Soften Edge"), ParamKind::bool(false)),
        Param::new("output", tl!("Output To:"), ParamKind::choice(choice(&OUTPUTS), Some("selection".into()))).disabled_options(disabled),
    ]
}

/// The Output To values the active layer of `st` allows: a layer mask needs a layer, a new layer or document its pixels.
fn outputs_for(doc: &Document, layer: Option<LayerId>) -> Vec<&'static str> {
    let layer = layer.and_then(|id| doc.layer(id));
    let pixels = layer.and_then(Layer::surface).is_some();
    OUTPUTS.iter().map(|(k, _)| *k).filter(|k| *k == "selection" || (layer.is_some() && (*k == "layerMask" || pixels))).collect()
}

/// Opens the dialog on the active document (or returns the open one).
pub fn open(app: &mut PhotocraftApp) -> Result<DialogId, String> {
    if let Some(st) = &app.focus_area
        && app.framework.dialogs.get_by_id::<HostedParamDialog>(st.dialog).is_some()
    {
        return Ok(st.dialog);
    }
    let st = app.session.active().ok_or("no document is open")?;
    let document = st.doc.id;
    let layer = st.active_layer.filter(|id| st.doc.layer(*id).is_some());
    let outputs = outputs_for(&st.doc, layer);
    let held = json!({"document": document.0, "layer": layer.map(|l| l.0)});
    let rows = rows(&outputs);
    let note: Arc<Mutex<Option<String>>> = Arc::default();
    let shared = note.clone();
    let title = Label::from(tl!("Focus Area"));
    let button = Label::from(tl!("Select and Mask…"));
    let dialog = open_param(app, COMMAND, DialogFields::new(), held, move |fields| {
        let line = shared.lock().ok().and_then(|n| n.clone());
        let dialog = ParamDialog::new(COMMAND, title.clone(), rows.clone())
            .values(Bind::bound(fields))
            .extra_buttons(vec![(SELECT_AND_MASK.to_owned(), button.clone())]);
        match line {
            Some(line) => dialog.footer_note(Label::from(line)),
            None => dialog,
        }
    });
    app.focus_area = Some(State { dialog, document, layer, note, preview: None, shown: None });
    Ok(dialog)
}

/// The `select.focusArea` params of the dialog's fields: the sliders' percentages as 0–1, and a slider's value only
/// when its Auto is off.
pub fn params(f: &DialogFields) -> Value {
    let auto_range = f.bool("autoRange").unwrap_or(true);
    let auto_noise = f.bool("autoNoise").unwrap_or(true);
    let mut p = json!({
        "autoRange": auto_range,
        "autoNoise": auto_noise,
        "softenEdge": f.bool("softenEdge").unwrap_or(false),
        "output": f.text("output").filter(|o| OUTPUTS.iter().any(|(k, _)| k == o)).unwrap_or("selection"),
    });
    let pct = |k: &str, d: f64| f.number(k).filter(|v| v.is_finite()).unwrap_or(d).clamp(0.0, 100.0) / 100.0;
    if !auto_range {
        p["range"] = json!(pct("range", 50.0));
    }
    if !auto_noise {
        p["noise"] = json!(pct("noise", 0.0));
    }
    p
}

/// The framework recipe of the View field: Reveal Layer is the image without a view (`hidden`).
pub fn recipe(f: &DialogFields) -> MaskViewRecipe {
    let view = f.text("view").unwrap_or(DEFAULT_VIEW);
    let mut state = MaskViewState::default();
    state.apply(MaskViewChange::Mode(MaskViewMode::from_id(view).unwrap_or(MaskViewMode::Overlay)));
    state.hide_view = view == "revealLayer";
    state.recipe()
}

/// The open dialog's fields, while it is open; drops the state of a dialog that closed.
fn open_fields(app: &mut PhotocraftApp) -> Option<DialogFields> {
    let id = app.focus_area.as_ref()?.dialog;
    match app.framework.dialogs.get_by_id::<HostedParamDialog>(id) {
        Some(d) => Some(d.fields().clone()),
        None => {
            app.focus_area = None;
            None
        }
    }
}

fn hash_of(v: impl Hash) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// Brings the preview up to date with the fields and the document: runs the command on the (reduced) document when
/// either changed, and shows what Auto picked in the greyed sliders.
fn refresh(app: &mut PhotocraftApp) -> Option<()> {
    let fields = open_fields(app)?;
    let (document, layer, dialog) = {
        let s = app.focus_area.as_ref()?;
        (s.document, s.layer, s.dialog)
    };
    let st = app.session.documents().iter().find(|st| st.doc.id == document)?;
    let mut p = params(&fields);
    let key = hash_of((p.to_string(), st.revision, layer.map(|l| l.0)));
    if app.focus_area.as_ref()?.preview.as_ref().is_some_and(|pv| pv.key == key) {
        return Some(());
    }
    let doc = st.doc.clone();
    p["output"] = json!("selection");
    let preview = match compute(&doc, layer, &p) {
        Ok((coverage, range, noise)) => {
            let (r, n) = (format!("{:.2}", range * 100.0), format!("{:.2}", noise * 100.0));
            let line = match &coverage {
                Some(_) => crate::i18n::fmt(tl!("In-focus area found at range {range} and noise {noise}"), &[("range", r.as_str()), ("noise", n.as_str())]),
                None => tl!("Nothing is in focus at this range").to_string(),
            };
            set_note(app, Some(line));
            Preview { key, coverage: coverage.map(Arc::new), range, noise }
        }
        Err(e) => {
            set_note(app, Some(e));
            Preview { key, coverage: None, range: 0.5, noise: 0.0 }
        }
    };
    // Auto shows the value it picked in its greyed slider.
    if let Some(d) = app.framework.dialogs.get_mut_by_id::<HostedParamDialog>(dialog) {
        if fields.bool("autoRange").unwrap_or(true) {
            d.set_field("range", craft::ui::patterns::form_dialogs::FieldValue::Number(round2(preview.range * 100.0)));
        }
        if fields.bool("autoNoise").unwrap_or(true) {
            d.set_field("noise", craft::ui::patterns::form_dialogs::FieldValue::Number(round2(preview.noise * 100.0)));
        }
    }
    let s = app.focus_area.as_mut()?;
    s.preview = Some(preview);
    s.shown = None;
    Some(())
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn set_note(app: &mut PhotocraftApp, line: Option<String>) {
    if let Some(s) = &app.focus_area
        && let Ok(mut n) = s.note.lock()
    {
        *n = line;
    }
}

/// `select.focusArea` with `p` on `doc` (reduced above 5 MP), its selection at the document's size, and the range and
/// noise level it used.
fn compute(doc: &Document, layer: Option<LayerId>, p: &Value) -> Result<(Option<Surface>, f64, f64), String> {
    let k = crate::proxy::factor(doc);
    let mut work = if k > 1 { crate::proxy::proxy_document(doc, k) } else { doc.clone() };
    work.selection = None;
    let proxy_size = [work.size.width, work.size.height];
    let mut s = photocraft_engine::Session::new();
    s.add_document(work, None);
    if let Some(id) = layer {
        s.select_layer(id).map_err(|e| e.to_string())?;
    }
    let mut p = p.clone();
    p["mode"] = json!("replace");
    let reply = s.execute(COMMAND, p).map_err(|e| e.to_string())?;
    let range = reply.get("range").and_then(Value::as_f64).unwrap_or(0.5);
    let noise = reply.get("noise").and_then(Value::as_f64).unwrap_or(0.0);
    let selection = s.active().and_then(|st| st.doc.selection.clone());
    Ok((selection.map(|sel| upsample(&sel, k, proxy_size, [doc.size.width, doc.size.height])), range, noise))
}

/// `sel` (a selection of a copy reduced `k` times, `proxy` pixels) at the full `size`, bilinear.
fn upsample(sel: &Surface, k: u32, proxy: [u32; 2], size: [u32; 2]) -> Surface {
    if k <= 1 {
        return sel.clone();
    }
    let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    let canvas = Rect::new(0, 0, side(size[0]), side(size[1]));
    let (pw, ph) = (proxy[0].max(1) as usize, proxy[1].max(1) as usize);
    let src = photocraft_algo::selection::mask_from_surface(Some(sel), Rect::new(0, 0, side(proxy[0]), side(proxy[1])));
    let outside = sel.default_pixel().first().copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let mut out = Surface::with_default(PixelFormat::GRAY8, &[outside]);
    let k = k as i32;
    let content = sel.content_bounds();
    let area = if outside > 0.0 {
        canvas
    } else if content.is_empty() {
        return out;
    } else {
        Rect::new(content.x0.saturating_mul(k) - k, content.y0.saturating_mul(k) - k, content.x1.saturating_mul(k) + k, content.y1.saturating_mul(k) + k)
            .intersect(&canvas)
    };
    let kf = k as f32;
    let at = |x: usize, y: usize| src.get(y.min(ph - 1) * pw + x.min(pw - 1)).copied().unwrap_or(outside);
    let mut row = vec![0u8; area.width().max(0) as usize];
    for y in area.y0..area.y1 {
        let fy = ((y as f32 + 0.5) / kf - 0.5).max(0.0);
        let (y0, ty) = (fy.floor() as usize, fy.fract());
        for (i, px) in row.iter_mut().enumerate() {
            let fx = (((area.x0 + i as i32) as f32 + 0.5) / kf - 0.5).max(0.0);
            let (x0, tx) = (fx.floor() as usize, fx.fract());
            let top = at(x0, y0) * (1.0 - tx) + at(x0 + 1, y0) * tx;
            let bottom = at(x0, y0 + 1) * (1.0 - tx) + at(x0 + 1, y0 + 1) * tx;
            *px = ((top * (1.0 - ty) + bottom * ty).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        out.write_interleaved(Rect::new(area.x0, y, area.x1, y + 1), &row);
    }
    out
}

/// The focus area the dialog previews, full size (`None` while the dialog is closed or nothing is in focus).
pub(crate) fn coverage(app: &mut PhotocraftApp) -> Option<Arc<Surface>> {
    refresh(app)?;
    app.focus_area.as_ref()?.preview.as_ref()?.coverage.clone()
}

/// The document the canvas shows for document `idx` while the dialog is open: the chosen view of the focus area, or
/// the document itself in Reveal Layer and Marching Ants (whose ants [`selection_overlay`] draws).
pub(crate) fn display_doc(app: &mut PhotocraftApp, idx: usize) -> Option<(Arc<Document>, u64)> {
    let document = app.focus_area.as_ref()?.document;
    let st = app.session.documents().get(idx)?;
    if st.doc.id != document {
        return None;
    }
    let doc = st.doc.clone();
    let fields = open_fields(app)?;
    let recipe = recipe(&fields);
    if recipe.hidden || (recipe.veils.is_empty() && recipe.layer_floor.is_none() && !recipe.hide_other_layers) {
        return None;
    }
    refresh(app)?;
    let s = app.focus_area.as_mut()?;
    let preview = s.preview.as_ref()?;
    let key = hash_of((preview.key, format!("{recipe:?}")));
    if let Some(shown) = s.shown.as_ref().filter(|sh| sh.key == key) {
        return Some((shown.doc.clone(), key));
    }
    let mut shown = (*doc).clone();
    crate::select_mask_view::show_coverage(&mut shown, s.layer, &recipe, preview.coverage.as_deref());
    let shown = Arc::new(shown);
    s.shown = Some(Shown { key, doc: shown.clone() });
    Some((shown, key))
}

/// The selection outline while the dialog is open over document `idx`: the focus area's ants in Marching Ants, none
/// in the other views (the view replaces the document's selection, as in Photoshop). `true` when it drew instead of
/// the document's selection.
pub(crate) fn selection_overlay(app: &mut PhotocraftApp, ui: &mut egui::Ui, rect: egui::Rect, idx: usize, label: &str) -> bool {
    let Some(document) = app.focus_area.as_ref().map(|s| s.document) else { return false };
    let Some(st) = app.session.documents().get(idx) else { return false };
    if st.doc.id != document {
        return false;
    }
    let size = [st.doc.size.width, st.doc.size.height];
    let Some(fields) = open_fields(app) else { return false };
    if !recipe(&fields).ants {
        return true;
    }
    if let Some(coverage) = coverage(app) {
        let mask = crate::canvas::outline::SurfaceMask::new(&coverage, crate::app::surface_fingerprint(&coverage), size);
        SelectionOverlay::new(format!("{label} Focus Area"), &mask).show_at(ui, rect);
    }
    true
}

/// Whether the dialog `key` is Focus Area.
pub(crate) fn owns(key: &str) -> bool {
    key == COMMAND
}

/// The document a dialog is about, from its captured value.
fn document(captured: &Value) -> Option<DocId> {
    captured.get("document").and_then(Value::as_u64).map(DocId)
}

/// OK is held until the document and layer are the ones the dialog opened on.
fn check(app: &mut PhotocraftApp, result: &ParamResult) -> Result<(), Label> {
    let held = captured(app, &result.key);
    let st = app.session.active().ok_or_else(|| Label::from(tl!("The document is closed")))?;
    if document(&held) != Some(st.doc.id) || held.get("layer").and_then(Value::as_u64) != st.active_layer.map(|l| l.0) {
        return Err(Label::from(tl!("The document or active layer changed. Open Focus Area again.")));
    }
    Ok(())
}

/// OK: `select.focusArea` with the fields, one history step; the values are remembered when it succeeded.
fn run(app: &mut PhotocraftApp, ctx: &egui::Context, result: ParamResult) {
    app.focus_area = None;
    match app.run(COMMAND, params(&result.fields)) {
        Ok(_) => result.remember(ctx),
        Err(e) => crate::notices::error(app, e),
    }
}

/// Cancel leaves the document as it was; the preview goes with the dialog.
fn cancel(app: &mut PhotocraftApp, _ctx: &egui::Context, _id: DialogId) {
    app.focus_area = None;
}

/// Select and Mask…: the focus area becomes the selection (one Focus Area step), the dialog closes and Select and
/// Mask opens on it.
fn footer(app: &mut PhotocraftApp, ctx: &egui::Context, id: DialogId, action: &str) {
    if action != SELECT_AND_MASK {
        return;
    }
    let Some(fields) = app.framework.dialogs.get_by_id::<HostedParamDialog>(id).map(|d| d.fields().clone()) else { return };
    let mut p = params(&fields);
    p["output"] = json!("selection");
    let made = app.run(COMMAND, p);
    app.framework.dialogs.cancel_by_id(ctx, id);
    app.focus_area = None;
    let opened = made.and_then(|_| crate::select_mask_ui::open(app).map(|_| Value::Null));
    if let Err(e) = opened {
        crate::notices::error(app, e);
    }
}

/// The dialog's family (`dialogs::params::PARAM_FAMILIES`).
pub(crate) const FAMILY: ParamFamily =
    ParamFamily { check: Some(check), footer: Some(footer), cancel: Some(cancel), document: Some(document), ..ParamFamily::new(owns, run) };

#[cfg(test)]
mod tests;

//! Pigment: Filter › Blur Gallery › Path Blur edited on the image (PORTS-B row 24, package B11).
//!
//! The framework's Blur Gallery pins have no Path kind, so Path Blur has its own canvas control, modelled on
//! `BlurPinsOverlay`: [`PathBlurOverlay`] draws and edits the paths over the canvas while the Path Blur dialog is the
//! top dialog, and [`path_row`] is the dialog's row for them (the selected path's Speed and Taper, Edit Blur Shapes,
//! Delete Path and the hints), which passes the canvas presses through the modal dialog.
//!
//! - A click on the image adds a point to the path being drawn, or starts a new path; a drag from the click pulls out
//!   the point's curve handles. A double-click (on the last point) ends the path. ⌥-click a point to make it a corner
//!   or a smooth point again.
//! - Drag a point, a handle or a path to move it. A handle drag keeps the point smooth (the other handle mirrors it);
//!   with ⌥ held at the press it moves alone.
//! - The selected path shows an arrow at each end: drag it to set that end's speed (End Point Speed). With Edit Blur
//!   Shapes checked, a red arrow at each end sets the blur's direction there.
//!
//! The dialog's fields hold what the command takes: `paths`, a JSON array of path objects (`points` as fractions of
//! the filter's bounds, `speed`, `taper`, and the extras `knots`, `endSpeeds`, `endShapes` that
//! `photocraft_engine::gallery_fx_params::path` reads), plus the row's own `selected` (the selected path, -1 for
//! none), `pathDrawing` (the selected path is still being drawn) and `editShapes`. The flat `speed`, `taper` and
//! start/end keys keep seeding the first path, as before; their rows give way to the path row.

use craft::behavior::kurbo::Point;
use craft::behavior::{CanvasView, CursorIcon, HitLevel, HitPriority, HitShape, Metrics, PartKey, PartRef, PointerButton, PressPhase, Sense};
use craft::ui::buttons::Button;
use craft::ui::canvas::canvas_space;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{
    Bind, BindMut, CanvasGesture, Common, Component, Cx, Edit as _, EditResponse, MeasureCx, Outcome as _, PaintUi, PartsCx, Pointer as _, Props as _,
    Remember as _, Role, Sampler as _, Show as _, ShowContainer as _,
};
use craft::ui::dialog::StackDialog as _;
use craft::ui::display::{Shade, Text};
use craft::ui::form::SliderField;
use craft::ui::layout_components::Stack;
use craft::ui::patterns::form_dialogs::{DialogFields, FieldValue, HostedParamDialog, Param, ParamKind};
use craft::ui::primitives::{Marker, PaintShape, StrokeWidth};
use craft::ui::runtime::env::{Label, UnitKind};
use craft::ui::style::{ComponentStyle, MarkerLook, StyleColor, StyleCx, TypeRole};
use egui::{Pos2, Rect, Vec2};
use serde_json::{Map, Value, json};

use crate::PhotocraftApp;

#[cfg(test)]
mod tests;

/// The Path Blur command.
pub(crate) const PATH: &str = "filter.blurGallery.pathBlur";
/// Most paths the overlay draws (the engine keeps extras for this many).
pub(crate) const MAX_PATHS: usize = photocraft_algo::MAX_EXTRA_PATHS;
/// Most points a path takes.
pub(crate) const MAX_POINTS: usize = photocraft_algo::MAX_KNOTS;
/// The fastest speed, px (the engine's limit).
const MAX_SPEED: f64 = 500.0;
/// The straight pieces a curve span is drawn and hit with.
const CURVE_STEPS: usize = 16;
/// The shortest an end arrow is drawn, screen points.
const MIN_ARROW: f32 = 18.0;

/// Whether `command` is Path Blur, whose image is the overlay's (not the preview locator's).
pub(crate) fn handles(command: &str) -> bool {
    command == PATH
}

// --- The model -------------------------------------------------------------------------------------------------

/// One point of a path with its curve handles, in document pixels. A missing handle sits on the point.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PathPoint {
    pub anchor: Point,
    pub handle_in: Option<Point>,
    pub handle_out: Option<Point>,
}

impl PathPoint {
    fn corner(anchor: Point) -> Self {
        PathPoint { anchor, handle_in: None, handle_out: None }
    }

    /// Whether a handle leaves the point.
    fn curves(&self) -> bool {
        self.handle_in.is_some_and(|h| h != self.anchor) || self.handle_out.is_some_and(|h| h != self.anchor)
    }

    fn incoming(&self) -> Point {
        self.handle_in.unwrap_or(self.anchor)
    }

    fn outgoing(&self) -> Point {
        self.handle_out.unwrap_or(self.anchor)
    }
}

/// One path: its points, Speed (px) and Taper (%), and the extras.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BlurPath {
    pub points: Vec<PathPoint>,
    pub speed: f64,
    pub taper: f64,
    /// End Point Speed at the start and the end, px.
    pub end_speeds: Option<[f64; 2]>,
    /// Blur Shapes: the blur direction at the start and the end (document pixels, any length).
    pub end_shapes: Option<[[f64; 2]; 2]>,
}

impl BlurPath {
    fn new(points: Vec<PathPoint>, speed: f64, taper: f64) -> Self {
        BlurPath { points, speed, taper, end_speeds: None, end_shapes: None }
    }

    /// The speed at end `end` (0 the start, 1 the end).
    fn end_speed(&self, end: usize) -> f64 {
        self.end_speeds.map_or(self.speed, |s| s[end])
    }

    /// The path as a polyline in document pixels: straight between corners, curves in [`CURVE_STEPS`] pieces.
    fn polyline(&self) -> Vec<Point> {
        let Some(first) = self.points.first() else { return Vec::new() };
        let mut out = vec![first.anchor];
        for w in self.points.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if a.handle_out.is_none_or(|h| h == a.anchor) && b.handle_in.is_none_or(|h| h == b.anchor) {
                out.push(b.anchor);
                continue;
            }
            let (p0, p1, p2, p3) = (a.anchor, a.outgoing(), b.incoming(), b.anchor);
            for k in 1..=CURVE_STEPS {
                let t = k as f64 / CURVE_STEPS as f64;
                let u = 1.0 - t;
                let (c0, c1, c2, c3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                out.push(Point::new(c0 * p0.x + c1 * p1.x + c2 * p2.x + c3 * p3.x, c0 * p0.y + c1 * p1.y + c2 * p2.y + c3 * p3.y));
            }
        }
        out
    }

    /// The unit direction the path runs in at end `end`, outward (back from the start, on from the end).
    fn outward(&self, end: usize) -> Option<(f64, f64)> {
        let line = self.polyline();
        let (a, b) = if end == 0 { (*line.get(1)?, *line.first()?) } else { (line[line.len().checked_sub(2)?], *line.last()?) };
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let m = dx.hypot(dy);
        (m > 1e-9).then(|| (dx / m, dy / m))
    }

    /// The point at end `end`.
    fn end_point(&self, end: usize) -> Option<Point> {
        if end == 0 { self.points.first() } else { self.points.last() }.map(|p| p.anchor)
    }

    /// The blur shape's direction at end `end` (the path's own when none is set), pointing along the path.
    fn shape(&self, end: usize) -> Option<(f64, f64)> {
        if let Some(shapes) = self.end_shapes {
            let [x, y] = shapes[end];
            let m = x.hypot(y);
            if m > 1e-9 {
                return Some((x / m, y / m));
            }
        }
        let (x, y) = self.outward(end)?;
        Some(if end == 0 { (-x, -y) } else { (x, y) })
    }
}

/// The paths of the Path Blur dialog over the filter's bounds (document pixels: `[x0, y0, x1, y1]`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BlurPaths {
    pub bounds: [f64; 4],
    pub paths: Vec<BlurPath>,
    pub selected: Option<usize>,
    /// The selected path is still being drawn: a click on the image adds its next point.
    pub drawing: bool,
    /// Edit Blur Shapes: the red shape arrows show and take presses.
    pub edit_shapes: bool,
}

impl BlurPaths {
    fn usable(&self) -> bool {
        let b = self.bounds;
        b[2] > b[0] && b[3] > b[1] && b.iter().all(|v| v.is_finite())
    }

    /// A document point from fractions of the bounds.
    fn to_document(&self, q: [f64; 2]) -> Point {
        let b = self.bounds;
        Point::new(b[0] + q[0] * (b[2] - b[0]), b[1] + q[1] * (b[3] - b[1]))
    }

    /// Fractions of the bounds from a document point.
    fn to_fraction(&self, p: Point) -> [f64; 2] {
        let b = self.bounds;
        [(p.x - b[0]) / (b[2] - b[0]), (p.y - b[1]) / (b[3] - b[1])]
    }

    fn selected_path(&self) -> Option<&BlurPath> {
        self.selected.and_then(|i| self.paths.get(i))
    }

    fn selected_path_mut(&mut self) -> Option<&mut BlurPath> {
        self.selected.and_then(|i| self.paths.get_mut(i))
    }

    /// Adds a point at `at` to the path being drawn, or starts a new path there. Returns the path and point index.
    fn add_point(&mut self, at: Point) -> Option<(usize, usize)> {
        if !(at.x.is_finite() && at.y.is_finite()) {
            return None;
        }
        if self.drawing
            && let Some(i) = self.selected
            && let Some(path) = self.paths.get_mut(i)
        {
            if path.points.len() >= MAX_POINTS {
                return None;
            }
            path.points.push(PathPoint::corner(at));
            return Some((i, path.points.len() - 1));
        }
        if self.paths.len() >= MAX_PATHS {
            return None;
        }
        let (speed, taper) = self.selected_path().map_or((50.0, 0.0), |p| (p.speed, p.taper));
        self.paths.push(BlurPath::new(vec![PathPoint::corner(at)], speed, taper));
        self.selected = Some(self.paths.len() - 1);
        self.drawing = true;
        Some((self.paths.len() - 1, 0))
    }

    /// Removes the selected path.
    pub(crate) fn delete_selected(&mut self) -> bool {
        let Some(i) = self.selected.filter(|i| *i < self.paths.len()) else { return false };
        self.paths.remove(i);
        self.selected = if self.paths.is_empty() { None } else { Some(i.min(self.paths.len() - 1)) };
        self.drawing = false;
        true
    }

    /// Makes point `k` of path `i` a corner, or a smooth point with handles along its neighbours.
    fn toggle_corner(&mut self, i: usize, k: usize) {
        let Some(path) = self.paths.get_mut(i) else { return };
        let n = path.points.len();
        let Some(p) = path.points.get(k).cloned() else { return };
        if p.curves() {
            path.points[k] = PathPoint::corner(p.anchor);
            return;
        }
        let prev = (k > 0).then(|| path.points[k - 1].anchor);
        let next = (k + 1 < n).then(|| path.points[k + 1].anchor);
        let (dir, back, on) = match (prev, next) {
            (Some(a), Some(b)) => ((b.x - a.x, b.y - a.y), a.distance(p.anchor) / 3.0, b.distance(p.anchor) / 3.0),
            (None, Some(b)) => ((b.x - p.anchor.x, b.y - p.anchor.y), 0.0, b.distance(p.anchor) / 3.0),
            (Some(a), None) => ((p.anchor.x - a.x, p.anchor.y - a.y), a.distance(p.anchor) / 3.0, 0.0),
            (None, None) => return,
        };
        let m = dir.0.hypot(dir.1);
        if m <= 1e-9 {
            return;
        }
        let (ux, uy) = (dir.0 / m, dir.1 / m);
        path.points[k].handle_in = (back > 0.0).then(|| Point::new(p.anchor.x - ux * back, p.anchor.y - uy * back));
        path.points[k].handle_out = (on > 0.0).then(|| Point::new(p.anchor.x + ux * on, p.anchor.y + uy * on));
    }
}

// --- The fields ------------------------------------------------------------------------------------------------

/// The path objects under `paths`, in either form an untagged read gives: `Json(Array)` or `List([Json, ..])`.
fn json_paths(fields: &DialogFields) -> Option<Vec<Value>> {
    match fields.get("paths") {
        Some(FieldValue::Json(Value::Array(list))) => Some(list.clone()),
        Some(FieldValue::List(items)) => Some(
            items
                .iter()
                .filter_map(|item| match item {
                    FieldValue::Json(v) => Some(v.clone()),
                    _ => None,
                })
                .collect(),
        ),
        _ => None,
    }
}

/// A finite `[x, y]`.
fn pair(v: &Value) -> Option<[f64; 2]> {
    let a = v.as_array()?;
    let (x, y) = (a.first()?.as_f64()?, a.get(1)?.as_f64()?);
    (x.is_finite() && y.is_finite()).then_some([x, y])
}

/// A finite number in `lo..=hi`, or `d`.
fn number(v: Option<&Value>, lo: f64, hi: f64, d: f64) -> f64 {
    v.and_then(Value::as_f64).filter(|n| n.is_finite()).map_or(d, |n| n.clamp(lo, hi))
}

/// One path from its command object.
fn path_of(model: &BlurPaths, v: &Value) -> Option<BlurPath> {
    if !v.is_object() {
        return None;
    }
    let knots: Vec<PathPoint> = v
        .get("knots")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|k| {
                    let anchor = model.to_document(pair(k.get("anchor")?)?);
                    let handle = |key: &str| k.get(key).and_then(pair).map(|h| model.to_document(h));
                    Some(PathPoint { anchor, handle_in: handle("in"), handle_out: handle("out") })
                })
                .take(MAX_POINTS)
                .collect()
        })
        .unwrap_or_default();
    // A path being drawn may have one point; its handles are kept all the same.
    let points = if !knots.is_empty() {
        knots
    } else {
        let listed = v.get("points").and_then(Value::as_array);
        let points: Vec<PathPoint> = match listed {
            Some(a) => a.iter().filter_map(pair).take(MAX_POINTS).map(|q| PathPoint::corner(model.to_document(q))).collect(),
            None => vec![PathPoint::corner(model.to_document([0.2, 0.5])), PathPoint::corner(model.to_document([0.8, 0.5]))],
        };
        points
    };
    let mut path = BlurPath::new(points, number(v.get("speed"), 0.0, MAX_SPEED, 50.0), number(v.get("taper"), 0.0, 100.0, 0.0));
    let two = |k: &str| v.get(k).and_then(Value::as_array).filter(|a| a.len() >= 2);
    path.end_speeds = two("endSpeeds").and_then(|a| Some([a[0].as_f64()?.clamp(0.0, MAX_SPEED), a[1].as_f64()?.clamp(0.0, MAX_SPEED)]));
    path.end_shapes = two("endShapes").and_then(|a| Some([pair(&a[0])?, pair(&a[1])?]));
    Some(path)
}

/// The first path from the flat keys (the remembered or scripted `speed`, `taper` and start and end), as the dialog
/// opens without paths.
fn seed(model: &BlurPaths, fields: &DialogFields) -> BlurPath {
    let num = |key: &str, d: f64| fields.number(key).filter(|v| v.is_finite()).unwrap_or(d);
    let start = model.to_document([num("startX", 0.2), num("startY", 0.5)]);
    let end = model.to_document([num("endX", 0.8), num("endY", 0.5)]);
    BlurPath::new(vec![PathPoint::corner(start), PathPoint::corner(end)], num("speed", 50.0).clamp(0.0, MAX_SPEED), num("taper", 0.0).clamp(0.0, 100.0))
}

/// The paths in `fields` over `bounds`; a dialog without them yet opens with one path from the flat keys.
pub(crate) fn paths_of(fields: &DialogFields, bounds: [f64; 4]) -> BlurPaths {
    let mut model = BlurPaths { bounds, paths: Vec::new(), selected: None, drawing: false, edit_shapes: fields.bool("editShapes").unwrap_or(false) };
    match json_paths(fields) {
        Some(list) => {
            model.paths = list.iter().filter_map(|v| path_of(&model, v)).collect();
            model.selected = fields.int("selected").and_then(|i| usize::try_from(i).ok()).filter(|i| *i < model.paths.len());
            model.drawing = model.selected.is_some() && fields.bool("pathDrawing").unwrap_or(false);
        }
        None => {
            let first = seed(&model, fields);
            model.paths.push(first);
            model.selected = Some(0);
        }
    }
    model
}

/// One path as the command takes it.
fn path_json(model: &BlurPaths, p: &BlurPath) -> Value {
    let frac = |q: Point| {
        let [x, y] = model.to_fraction(q);
        json!([x, y])
    };
    let mut o = Map::new();
    o.insert("points".into(), Value::Array(p.points.iter().map(|k| frac(k.anchor)).collect()));
    o.insert("speed".into(), json!(p.speed));
    o.insert("taper".into(), json!(p.taper));
    if p.points.iter().any(PathPoint::curves) {
        let knots = p
            .points
            .iter()
            .map(|k| {
                let mut knot = Map::new();
                knot.insert("anchor".into(), frac(k.anchor));
                if let Some(h) = k.handle_in.filter(|h| *h != k.anchor) {
                    knot.insert("in".into(), frac(h));
                }
                if let Some(h) = k.handle_out.filter(|h| *h != k.anchor) {
                    knot.insert("out".into(), frac(h));
                }
                Value::Object(knot)
            })
            .collect();
        o.insert("knots".into(), Value::Array(knots));
    }
    if let Some([a, b]) = p.end_speeds {
        o.insert("endSpeeds".into(), json!([a, b]));
    }
    if let Some([a, b]) = p.end_shapes {
        o.insert("endShapes".into(), json!([a, b]));
    }
    Value::Object(o)
}

/// Gives `set` each field the paths map to: `paths` (the command's), `selected`, `pathDrawing` and `editShapes`
/// (the row's own). The row writes with `DialogFields::set`, the overlay with `HostedParamDialog::set_field`.
pub(crate) fn write_paths(model: &BlurPaths, mut set: impl FnMut(&'static str, FieldValue)) {
    set("paths", FieldValue::Json(Value::Array(model.paths.iter().map(|p| path_json(model, p)).collect())));
    set("selected", FieldValue::Int(model.selected.map_or(-1, |i| i as i64)));
    set("pathDrawing", FieldValue::Bool(model.drawing));
    set("editShapes", FieldValue::Bool(model.edit_shapes));
}

/// The filter's bounds in document pixels: the selection's, else the canvas (as the pins').
fn document_bounds(app: &mut PhotocraftApp) -> Option<[f64; 4]> {
    let (doc, canvas, selection) = app.session.active().map(|st| (st.doc.id, st.doc.bounds(), st.doc.selection.clone()))?;
    let b = selection.map(|s| app.cached_bounds(u64::MAX - doc.0, &s)).filter(|b| !b.is_empty()).unwrap_or(canvas);
    Some([f64::from(b.x0), f64::from(b.y0), f64::from(b.x1), f64::from(b.y1)])
}

// --- The dialog rows -------------------------------------------------------------------------------------------

/// The flat keys whose rows the path row replaces: the paths hold them now.
const FLAT: [&str; 6] = ["speed", "taper", "startX", "startY", "endX", "endY"];

/// Path Blur's rows: the path row in place of the flat path rows, then Centered Blur and the flash mode with
/// Photoshop's words. Without a document the rows stay as they are.
pub(crate) fn rows(app: &mut PhotocraftApp, params: &mut Vec<Param>) {
    let Some(bounds) = document_bounds(app) else { return };
    let at = params.iter().position(|p| FLAT.contains(&p.key.as_str())).unwrap_or(params.len());
    params.retain(|p| !FLAT.contains(&p.key.as_str()));
    let at = at.min(params.len());
    params.insert(at, path_row(bounds));
    let mut after = Vec::new();
    for key in ["centered", "mode"] {
        if let Some(i) = params.iter().position(|p| p.key == key) {
            let mut p = params.remove(i);
            if key == "centered" {
                p.label = Label::from(tl!("Centered Blur"));
            } else {
                p.label = Label::from(tl!("Flash"));
                if let ParamKind::Choice { options, .. } = &mut p.kind {
                    for (id, label) in options.iter_mut() {
                        *label = Label::from(match id.as_str() {
                            "basic" => tl!("Basic Blur").to_string(),
                            "rearSyncFlash" => tl!("Rear Sync Flash").to_string(),
                            other => other.to_owned(),
                        });
                    }
                }
            }
            after.push(p);
        }
    }
    let at = params.iter().position(|p| p.key == "paths").map_or(params.len(), |i| i + 1);
    params.splice(at..at, after);
}

/// The dialog row of the paths: the selected path's Speed and Taper, Edit Blur Shapes, Delete Path and the hints,
/// with the canvas's presses passed through the modal dialog. A dialog that opens without paths gets one from the
/// flat keys.
pub(crate) fn path_row(bounds: [f64; 4]) -> Param {
    Param::custom("paths", tl!("Paths"), move |ui, fields, cx| {
        if json_paths(fields).is_none() {
            write_paths(&paths_of(fields, bounds), |k, v| fields.set(k, v));
        }
        let canvas = cx.canvas();
        let mut model = paths_of(fields, bounds);
        let before = model.clone();
        let group = Stack::new().label(tl!("Paths")).show(ui, |ui, cx| {
            if let Some(canvas) = canvas {
                cx.pass_canvas_gesture(canvas, CanvasGesture::PRIMARY);
            }
            path_controls(ui, &mut model);
        });
        if model != before {
            write_paths(&model, |k, v| fields.set(k, v));
        }
        group.response().clone()
    })
    .companions(["selected", "pathDrawing", "editShapes"])
}

/// The row's controls over `model`.
fn path_controls(ui: &mut egui::Ui, model: &mut BlurPaths) {
    match model.selected_path_mut() {
        Some(path) => {
            let mut speed = path.speed;
            SliderField::new(tl!("Speed"), Bind::bound(&mut speed), 0.0..=MAX_SPEED).step(1.0).unit_kind(UnitKind::Pixels).show(ui);
            if speed != path.speed && speed.is_finite() {
                // The end speeds keep their ratio to the speed.
                if let Some(ends) = path.end_speeds.as_mut()
                    && path.speed > 0.0
                {
                    let k = speed / path.speed;
                    *ends = ends.map(|e| (e * k).clamp(0.0, MAX_SPEED));
                }
                path.speed = speed.clamp(0.0, MAX_SPEED);
            }
            let mut taper = path.taper;
            SliderField::new(tl!("Taper"), Bind::bound(&mut taper), 0.0..=100.0).step(1.0).unit_kind(UnitKind::Percent).show(ui);
            if taper.is_finite() {
                path.taper = taper.clamp(0.0, 100.0);
            }
        }
        None => {
            Text::new(tl!("No path selected")).role(TypeRole::Label).shade(Shade::Muted).show(ui);
        }
    }
    let mut shapes = model.edit_shapes;
    Checkbox::new(Bind::bound(&mut shapes)).label(tl!("Edit Blur Shapes")).show(ui);
    model.edit_shapes = shapes;
    ui.horizontal(|ui| {
        if Button::new(tl!("Delete Path")).enabled(model.selected.is_some()).show(ui).clicked() {
            model.delete_selected();
        }
        if model.drawing && Button::new(tl!("End Path")).show(ui).clicked() {
            model.drawing = false;
        }
    });
    let hint = |ui: &mut egui::Ui, text: &str| {
        Text::new(text.to_owned()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
    };
    hint(ui, tl!("Click the image to add points to a path, drag to curve, double-click to end it. ⌥-click a point for a corner."));
    hint(ui, tl!("Drag an end arrow to set that end's speed."));
}

// --- The overlay -----------------------------------------------------------------------------------------------

/// The paths over the canvas while the Path Blur dialog is the top dialog. Called among the canvas body's controls
/// with the canvas's rect; reads the paths from the dialog's fields and writes back only its own edit, as the pins'
/// overlay does.
pub(crate) fn overlay(app: &mut PhotocraftApp, ui: &mut egui::Ui, at: egui::Rect) {
    let top = app.framework.dialogs.stack().top();
    let open = app.framework.dialogs.get::<HostedParamDialog>().filter(|d| Some(d.id()) == top).and_then(|d| d.key()).is_some_and(handles);
    if !open {
        return;
    }
    let Some(bounds) = document_bounds(app) else { return };
    let Some(dialog) = app.framework.dialogs.get_mut::<HostedParamDialog>() else { return };
    let mut model = paths_of(dialog.fields(), bounds);
    let before = model.clone();
    PathBlurOverlay::new(tl!("Blur Paths"), Bind::bound(&mut model)).show_at(ui, at);
    if model != before {
        write_paths(&model, |k, v| dialog.set_field(k, v));
    }
}

/// Preview proxies run at 1/`k` of the document: the paths' speeds and end speeds are document pixels, so they
/// scale with them, as the flat `speed` does.
pub(crate) fn scale_for_proxy(command: &str, params: &mut Value, k: u32) {
    if k <= 1 || !handles(command) {
        return;
    }
    let Some(list) = params.get_mut("paths").and_then(Value::as_array_mut) else { return };
    let k = f64::from(k);
    for path in list {
        if let Some(s) = path.get("speed").and_then(Value::as_f64) {
            path["speed"] = json!(s / k);
        }
        if let Some(ends) = path.get_mut("endSpeeds").and_then(Value::as_array_mut) {
            for e in ends.iter_mut() {
                if let Some(s) = e.as_f64() {
                    *e = json!(s / k);
                }
            }
        }
    }
}

/// A point of a path.
const POINT: PartKey = PartKey::new("point");
/// A curve handle of the selected path: `IN.at(point)`, `OUT.at(point)`.
const IN: PartKey = PartKey::new("in");
const OUT: PartKey = PartKey::new("out");
/// The selected path's end speed arrows: `SPEED.at(0)` the start, `SPEED.at(1)` the end.
const SPEED: PartKey = PartKey::new("speed");
/// The selected path's blur shape arrows, as [`SPEED`].
const SHAPE: PartKey = PartKey::new("shape");
/// A path's line: `LINE.at(path)`.
const LINE: PartKey = PartKey::new("line");
/// The image behind the paths: a press there adds a point.
const ADD: PartKey = PartKey::new("add");

/// What a press on the overlay grabs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    New,
    Point { path: usize, point: usize },
    In { path: usize, point: usize },
    Out { path: usize, point: usize },
    Line { path: usize },
    Speed { path: usize, end: usize },
    Shape { path: usize, end: usize },
}

impl Grab {
    fn cursor(self) -> CursorIcon {
        match self {
            Grab::New => CursorIcon::Crosshair,
            Grab::Point { .. } | Grab::In { .. } | Grab::Out { .. } => CursorIcon::Move,
            Grab::Line { .. } => CursorIcon::Grab,
            Grab::Speed { .. } | Grab::Shape { .. } => CursorIcon::Alias,
        }
    }
}

/// One mark that takes the pointer.
struct Mark {
    part: PartRef,
    grab: Grab,
    shape: HitShape,
    priority: HitPriority,
}

/// The tip of the arrow at end `end` of `path`: its speed arrow, or with `shape` its blur shape arrow, in screen
/// points.
fn arrow(path: &BlurPath, view: &CanvasView, end: usize, shape: bool) -> Option<(Pos2, Pos2)> {
    let at = path.end_point(end)?;
    let (ux, uy) = if shape { path.shape(end)? } else { path.outward(end)? };
    let base = view.to_screen(at);
    let tip = view.to_screen(Point::new(at.x + ux * path.end_speed(end), at.y + uy * path.end_speed(end)));
    let along = tip - base;
    let length = along.length();
    if !length.is_finite() {
        return None;
    }
    // Short arrows are drawn at a grabbable length in the arrow's direction.
    let tip = if length < MIN_ARROW {
        let dir = view.to_screen(Point::new(at.x + ux, at.y + uy)) - base;
        let dir = if dir.length() > 1e-6 { dir.normalized() } else { Vec2::X };
        base + dir * MIN_ARROW
    } else {
        tip
    };
    Some((base, tip))
}

/// The marks in grab order: the selected path's handles and arrows, every point, every line, the image.
fn marks(model: &BlurPaths, view: &CanvasView, grab: f32, canvas: Rect) -> Vec<Mark> {
    let screen = |p: Point| view.to_screen(p);
    let handle = HitPriority::new(HitLevel::Handle, 0);
    let mut out = Vec::new();
    if let Some(i) = model.selected
        && let Some(path) = model.paths.get(i)
    {
        for (k, p) in path.points.iter().enumerate() {
            for (key, h, g) in [(IN, p.handle_in, Grab::In { path: i, point: k }), (OUT, p.handle_out, Grab::Out { path: i, point: k })] {
                if let Some(h) = h.filter(|h| *h != p.anchor) {
                    out.push(Mark { part: key.at(k as u64), grab: g, shape: HitShape::circle(screen(h), grab), priority: handle });
                }
            }
        }
        if !model.drawing {
            for end in 0..2 {
                if let Some((_, tip)) = arrow(path, view, end, false) {
                    out.push(Mark { part: SPEED.at(end as u64), grab: Grab::Speed { path: i, end }, shape: HitShape::circle(tip, grab), priority: handle });
                }
                if model.edit_shapes
                    && let Some((_, tip)) = arrow(path, view, end, true)
                {
                    out.push(Mark { part: SHAPE.at(end as u64), grab: Grab::Shape { path: i, end }, shape: HitShape::circle(tip, grab), priority: handle });
                }
            }
        }
    }
    let mut index = 0u64;
    for (i, path) in model.paths.iter().enumerate() {
        for (k, p) in path.points.iter().enumerate() {
            out.push(Mark {
                part: POINT.at(index),
                grab: Grab::Point { path: i, point: k },
                shape: HitShape::circle(screen(p.anchor), grab),
                priority: HitPriority::new(HitLevel::Body, 0),
            });
            index += 1;
        }
    }
    for (i, path) in model.paths.iter().enumerate() {
        let line: Vec<Pos2> = path.polyline().into_iter().map(screen).collect();
        if line.len() >= 2 {
            out.push(Mark {
                part: LINE.at(i as u64),
                grab: Grab::Line { path: i },
                shape: HitShape::polyline(line, false),
                priority: HitPriority::new(HitLevel::Edge, 0),
            });
        }
    }
    out.push(Mark { part: ADD.into(), grab: Grab::New, shape: HitShape::Rect(canvas), priority: HitPriority::new(HitLevel::Background, 0) });
    out
}

/// Moves what `grab` holds in `next` (a copy of `start`) by the drag from `from` to `to`, in document pixels.
/// `alone`: a handle moves without mirroring the other.
fn drag(next: &mut BlurPaths, start: &BlurPaths, grab: Grab, from: Point, to: Point, alone: bool) {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let shift = |p: Point| Point::new(p.x + dx, p.y + dy);
    match grab {
        Grab::New => {}
        Grab::Point { path, point } => {
            let (Some(src), Some(dst)) =
                (start.paths.get(path).and_then(|p| p.points.get(point)), next.paths.get_mut(path).and_then(|p| p.points.get_mut(point)))
            else {
                return;
            };
            *dst = PathPoint { anchor: shift(src.anchor), handle_in: src.handle_in.map(shift), handle_out: src.handle_out.map(shift) };
        }
        Grab::In { path, point } | Grab::Out { path, point } => {
            let Some(p) = next.paths.get_mut(path).and_then(|p| p.points.get_mut(point)) else { return };
            let mirror = Point::new(2.0 * p.anchor.x - to.x, 2.0 * p.anchor.y - to.y);
            let outgoing = matches!(grab, Grab::Out { .. });
            let (this, other) = if outgoing { (&mut p.handle_out, &mut p.handle_in) } else { (&mut p.handle_in, &mut p.handle_out) };
            *this = Some(to);
            if !alone {
                *other = Some(mirror);
            }
        }
        Grab::Line { path } => {
            let (Some(src), Some(dst)) = (start.paths.get(path), next.paths.get_mut(path)) else { return };
            for (s, d) in src.points.iter().zip(dst.points.iter_mut()) {
                *d = PathPoint { anchor: shift(s.anchor), handle_in: s.handle_in.map(shift), handle_out: s.handle_out.map(shift) };
            }
        }
        Grab::Speed { path, end } => {
            let Some(p) = next.paths.get_mut(path) else { return };
            let Some(at) = p.end_point(end) else { return };
            let (Some((ux, uy)), true) = (p.outward(end), to.x.is_finite() && to.y.is_finite()) else { return };
            // The speed is the drag's reach along the arrow.
            let along = ((to.x - at.x) * ux + (to.y - at.y) * uy).clamp(0.0, MAX_SPEED);
            let mut ends = p.end_speeds.unwrap_or([p.speed, p.speed]);
            ends[end] = along.round();
            p.end_speeds = Some(ends);
            p.speed = ends[0].max(ends[1]);
        }
        Grab::Shape { path, end } => {
            let Some(p) = next.paths.get_mut(path) else { return };
            let Some(at) = p.end_point(end) else { return };
            let (vx, vy) = (to.x - at.x, to.y - at.y);
            if !(vx.is_finite() && vy.is_finite()) || vx.hypot(vy) < 1e-6 {
                return;
            }
            let mut shapes = match (p.end_shapes, p.shape(0), p.shape(1)) {
                (Some(s), ..) => s,
                (None, Some(a), Some(b)) => [[a.0, a.1], [b.0, b.1]],
                _ => return,
            };
            shapes[end] = [vx, vy];
            p.end_shapes = Some(shapes);
        }
    }
}

/// The press the overlay holds.
#[derive(Clone)]
struct Held {
    grab: Grab,
    start: BlurPaths,
    /// What a release without a drag sets: the point added, the path selected or ended, the corner toggled.
    pending: Option<BlurPaths>,
    from: Point,
    alone: bool,
    began: bool,
}

#[derive(Clone, Default)]
struct HeldSlot(Option<Held>);

/// The overlay's sizes and colours.
#[derive(Clone, Debug, PartialEq, ComponentStyle)]
#[non_exhaustive]
pub(crate) struct PathBlurStyle {
    #[style(metrics)]
    metrics: Metrics,
    /// The points and lines: the marker's ring over its halo.
    marker: MarkerLook,
    /// How near a press grabs a point, a handle or an arrow.
    grab: f32,
    /// A handle dot's radius.
    dot: f32,
    /// The selected path and its speed arrows.
    accent: StyleColor,
    /// The blur shape arrows (Photoshop's red).
    shape: StyleColor,
}

fn path_style(cx: &StyleCx<'_>) -> PathBlurStyle {
    let tokens = cx.tokens;
    PathBlurStyle {
        metrics: Metrics::new(),
        marker: cx.marker(),
        grab: tokens.size.hit.target,
        dot: cx.handle().side / 2.0,
        accent: cx.color(tokens.color.accent.solid),
        shape: cx.color(tokens.color.status.bad.solid),
    }
}

/// Path Blur's paths over a canvas: each path's line and points; the selected path's handles and end speed arrows
/// (and, with Edit Blur Shapes, its red shape arrows).
///
/// A press on the image adds a point to the path being drawn or starts a new one, and a drag from it pulls the
/// point's handles; a double-click on a point ends the path; ⌥-click toggles a corner. A press on a point, a handle,
/// a line or an arrow selects and drags it. A press that moves is one gesture; a click that only adds, selects or
/// ends is a set. Escape cancels the drag. Show it at the canvas's rect in the canvas body, after the document.
#[derive(craft::ui::contract::Component, craft::ui::contract::Props)]
#[component(canvas_control)]
pub(crate) struct PathBlurOverlay<'a> {
    #[common]
    common: Common,
    paths: Bind<'a, BlurPaths>,
}

impl<'a> PathBlurOverlay<'a> {
    /// The paths named `label` over `paths`.
    pub(crate) fn new(label: impl Into<Label>, paths: Bind<'a, BlurPaths>) -> Self {
        PathBlurOverlay { common: Common::new(), paths }.label(label)
    }

    /// The pointer on the paths: a press grabs or adds, a drag shapes, the release commits.
    fn run_pointer(&mut self, cx: &mut Cx<'_, Self>, view: &CanvasView, model: &BlurPaths) {
        let grab = cx.style.grab;
        let mut held = cx.memory::<HeldSlot>().0.take();
        for mark in marks(model, view, grab, cx.rect) {
            let Some(result) = cx.part_if_declared(mark.part) else { continue };
            let press = result.press;
            match press.phase {
                PressPhase::Down { start, .. } if start.button == PointerButton::Primary && press.mods.cmd => {}
                PressPhase::Down { start, .. } if start.button == PointerButton::Primary => {
                    let from = view.to_doc(start.origin);
                    let mut at = model.clone();
                    let mut grab = mark.grab;
                    let mut pending = None;
                    match grab {
                        Grab::New => {
                            if let Some((path, point)) = at.add_point(from) {
                                // A drag from the new point pulls out its handles.
                                grab = Grab::Out { path, point };
                                pending = Some(at.clone());
                            }
                        }
                        Grab::Point { path, point } => {
                            if start.clicks >= 2 {
                                at.selected = Some(path);
                                at.drawing = false;
                            } else if press.mods.alt {
                                at.toggle_corner(path, point);
                                // The toggle is the press's whole edit: a drag after it changes nothing.
                                grab = Grab::New;
                            } else {
                                if at.selected != Some(path) {
                                    at.drawing = false;
                                }
                                at.selected = Some(path);
                            }
                            pending = Some(at.clone());
                        }
                        Grab::Line { path } => {
                            at.selected = Some(path);
                            at.drawing = false;
                            pending = Some(at.clone());
                        }
                        _ => {}
                    }
                    if pending.as_ref() == Some(model) {
                        pending = None;
                    }
                    held = Some(Held { grab, start: at, pending, from, alone: press.mods.alt, began: false });
                }
                PressPhase::DragStart { start, pos, .. } | PressPhase::Drag { start, pos, .. } if start.button == PointerButton::Primary => {
                    let Some(h) = held.as_mut().filter(|h| h.grab != Grab::New) else { continue };
                    if !h.began {
                        cx.begin();
                        h.began = true;
                    }
                    let mut next = h.start.clone();
                    drag(&mut next, &h.start, h.grab, h.from, view.to_doc(pos), h.alone);
                    cx.propose(next);
                }
                PressPhase::Release { start, .. } if start.button == PointerButton::Primary => {
                    if let Some(mut h) = held.take() {
                        if h.began {
                            cx.commit();
                        } else if let Some(pending) = h.pending.take() {
                            cx.set(pending);
                        }
                    }
                }
                PressPhase::Cancel { .. } => {
                    held = None;
                }
                _ => {}
            }
        }
        cx.memory::<HeldSlot>().0 = held;
    }
}

impl Component for PathBlurOverlay<'_> {
    const ROLE: Role = Role::GROUP;
    const OVERLAYS: bool = false;
    type Style = PathBlurStyle;
    type Output = EditResponse<BlurPaths>;

    fn style(cx: &StyleCx<'_>, _: PathBlurOverlayStyleKey) -> PathBlurStyle {
        path_style(cx)
    }

    fn measure(&mut self, _: &MeasureCx<'_, Self>) -> Vec2 {
        Vec2::ZERO
    }

    fn bind(&mut self) -> Option<BindMut<'_, BlurPaths>> {
        Some(self.paths.reborrow())
    }

    fn parts(&mut self, rect: Rect, cx: &mut PartsCx<'_, Self>) {
        let (Some(space), Some(model)) = (canvas_space(&cx.env), cx.value()) else { return };
        if !model.usable() {
            return;
        }
        for mark in marks(model, &space.view, cx.style.grab, rect) {
            let cursor = mark.grab.cursor();
            let part = cx.part(mark.part, mark.shape).sense(Sense::DRAG | Sense::CLICK).priority(mark.priority).cursor(cursor);
            if mark.grab == Grab::New {
                part.pointer_only("the Path Blur dialog's row ends and deletes paths; points are added on the image");
            } else {
                part.drag_cursor(cursor).pointer_only("points, handles and arrows are shaped by pointer; the Path Blur row sets the speed and taper");
            }
        }
    }

    fn update(&mut self, cx: &mut Cx<'_, Self>) {
        let (Some(space), Some(model)) = (canvas_space(&cx.env), cx.value().cloned()) else { return };
        if !model.usable() {
            return;
        }
        self.run_pointer(cx, &space.view, &model);
    }

    fn paint(&mut self, ui: &mut PaintUi<'_>, cx: &Cx<'_, Self>) {
        let (Some(space), Some(model)) = (canvas_space(&cx.env), cx.value()) else { return };
        if !model.usable() {
            return;
        }
        let draw = ui.draw();
        let (style, view) = (&cx.style, space.view);
        let screen = |p: Point| view.to_screen(p);
        let line = |points: Vec<Pos2>, color: StyleColor, thick: bool| {
            let shape = PaintShape::Path(points);
            draw.stroke(&shape, StrokeWidth::Thick, style.marker.halo);
            draw.stroke(&shape, if thick { StrokeWidth::Thick } else { StrokeWidth::Thin }, color);
        };
        let arrow_line = |(base, tip): (Pos2, Pos2), color: StyleColor| {
            let along = tip - base;
            let dir = if along.length() > 1e-6 { along.normalized() } else { Vec2::X };
            let side = Vec2::new(-dir.y, dir.x) * 4.0;
            line(vec![base, tip], color, true);
            line(vec![tip - dir * 7.0 + side, tip, tip - dir * 7.0 - side], color, true);
        };
        for (i, path) in model.paths.iter().enumerate() {
            let selected = model.selected == Some(i);
            let points: Vec<Pos2> = path.polyline().into_iter().map(screen).collect();
            if points.len() >= 2 {
                line(points, if selected { style.accent } else { style.marker.ring }, selected);
            }
            if selected {
                for p in &path.points {
                    for h in [p.handle_in, p.handle_out].into_iter().flatten().filter(|h| *h != p.anchor) {
                        line(vec![screen(p.anchor), screen(h)], style.marker.ring, false);
                        let dot = PaintShape::Circle(screen(h), style.dot);
                        draw.fill(&dot, style.marker.ring);
                        draw.stroke(&dot, StrokeWidth::Thin, style.marker.halo);
                    }
                }
                if !model.drawing {
                    for end in 0..2 {
                        if let Some(a) = arrow(path, &view, end, false) {
                            arrow_line(a, style.accent);
                        }
                        if model.edit_shapes
                            && let Some(a) = arrow(path, &view, end, true)
                        {
                            arrow_line(a, style.shape);
                        }
                    }
                }
            }
            for p in &path.points {
                let at = screen(p.anchor);
                if selected {
                    draw.marker(&style.marker, &Marker::filled(at, style.marker.ring.egui()));
                } else {
                    draw.marker(&style.marker, &Marker::hollow(at));
                }
            }
        }
    }

    fn finish(self, cx: Cx<'_, Self>) -> EditResponse<BlurPaths> {
        cx.edit_response()
    }
}

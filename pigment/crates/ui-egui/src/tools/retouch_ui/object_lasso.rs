//! Pigment (B16): Object Selection's Lasso mode (PORTS-B row 34). In Lasso mode the tool draws an outline around the
//! object with the framework `LassoTool` that Patch and Content-Aware Move already use (`RetouchTools.lasso`), and the
//! closed outline runs `select.object` with `"lasso"`. A click with no outline keeps the Rectangle mode's click: the
//! Object Finder's object, or a Quick Selection dab with Object Finder off.

use craft::behavior::PixelSize;
use craft::behavior::geometry::SelectionOperation;
use craft::behavior::kurbo::{Point, Rect};
use craft::imaging::ui::select::{LassoTool, SelectEvent, SelectPhase, SelectionProbe, SelectionShape};
use craft::keymap::Mods;
use serde_json::json;

use crate::PhotocraftApp;
use crate::canvas::tools::selection::PcSelection;
use crate::state::{ObjectMode, Tool};

/// The lasso is Object Selection's: the tool is Object Selection and its Mode is Lasso.
pub(crate) fn active(app: &PhotocraftApp) -> bool {
    app.ui.tool == Tool::ObjectSelection && app.ui.tool_options.object_mode == ObjectMode::Lasso
}

/// The document as the retouch lasso sees it. For Object Selection's lasso every press draws: a press inside the
/// selection is never the lasso's selection drag, because Object Selection decides that itself
/// (`RetouchTool::drags_outline`, with Object Finder on), as the Rectangle mode does.
pub(crate) struct LassoProbe {
    selection: PcSelection,
    object: bool,
}

impl LassoProbe {
    pub(crate) fn of(app: &PhotocraftApp) -> Self {
        Self { selection: PcSelection::of(app), object: active(app) }
    }

    /// Object Selection's lasso, not Patch's or Content-Aware Move's.
    pub(crate) fn object(&self) -> bool {
        self.object
    }
}

impl SelectionProbe for LassoProbe {
    fn document(&self) -> u64 {
        self.selection.document()
    }

    fn size(&self) -> PixelSize {
        self.selection.size()
    }

    fn has_selection(&self) -> bool {
        self.selection.has_selection()
    }

    fn inside_selection(&self, at: Point) -> bool {
        !self.object && self.selection.inside_selection(at)
    }

    fn bounds(&self) -> Option<Rect> {
        self.selection.bounds()
    }

    fn floating(&self) -> bool {
        !self.object && self.selection.floating()
    }

    fn on_floating(&self, at: Point) -> bool {
        !self.object && self.selection.on_floating(at)
    }
}

/// The press of an Object Selection lasso, for its click: the lasso reports a click only as a Deselect, and only in
/// New, so the tool keeps where and with which keys it was pressed.
#[derive(Default)]
pub(crate) struct LassoClick {
    press: Option<([f64; 2], Mods)>,
    released: Option<([f64; 2], Mods)>,
}

impl LassoClick {
    pub(crate) fn press(&mut self, at: [f64; 2], mods: Mods) {
        self.press = Some((at, mods));
        self.released = None;
    }

    pub(crate) fn release(&mut self) {
        self.released = self.press.take();
    }

    pub(crate) fn cancel(&mut self) {
        *self = Self::default();
    }
}

/// Runs what Object Selection's lasso reported, before the retouch family's own handling; `true` when the lasso was
/// Object Selection's (its events are then taken).
pub(crate) fn drain(app: &mut PhotocraftApp, click: &mut LassoClick, lasso: &mut LassoTool) -> bool {
    if app.ui.tool != Tool::ObjectSelection {
        click.cancel();
        return false;
    }
    if !active(app) {
        // Rectangle mode: an outline left open between clicks when the Mode changed is dropped.
        lasso.reset();
        lasso.take_events();
        click.cancel();
        return true;
    }
    let mut closed = false;
    for event in lasso.take_events() {
        if let SelectEvent::Commit { shape: SelectionShape::Polygon(points), operation, .. } = event {
            closed = true;
            finish_object_lasso(app, &points, operation);
        }
    }
    // A release that closed nothing and left no outline open between clicks was a click.
    if let Some((at, mods)) = click.released.take()
        && !closed
        && lasso.phase() == SelectPhase::Idle
    {
        super::finish_object_selection(app, at, at, mods);
    }
    true
}

/// Object Selection in Lasso mode: the object inside the closed outline, combined with the selection as the outline's
/// press decided (the bar's mode, ⇧ adds, ⌥ subtracts).
pub fn finish_object_lasso(app: &mut PhotocraftApp, points: &[Point], operation: SelectionOperation) {
    // Indexed Color and Bitmap: the reference application's alert, as the rectangle gives it (#12867).
    if let Some(why) = app.session.active().and_then(|st| photocraft_engine::smartselect_cmds::object_mode_refusal(st.doc.mode)) {
        crate::object_finder::clear(app);
        let _ = crate::dialogs::alerts::alert(app, tl!(why));
        return;
    }
    let o = &app.ui.tool_options;
    let lasso: Vec<[f64; 2]> = points.iter().map(|p| [p.x, p.y]).collect();
    let params = json!({
        "lasso": lasso,
        "mode": crate::tool_feedback::mode_name(operation),
        "sampleAllLayers": o.sample_all.object_selection,
        "hardEdge": o.object_hard_edge,
        "objectSubtract": o.object_subtract,
    });
    let r = app.run("select.object", params);
    crate::object_finder::clear(app);
    super::report_smart_result(app, r, tl!("Object Selection found nothing there — try a tighter outline"));
}

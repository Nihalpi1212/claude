//! Pigment: the Lens Correction workspace's own canvas tools (PORTS-B row 25): Remove Distortion, Straighten and Move
//! Grid. Hand and Zoom are the framework's. Each tool works in canvas units (the proxy's pixels), converts to document
//! pixels with the ratio [`picture`](LensTools::picture) gives, and collects [`LensEdit`]s the workspace applies after
//! the pass, as Adaptive Wide Angle's Constraint tool does.

use craft::behavior::kurbo::Point;
use craft::behavior::{CancelReason, Cursor, PaintedCursor};
use craft::ui::canvas::{CanvasTool, ToolAction, ToolContext, ToolPath, ToolPointer};
use craft::ui::primitives::{Draw, PaintShape, StrokeWidth};

/// A Straighten line shorter than this many screen points does nothing (Wide Angle's dead zone).
const DRAG_MINIMUM: f32 = 6.0;

/// What a tool asks of the workspace's fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LensEdit {
    /// Remove Distortion's new value (−100..=100).
    Distortion(f64),
    /// The tilt the Straighten line measured: `angle` moves by it (`photocraft_algo::lens::straighten_angle`).
    Straighten(f64),
    /// The grid's new offset from the image centre, in document pixels.
    GridOffset([f64; 2]),
}

/// The picture the tools work on: its size in canvas units and document pixels per canvas unit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Picture {
    canvas: [f64; 2],
    scale: [f64; 2],
}

impl Default for Picture {
    fn default() -> Self {
        Picture { canvas: [1.0, 1.0], scale: [1.0, 1.0] }
    }
}

impl Picture {
    /// A canvas of `canvas` pixels showing a document of `document` pixels.
    pub(crate) fn new(canvas: [u32; 2], document: [u32; 2]) -> Self {
        let ratio = |d: u32, c: u32| if c == 0 { 1.0 } else { f64::from(d) / f64::from(c) };
        Picture { canvas: [f64::from(canvas[0].max(1)), f64::from(canvas[1].max(1))], scale: [ratio(document[0], canvas[0]), ratio(document[1], canvas[1])] }
    }

    fn centre(&self) -> Point {
        Point::new(self.canvas[0] / 2.0, self.canvas[1] / 2.0)
    }

    fn half_diagonal(&self) -> f64 {
        (self.canvas[0].hypot(self.canvas[1]) / 2.0).max(1.0)
    }

    fn in_document(&self, p: Point) -> [f64; 2] {
        [p.x * self.scale[0], p.y * self.scale[1]]
    }

    fn inside(&self, p: Point) -> bool {
        (0.0..=self.canvas[0]).contains(&p.x) && (0.0..=self.canvas[1]).contains(&p.y)
    }
}

fn canvas_point(cx: &ToolContext<'_>, pointer: &ToolPointer) -> Option<Point> {
    cx.space().map(|space| space.view.to_doc(pointer.pos))
}

/// Remove Distortion (D): a drag toward the centre pinches (positive, corrects barrel distortion), away from it
/// bulges (negative), ±100 over half the preview's diagonal, as the JavaScript Pigment's tool did (its factor was
/// 150; PORTS-B row 25 says 100).
#[derive(Clone, Debug, Default)]
pub(crate) struct DistortionTool {
    picture: Picture,
    /// The value the fields hold now; a press starts from it.
    current: f64,
    /// The press: its radius from the centre and the value then.
    press: Option<(f64, f64)>,
    edits: Vec<LensEdit>,
}

impl DistortionTool {
    pub(crate) fn picture(&mut self, picture: Picture, current: f64) {
        self.picture = picture;
        self.current = current;
    }

    pub(crate) fn take_edits(&mut self) -> Vec<LensEdit> {
        std::mem::take(&mut self.edits)
    }

    pub(crate) fn dragging(&self) -> bool {
        self.press.is_some()
    }

    /// The value a drag from radius `r0` (starting at `d0`) to radius `r` gives.
    pub(crate) fn value(&self, d0: f64, r0: f64, r: f64) -> f64 {
        (d0 - (r - r0) / self.picture.half_diagonal() * 100.0).round().clamp(-100.0, 100.0)
    }

    fn radius(&self, p: Point) -> f64 {
        p.distance(self.picture.centre())
    }
}

impl CanvasTool for DistortionTool {
    fn press(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) -> ToolAction {
        let Some(at) = canvas_point(cx, pointer).filter(|p| self.picture.inside(*p)) else { return ToolAction::Ignored };
        self.press = Some((self.radius(at), self.current));
        ToolAction::Claimed
    }

    fn drag(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) {
        let (Some((r0, d0)), Some(at)) = (self.press, canvas_point(cx, pointer)) else { return };
        let v = self.value(d0, r0, self.radius(at));
        if v != self.current {
            self.current = v;
            self.edits.push(LensEdit::Distortion(v));
        }
    }

    fn release(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) {
        self.drag(pointer, cx);
        self.press = None;
    }

    fn cancel(&mut self, _: CancelReason, _: &mut ToolContext<'_>) {
        // The value goes back to the press's.
        if let Some((_, d0)) = self.press.take()
            && d0 != self.current
        {
            self.current = d0;
            self.edits.push(LensEdit::Distortion(d0));
        }
    }

    fn paint(&self, _: &Draw<'_>, _: &ToolContext<'_>) {}

    fn cursor(&self, _: &ToolContext<'_>) -> Cursor {
        PaintedCursor::Crosshair.into()
    }

    fn command_form(&self) -> ToolPath {
        ToolPath::Command("the Remove Distortion slider of the Custom tab")
    }
}

/// Straighten (A): a line drawn along what should be level or upright turns the image by the line's tilt.
#[derive(Clone, Debug, Default)]
pub(crate) struct StraightenTool {
    picture: Picture,
    drag: Option<[Point; 2]>,
    edits: Vec<LensEdit>,
}

impl StraightenTool {
    pub(crate) fn picture(&mut self, picture: Picture) {
        self.picture = picture;
    }

    pub(crate) fn take_edits(&mut self) -> Vec<LensEdit> {
        std::mem::take(&mut self.edits)
    }

    /// The line being drawn, in canvas units.
    #[cfg(test)]
    pub(crate) fn draft(&self) -> Option<[Point; 2]> {
        self.drag
    }
}

impl CanvasTool for StraightenTool {
    fn press(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) -> ToolAction {
        let Some(at) = canvas_point(cx, pointer).filter(|p| self.picture.inside(*p)) else { return ToolAction::Ignored };
        self.drag = Some([at, at]);
        ToolAction::Claimed
    }

    fn drag(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) {
        if let (Some(drag), Some(at)) = (self.drag.as_mut(), canvas_point(cx, pointer)) {
            drag[1] = at;
        }
    }

    fn release(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) {
        let Some([a, _]) = self.drag.take() else { return };
        let (Some(b), Some(space)) = (canvas_point(cx, pointer), cx.space()) else { return };
        if space.view.to_screen(a).distance(space.view.to_screen(b)) > DRAG_MINIMUM {
            let tilt = photocraft_algo::lens::straighten_angle(self.picture.in_document(a), self.picture.in_document(b));
            if tilt.is_finite() {
                self.edits.push(LensEdit::Straighten(tilt));
            }
        }
    }

    fn cancel(&mut self, _: CancelReason, _: &mut ToolContext<'_>) {
        self.drag = None;
    }

    fn paint(&self, draw: &Draw<'_>, cx: &ToolContext<'_>) {
        // The theme's colour for a draft line on the canvas.
        let (Some([a, b]), Some(space), Some(style)) = (self.drag, cx.space(), cx.style()) else { return };
        let (a, b) = (space.view.to_screen(a), space.view.to_screen(b));
        draw.stroke(&PaintShape::Path(vec![a, b]), StrokeWidth::Medium, style.color(style.tokens.color.overlay.line));
    }

    fn cursor(&self, _: &ToolContext<'_>) -> Cursor {
        PaintedCursor::Crosshair.into()
    }

    fn command_form(&self) -> ToolPath {
        ToolPath::Command("the Angle field of the Custom tab")
    }
}

/// Move Grid (M): a drag moves the grid over the image.
#[derive(Clone, Debug, Default)]
pub(crate) struct MoveGridTool {
    picture: Picture,
    offset: [f64; 2],
    press: Option<(Point, [f64; 2])>,
    edits: Vec<LensEdit>,
}

impl MoveGridTool {
    pub(crate) fn picture(&mut self, picture: Picture, offset: [f64; 2]) {
        self.picture = picture;
        self.offset = offset;
    }

    pub(crate) fn take_edits(&mut self) -> Vec<LensEdit> {
        std::mem::take(&mut self.edits)
    }
}

impl CanvasTool for MoveGridTool {
    fn press(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) -> ToolAction {
        let Some(at) = canvas_point(cx, pointer) else { return ToolAction::Ignored };
        self.press = Some((at, self.offset));
        ToolAction::Claimed
    }

    fn drag(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) {
        let (Some((p0, o0)), Some(at)) = (self.press, canvas_point(cx, pointer)) else { return };
        let [dx, dy] = self.picture.in_document(Point::new(at.x - p0.x, at.y - p0.y));
        let next = [(o0[0] + dx).round(), (o0[1] + dy).round()];
        if next != self.offset {
            self.offset = next;
            self.edits.push(LensEdit::GridOffset(next));
        }
    }

    fn release(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) {
        self.drag(pointer, cx);
        self.press = None;
    }

    fn cancel(&mut self, _: CancelReason, _: &mut ToolContext<'_>) {
        if let Some((_, o0)) = self.press.take()
            && o0 != self.offset
        {
            self.offset = o0;
            self.edits.push(LensEdit::GridOffset(o0));
        }
    }

    fn paint(&self, _: &Draw<'_>, _: &ToolContext<'_>) {}

    fn cursor(&self, _: &ToolContext<'_>) -> Cursor {
        PaintedCursor::Crosshair.into()
    }

    fn command_form(&self) -> ToolPath {
        ToolPath::Command("the gridOffset field (automation)")
    }
}

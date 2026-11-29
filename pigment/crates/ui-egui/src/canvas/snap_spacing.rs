//! Pigment: Smart Guides' equal spacing and the distances shown during a Move drag (PORTS-B B9, rows 22 and 35).
//!
//! The framework's snapping (`craft::behavior::geometry::SnapTargets`) knows edges, centres, guides, the grid and the
//! selection, not gaps. With View › Snap, Snap To › Layers and View › Show › Smart Guides on, a moved box also snaps
//! where its gap to a neighbour equals the gap between two other layers in its row (or column), before or after
//! them, or where it sits centred between two layers, as the JavaScript Pigment's `lib/smart-guides.js`
//! `spacingTargets` did and as Photoshop's pink equal-spacing marks do. The spacing offset replaces the alignment
//! offset on an axis when it is closer (or nothing aligned there); [`snap_rect`] is the Move tool's one call.
//!
//! While a Move drag runs with Smart Guides on, [`show`] paints the equal gaps the box sits at, each labelled with
//! its value in the ruler unit, and on an axis without one the distance to the nearest layer beside the box (the
//! canvas edges where there is none), as Photoshop's distance labels do. It is an overlay only: nothing here changes
//! the document. The ⌘-hover and ⌥-duplicate distances stay upstream's (`move_distance`).

use std::sync::Arc;

use craft::behavior::kurbo::{self, Point, Rect, Vec2};
use craft::behavior::{Axis, CanvasView};
use craft::draw::ui::measure::box_distances;
use craft::keymap::{Mods, Platform};
use craft::ui::canvas::{ToolContext, snap_suspended, snap_tolerance};
use craft::ui::canvas_controls::{Measure, SmartGuides, SmartLine};
use craft::ui::contract::Show as _;
use photocraft_doc::{DocId, LayerId};
use photocraft_engine::snap::target_rect_of;

use crate::PhotocraftApp;

/// Closer than this (document units) a box edge sits on an equal-spacing position: moves are whole pixels.
const ON: f64 = 0.5;

/// One equal gap to mark: from `gap.0` to `gap.1` along `along` (`Axis::X`: a horizontal gap), drawn across at `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpacingMark {
    pub along: Axis,
    pub gap: (f64, f64),
    pub at: f64,
}

/// The neighbour boxes of the last pass, kept at `PhotocraftApp::snap_spacing`.
pub(crate) struct Cache {
    doc: DocId,
    revision: u64,
    exclude: Vec<LayerId>,
    boxes: Arc<Vec<[f64; 4]>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    Start,
    Centre,
    End,
}

/// A position one edge of the moved box may take, and the two gaps that are then equal (`None` across: the moved
/// box's middle).
struct Target {
    pos: f64,
    edge: Edge,
    gaps: [(f64, f64, Option<f64>); 2],
}

fn other(axis: Axis) -> Axis {
    match axis {
        Axis::X => Axis::Y,
        Axis::Y => Axis::X,
    }
}

/// The span of `b` along `axis`.
fn span(b: &[f64; 4], axis: Axis) -> (f64, f64) {
    match axis {
        Axis::X => (b[0], b[2]),
        Axis::Y => (b[1], b[3]),
    }
}

fn edges(b: &[f64; 4], axis: Axis) -> [f64; 3] {
    let (lo, hi) = span(b, axis);
    [lo, (lo + hi) / 2.0, hi]
}

fn edge_of(b: &[f64; 4], axis: Axis, edge: Edge) -> f64 {
    let e = edges(b, axis);
    match edge {
        Edge::Start => e[0],
        Edge::Centre => e[1],
        Edge::End => e[2],
    }
}

/// Whether `a` and `b` overlap along `axis` (touching does not count).
fn overlaps(a: &[f64; 4], b: &[f64; 4], axis: Axis) -> bool {
    let (a0, a1) = span(a, axis);
    let (b0, b1) = span(b, axis);
    a0 < b1 && b0 < a1
}

/// The equal-spacing positions of `r` along `along` among `boxes` (`spacingTargets`): for each box and the nearest
/// box that starts after it in `r`'s row, the position after the pair and the one before it with the same gap, and
/// the position centred between them when `r` fits. Only boxes that overlap `r` across `along` count. The JavaScript
/// paired neighbours in sorted order; here each box pairs with the first one that starts past its end, so a box
/// spanning the row (an artboard, a full-canvas layer) does not hide the pairs beside it.
fn targets(r: &[f64; 4], boxes: &[[f64; 4]], along: Axis) -> Vec<Target> {
    let across = other(along);
    let mut row: Vec<[f64; 4]> = boxes
        .iter()
        .filter(|b| b.iter().all(|v| v.is_finite()) && overlaps(b, r, across) && span(b, along).1 > span(b, along).0)
        .copied()
        .collect();
    row.sort_by(|a, b| span(a, along).0.total_cmp(&span(b, along).0));
    let (r0, r1) = span(r, along);
    let w = r1 - r0;
    let mut out = Vec::new();
    for a in &row {
        let (a0, a1) = span(a, along);
        let i = row.partition_point(|c| span(c, along).0 <= a1);
        let Some(c) = row.get(i) else { continue };
        let (c0, c1) = span(c, along);
        let gap = c0 - a1;
        if !(gap > 0.0) {
            continue;
        }
        let (p0, p1) = span(a, across);
        let (q0, q1) = span(c, across);
        let at = (p0.max(q0) + p1.min(q1)) / 2.0;
        let pair = (a1, c0, Some(at));
        out.push(Target { pos: c1 + gap, edge: Edge::Start, gaps: [pair, (c1, c1 + gap, None)] });
        out.push(Target { pos: a0 - gap, edge: Edge::End, gaps: [pair, (a0 - gap, a0, None)] });
        if gap > w {
            let half = (gap - w) / 2.0;
            out.push(Target { pos: (a1 + c0) / 2.0, edge: Edge::Centre, gaps: [(a1, a1 + half, None), (c0 - half, c0, None)] });
        }
    }
    out
}

/// The offset along `along` that puts `r` on its nearest equal-spacing position within `tol`.
fn best(r: &[f64; 4], boxes: &[[f64; 4]], along: Axis, tol: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for t in targets(r, boxes, along) {
        let d = t.pos - edge_of(r, along, t.edge);
        if d.abs() <= tol && best.is_none_or(|b| d.abs() < b.abs() - 1e-9) {
            best = Some(d);
        }
    }
    best
}

/// The equal gaps `r` sits at along `along` (`spacingMarks`): those of the position it is nearest to.
fn marks_at(r: &[f64; 4], boxes: &[[f64; 4]], along: Axis) -> Vec<SpacingMark> {
    let (m0, m1) = span(r, other(along));
    let hit = targets(r, boxes, along)
        .into_iter()
        .map(|t| ((t.pos - edge_of(r, along, t.edge)).abs(), t))
        .filter(|(d, _)| *d < ON)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    hit.map(|(_, t)| t.gaps.iter().map(|&(from, to, at)| SpacingMark { along, gap: (from, to), at: at.unwrap_or((m0 + m1) / 2.0) }).collect())
        .unwrap_or_default()
}

/// Equal spacing for `r` among `boxes` within `tol`: the offset per axis (x, then y) that puts it on an
/// equal-spacing position, and the gaps marked with it moved by those offsets.
pub(crate) fn spacing(r: [f64; 4], boxes: &[[f64; 4]], tol: f64) -> (Option<f64>, Option<f64>, Vec<SpacingMark>) {
    let dx = best(&r, boxes, Axis::X, tol);
    let dy = best(&r, boxes, Axis::Y, tol);
    let (x, y) = (dx.unwrap_or(0.0), dy.unwrap_or(0.0));
    let moved = [r[0] + x, r[1] + y, r[2] + x, r[3] + y];
    let mut marks = marks_at(&moved, boxes, Axis::X);
    marks.extend(marks_at(&moved, boxes, Axis::Y));
    (dx, dy, marks)
}

/// Whether equal spacing snaps: View › Snap, Snap To › Layers and Smart Guides (with Extras).
fn snaps(app: &PhotocraftApp) -> bool {
    let o = crate::snap_ui::options(app);
    o.on && o.layers && o.smart_guides
}

/// The other visible layers' boxes in document `idx`, as Snap To Layers takes them (`target_rect_of`), without the
/// layers a drag moves and without the Background. The same `Arc` comes back while the document revision and the
/// moving set stay.
fn boxes(app: &mut PhotocraftApp, idx: usize) -> Arc<Vec<[f64; 4]>> {
    let exclude = if app.session.active_index() == Some(idx) { crate::snap_ui::moving_set(app) } else { Vec::new() };
    let Some(st) = app.session.documents().get(idx) else { return Arc::default() };
    let (doc, revision) = (st.doc.id, st.revision);
    if let Some(c) = app.snap_spacing.as_ref().filter(|c| c.doc == doc && c.revision == revision && c.exclude == exclude) {
        return c.boxes.clone();
    }
    let d = &st.doc;
    let boxes: Vec<[f64; 4]> = d
        .walk()
        .into_iter()
        .filter(|(_, _, l)| l.visible && !exclude.contains(&l.id) && !d.is_background(l.id))
        .filter_map(|(_, _, l)| target_rect_of(d, l))
        .collect();
    let boxes = Arc::new(boxes);
    app.snap_spacing = Some(Cache { doc, revision, exclude, boxes: boxes.clone() });
    boxes
}

fn rect4(r: kurbo::Rect) -> [f64; 4] {
    let r = r.abs();
    [r.x0, r.y0, r.x1, r.y1]
}

/// The Move tool's snap of its moved box `rect` (document units) under `view` with `mods` held: the canvas's own
/// snap (`ToolContext::snap_rect`), except on an axis where an equal-spacing position is closer than what aligned
/// (or nothing aligned). Then the lines drawn are those the final box aligns on exactly.
pub(crate) fn snap_rect(app: &mut PhotocraftApp, cx: &mut ToolContext<'_>, rect: kurbo::Rect, mods: Mods, view: &CanvasView) -> Vec2 {
    let os = Platform::current();
    let (Some(tol), Some(idx)) = (snap_tolerance(view, mods, os, false), app.session.active_index()) else { return cx.snap_rect(rect) };
    if !snaps(app) || !rect.is_finite() {
        return cx.snap_rect(rect);
    }
    let boxes = boxes(app, idx);
    let r = rect4(rect);
    let (sx, sy) = (best(&r, &boxes, Axis::X, tol), best(&r, &boxes, Axis::Y, tol));
    if sx.is_none() && sy.is_none() {
        return cx.snap_rect(rect);
    }
    let exclude = crate::snap_ui::moving_set(app);
    let targets = crate::snap_ui::targets(app, idx, &exclude);
    let (align, lines) = targets.snap_rect(rect, tol);
    // A vertical line (`Axis::Y`) snapped x.
    let pick = |spacing: Option<f64>, aligned: f64, line_along: Axis| match spacing {
        Some(s) if !lines.iter().any(|l| l.along == line_along) || s.abs() < aligned.abs() - 1e-9 => s,
        _ => aligned,
    };
    let delta = Vec2::new(pick(sx, align.x, Axis::Y), pick(sy, align.y, Axis::X));
    let (_, lines) = targets.snap_rect(rect + delta, 1e-6);
    cx.add_snapped(lines);
    delta
}

/// The distance along `along` from `moved` to the nearest box beside it that overlaps it across, else to the canvas
/// edges: the measures and dashed extensions of `box_distances` that run along `along`.
fn nearest(moved: Rect, boxes: &[[f64; 4]], canvas: Rect, along: Axis, label: &dyn Fn(f64, Axis) -> String) -> (Vec<SmartLine>, Vec<Measure>) {
    let m = rect4(moved);
    let (m0, m1) = span(&m, along);
    let gap = |b: &[f64; 4]| {
        let (b0, b1) = span(b, along);
        if b0 >= m1 {
            Some(b0 - m1)
        } else if b1 <= m0 {
            Some(m0 - b1)
        } else {
            None
        }
    };
    let neighbour = boxes
        .iter()
        .filter(|b| overlaps(b, &m, other(along)))
        .filter_map(|b| gap(b).map(|g| (g, b)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, b)| Rect::new(b[0], b[1], b[2], b[3]));
    let (lines, measures) = box_distances(moved, neighbour.unwrap_or(canvas), label);
    // A distance along x runs horizontally; its extension is vertical.
    let runs = |a: Point, b: Point| match along {
        Axis::X => (a.y - b.y).abs() < 1e-9 && (a.x - b.x).abs() > 0.0,
        Axis::Y => (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() > 0.0,
    };
    let lines = lines.into_iter().filter(|l| !runs(l.a, l.b)).collect();
    let measures = measures.into_iter().filter(|d| runs(d.a, d.b)).collect();
    (lines, measures)
}

/// What [`show`] paints now with `mods` held: during a Move tool layer drag with Smart Guides on, the equal gaps the
/// moved box sits at, each labelled, and on an axis without them the distance to the nearest neighbour (or the
/// canvas edges). `None` outside such a drag, during an ⌥-drag duplicate (upstream's `move_distance` measures
/// the copy then) and with an open Free Transform.
pub(crate) fn overlay(app: &mut PhotocraftApp, mods: Mods) -> Option<(Vec<SmartLine>, Vec<Measure>)> {
    if !app.ui.view.shows(app.ui.view.show.smart_guides) || app.ui.transform.is_some() || crate::move_mods::duplicated(app) {
        return None;
    }
    let (r, d) = app.canvas_tools.mover.dragged_box()?;
    let idx = app.session.active_index()?;
    let marks_on = snaps(app) && !snap_suspended(mods, Platform::current(), false);
    let boxes = boxes(app, idx);
    let st = app.session.active()?;
    let (dpi, size) = (f64::from(st.doc.resolution_dpi), st.doc.size);
    let ur = &app.session.prefs().units_and_rulers;
    let label = |len: f64, axis: Axis| {
        let extent = (match axis {
            Axis::X => size.width,
            _ => size.height,
        }) as f64;
        format!("{} {}", ur.format(len, dpi, extent), ur.rulers.suffix())
    };
    let moved = [r[0] + d[0], r[1] + d[1], r[2] + d[0], r[3] + d[1]];
    let moved_rect = Rect::new(moved[0], moved[1], moved[2], moved[3]);
    let canvas = Rect::new(0.0, 0.0, f64::from(size.width), f64::from(size.height));
    let (mut lines, mut measures) = (Vec::new(), Vec::new());
    for along in [Axis::X, Axis::Y] {
        let marks = if marks_on { marks_at(&moved, &boxes, along) } else { Vec::new() };
        if marks.is_empty() {
            let (l, m) = nearest(moved_rect, &boxes, canvas, along, &label);
            lines.extend(l);
            measures.extend(m);
            continue;
        }
        for m in marks {
            let point = |s: f64| match m.along {
                Axis::X => Point::new(s, m.at),
                Axis::Y => Point::new(m.at, s),
            };
            measures.push(Measure::new(point(m.gap.0), point(m.gap.1)).labelled(label(m.gap.1 - m.gap.0, m.along)));
        }
    }
    Some((lines, measures))
}

/// Paints [`overlay`] over the canvas `rect` in the Smart Guides colour.
pub(crate) fn show(app: &mut PhotocraftApp, ui: &mut egui::Ui, canvas: egui::Rect) {
    let mods = craft::ui::runtime::pointer::frame(ui.ctx()).mods;
    let Some((lines, measures)) = overlay(app, mods) else { return };
    let guides = SmartGuides::new(&lines, &measures);
    let guides = match crate::snap_ui::smart_guide_color(app) {
        Some(color) => guides.color(color),
        None => guides,
    };
    guides.show_at(ui, canvas);
}

#[cfg(test)]
mod tests;

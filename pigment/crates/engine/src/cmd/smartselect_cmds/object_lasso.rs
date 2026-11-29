//! Pigment (B16): Object Selection's Lasso mode and Object Subtract (PORTS-B row 34).
//!
//! - `"lasso": [[x, y], …≥3]` finds the object inside a drawn outline: GrabCut's probable
//!   foreground is the polygon (even-odd, sampled at pixel centres), and the rest of its padded
//!   window is background, as the rectangle mode does with its rectangle.
//! - `"objectSubtract": false` with mode `subtract` removes the drawn region itself (the
//!   rectangle, or the polygon as the Lasso tool draws it) with no object search: Photoshop's
//!   Object Subtract off, and the JavaScript Pigment's `plain()`. It is ignored in other modes.
//!
//! Hard Edge (upstream's) shapes the lasso's object as it shapes the rectangle's.

use std::cell::RefCell;

use photocraft_algo::selection as sel;

use serde_json::{Value, json};

use super::{Rect, SelectionMode, apply, b, bad, check_sampled_pixels, grabcut, mode, object_edge, rect_param, select_mask_edits, with_sampler};
use crate::{EngineError, Result, Session};

const CMD: &str = "select.object";

/// Object Selection's working-resolution budget (pixels), as the rectangle mode uses it.
const WORK_PX: usize = 160_000;

/// The call when it uses a Pigment key (`lasso`, or a rectangle with `objectSubtract: false` in
/// subtract mode); `None` leaves it to upstream's body.
pub(super) fn try_run(s: &mut Session, p: &Value) -> Result<Option<Value>> {
    let object_subtract = match p.get("objectSubtract") {
        None => true,
        Some(v) => v.as_bool().ok_or_else(|| bad(CMD, "objectSubtract must be true or false"))?,
    };
    let lasso = match p.get("lasso") {
        None => None,
        Some(v) => Some(lasso_points(v)?),
    };
    if lasso.is_some() && (p.get("rect").is_some() || p.get("point").is_some()) {
        return Err(bad(CMD, "give one of \"rect\", \"lasso\" or \"point\""));
    }
    let m = mode(p, "replace");
    let plain = m == SelectionMode::Subtract && !object_subtract;
    match lasso {
        Some(pts) if plain => plain_subtract(s, Drawn::Polygon(&pts)).map(Some),
        Some(pts) => object_in_lasso(s, p, &pts, m).map(Some),
        None if plain => match rect_param(p) {
            Some(r) => plain_subtract(s, Drawn::Rect(r)).map(Some),
            // A point (the Object Finder) has no drawn region: upstream subtracts its object.
            None => Ok(None),
        },
        None => Ok(None),
    }
}

/// `"lasso"`: at least 3 and at most [`select_mask_edits::MAX_EDIT_POINTS`] `[x, y]` pairs of
/// finite numbers within ±10⁷.
fn lasso_points(v: &Value) -> Result<Vec<(f32, f32)>> {
    let list = v.as_array().ok_or_else(|| bad(CMD, "lasso must be an array of [x, y] points"))?;
    if list.len() < 3 {
        return Err(bad(CMD, "lasso needs at least 3 points"));
    }
    if list.len() > select_mask_edits::MAX_EDIT_POINTS {
        return Err(bad(CMD, &format!("lasso holds more than {} points", select_mask_edits::MAX_EDIT_POINTS)));
    }
    let coord = |v: &Value| v.as_f64().filter(|v| v.is_finite() && v.abs() <= 1e7).map(|v| v as f32);
    let point = |q: &Value| {
        let xy = q.as_array().filter(|a| a.len() == 2)?;
        Some((coord(xy.first()?)?, coord(xy.get(1)?)?))
    };
    list.iter().map(point).collect::<Option<Vec<_>>>().ok_or_else(|| bad(CMD, "lasso points must be [x, y] pairs of finite numbers"))
}

/// The pixels the polygon's points span (whole pixels, outward).
fn polygon_bounds(pts: &[(f32, f32)]) -> Rect {
    let (mut lo, mut hi) = ((f32::INFINITY, f32::INFINITY), (f32::NEG_INFINITY, f32::NEG_INFINITY));
    for &(x, y) in pts {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    if !(lo.0 <= hi.0 && lo.1 <= hi.1) {
        return Rect::EMPTY;
    }
    Rect::new(lo.0.floor() as i32, lo.1.floor() as i32, hi.0.ceil() as i32, hi.1.ceil() as i32)
}

/// Even-odd point-in-polygon at pixel centres, with the crossings of the last row asked kept:
/// GrabCut's trimap asks row by row, so each row costs one pass over the edges.
pub(super) struct Inside<'a> {
    pts: &'a [(f32, f32)],
    row: RefCell<(Option<i32>, Vec<f32>)>,
}

impl<'a> Inside<'a> {
    pub(super) fn new(pts: &'a [(f32, f32)]) -> Self {
        Self { pts, row: RefCell::new((None, Vec::new())) }
    }

    pub(super) fn contains(&self, x: i32, y: i32) -> bool {
        let mut row = self.row.borrow_mut();
        if row.0 != Some(y) {
            let cy = y as f32 + 0.5;
            let xs = &mut row.1;
            xs.clear();
            // An edge a→b crosses the row iff top <= cy < bottom (`selection::polygon`'s rule).
            for (&a, &b) in self.pts.iter().zip(self.pts.iter().cycle().skip(1)) {
                let (top, bottom) = if a.1 < b.1 { (a, b) } else { (b, a) };
                if top.1 <= cy && cy < bottom.1 {
                    xs.push(top.0 + (cy - top.1) / (bottom.1 - top.1) * (bottom.0 - top.0));
                }
            }
            xs.sort_by(f32::total_cmp);
            row.0 = Some(y);
        }
        let cx = x as f32 + 0.5;
        row.1.partition_point(|v| *v < cx) % 2 == 1
    }
}

/// `select.object` with `"lasso"`: the object GrabCut finds inside the polygon.
fn object_in_lasso(s: &mut Session, p: &Value, pts: &[(f32, f32)], m: SelectionMode) -> Result<Value> {
    let all_layers = b(p, "sampleAllLayers", false);
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let bounds = polygon_bounds(pts);
    check_sampled_pixels(&d.doc, d.active_layer, all_layers, bounds)?;
    let canvas = d.doc.bounds();
    let inside = Inside::new(pts);
    let found = with_sampler(s, all_layers, |smp, doc| grabcut::object_select_in(smp, doc.bounds(), bounds, &|x, y| inside.contains(x, y), WORK_PX))?;
    apply(s, "Object Selection", object_edge(canvas, p, found.as_ref()).as_deref(), m)
}

/// A region the user drew.
enum Drawn<'a> {
    Rect(Rect),
    Polygon(&'a [(f32, f32)]),
}

/// Object Subtract off: the drawn region leaves the selection as it is, one history step. A
/// region off the canvas changes nothing.
fn plain_subtract(s: &mut Session, drawn: Drawn<'_>) -> Result<Value> {
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let canvas = d.doc.bounds();
    let had = d.doc.selection.is_some();
    let (band, mask) = match drawn {
        Drawn::Rect(r) => {
            let band = r.intersect(&canvas);
            let len = (band.width() as usize).saturating_mul(band.height() as usize);
            (band, crate::allocation::filled(len, 1.0f32, "subtracting an Object Selection rectangle")?)
        }
        // The Lasso tool's anti-aliased polygon, with the canvas's coordinate origin.
        Drawn::Polygon(pts) => {
            let band = polygon_bounds(pts).inflate(1).intersect(&canvas);
            (band, sel::polygon_window(pts, canvas, band, true))
        }
    };
    if band.is_empty() || !mask.iter().any(|v| *v > 0.0) {
        return Ok(json!({ "selected": had, "changed": false }));
    }
    let selected = s.edit("Object Selection", |doc, _| {
        doc.selection = sel::combine_band(doc.selection.as_ref(), &mask, band, SelectionMode::Subtract);
        Ok(doc.selection.is_some())
    })?;
    Ok(json!({ "selected": selected, "changed": true, "bounds": [band.x0, band.y0, band.width() as i32, band.height() as i32] }))
}

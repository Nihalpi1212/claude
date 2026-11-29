//! Pigment: Path Blur's on-image extras (PORTS-B row 24, package B11).
//!
//! `filter.blurGallery.pathBlur` takes, besides upstream's keys:
//! - `centered` (bool, true: Centered Blur; `centeredBlur`, the JavaScript Pigment's name, is
//!   read too) and `mode` (`basic` or `rearSyncFlash`);
//! - in each `paths` object: `knots` (`[{"anchor":[x,y],"in":[x,y],"out":[x,y]}]`, fractions of
//!   the bounds; a knot without handles is a corner), `endSpeeds` (`[start, end]`, px) and
//!   `endShapes` (`[[dx,dy],[dx,dy]]`, the blur direction at each end).
//!
//! Knots replace the path's `points`: the anchors become its points, so a path of corner knots
//! is the plain Path Blur. Every count and number is clamped for the panic hunt.

use photocraft_algo::{BlurPath, FilterParams, Knot, MAX_EXTRA_PATHS, MAX_KNOTS, PathExtras, PathMode, PathShape};
use serde_json::Value;

/// The Path Blur command.
pub const ID: &str = "filter.blurGallery.pathBlur";
/// The fastest end speed, px (the Speed limit of #708).
pub const MAX_SPEED: f32 = 500.0;
/// Anchors and handles stay within this many bounds of the image (fractions).
const REACH: f32 = 10.0;

/// A finite `[x, y]` within `±limit`.
fn pair(v: &Value, limit: f32) -> Option<[f32; 2]> {
    let a = v.as_array()?;
    let x = a.first()?.as_f64()? as f32;
    let y = a.get(1)?.as_f64()? as f32;
    (x.is_finite() && y.is_finite()).then(|| [x.clamp(-limit, limit), y.clamp(-limit, limit)])
}

/// A knot: its anchor, and the handles that are numbers.
fn knot(v: &Value) -> Option<Knot> {
    Some(Knot {
        anchor: pair(v.get("anchor")?, REACH)?,
        handle_in: v.get("in").and_then(|h| pair(h, REACH)),
        handle_out: v.get("out").and_then(|h| pair(h, REACH)),
    })
}

/// An end speed, px.
fn speed(v: &Value) -> Option<f32> {
    v.as_f64().filter(|s| s.is_finite()).map(|s| (s as f32).clamp(0.0, MAX_SPEED))
}

/// One `paths` object's extras.
fn shape(v: &Value) -> PathShape {
    let knots = v.get("knots").and_then(Value::as_array).map(|a| a.iter().filter_map(knot).take(MAX_KNOTS).collect()).unwrap_or_default();
    let two = |k: &str| v.get(k).and_then(Value::as_array).filter(|a| a.len() >= 2);
    let end_speeds = two("endSpeeds").and_then(|a| Some([speed(&a[0])?, speed(&a[1])?]));
    let end_shapes = two("endShapes").and_then(|a| Some([pair(&a[0], 1e3)?, pair(&a[1], 1e3)?]));
    PathShape { knots, end_speeds, end_shapes }
}

/// Path Blur's extras in `p`, or `None` when they leave the plain blur. The anchors of each
/// path's knots replace its points in `base`.
pub(crate) fn extras(p: &Value, base: &mut FilterParams) -> Option<PathExtras> {
    let FilterParams::PathBlur { paths } = base else { return None };
    // The same objects `filters_ext::path_blur` kept (it drops the ones that are not paths).
    let objects: Vec<&Value> = p
        .get("paths")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter(|e| serde_json::from_value::<BlurPath>((*e).clone()).is_ok()).collect())
        .unwrap_or_default();
    let shapes: Vec<PathShape> = objects.iter().take(MAX_EXTRA_PATHS.min(paths.len())).map(|v| shape(v)).collect();
    for (path, s) in paths.iter_mut().zip(&shapes) {
        if s.knots.len() >= 2 {
            path.points = s.knots.iter().map(|k| k.anchor).collect();
        }
    }
    let centered = ["centered", "centeredBlur"].iter().find_map(|k| p.get(*k).and_then(Value::as_bool)).unwrap_or(true);
    let mode = match p.get("mode").and_then(Value::as_str) {
        Some("rearSyncFlash") => PathMode::RearSyncFlash,
        _ => PathMode::Basic,
    };
    let extras = PathExtras { centered, mode, paths: shapes };
    (!extras.is_plain(paths)).then_some(extras)
}

#[cfg(test)]
mod tests;

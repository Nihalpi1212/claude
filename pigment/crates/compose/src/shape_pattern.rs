//! Pigment: a shape layer's pattern fill and pattern stroke, rendered.
//!
//! `photocraft-vector` renders a shape's pattern paint as transparent, since the pattern's pixels
//! live in the document. [`render_shape`] samples each pattern paint from the document's
//! patterns, laid out as a Pattern Fill layer seen through the shape's path is (Photoshop stores
//! a shape layer so): linked patterns start at the path's bounds, in the document's colour mode.

use photocraft_doc::{Document, Fill, ShapeLayer};
use photocraft_geom::Rect;
use photocraft_raster::Surface;
use photocraft_vector::Paint;
use photocraft_vector::sampled_paint::SampledPaint;

use crate::pattern::{Placement, Tile};

/// Does `sh` paint anything with a pattern?
pub fn has_pattern(sh: &ShapeLayer) -> bool {
    let pattern = |f: &Fill| matches!(f, Fill::Pattern { .. });
    sh.fill.as_ref().is_some_and(pattern) || sh.stroke.as_ref().is_some_and(|s| pattern(&s.paint))
}

/// The frame a linked pattern of `sh` starts at: the path's bounds on whole pixels, within
/// `canvas` (as `content::fill_frame` gives a fill layer with that path as its vector mask).
pub fn frame(sh: &ShapeLayer, canvas: Rect) -> Rect {
    match sh.path.control_bounds() {
        Some((x0, y0, x1, y1)) if !sh.path.inverted && [x0, y0, x1, y1].iter().all(|v| v.is_finite()) => {
            let clamp = |v: f64| v.clamp(f64::from(i32::MIN / 4), f64::from(i32::MAX / 4)) as i32;
            let b = Rect::new(clamp(x0.floor()), clamp(y0.floor()), clamp(x1.ceil()), clamp(y1.ceil())).intersect(&canvas);
            if b.is_empty() { canvas } else { b }
        }
        _ => canvas,
    }
}

/// The paint a pattern `f` of a shape in `doc` samples, laid out from `frame`. `None` for a
/// colour or a gradient, and for a pattern the document doesn't hold or can't paint (it stays
/// transparent, as before).
pub fn paint(doc: &Document, f: &Fill, frame: Rect) -> Option<Paint> {
    let Fill::Pattern { name, id, scale, angle, link, phase } = f else { return None };
    let pat = photocraft_doc::pattern::find(&doc.patterns, id, name)?;
    let tile = Tile::new_in(pat, doc.pixel_format().mode)?;
    let place = Placement::new(frame, *link, *phase, *scale, *angle);
    Some(Paint::Sampled(SampledPaint::new(move |x, y| tile.sample_area(&place, x, y))))
}

/// `sh`'s appearance over the canvas, as [`photocraft_vector::render_shape`] renders it, with its
/// pattern paints drawn from `doc`'s patterns.
pub fn render_shape(doc: &Document, sh: &ShapeLayer) -> Surface {
    let canvas = doc.bounds();
    if !has_pattern(sh) {
        return photocraft_vector::render_shape(sh, doc.pixel_format(), canvas);
    }
    let frame = frame(sh, canvas);
    photocraft_vector::sampled_paint::render_shape_with(sh, doc.pixel_format(), canvas, |f| paint(doc, f, frame))
}

#[cfg(test)]
#[path = "shape_pattern_tests.rs"]
mod tests;

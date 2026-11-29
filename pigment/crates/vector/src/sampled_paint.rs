//! Pigment: shape paints the caller samples, for pattern fills and pattern strokes.
//!
//! [`Paint::from_fill`] renders a pattern as transparent: the pattern's pixels live in the
//! document's pattern table, above this crate. A caller that has them (`photocraft-compose`'s
//! `shape_pattern`) builds a [`SampledPaint`] for each pattern paint and renders the shape with
//! [`render_shape_with`], so a pattern-filled or pattern-stroked shape shows its pattern.

use std::sync::Arc;

use photocraft_color::PixelFormat;
use photocraft_doc::{Fill, ShapeLayer};
use photocraft_geom::Rect;
use photocraft_raster::Surface;

use crate::{CompiledShape, DEFAULT_TOLERANCE, Paint};

/// Straight RGBA at a pixel centre `(x, y)` in document pixels.
type Sampler = dyn Fn(f64, f64) -> [f32; 4] + Send + Sync;

/// A colour sampled at each pixel centre.
#[derive(Clone)]
pub struct SampledPaint(Arc<Sampler>);

impl SampledPaint {
    pub fn new(f: impl Fn(f64, f64) -> [f32; 4] + Send + Sync + 'static) -> Self {
        SampledPaint(Arc::new(f))
    }

    /// Straight RGBA at `(x, y)`; a non-finite sample is transparent.
    pub fn at(&self, x: f64, y: f64) -> [f32; 4] {
        let p = (self.0)(x, y);
        if p.iter().all(|v| v.is_finite()) { p } else { [0.0; 4] }
    }
}

impl std::fmt::Debug for SampledPaint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SampledPaint")
    }
}

impl CompiledShape {
    /// This shape with its fill's paint and its stroke's paint replaced where `fill` or `stroke`
    /// gives one (the others stay as compiled).
    pub fn with_paints(mut self, fill: Option<Paint>, stroke: Option<Paint>) -> Self {
        if let (Some((_, p)), Some(new)) = (self.fill.as_mut(), fill) {
            *p = new;
        }
        if let (Some((_, p, _)), Some(new)) = (self.stroke.as_mut(), stroke) {
            *p = new;
        }
        self
    }
}

/// [`crate::render_shape`] with the paint `paint_of` gives for a fill or stroke paint, where it
/// gives one (the shape's pattern paints); the others render as upstream's.
pub fn render_shape_with(shape: &ShapeLayer, format: PixelFormat, clip: Rect, paint_of: impl Fn(&Fill) -> Option<Paint>) -> Surface {
    let fill = shape.fill.as_ref().and_then(&paint_of);
    let stroke = shape.stroke.as_ref().and_then(|s| paint_of(&s.paint));
    CompiledShape::new(shape, DEFAULT_TOLERANCE, clip).with_paints(fill, stroke).render(format, clip)
}

#[cfg(test)]
mod tests {
    use photocraft_color::Color;
    use photocraft_doc::ShapeStroke;

    use super::*;

    fn square() -> ShapeLayer {
        ShapeLayer { path: crate::shapes::rect(4.0, 4.0, 24.0, 24.0), fill: Some(Fill::Solid(Color::rgb(1.0, 0.0, 0.0))), ..Default::default() }
    }

    fn pixel(s: &Surface, x: i32, y: i32) -> [f32; 4] {
        let mut px = [[0.0f32; 4]];
        s.read_rgba_into(Rect::new(x, y, x + 1, y + 1), &mut px);
        px[0]
    }

    #[test]
    fn a_sampled_paint_replaces_the_fill_and_the_stroke() {
        let clip = Rect::new(0, 0, 32, 32);
        let mut sh = square();
        // Stripes: blue on even columns, green on odd ones.
        let stripes = SampledPaint::new(|x, _| if (x.floor() as i64) % 2 == 0 { [0.0, 0.0, 1.0, 1.0] } else { [0.0, 1.0, 0.0, 1.0] });
        let s = render_shape_with(&sh, PixelFormat::RGBA8, clip, |_| Some(Paint::Sampled(stripes.clone())));
        assert_eq!(pixel(&s, 10, 10), [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(pixel(&s, 11, 10), [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(pixel(&s, 1, 1)[3], 0.0, "outside the path");
        // Without a sampled paint it is upstream's render.
        assert_eq!(
            render_shape_with(&sh, PixelFormat::RGBA8, clip, |_| None).read_region(clip),
            crate::render_shape(&sh, PixelFormat::RGBA8, clip).read_region(clip)
        );
        // The stroke alone.
        sh.stroke = Some(ShapeStroke { width: 4.0, ..Default::default() });
        // The default stroke is black, the fill red: replace only the black.
        let s =
            render_shape_with(&sh, PixelFormat::RGBA8, clip, |f| matches!(f, Fill::Solid(c) if c.to_rgb()[0] < 0.5).then(|| Paint::Sampled(stripes.clone())));
        assert_eq!(pixel(&s, 16, 16), [1.0, 0.0, 0.0, 1.0], "the red fill stays");
        assert!(pixel(&s, 4, 16)[2] > 0.9 || pixel(&s, 4, 16)[1] > 0.9, "the stroke is striped: {:?}", pixel(&s, 4, 16));
    }

    #[test]
    fn a_non_finite_sample_is_transparent() {
        let p = SampledPaint::new(|_, _| [f32::NAN, 0.0, 0.0, 1.0]);
        assert_eq!(p.at(0.5, 0.5), [0.0; 4]);
        assert_eq!(format!("{:?}", Paint::Sampled(p)), "Sampled(SampledPaint)");
    }
}

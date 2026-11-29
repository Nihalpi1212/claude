//! Pigment: the GPU programs of Color and Vibrance and Grain (`compose.wgsl` `adjust()` kinds 9
//! with gains, and 18), mirroring `photocraft_compose::adjust_extra`. Clarity and Dehaze has no
//! program: the planner sends a stack holding it to the CPU.

use photocraft_compose::adjust::{Transfer, VIBRANCE_BOOST};
use photocraft_compose::adjust_extra;
use photocraft_doc::Adjustment;

use super::lower::Program;

fn transfer_exponent(t: Transfer) -> f32 {
    match t {
        Transfer::Srgb => 0.0,
        Transfer::Gamma(g) => g,
    }
}

pub(super) fn program(adj: &Adjustment, transfer: Transfer, depth: photocraft_color::SampleType) -> Program {
    let mut p = [[0.0f32; 4]; 4];
    let hdr = depth == photocraft_color::SampleType::F32;
    match adj {
        Adjustment::ColorVibrance { temperature, tint, vibrance, saturation } => {
            // The Vibrance kernel (compose::adjust::vibrance_px) with the white-balance gains in
            // p3 first (p2.w set), as adjust_extra::color_vibrance_px.
            let hi = if hdr { f32::MAX } else { 1.0 };
            p[0] = [vibrance.clamp(-100.0, 100.0) / 100.0, saturation.clamp(-100.0, 100.0) / 100.0, transfer_exponent(transfer), hi];
            let b = VIBRANCE_BOOST;
            p[1] = [b[0], b[1], b[2], b[3]];
            p[2] = [b[4], b[5], b[6], 0.0];
            if let Some(g) = adjust_extra::color_vibrance_gains(*temperature, *tint) {
                p[2][3] = 1.0;
                p[3] = [g[0], g[1], g[2], 0.0];
            }
            (9, p, None)
        }
        Adjustment::Grain { amount, size, roughness, seed } => {
            let amount = amount.clamp(0.0, 100.0) / 100.0;
            if amount.is_nan() || amount <= 0.0 {
                return (0, p, None);
            }
            p[0] = [amount, adjust_extra::grain_cell(*size), roughness.clamp(0.0, 100.0) / 100.0, adjust_extra::seed_salt(*seed) as f32];
            (18, p, None)
        }
        _ => (0, p, None),
    }
}

/// Pigment (BR2-H1): a stroked pattern shape split into its fill and its vector stroke (for its
/// clipped layers or its effects) keeps its pattern in the fill part, as the CPU's split does.
#[cfg(test)]
mod shape_split_tests {
    use photocraft_color::{Color, ColorMode, PixelFormat, SampleType};
    use photocraft_doc::{Document, Fill, Layer, LayerContent, Pattern, ShapeLayer, ShapeStroke, Size};
    use photocraft_geom::Rect;
    use photocraft_raster::Surface;

    use super::super::{Role, plan};

    #[test]
    fn a_split_pattern_shape_uploads_its_pattern_as_the_fill_part() {
        let mut d = Document::with_background("p", Size::new(64, 48), ColorMode::Rgb, SampleType::U8, Color::WHITE);
        let mut s = Surface::new(PixelFormat::RGBA8);
        s.fill_rect(Rect::new(0, 0, 8, 8), &[0.1, 0.3, 0.8, 1.0]);
        d.patterns.push(Pattern { id: "h1".into(), name: "H1".into(), width: 8, height: 8, surface: s });
        let pattern = Fill::Pattern { name: "H1".into(), scale: 1.0, id: "h1".into(), angle: 0.0, link: true, phase: (0.0, 0.0) };
        let mut sh = ShapeLayer {
            path: photocraft_vector::shapes::rect(9.0, 7.0, 40.0, 30.0),
            fill: Some(pattern),
            stroke: Some(ShapeStroke { width: 4.0, paint: Fill::Solid(Color::BLACK), ..Default::default() }),
            ..Default::default()
        };
        sh.cache = Some(photocraft_compose::shape_pattern::render_shape(&d, &sh));
        let shape = Layer::new("Shape", LayerContent::Shape(sh));
        let id = shape.id;
        d.layers.push(shape);
        let mut red = Layer::raster("Red", PixelFormat::RGBA8);
        red.surface_mut().unwrap().fill_rect(d.bounds(), &[1.0, 0.0, 0.0, 1.0]);
        red.clipped = true;
        d.layers.push(red);
        let p = plan(&d).unwrap();
        let part = |role: Role| {
            let t = p.passes.iter().filter_map(|q| q.tex.as_ref()).find(|t| t.layer == id && t.role == role).expect("the shape's part");
            t.surface.get().pixel(25, 18)
        };
        let fill = part(Role::Content);
        assert!((fill[2] - 0.8).abs() < 0.02 && fill[3] > 0.99, "the fill part holds the pattern: {fill:?}");
        assert!(part(Role::Stroke)[3] < 0.01, "the stroke part is empty inside");
    }
}

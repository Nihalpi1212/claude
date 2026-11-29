//! Pigment (B15): a pattern-filled shape renders the pattern a Pattern Fill layer seen through
//! the same path renders (Photoshop's shape layer), and a pattern stroke shows its pattern.

use photocraft_color::{Color, ColorMode, PixelFormat, SampleType};
use photocraft_doc::{Document, Fill, Layer, LayerContent, Pattern, ShapeLayer, ShapeStroke, Size, VectorMask};
use photocraft_geom::Rect;
use photocraft_raster::Surface;

use super::*;

fn checker() -> Pattern {
    let mut s = Surface::new(PixelFormat::RGBA8);
    s.fill_rect(Rect::new(0, 0, 8, 8), &[0.9, 0.85, 0.2, 1.0]);
    s.fill_rect(Rect::new(0, 0, 4, 4), &[0.1, 0.3, 0.8, 1.0]);
    s.fill_rect(Rect::new(4, 4, 8, 8), &[0.1, 0.3, 0.8, 1.0]);
    Pattern { id: "b15-checker".into(), name: "Checker".into(), width: 8, height: 8, surface: s }
}

fn fill(scale: f32, angle: f32, link: bool, phase: (f32, f32)) -> Fill {
    Fill::Pattern { name: "Checker".into(), scale, id: "b15-checker".into(), angle, link, phase }
}

fn doc(mode: ColorMode, depth: SampleType) -> Document {
    let mut d = Document::with_background("p", Size::new(64, 48), mode, depth, Color::WHITE);
    d.patterns.push(checker());
    d
}

fn diff(a: &Document, b: &Document) -> f32 {
    let (a, b) = (crate::flatten(a), crate::flatten(b));
    a.px.iter().zip(&b.px).flat_map(|(p, q)| p.iter().zip(q).map(|(u, v)| (u - v).abs())).fold(0.0, f32::max)
}

#[test]
fn a_pattern_shape_renders_as_a_pattern_fill_seen_through_its_path() {
    for mode in [ColorMode::Rgb, ColorMode::Grayscale, ColorMode::Cmyk] {
        for depth in [SampleType::U8, SampleType::U16, SampleType::F32] {
            for (scale, angle, link, phase) in [(1.0, 0.0, true, (0.0, 0.0)), (0.5, 30.0, false, (3.0, -2.0)), (2.0, -90.0, true, (1.0, 1.0))] {
                let path = photocraft_vector::shapes::rect(9.0, 7.0, 40.0, 30.0);
                let mut sh = ShapeLayer { path: path.clone(), fill: Some(fill(scale, angle, link, phase)), ..Default::default() };
                let mut with_shape = doc(mode, depth);
                sh.cache = Some(render_shape(&with_shape, &sh));
                with_shape.layers.push(Layer::new("Shape", LayerContent::Shape(sh)));
                let mut with_fill = doc(mode, depth);
                let mut l = Layer::new("Fill", LayerContent::Fill(fill(scale, angle, link, phase)));
                l.vector_mask = Some(VectorMask::new(path));
                with_fill.layers.push(l);
                let d = diff(&with_shape, &with_fill);
                // CMYK: the shape's CMYK pixels composite natively, a pattern fill layer through
                // display RGB (`cmyk::cmyk_pixels`), so the two round their inks apart a little.
                let tolerance = if mode == ColorMode::Cmyk { 0.06 } else { 0.02 };
                assert!(d < tolerance, "{mode:?}/{depth:?} {scale}/{angle}/{link}: {d}");
                // And it is not the white background (the pattern shows).
                let blank = doc(mode, depth);
                assert!(diff(&with_shape, &blank) > 0.3, "{mode:?}/{depth:?}: the pattern shows");
            }
        }
    }
}

#[test]
fn a_pattern_stroke_shows_its_pattern_and_a_missing_pattern_stays_transparent() {
    let d = doc(ColorMode::Rgb, SampleType::U8);
    let sh = ShapeLayer {
        path: photocraft_vector::shapes::rect(9.0, 7.0, 40.0, 30.0),
        fill: Some(Fill::Solid(Color::rgb(1.0, 0.0, 0.0))),
        stroke: Some(ShapeStroke { width: 6.0, paint: fill(1.0, 0.0, true, (0.0, 0.0)), ..Default::default() }),
        ..Default::default()
    };
    let s = render_shape(&d, &sh);
    let mut row = vec![[0.0f32; 4]; 40];
    s.read_rgba_into(Rect::new(9, 7, 49, 8), &mut row);
    assert!(row.iter().any(|p| p[2] > 0.7) && row.iter().any(|p| p[1] > 0.7 && p[0] > 0.7), "both checker colours on the stroke: {row:?}");
    let mut centre = [[0.0f32; 4]];
    s.read_rgba_into(Rect::new(28, 22, 29, 23), &mut centre);
    assert_eq!(centre[0], [1.0, 0.0, 0.0, 1.0], "the fill stays red");
    // No such pattern: the stroke is transparent (upstream's render), not a panic.
    let mut gone = ShapeLayer { fill: None, ..sh.clone() };
    gone.stroke.as_mut().unwrap().paint = Fill::Pattern { name: "Nope".into(), scale: 1.0, id: "nope".into(), angle: 0.0, link: true, phase: (0.0, 0.0) };
    let s = render_shape(&d, &gone);
    s.read_rgba_into(Rect::new(9, 7, 49, 8), &mut row);
    assert!(row.iter().all(|p| p[3] == 0.0), "{row:?}");
    // Without a pattern it is upstream's render.
    let plain = ShapeLayer { stroke: None, ..sh };
    assert_eq!(render_shape(&d, &plain).read_region(d.bounds()), photocraft_vector::render_shape(&plain, d.pixel_format(), d.bounds()).read_region(d.bounds()));
}

#[test]
fn hostile_placements_never_panic() {
    let d = doc(ColorMode::Rgb, SampleType::U8);
    for (scale, angle, phase) in [(0.0, 0.0, (0.0, 0.0)), (f32::NAN, f32::INFINITY, (f32::NAN, 1e30)), (1e-9, 1e9, (-1e30, 1e30))] {
        let sh = ShapeLayer { path: photocraft_vector::shapes::rect(9.0, 7.0, 40.0, 30.0), fill: Some(fill(scale, angle, true, phase)), ..Default::default() };
        let _ = render_shape(&d, &sh);
    }
    let huge =
        ShapeLayer { path: photocraft_vector::shapes::rect(-1e12, -1e12, 2e12, 2e12), fill: Some(fill(1.0, 0.0, true, (0.0, 0.0))), ..Default::default() };
    assert!(frame(&huge, d.bounds()) == d.bounds());
    let _ = render_shape(&d, &huge);
}

/// A stroked pattern shape with an effect or a clipped layer composites through
/// `shape_split` (the vector stroke above the clipped layers and interior effects): the fill
/// part must hold the pattern, not leave it to the fitted stroke (BR2-H1).
fn split_doc(fill_paint: Fill, stroke: ShapeStroke) -> Document {
    let mut d = doc(ColorMode::Rgb, SampleType::U8);
    let mut sh = ShapeLayer { path: photocraft_vector::shapes::rect(9.0, 7.0, 40.0, 30.0), fill: Some(fill_paint), stroke: Some(stroke), ..Default::default() };
    sh.cache = Some(render_shape(&d, &sh));
    d.layers.push(Layer::new("Shape", LayerContent::Shape(sh)));
    d
}

fn flat_px(d: &Document, x: usize, y: usize) -> [f32; 4] {
    crate::flatten(d).px[y * d.size.width as usize + x]
}

fn is_checker(p: [f32; 4]) -> bool {
    let near = |q: [f32; 3]| (0..3).all(|i| (p[i] - q[i]).abs() < 0.05);
    near([0.9, 0.85, 0.2]) || near([0.1, 0.3, 0.8])
}

#[test]
fn a_split_pattern_shape_keeps_its_pattern_under_clipped_layers_and_effects() {
    use photocraft_doc::{Effect, FxCommon};
    let black = ShapeStroke { width: 4.0, paint: Fill::Solid(Color::BLACK), ..Default::default() };
    // (a) A red layer clipped to the pattern shape shows inside it.
    let mut d = split_doc(fill(1.0, 0.0, true, (0.0, 0.0)), black.clone());
    let mut red = Layer::raster("Red", PixelFormat::RGBA8);
    red.surface_mut().unwrap().fill_rect(d.bounds(), &[1.0, 0.0, 0.0, 1.0]);
    red.clipped = true;
    d.layers.push(red);
    let p = flat_px(&d, 25, 18);
    assert!(p[0] > 0.95 && p[1] < 0.05 && p[2] < 0.05, "the clipped layer shows inside the shape: {p:?}");
    // The stroke stays above the clipped layer.
    let p = flat_px(&d, 9, 18);
    assert!(p[0] < 0.05 && p[1] < 0.05 && p[2] < 0.05, "black stroke on top: {p:?}");
    // (b) A Color Overlay covers the pattern interior.
    let mut d = split_doc(fill(1.0, 0.0, true, (0.0, 0.0)), black);
    if let Some(l) = d.layers.last_mut() {
        l.effects.items.push(Effect::ColorOverlay { common: FxCommon::new(photocraft_color::BlendMode::Normal, 1.0), color: Color::rgb(0.0, 0.0, 1.0) });
    }
    let p = flat_px(&d, 25, 18);
    assert!(p[0] < 0.05 && p[1] < 0.05 && p[2] > 0.95, "the overlay covers the interior: {p:?}");
    // (c) A pattern stroke (inside) over a solid fill, with a drop shadow, keeps its pattern.
    let stroke = ShapeStroke { width: 4.0, paint: fill(1.0, 0.0, true, (0.0, 0.0)), align: photocraft_doc::vector::StrokeAlign::Inside, ..Default::default() };
    let mut d = split_doc(Fill::Solid(Color::rgb(1.0, 0.0, 0.0)), stroke);
    if let Some(l) = d.layers.last_mut() {
        l.effects.items.push(Effect::DropShadow(photocraft_doc::Shadow {
            common: FxCommon::new(photocraft_color::BlendMode::Normal, 1.0),
            color: Color::BLACK,
            angle: 90.0,
            use_global_light: false,
            distance: 3.0,
            spread: 0.0,
            size: 0.0,
            contour: photocraft_doc::Contour::Linear,
            anti_alias: false,
            noise: 0.0,
            knocks_out: true,
        }));
    }
    for x in [10, 11] {
        let p = flat_px(&d, x, 18);
        assert!(is_checker(p), "the inside pattern stroke shows at x {x}: {p:?}");
    }
    let p = flat_px(&d, 25, 18);
    assert!(p[0] > 0.95 && p[1] < 0.05, "the red fill inside: {p:?}");
}

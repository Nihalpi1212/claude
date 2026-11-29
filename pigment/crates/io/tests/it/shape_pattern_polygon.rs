//! Pigment (B15): a shape layer's pattern fill and pattern stroke, and a smoothed polygon or
//! star, survive a PSD and a `.pigment` save and reopen.
//!
//! PSD stores the pattern paints in `vscg` and `vstk` (Photoshop's `patternLayer`, with Scale,
//! Angle, Link with Layer and Phase). It has no live polygon (upstream maps none), so a smoothed
//! star reopens from PSD as its outline; the native format keeps it live with its smooth flags.

use photocraft_color::{Color, ColorMode, PixelFormat, SampleType};
use photocraft_doc::{Document, Fill, Layer, LayerContent, LiveShape, Pattern, ShapeLayer, ShapeStroke, Size};
use photocraft_geom::Rect;
use photocraft_io::*;
use photocraft_raster::Surface;

fn checker(id: &str, name: &str, a: [f32; 4]) -> Pattern {
    let mut s = Surface::new(PixelFormat::RGBA8);
    s.fill_rect(Rect::new(0, 0, 8, 8), &[0.8, 0.8, 0.8, 1.0]);
    s.fill_rect(Rect::new(0, 0, 4, 4), &a);
    s.fill_rect(Rect::new(4, 4, 8, 8), &a);
    Pattern { id: id.into(), name: name.into(), width: 8, height: 8, surface: s }
}

fn shape(sh: ShapeLayer, name: &str) -> Layer {
    let mut sh = sh;
    sh.cache = Some(photocraft_vector::render_shape(&sh, PixelFormat::RGBA8, Rect::new(0, 0, 128, 96)));
    Layer::new(name, LayerContent::Shape(sh))
}

fn reopen(d: &Document, path: &str) -> Document {
    let r = export(d, path, &ExportOptions::default()).unwrap_or_else(|e| panic!("{path}: {e}"));
    import(path, &r.bytes).unwrap_or_else(|e| panic!("{path}: {e}")).document
}

fn shape_of<'a>(d: &'a Document, name: &str) -> &'a ShapeLayer {
    match &d.layers.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("no layer {name}")).content {
        LayerContent::Shape(s) => s,
        other => panic!("{name} is {}", other.kind_name()),
    }
}

/// `(name, id, scale, angle, link, phase)` of a pattern paint.
fn pattern(f: &Fill) -> (String, String, f32, f32, bool, (f32, f32)) {
    match f {
        Fill::Pattern { name, id, scale, angle, link, phase } => (name.clone(), id.clone(), *scale, *angle, *link, *phase),
        other => panic!("not a pattern: {other:?}"),
    }
}

fn close(a: (String, String, f32, f32, bool, (f32, f32)), b: (String, String, f32, f32, bool, (f32, f32)), what: &str) {
    let near = |x: f32, y: f32| (x - y).abs() < 1e-3;
    assert!(a.0 == b.0 && a.1 == b.1 && near(a.2, b.2) && near(a.3, b.3) && a.4 == b.4 && near(a.5.0, b.5.0) && near(a.5.1, b.5.1), "{what}: {a:?} / {b:?}");
}

fn pattern_doc() -> Document {
    pattern_doc_at(SampleType::U8)
}

fn pattern_doc_at(depth: SampleType) -> Document {
    let mut d = Document::with_background("p", Size::new(128, 96), ColorMode::Rgb, depth, Color::WHITE);
    let (bricks, dots) = (
        checker("1f6c1b0e-0000-4000-8000-00000000b015", "Bricks", [0.7, 0.2, 0.1, 1.0]),
        checker("2f6c1b0e-0000-4000-8000-00000000b015", "Dots", [0.1, 0.3, 0.8, 1.0]),
    );
    let sh = ShapeLayer {
        path: photocraft_vector::shapes::rect(16.0, 12.0, 96.0, 64.0),
        fill: Some(Fill::Pattern { name: bricks.name.clone(), scale: 0.5, id: bricks.id.clone(), angle: -30.0, link: false, phase: (3.0, -4.0) }),
        stroke: Some(ShapeStroke {
            width: 6.0,
            paint: Fill::Pattern { name: dots.name.clone(), scale: 2.0, id: dots.id.clone(), angle: 45.0, link: true, phase: (0.0, 0.0) },
            ..Default::default()
        }),
        ..Default::default()
    };
    d.patterns.extend([bricks, dots]);
    // The cache as the engine renders it (`refresh_shape`): the patterns drawn.
    let mut layer = shape(sh, "Patterned");
    if let LayerContent::Shape(sh) = &mut layer.content {
        sh.cache = Some(photocraft_compose::shape_pattern::render_shape(&d, sh));
    }
    d.layers.push(layer);
    d
}

#[test]
fn a_pattern_filled_and_stroked_shape_survives_psd_and_pigment() {
    let d = pattern_doc();
    let want = shape_of(&d, "Patterned");
    for path in ["x.psd", "x.pigment"] {
        let back = reopen(&d, path);
        let got = shape_of(&back, "Patterned");
        close(pattern(got.fill.as_ref().expect("a fill")), pattern(want.fill.as_ref().unwrap()), &format!("{path} fill"));
        close(pattern(&got.stroke.as_ref().expect("a stroke").paint), pattern(&want.stroke.as_ref().unwrap().paint), &format!("{path} stroke"));
        let mut ids: Vec<&str> = back.patterns.iter().map(|p| p.id.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["1f6c1b0e-0000-4000-8000-00000000b015", "2f6c1b0e-0000-4000-8000-00000000b015"], "{path}: both patterns are saved");
        // And it looks the same.
        let (a, b) = (photocraft_compose::flatten(&d), photocraft_compose::flatten(&back));
        let diff = a.px.iter().zip(&b.px).flat_map(|(p, q)| p.iter().zip(q).map(|(u, v)| (u - v).abs())).fold(0.0, f32::max);
        assert!(diff < 0.02, "{path}: the reopened shape differs by {diff}");
    }
}

/// The PSD written for a pattern shape carries the pattern fill (`PtFl`, as Photoshop writes a
/// new shape's fill) and the pattern stroke in `vstk` (Photoshop's `patternLayer`), each with its
/// angle and scale.
#[test]
fn the_psd_carries_pattern_layers_with_scale_and_angle() {
    let r = export(&pattern_doc(), "x.psd", &ExportOptions::default()).unwrap();
    let count = |needle: &[u8]| r.bytes.windows(needle.len()).filter(|w| *w == needle).count();
    assert!(count(b"PtFl") >= 1, "the fill: a pattern fill block (PtFl)");
    assert!(count(b"vstk") >= 1 && count(b"patternLayer") >= 1, "the stroke: vstk with a patternLayer");
    assert!(count(b"Angl") >= 2 && count(b"Scl ") >= 2);
}

#[test]
fn a_smoothed_star_keeps_its_outline_in_psd_and_stays_live_in_pigment() {
    for (smooth_corners, smooth_indents) in [(true, false), (false, true), (true, true)] {
        let live = LiveShape::Polygon { rect: [16.0, 8.0, 96.0, 80.0], sides: 5, star_ratio: 0.5, corner_radius: 0.0, smooth_corners, smooth_indents };
        let mut d = Document::with_background("s", Size::new(128, 96), ColorMode::Rgb, SampleType::U8, Color::WHITE);
        let path = photocraft_vector::shapes::live_path(&live);
        d.layers.push(shape(
            ShapeLayer { path: path.clone(), fill: Some(Fill::Solid(Color::rgb(0.2, 0.5, 0.1))), live: Some(live.clone()), ..Default::default() },
            "Star",
        ));
        let native = reopen(&d, "x.pigment");
        assert_eq!(shape_of(&native, "Star").live, Some(live.clone()), "{smooth_corners}/{smooth_indents}: live in .pigment");
        assert_eq!(shape_of(&native, "Star").path, path);
        let psd = reopen(&d, "x.psd");
        let pts = |p: &photocraft_doc::Path| p.subpaths.iter().flat_map(|s| s.knots.iter().flat_map(|k| [k.anchor, k.in_ctrl, k.out_ctrl])).collect::<Vec<_>>();
        let (a, b) = (pts(&shape_of(&psd, "Star").path), pts(&path));
        assert_eq!(a.len(), b.len(), "{smooth_corners}/{smooth_indents}");
        assert!(
            a.iter().zip(&b).all(|(p, q)| (p.x - q.x).abs() < 1e-3 && (p.y - q.y).abs() < 1e-3),
            "{smooth_corners}/{smooth_indents}: the outline survives PSD"
        );
    }
}

/// Review BR2: a shape with a pattern fill and no stroke reopens from PSD as a shape (Photoshop's
/// shapes carry a `vstk`; without one the importer made it a pattern fill layer with a vector
/// mask), showing its pattern, at 8 bits (stored pixels) and at 32 bits (no stored pixels: the
/// importer renders it from the document's patterns).
#[test]
fn a_pattern_filled_shape_without_a_stroke_reopens_from_psd_as_a_shape_showing_its_pattern() {
    for depth in [SampleType::U8, SampleType::F32] {
        let mut d = pattern_doc_at(depth);
        let lite = Document { layers: Vec::new(), ..d.clone() };
        let sh = match &mut d.layers.iter_mut().find(|l| l.name == "Patterned").unwrap().content {
            LayerContent::Shape(sh) => sh,
            _ => unreachable!(),
        };
        sh.stroke = None;
        sh.cache = Some(photocraft_compose::shape_pattern::render_shape(&lite, sh));
        let back = reopen(&d, "x.psd");
        let got = shape_of(&back, "Patterned");
        close(pattern(got.fill.as_ref().expect("a fill")), pattern(shape_of(&d, "Patterned").fill.as_ref().unwrap()), &format!("{depth:?} fill"));
        assert!(got.stroke.is_none(), "{depth:?}: still no stroke");
        let (a, b) = (photocraft_compose::flatten(&d), photocraft_compose::flatten(&back));
        let diff = a.px.iter().zip(&b.px).flat_map(|(p, q)| p.iter().zip(q).map(|(u, v)| (u - v).abs())).fold(0.0, f32::max);
        assert!(diff < 0.02, "{depth:?}: the reopened shape differs by {diff}");
        // The pattern shows: the shape is not the white background.
        let w = b.rect.width() as usize;
        assert!((16..72).flat_map(|y| (20..108).map(move |x| y * w + x)).any(|i| b.px[i][0] < 0.75), "{depth:?}: the pattern is drawn");
    }
}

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
    let mut d = Document::with_background("p", Size::new(128, 96), ColorMode::Rgb, SampleType::U8, Color::WHITE);
    let (bricks, dots) = (checker("1f6c1b0e-0000-4000-8000-00000000b015", "Bricks", [0.7, 0.2, 0.1, 1.0]), checker("2f6c1b0e-0000-4000-8000-00000000b015", "Dots", [0.1, 0.3, 0.8, 1.0]));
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
    d.layers.push(shape(sh, "Patterned"));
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

/// A PSD written for a pattern shape carries the angle and scale in `vscg` (Photoshop's
/// `patternLayer`), and a second save keeps the block byte-identical.
#[test]
fn the_psd_pattern_block_keeps_scale_and_angle() {
    let d = pattern_doc();
    let b = reopen(&d, "x.psd");
    let l = b.layers.iter().find(|l| l.name == "Patterned").expect("layer");
    let vscg = l.psd_blocks.iter().find(|(k, _)| k == b"vscg").map(|(_, v)| v.clone()).expect("a vscg block");
    let text = String::from_utf8_lossy(&vscg);
    assert!(text.contains("patternLayer") && text.contains("Angl") && text.contains("Scl "), "{text}");
    let c = reopen(&b, "x.psd");
    let again = c.layers.iter().find(|l| l.name == "Patterned").and_then(|l| l.psd_blocks.iter().find(|(k, _)| k == b"vscg")).map(|(_, v)| v.clone());
    assert_eq!(again.as_deref(), Some(&*vscg));
}

#[test]
fn a_smoothed_star_keeps_its_outline_in_psd_and_stays_live_in_pigment() {
    for (smooth_corners, smooth_indents) in [(true, false), (false, true), (true, true)] {
        let live = LiveShape::Polygon { rect: [16.0, 8.0, 96.0, 80.0], sides: 5, star_ratio: 0.5, corner_radius: 0.0, smooth_corners, smooth_indents };
        let mut d = Document::with_background("s", Size::new(128, 96), ColorMode::Rgb, SampleType::U8, Color::WHITE);
        let path = photocraft_vector::shapes::live_path(&live);
        d.layers.push(shape(ShapeLayer { path: path.clone(), fill: Some(Fill::Solid(Color::rgb(0.2, 0.5, 0.1))), live: Some(live.clone()), ..Default::default() }, "Star"));
        let native = reopen(&d, "x.pigment");
        assert_eq!(shape_of(&native, "Star").live, Some(live.clone()), "{smooth_corners}/{smooth_indents}: live in .pigment");
        assert_eq!(shape_of(&native, "Star").path, path);
        let psd = reopen(&d, "x.psd");
        let pts = |p: &photocraft_doc::Path| p.subpaths.iter().flat_map(|s| s.knots.iter().flat_map(|k| [k.anchor, k.in_ctrl, k.out_ctrl])).collect::<Vec<_>>();
        let (a, b) = (pts(&shape_of(&psd, "Star").path), pts(&path));
        assert_eq!(a.len(), b.len(), "{smooth_corners}/{smooth_indents}");
        assert!(a.iter().zip(&b).all(|(p, q)| (p.x - q.x).abs() < 1e-3 && (p.y - q.y).abs() < 1e-3), "{smooth_corners}/{smooth_indents}: the outline survives PSD");
    }
}

//! Pigment: Lens Correction's Fix Green/Magenta Fringe (PORTS-B row 26). Green is the
//! reference channel, so the slider scales red and blue together, opposite to green.
//!
//! Sign: `green_magenta` enters both channels the way `red_cyan` and `blue_yellow` enter one
//! each, so G/M +50 equals R/C +50 with B/Y +50. (PORTS-B's test text says "−50"; that does not
//! match its own formula, `ca -= gm × 4e-5`, which the code follows. Recorded in PKG-port-B12.md.)

use photocraft_color::{ColorMode, PixelFormat, SampleType};
use photocraft_geom::Rect;
use photocraft_raster::Surface;

use super::{LensCorrection, LensMap, correct};

const FRAME: Rect = Rect { x0: 0, y0: 0, x1: 300, y1: 200 };

fn dist(p: [f64; 2], c: [f64; 2]) -> f64 {
    (p[0] - c[0]).hypot(p[1] - c[1])
}

#[test]
fn zero_is_identity() {
    let plain = LensMap::new(&LensCorrection::default(), FRAME);
    let gm0 = LensMap::new(&LensCorrection { green_magenta: 0.0, ..Default::default() }, FRAME);
    for (x, y) in [(0.0, 0.0), (10.0, 190.0), (150.0, 100.0), (299.5, 0.5)] {
        assert_eq!(plain.sample(x, y), gm0.sample(x, y));
        let s = gm0.sample(x, y).unwrap();
        assert_eq!(s.p, s.pr);
        assert_eq!(s.p, s.pb);
    }
    // And on pixels: a default correction with G/M 0 changes nothing.
    let mut src = Surface::new(PixelFormat::new(ColorMode::Rgb, SampleType::U8, true));
    src.fill_rect(FRAME, &[0.2, 0.5, 0.8, 1.0]);
    src.fill_rect(Rect::new(40, 30, 90, 80), &[0.9, 0.1, 0.3, 1.0]);
    let out = correct(&src, FRAME, &LensCorrection::default());
    assert_eq!(src.read_region(FRAME), out.read_region(FRAME));
}

#[test]
fn plus_fifty_moves_red_and_blue_outward_as_red_cyan_and_blue_yellow_together() {
    let c = [150.0, 100.0];
    let gm = LensMap::new(&LensCorrection { green_magenta: 50.0, ..Default::default() }, FRAME);
    let both = LensMap::new(&LensCorrection { red_cyan: 50.0, blue_yellow: 50.0, ..Default::default() }, FRAME);
    for (x, y) in [(5.0, 5.0), (290.0, 20.0), (30.0, 180.0), (200.0, 150.0)] {
        let (a, b) = (gm.sample(x, y).unwrap(), both.sample(x, y).unwrap());
        // Green stays put; red and blue are read nearer the centre, so their edges land farther
        // out than green's (the image of those channels is magnified).
        assert_eq!(a.p, b.p);
        assert!(dist(a.pr, c) < dist(a.p, c), "{a:?}");
        assert!(dist(a.pb, c) < dist(a.p, c), "{a:?}");
        // By the same amount for both channels, and the same as R/C and B/Y together.
        assert!((dist(a.pr, c) - dist(a.pb, c)).abs() < 1e-9);
        for k in 0..2 {
            assert!((a.pr[k] - b.pr[k]).abs() < 1e-9 && (a.pb[k] - b.pb[k]).abs() < 1e-9, "{a:?} {b:?}");
        }
    }
    // The opposite sign moves them inward by the same distance.
    let neg = LensMap::new(&LensCorrection { green_magenta: -50.0, ..Default::default() }, FRAME);
    let (p, n) = (gm.sample(5.0, 5.0).unwrap(), neg.sample(5.0, 5.0).unwrap());
    let (dp, dn) = (dist(p.p, c) - dist(p.pr, c), dist(n.pr, c) - dist(n.p, c));
    assert!(dp > 0.0 && (dp - dn).abs() < 1e-9, "{dp} {dn}");
}

#[test]
fn green_magenta_adds_to_the_other_fringes_and_profile_ca() {
    // G/M stacks on R/C: R/C −50 and G/M +50 cancel on red, leaving blue moved by G/M alone.
    let m = LensMap::new(&LensCorrection { red_cyan: -50.0, green_magenta: 50.0, ..Default::default() }, FRAME);
    let s = m.sample(10.0, 10.0).unwrap();
    assert!((s.pr[0] - s.p[0]).abs() < 1e-9 && (s.pr[1] - s.p[1]).abs() < 1e-9, "{s:?}");
    assert!(s.pb[0] > s.p[0]);
    // It is a manual slider: Correct CA (the profile's part) off does not switch it off.
    let off = LensMap::new(&LensCorrection { correct_ca: false, green_magenta: 50.0, ..Default::default() }, FRAME);
    let s = off.sample(10.0, 10.0).unwrap();
    assert!(s.pr[0] > s.p[0]);
}

#[test]
fn green_magenta_shows_as_magenta_and_green_fringes_on_pixels() {
    // A white square on black near the corner: with G/M on, red and blue spread past green's edge
    // on the outer side (a magenta fringe) and fall short of it inside (green).
    let fmt = PixelFormat::new(ColorMode::Rgb, SampleType::F32, false);
    let mut src = Surface::new(fmt);
    src.fill_rect(FRAME, &[0.0, 0.0, 0.0]);
    src.fill_rect(Rect::new(10, 10, 60, 60), &[1.0, 1.0, 1.0]);
    let out = correct(&src, FRAME, &LensCorrection { green_magenta: 100.0, edge: super::EdgeMode::Extension, ..Default::default() });
    // The outer (top-left) edge of the square at x = 9: magenta.
    let px = out.pixel(9, 35);
    assert!(px[0] > px[1] + 0.05 && px[2] > px[1] + 0.05, "{px:?}");
    // Serde: the field is camelCase and defaults when absent (older params).
    let json = serde_json::to_value(LensCorrection { green_magenta: 12.0, ..Default::default() }).unwrap();
    assert_eq!(json["greenMagenta"], 12.0);
    let back: LensCorrection = serde_json::from_value(serde_json::json!({ "redCyan": 3.0 })).unwrap();
    assert_eq!(back.green_magenta, 0.0);
}

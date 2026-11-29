use super::*;
use crate::gallery::effects::{GalleryEffects, GalleryFx, Strobe};
use crate::{FilterParams, kernel};
use photocraft_color::{ColorMode, PixelFormat};
use photocraft_raster::Surface;

const W: i32 = 101;

fn bounds() -> Rect {
    Rect::new(0, 0, W, W)
}

fn ctx(alpha: bool) -> Ctx {
    Ctx { bounds: bounds(), mode: ColorMode::Rgb, alpha }
}

/// A dark RGBA image with a white 3×3 square centred on `(cx, cy)`.
fn dot(cx: i32, cy: i32) -> Image {
    let r = bounds();
    let mut data = Vec::with_capacity((W * W * 4) as usize);
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let v = if (x - cx).abs() <= 1 && (y - cy).abs() <= 1 { 1.0 } else { 0.05 };
            data.extend_from_slice(&[v, v, v, 1.0]);
        }
    }
    Image { rect: r, ch: 4, data }
}

/// A busy RGBA test pattern.
fn pattern() -> Image {
    let r = bounds();
    let mut data = Vec::with_capacity((W * W * 4) as usize);
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            data.extend_from_slice(&[
                ((x * 7 + y * 3) % 23) as f32 / 22.0,
                ((x ^ y) % 17) as f32 / 16.0,
                if (x / 9 + y / 9) % 2 == 0 { 0.9 } else { 0.2 },
                1.0 - ((x + y) % 5) as f32 / 10.0,
            ]);
        }
    }
    Image { rect: r, ch: 4, data }
}

fn straight(speed: f32) -> BlurPath {
    BlurPath { points: vec![[0.0, 0.5], [1.0, 0.5]], speed, taper: 0.0 }
}

fn wrapped(paths: Vec<BlurPath>, extras: PathExtras) -> FilterParams {
    FilterParams::GalleryFx(Box::new(GalleryFx { blur: FilterParams::PathBlur { paths }, effects: GalleryEffects::default(), path: Some(extras) }))
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}

fn red(v: &[f32], x: i32, y: i32) -> f32 {
    v[((y * W + x) * 4) as usize]
}

/// The x centroid of the brightness above the background on row `y`.
fn centroid(v: &[f32], y: i32) -> f32 {
    let (mut s, mut m) = (0.0, 0.0);
    for x in 0..W {
        let e = (red(v, x, y) - 0.05).max(0.0);
        s += e * x as f32;
        m += e;
    }
    s / m
}

#[test]
fn plain_extras_are_the_plain_path_blur_bit_for_bit() {
    let src = pattern();
    let paths = vec![
        BlurPath { points: vec![[0.1, 0.3], [0.5, 0.6], [0.9, 0.7]], speed: 14.0, taper: 20.0 },
        BlurPath { points: vec![[0.2, 0.9], [0.8, 0.1]], speed: 9.0, taper: 0.0 },
    ];
    let plain = FilterParams::PathBlur { paths: paths.clone() };
    // Corners as knots, end speeds equal to the speed: the same blur.
    let extras = PathExtras {
        paths: vec![
            PathShape {
                knots: paths[0].points.iter().map(|&a| Knot { anchor: a, handle_in: Some(a), handle_out: None }).collect(),
                end_speeds: Some([14.0, 14.0]),
                end_shapes: None,
            },
            PathShape::default(),
        ],
        ..PathExtras::default()
    };
    assert!(extras.is_plain(&paths));
    for alpha in [true, false] {
        let want = kernel(&plain, &src, bounds(), &ctx(alpha));
        assert_eq!(bits(&kernel(&wrapped(paths.clone(), extras.clone()), &src, bounds(), &ctx(alpha))), bits(&want));
        assert_eq!(bits(&kernel(&wrapped(paths.clone(), PathExtras::default()), &src, bounds(), &ctx(alpha))), bits(&want));
    }
    assert_eq!(wrapped(paths.clone(), extras).halo(), plain.halo());
}

#[test]
fn a_two_knot_curve_with_zero_handles_is_the_polyline() {
    let src = pattern();
    let path = BlurPath { points: vec![[0.15, 0.2], [0.85, 0.75]], speed: 12.0, taper: 30.0 };
    let knots = vec![Knot { anchor: [0.15, 0.2], handle_in: None, handle_out: Some([0.15, 0.2]) }, Knot::corner([0.85, 0.75])];
    // Points elsewhere: the knots win.
    let moved = BlurPath { points: vec![[0.5, 0.0], [0.5, 1.0]], ..path.clone() };
    let extras = PathExtras { paths: vec![PathShape { knots, ..PathShape::default() }], ..PathExtras::default() };
    let want = kernel(&FilterParams::PathBlur { paths: vec![path] }, &src, bounds(), &ctx(true));
    assert_eq!(bits(&path_fx_kernel(&[moved], &extras, &src)), bits(&want));
}

fn path_fx_kernel(paths: &[BlurPath], extras: &PathExtras, src: &Image) -> Vec<f32> {
    run(src, bounds(), &ctx(true), paths, extras)
}

#[test]
fn centered_blur_off_moves_the_smear_behind_by_half_the_length() {
    let src = dot(50, 50);
    let paths = vec![straight(40.0)];
    let on = kernel(&wrapped(paths.clone(), PathExtras::default()), &src, bounds(), &ctx(true));
    let off = kernel(&wrapped(paths.clone(), PathExtras { centered: false, ..PathExtras::default() }), &src, bounds(), &ctx(true));
    let (c_on, c_off) = (centroid(&on, 50), centroid(&off, 50));
    assert!((c_on - 50.0).abs() < 1.0, "centred smear around the dot: {c_on}");
    assert!((c_off - c_on - 20.0).abs() < 1.5, "not centred: shifted by about len/2: {c_on} → {c_off}");
    // Nothing reaches the far side of the dot when not centred.
    assert!(red(&off, 40, 50) < 0.06);
    assert!(red(&on, 40, 50) > 0.06);
    // The halo covers the whole length.
    assert_eq!(wrapped(paths, PathExtras { centered: false, ..PathExtras::default() }).halo(), crate::Halo::Radius(42));
}

#[test]
fn end_speed_zero_tapers_the_blur_to_nothing_at_that_end() {
    let src = pattern();
    let paths = vec![BlurPath { points: vec![[0.1, 0.5], [0.9, 0.5]], speed: 30.0, taper: 0.0 }];
    let extras = PathExtras { paths: vec![PathShape { end_speeds: Some([30.0, 0.0]), ..PathShape::default() }], ..PathExtras::default() };
    assert!(!extras.is_plain(&paths));
    let v = kernel(&wrapped(paths.clone(), extras.clone()), &src, bounds(), &ctx(true));
    let flow = PathFlow::with_extras(&paths, Some(&extras), bounds());
    let len = |x: f32| flow.at(x, 50.5).map_or(0.0, |f| f.2);
    assert!((len(10.5) - 30.0).abs() < 0.5, "full speed at the start: {}", len(10.5));
    assert!((len(50.5) - 15.0).abs() < 0.5, "half way: {}", len(50.5));
    assert!(len(92.5) < 0.5, "none at the end: {}", len(92.5));
    let at = |x: i32| &v[((50 * W + x) * 4) as usize..][..4];
    let s = |x: i32| &src.data[((50 * W + x) * 4) as usize..][..4];
    assert_eq!(at(92), s(92), "the end is sharp");
    assert_ne!(at(15), s(15), "the start is blurred");
    // The halo is the larger end speed's.
    assert_eq!(wrapped(paths, extras).halo(), crate::Halo::Radius(17));
}

#[test]
fn handles_curve_the_blur_direction() {
    // An arch: up from the bottom left, over the top, down to the bottom right.
    let paths = vec![BlurPath { points: vec![[0.2, 0.8], [0.8, 0.8]], speed: 20.0, taper: 0.0 }];
    let knots = vec![
        Knot { anchor: [0.2, 0.8], handle_in: None, handle_out: Some([0.2, 0.2]) },
        Knot { anchor: [0.8, 0.8], handle_in: Some([0.8, 0.2]), handle_out: None },
    ];
    let extras = PathExtras { paths: vec![PathShape { knots, ..PathShape::default() }], ..PathExtras::default() };
    assert!(!extras.is_plain(&paths));
    let flow = PathFlow::with_extras(&paths, Some(&extras), bounds());
    // The apex is at (0.5, 0.35) of the bounds.
    let (ux, _, _) = flow.at(0.5 * W as f32, 0.35 * W as f32).unwrap();
    assert!(ux.abs() > 0.95, "level at the apex: {ux}");
    let (_, uy, _) = flow.at(0.2 * W as f32, 0.7 * W as f32).unwrap();
    assert!(uy.abs() > 0.9, "upright near the start: {uy}");
    // The plain polyline would be level everywhere.
    let (_, uy, _) = PathFlow::new(&paths, bounds()).at(0.2 * W as f32, 0.7 * W as f32).unwrap();
    assert!(uy.abs() < 1e-3);
    let src = pattern();
    assert_ne!(
        bits(&kernel(&wrapped(paths.clone(), extras), &src, bounds(), &ctx(true))),
        bits(&kernel(&FilterParams::PathBlur { paths }, &src, bounds(), &ctx(true)))
    );
}

#[test]
fn blur_shapes_bend_the_direction_at_the_ends_only() {
    let paths = vec![BlurPath { points: vec![[0.1, 0.5], [0.9, 0.5]], speed: 20.0, taper: 0.0 }];
    let extras = PathExtras { paths: vec![PathShape { end_shapes: Some([[0.0, 1.0], [1.0, 1.0]]), ..PathShape::default() }], ..PathExtras::default() };
    let flow = PathFlow::with_extras(&paths, Some(&extras), bounds());
    let (ux, uy, _) = flow.at(10.5, 50.5).unwrap();
    assert!(uy > 0.99 && ux.abs() < 0.1, "the start shape points down: {ux}, {uy}");
    let (ux, uy, _) = flow.at(90.5, 50.5).unwrap();
    assert!((ux - uy).abs() < 0.05 && ux > 0.6, "the end shape is diagonal: {ux}, {uy}");
    let (ux, uy, _) = flow.at(50.5, 50.5).unwrap();
    assert!(ux > 0.999 && uy.abs() < 0.01, "the middle follows the path: {ux}, {uy}");
}

#[test]
fn rear_sync_flash_leaves_a_sharp_copy_at_the_end_of_the_motion() {
    let src = dot(50, 50);
    let paths = vec![straight(40.0)];
    let rear = |centered| PathExtras { centered, mode: PathMode::RearSyncFlash, ..PathExtras::default() };
    let basic = |centered| PathExtras { centered, ..PathExtras::default() };
    for centered in [false, true] {
        let r = kernel(&wrapped(paths.clone(), rear(centered)), &src, bounds(), &ctx(true));
        let b = kernel(&wrapped(paths.clone(), basic(centered)), &src, bounds(), &ctx(true));
        // Not centred, the copy sits on the dot; centred, half the length before it.
        let x = if centered { 30 } else { 50 };
        assert!(red(&r, x, 50) > 0.45 && red(&b, x, 50) < 0.2, "centred {centered}: {} vs {}", red(&r, x, 50), red(&b, x, 50));
        // The trail stays, at half strength.
        let trail = if centered { 60 } else { 70 };
        assert!((red(&r, trail, 50) - 0.05) > 0.3 * (red(&b, trail, 50) - 0.05), "centred {centered}: the trail");
    }
}

#[test]
fn a_strobe_without_centred_blur_flashes_behind_the_pixel() {
    let src = dot(50, 50);
    let fx = GalleryFx {
        blur: FilterParams::PathBlur { paths: vec![straight(40.0)] },
        effects: GalleryEffects { strobe: Strobe { strength: 100.0, flashes: 3, duration_deg: 1.0 }, ..GalleryEffects::default() },
        path: Some(PathExtras { centered: false, ..PathExtras::default() }),
    };
    let v = kernel(&FilterParams::GalleryFx(Box::new(fx)), &src, bounds(), &ctx(true));
    let peak = |x: i32| (x - 2..=x + 2).map(|xx| red(&v, xx, 50)).fold(0.0, f32::max);
    for x in [50, 70, 90] {
        assert!(peak(x) > 0.2, "a flash at x {x}: {}", peak(x));
    }
    for x in [30, 60, 80] {
        assert!(peak(x) < 0.1, "no flash at x {x}: {}", peak(x));
    }
}

/// Runs `params` over a 101×101 RGBA8 surface with tiles of `tile` px.
fn tiled(src: &Image, params: &FilterParams, tile: i32) -> Vec<f32> {
    let mut surface = Surface::new(PixelFormat::RGBA8);
    surface.write_region(bounds(), &src.data);
    crate::apply_tiled(&surface, params, bounds(), bounds(), None, tile, Some(bounds())).read_region(bounds())
}

#[test]
fn tiled_equals_untiled_with_every_extra_on() {
    let src = pattern();
    let paths = vec![
        BlurPath { points: vec![[0.1, 0.2], [0.9, 0.3]], speed: 25.0, taper: 30.0 },
        BlurPath { points: vec![[0.2, 0.9], [0.8, 0.6]], speed: 8.0, taper: 0.0 },
    ];
    let shape = PathShape {
        knots: vec![
            Knot { anchor: [0.1, 0.2], handle_in: None, handle_out: Some([0.4, 0.8]) },
            Knot { anchor: [0.9, 0.3], handle_in: Some([0.6, 0.0]), handle_out: None },
        ],
        end_speeds: Some([5.0, 35.0]),
        end_shapes: Some([[1.0, 1.0], [0.0, -1.0]]),
    };
    for (centered, mode) in [(false, PathMode::RearSyncFlash), (true, PathMode::Basic), (false, PathMode::Basic)] {
        let extras = PathExtras { centered, mode, paths: vec![shape.clone()] };
        let fx = GalleryFx {
            blur: FilterParams::PathBlur { paths: paths.clone() },
            effects: GalleryEffects {
                strobe: Strobe { strength: 40.0, flashes: 3, duration_deg: 20.0 },
                noise: crate::GalleryNoise { amount: 50.0, kind: crate::NoiseKind::Grain, seed: 4, ..crate::GalleryNoise::default() },
                ..GalleryEffects::default()
            },
            path: Some(extras),
        };
        let params = FilterParams::GalleryFx(Box::new(fx));
        let whole = tiled(&src, &params, 4096);
        for tile in [13, 32] {
            assert_eq!(bits(&tiled(&src, &params, tile)), bits(&whole), "centred {centered}, {mode:?}, tile {tile}");
        }
    }
}

#[test]
fn hostile_extras_stay_finite_and_bounded() {
    let src = pattern();
    let many: Vec<Knot> = (0..5000)
        .map(|i| Knot { anchor: [(i % 7) as f32 / 7.0, (i % 5) as f32 / 5.0], handle_in: Some([0.5, f32::NAN]), handle_out: Some([1e30, -1e30]) })
        .collect();
    let paths = vec![BlurPath { points: vec![], speed: f32::INFINITY, taper: f32::NAN }, straight(10.0)];
    let extras = PathExtras {
        centered: false,
        mode: PathMode::RearSyncFlash,
        paths: vec![
            PathShape { knots: many, end_speeds: Some([f32::NAN, f32::INFINITY]), end_shapes: Some([[f32::NAN, 0.0], [0.0, 0.0]]) },
            PathShape { knots: vec![Knot::corner([f32::NAN, 0.5]), Knot::corner([0.5, 0.5])], end_speeds: Some([-20.0, 1e9]), end_shapes: None },
        ],
    };
    let flow = PathFlow::with_extras(&paths, Some(&extras), bounds());
    assert!(flow.segs.len() <= MAX_SEGMENTS + 4 * MAX_KNOTS, "{} pieces", flow.segs.len());
    let params = wrapped(paths, extras);
    assert!(matches!(params.halo(), crate::Halo::Radius(r) if r > 0));
    let v = kernel(&params, &src, bounds(), &ctx(true));
    assert_eq!(v.len(), (W * W * 4) as usize);
    assert!(v.iter().all(|f| f.is_finite()));
}

#[test]
fn the_extras_serialise_inside_the_wrapper() {
    let extras = PathExtras {
        centered: false,
        mode: PathMode::RearSyncFlash,
        paths: vec![PathShape {
            knots: vec![Knot { anchor: [0.1, 0.2], handle_in: None, handle_out: Some([0.3, 0.1]) }, Knot::corner([0.9, 0.5])],
            end_speeds: Some([10.0, 40.0]),
            end_shapes: None,
        }],
    };
    let p = wrapped(vec![straight(20.0)], extras);
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!(json["path"]["mode"], "rearSyncFlash");
    assert_eq!(json["path"]["paths"][0]["knots"][0]["out"], serde_json::json!([0.3f32, 0.1f32]));
    assert!(json["path"]["paths"][0]["knots"][0].get("in").is_none());
    assert_eq!(serde_json::from_value::<FilterParams>(json).unwrap(), p);
    // Without extras the wrapper's form is B10's.
    let plain = FilterParams::GalleryFx(Box::new(GalleryFx {
        blur: FilterParams::PathBlur { paths: vec![straight(20.0)] },
        effects: GalleryEffects::default(),
        path: None,
    }));
    assert!(serde_json::to_value(&plain).unwrap().get("path").is_none());
}

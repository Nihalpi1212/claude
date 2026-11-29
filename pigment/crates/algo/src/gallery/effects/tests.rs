use super::*;
use crate::{BlurPath, IrisPin, kernel};
use photocraft_color::PixelFormat;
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

fn blurs() -> Vec<FilterParams> {
    vec![
        FilterParams::TiltShift { blur: 8.0, center_x: 0.5, center_y: 0.5, angle: 20.0, focus: 0.1, transition: 0.2 },
        FilterParams::IrisBlur { pins: vec![IrisPin { blur: 8.0, ..IrisPin::default() }] },
        FilterParams::FieldBlur { pins: vec![FieldPin { x: 0.2, y: 0.2, blur: 0.0 }, FieldPin { x: 0.8, y: 0.8, blur: 9.0 }] },
        FilterParams::SpinBlur { pins: vec![SpinPin { radius_x: 0.4, radius_y: 0.35, blur_angle: 40.0, ..SpinPin::default() }] },
        FilterParams::PathBlur { paths: vec![BlurPath { points: vec![[0.1, 0.3], [0.9, 0.7]], speed: 14.0, taper: 20.0 }] },
    ]
}

fn fx(blur: FilterParams, effects: GalleryEffects) -> FilterParams {
    FilterParams::GalleryFx(Box::new(GalleryFx { blur, effects, path: None }))
}

fn noise(amount: f32, kind: NoiseKind, seed: u32) -> GalleryEffects {
    GalleryEffects {
        noise: GalleryNoise { amount, kind, size: 30.0, roughness: 40.0, color: 50.0, highlights: 30.0, seed, ..GalleryNoise::default() },
        ..GalleryEffects::default()
    }
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}

/// The largest first-channel value in the 5×5 block around `(x, y)`.
fn peak(v: &[f32], x: i32, y: i32) -> f32 {
    let mut m = 0.0f32;
    for yy in (y - 2).max(0)..=(y + 2).min(W - 1) {
        for xx in (x - 2).max(0)..=(x + 2).min(W - 1) {
            m = m.max(v[((yy * W + xx) * 4) as usize]);
        }
    }
    m
}

#[test]
fn light_bokeh_brightens_a_blurred_highlight() {
    let src = dot(50, 50);
    let blur = FilterParams::FieldBlur { pins: vec![FieldPin { x: 0.5, y: 0.5, blur: 6.0 }] };
    let plain = kernel(&blur, &src, bounds(), &ctx(true));
    let bokeh = GalleryEffects { bokeh: Bokeh { light: 100.0, ..Bokeh::default() }, ..GalleryEffects::default() };
    let lit = kernel(&fx(blur.clone(), bokeh.clone()), &src, bounds(), &ctx(true));
    let (before, after) = (peak(&plain, 50, 50), peak(&lit, 50, 50));
    assert!(after > before * 2.0, "bokeh peak {after} vs plain {before}");
    // Outside the light range nothing is boosted: the dark background stays as the plain blur.
    assert_eq!(plain[0].to_bits(), lit[0].to_bits());
    // A light range that excludes white boosts nothing.
    let narrow = GalleryEffects { bokeh: Bokeh { light: 100.0, range: [60, 120], ..Bokeh::default() }, ..GalleryEffects::default() };
    let none = kernel(&fx(blur, narrow), &src, bounds(), &ctx(true));
    assert!((peak(&none, 50, 50) - before).abs() < 1e-4);
    assert!(bokeh.active_for(&FilterParams::IrisBlur { pins: vec![] }));
    assert!(!bokeh.active_for(&FilterParams::SpinBlur { pins: vec![] }), "Spin has no Effects panel");
}

#[test]
fn bokeh_color_saturates_the_highlights() {
    let r = bounds();
    let mut data = Vec::new();
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let lit = (x - 50).abs() <= 3 && (y - 50).abs() <= 3;
            data.extend_from_slice(&if lit { [1.0, 0.85, 0.8, 1.0] } else { [0.05, 0.05, 0.05, 1.0] });
        }
    }
    let src = Image { rect: r, ch: 4, data };
    let blur = FilterParams::IrisBlur { pins: vec![IrisPin { blur: 3.0, radius_x: 0.01, radius_y: 0.01, ..IrisPin::default() }] };
    let run = |color: f32| {
        let e = GalleryEffects { bokeh: Bokeh { light: 20.0, color, range: [150, 255] }, ..GalleryEffects::default() };
        let v = kernel(&fx(blur.clone(), e), &src, r, &ctx(true));
        let i = ((50 * W + 50) * 4) as usize;
        v[i] - v[i + 2]
    };
    assert!(run(100.0) > run(0.0) * 1.5, "{} vs {}", run(100.0), run(0.0));
}

#[test]
fn every_effect_off_is_the_plain_blur_bit_for_bit() {
    let src = pattern();
    for alpha in [false, true] {
        for blur in blurs() {
            let plain = kernel(&blur, &src, bounds(), &ctx(alpha));
            let off = kernel(&fx(blur.clone(), GalleryEffects::default()), &src, bounds(), &ctx(alpha));
            assert_eq!(bits(&plain), bits(&off), "{}", blur.label());
            assert!(!GalleryEffects::default().active_for(&blur));
            // Noise amount 0 is the old output, whatever the other noise settings say.
            let zero = kernel(&fx(blur.clone(), noise(0.0, NoiseKind::Grain, 7)), &src, bounds(), &ctx(alpha));
            assert_eq!(bits(&plain), bits(&zero), "{}", blur.label());
            assert_eq!(fx(blur.clone(), GalleryEffects::default()).label(), blur.label());
            assert_eq!(fx(blur.clone(), GalleryEffects::default()).halo(), blur.halo());
        }
    }
}

#[test]
fn noise_is_seeded_and_follows_the_blur() {
    let src = pattern();
    let iris = FilterParams::IrisBlur { pins: vec![IrisPin { blur: 10.0, radius_x: 0.2, radius_y: 0.2, feather: 0.5, ..IrisPin::default() }] };
    for kind in [NoiseKind::Uniform, NoiseKind::Gaussian, NoiseKind::Grain] {
        let plain = kernel(&iris, &src, bounds(), &ctx(true));
        let a = kernel(&fx(iris.clone(), noise(80.0, kind, 3)), &src, bounds(), &ctx(true));
        let b = kernel(&fx(iris.clone(), noise(80.0, kind, 3)), &src, bounds(), &ctx(true));
        let c = kernel(&fx(iris.clone(), noise(80.0, kind, 4)), &src, bounds(), &ctx(true));
        assert_eq!(bits(&a), bits(&b), "{kind:?}: a fixed seed is deterministic");
        assert_ne!(bits(&a), bits(&c), "{kind:?}: another seed is other noise");
        let at = |v: &[f32], x: i32, y: i32| v[((y * W + x) * 4) as usize];
        // The sharp centre keeps no noise; the blurred corner gets it.
        assert_eq!(at(&a, 50, 50).to_bits(), at(&plain, 50, 50).to_bits(), "{kind:?}");
        let changed = (0..20).flat_map(|y| (0..20).map(move |x| (x, y))).filter(|&(x, y)| at(&a, x, y) != at(&plain, x, y)).count();
        assert!(changed > 300, "{kind:?}: {changed} of 400 corner pixels changed");
        // Alpha is never noised.
        for (p, q) in a.chunks_exact(4).zip(plain.chunks_exact(4)) {
            assert_eq!(p[3].to_bits(), q[3].to_bits());
        }
    }
}

#[test]
fn monochromatic_noise_is_the_same_in_every_channel() {
    let r = bounds();
    let src = Image { rect: r, ch: 4, data: [0.4, 0.4, 0.4, 1.0].repeat((W * W) as usize) };
    let blur = FilterParams::FieldBlur { pins: vec![FieldPin { x: 0.5, y: 0.5, blur: 5.0 }] };
    let mut e = noise(60.0, NoiseKind::Gaussian, 1);
    e.noise.mono = true;
    e.noise.color = 100.0;
    let v = kernel(&fx(blur.clone(), e.clone()), &src, r, &ctx(true));
    assert!(v.chunks_exact(4).all(|p| p[0] == p[1] && p[1] == p[2]));
    assert!(v.chunks_exact(4).any(|p| p[0] != 0.4));
    e.noise.mono = false;
    let v = kernel(&fx(blur, e), &src, r, &ctx(true));
    assert!(v.chunks_exact(4).any(|p| p[0] != p[1]));
}

/// Runs `params` over a 101×101 RGBA8 surface with tiles of `tile` px.
fn tiled(src: &Image, params: &FilterParams, tile: i32) -> Vec<f32> {
    let mut surface = Surface::new(PixelFormat::RGBA8);
    surface.write_region(bounds(), &src.data);
    crate::apply_tiled(&surface, params, bounds(), bounds(), None, tile, Some(bounds())).read_region(bounds())
}

#[test]
fn tiled_equals_untiled_with_every_effect_on() {
    let src = pattern();
    let all = GalleryEffects {
        bokeh: Bokeh { light: 70.0, color: 40.0, range: [120, 255] },
        strobe: Strobe { strength: 60.0, flashes: 4, duration_deg: 30.0 },
        noise: GalleryNoise { amount: 70.0, kind: NoiseKind::Grain, size: 35.0, roughness: 50.0, color: 40.0, highlights: 20.0, mono: false, seed: 9 },
    };
    for blur in blurs() {
        let params = fx(blur.clone(), all.clone());
        assert!(all.active_for(&blur));
        let whole = tiled(&src, &params, 4096);
        for tile in [13, 32] {
            assert_eq!(bits(&tiled(&src, &params, tile)), bits(&whole), "{} at tile {tile}", blur.label());
        }
        assert_ne!(bits(&whole), bits(&tiled(&src, &blur, 4096)), "{}: the effects change the image", blur.label());
    }
}

#[test]
fn a_three_flash_spin_strobe_shows_three_peaks_along_the_arc() {
    // The dot sits 30 px right of the pin's centre (50.5, 50.5); the spin covers 90°.
    let src = dot(80, 50);
    let blur = FilterParams::SpinBlur { pins: vec![SpinPin { radius_x: 0.45, radius_y: 0.45, blur_angle: 90.0, ..SpinPin::default() }] };
    let strobe = GalleryEffects { strobe: Strobe { strength: 100.0, flashes: 3, duration_deg: 1.0 }, ..GalleryEffects::default() };
    let v = kernel(&fx(blur.clone(), strobe), &src, bounds(), &ctx(true));
    let at = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        peak(&v, (50.5 + 30.0 * c).floor() as i32, (50.5 + 30.0 * s).floor() as i32)
    };
    for deg in [-45.0, 0.0, 45.0] {
        assert!(at(deg) > 0.2, "a flash at {deg}°: {}", at(deg));
    }
    for deg in [-22.5, 22.5] {
        assert!(at(deg) < 0.1, "no flash at {deg}°: {}", at(deg));
    }
    // The continuous blur smears the dot over the whole arc instead.
    let smooth = kernel(&blur, &src, bounds(), &ctx(true));
    let (s, c) = 22.5f32.to_radians().sin_cos();
    assert!(peak(&smooth, (50.5 + 30.0 * c) as i32, (50.5 + 30.0 * s) as i32) > 0.06);
}

#[test]
fn a_three_flash_path_strobe_shows_three_peaks_along_the_path() {
    let src = dot(50, 50);
    let blur = FilterParams::PathBlur { paths: vec![BlurPath { points: vec![[0.0, 0.5], [1.0, 0.5]], speed: 40.0, taper: 0.0 }] };
    let strobe = GalleryEffects { strobe: Strobe { strength: 100.0, flashes: 3, duration_deg: 1.0 }, ..GalleryEffects::default() };
    let v = kernel(&fx(blur, strobe), &src, bounds(), &ctx(true));
    for x in [30, 50, 70] {
        assert!(peak(&v, x, 50) > 0.2, "a flash at x {x}: {}", peak(&v, x, 50));
    }
    for x in [40, 60] {
        assert!(peak(&v, x, 50) < 0.1, "no flash at x {x}: {}", peak(&v, x, 50));
    }
}

#[test]
fn hostile_settings_stay_finite() {
    let src = pattern();
    let hostile = GalleryEffects {
        bokeh: Bokeh { light: f32::INFINITY, color: f32::NAN, range: [255, 0] },
        strobe: Strobe { strength: f32::NAN, flashes: u32::MAX, duration_deg: f32::NEG_INFINITY },
        noise: GalleryNoise {
            amount: 1e30,
            kind: NoiseKind::Grain,
            size: f32::NAN,
            roughness: -5.0,
            color: 1e9,
            highlights: f32::NAN,
            mono: false,
            seed: u32::MAX,
        },
    };
    let mut strong = hostile.clone();
    strong.strobe = Strobe { strength: 100.0, flashes: u32::MAX, duration_deg: 1e9 };
    for blur in blurs() {
        for e in [&hostile, &strong] {
            let v = kernel(&fx(blur.clone(), e.clone()), &src, bounds(), &ctx(true));
            assert_eq!(v.len(), (W * W * 4) as usize);
            assert!(v.iter().all(|f| f.is_finite()), "{}", blur.label());
        }
    }
}

#[test]
fn the_wrapper_serialises_with_its_blur() {
    let p = fx(blurs().remove(3), GalleryEffects { strobe: Strobe { strength: 50.0, ..Strobe::default() }, ..GalleryEffects::default() });
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!(json["filter"], "galleryFx");
    assert_eq!(json["blur"]["filter"], "spinBlur");
    assert_eq!(serde_json::from_value::<FilterParams>(json).unwrap(), p);
}

//! Shake Reduction: the trace estimate, the deconvolution, the tiles, regions and hostile values.

use super::*;
use crate::FilterParams;
use photocraft_color::{ColorMode, PixelFormat, SampleType};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const W: i32 = 384;
const H: i32 = 320;

fn rect() -> Rect {
    Rect::new(0, 0, W, H)
}

/// JS `randomSeeded`'s role: a small deterministic generator in 0..1.
fn rng(seed: u32) -> impl FnMut() -> f32 {
    let mut s = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// JS `sceneImage`: colour ramps with 20 flat discs, straight RGBA in 0..1.
fn scene(w: i32, h: i32, seed: u32) -> Vec<f32> {
    let mut d = vec![0.0f32; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let (fx, fy) = (x as f32 / w as f32, y as f32 / h as f32);
            d[i..i + 4].copy_from_slice(&[(60.0 + 120.0 * fx) / 255.0, (80.0 + 100.0 * fy) / 255.0, (140.0 - 60.0 * fx) / 255.0, 1.0]);
        }
    }
    let mut rnd = rng(seed);
    for _ in 0..20 {
        let (cx, cy, r) = (rnd() * w as f32, rnd() * h as f32, 6.0 + rnd() * 40.0);
        let c = [rnd(), rnd(), rnd()];
        for y in 0..h {
            for x in 0..w {
                if (x as f32 - cx).powi(2) + (y as f32 - cy).powi(2) <= r * r {
                    let i = ((y * w + x) * 4) as usize;
                    d[i..i + 3].copy_from_slice(&c);
                }
            }
        }
    }
    d
}

/// JS `motionBox`: an `l`-px box blur along x (`vertical`: along y), edges repeated.
fn motion(d: &[f32], w: i32, h: i32, l: i32, vertical: bool) -> Vec<f32> {
    let mut o = d.to_vec();
    let half = l / 2;
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 3];
            for k in -half..=half {
                let (xx, yy) = if vertical { (x, (y + k).clamp(0, h - 1)) } else { ((x + k).clamp(0, w - 1), y) };
                let i = ((yy * w + xx) * 4) as usize;
                (0..3).for_each(|c| acc[c] += d[i + c]);
            }
            let j = ((y * w + x) * 4) as usize;
            (0..3).for_each(|c| o[j + c] = acc[c] / l as f32);
        }
    }
    o
}

fn surface(data: &[f32], sample: SampleType) -> Surface {
    sized(data, rect(), sample)
}

fn sized(data: &[f32], r: Rect, sample: SampleType) -> Surface {
    let mut s = Surface::new(PixelFormat::new(ColorMode::Rgb, sample, true));
    s.write_region(r, data);
    s
}

fn pixels(s: &Surface) -> Vec<f32> {
    s.read_region(rect())
}

/// Mean squared error of the colour channels against `reference`, inside `r`.
fn mse(a: &[f32], reference: &[f32], r: Rect) -> f64 {
    mse_in(a, reference, W, r)
}

/// [`mse`] for images `w` px wide.
fn mse_in(a: &[f32], reference: &[f32], w: i32, r: Rect) -> f64 {
    let (mut sum, mut n) = (0.0f64, 0usize);
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let i = ((y * w + x) * 4) as usize;
            for c in 0..3 {
                sum += f64::from(a[i + c] - reference[i + c]).powi(2);
                n += 1;
            }
        }
    }
    sum / n as f64
}

fn apply(s: &Surface, o: &ShakeOptions) -> Surface {
    apply_with(s, o, rect(), rect(), None, &Interrupt::NONE).expect("shake reduction")
}

fn fold_180(angle: f32) -> f32 {
    let a = angle.rem_euclid(180.0);
    a.min(180.0 - a)
}

#[test]
fn line_kernel_is_normalised_and_centred() {
    for (len, angle) in [(15.0, 0.0), (9.5, 30.0), (0.0, 0.0), (41.0, -90.0), (f32::NAN, f32::INFINITY), (1e9, 1e9)] {
        let k = line_kernel(len, angle);
        assert_eq!(k.data.len(), k.size * k.size);
        assert_eq!(k.size, 2 * k.half + 1);
        let sum: f32 = k.data.iter().sum();
        assert!((sum - 1.0).abs() < 1e-5, "{len} {angle}: {sum}");
        assert!(k.data.iter().all(|v| v.is_finite() && *v >= 0.0));
    }
    // A horizontal trace weighs only the centre row.
    let k = line_kernel(15.0, 0.0);
    let row: f32 = k.data[k.half * k.size..(k.half + 1) * k.size].iter().sum();
    assert!((row - 1.0).abs() < 1e-5);
}

#[test]
fn a_15_px_horizontal_shake_is_found() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 15, false), SampleType::U8);
    let k = estimate_kernel(&blurred, rect(), 41.0).expect("a trace on the blurred image");
    assert!((k.length - 15.0).abs() <= 2.0, "length {}", k.length);
    assert!(fold_180(k.angle) <= 5.0, "angle {}", k.angle);
    assert!(k.size >= 15);
}

#[test]
fn a_vertical_shake_is_found_vertical() {
    let blurred = surface(&motion(&scene(W, H, 7), W, H, 11, true), SampleType::U8);
    let k = estimate_kernel(&blurred, rect(), 41.0).expect("a vertical trace");
    assert!((k.length - 11.0).abs() <= 2.0, "length {}", k.length);
    assert!((fold_180(k.angle) - 90.0).abs() <= 5.0, "angle {}", k.angle);
}

#[test]
fn trace_bounds_below_the_real_length_cannot_find_it() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 31, false), SampleType::U8);
    assert!(estimate_kernel(&blurred, rect(), 12.0).is_none());
}

#[test]
fn a_sharp_image_comes_back_unchanged() {
    let sharp = surface(&scene(W, H, 5), SampleType::U8);
    assert!(estimate_kernel(&sharp, rect(), 41.0).is_none(), "nothing to find on the sharp image");
    let out = apply(&sharp, &ShakeOptions::default());
    assert_eq!(pixels(&out), pixels(&sharp));
}

#[test]
fn the_deconvolution_comes_closer_to_the_original() {
    let original = scene(W, H, 5);
    let blurred = surface(&motion(&original, W, H, 15, false), SampleType::U8);
    let before = pixels(&blurred);
    let out = pixels(&apply(&blurred, &ShakeOptions::default()));
    let (b, a) = (mse(&before, &original, rect()), mse(&out, &original, rect()));
    assert!(a < b * 0.9, "MSE {b} -> {a}");
    // Every setting off is still closer, and each preset noise level runs.
    let raw = ShakeOptions { smoothing: 0.0, artifact_suppression: 0.0, ..ShakeOptions::default() };
    assert!(mse(&pixels(&apply(&blurred, &raw)), &original, rect()) < b);
    for noise in [SourceNoise::Low, SourceNoise::Medium, SourceNoise::High] {
        let o = ShakeOptions { source_noise: noise, ..ShakeOptions::default() };
        assert!(mse(&pixels(&apply(&blurred, &o)), &original, rect()) < b, "{noise:?}");
    }
    // Alpha is untouched.
    assert!(out.chunks_exact(4).all(|px| px[3] == 1.0));
}

#[test]
fn the_result_is_deterministic() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 15, false), SampleType::U8);
    let a = pixels(&apply(&blurred, &ShakeOptions::default()));
    let b = pixels(&apply(&blurred, &ShakeOptions::default()));
    assert_eq!(a, b);
    assert_ne!(a, pixels(&blurred));
}

#[test]
fn tiles_match_one_whole_area_tile() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 15, false), SampleType::F32);
    let o = ShakeOptions::default();
    let whole = pixels(&run(&blurred, &o, (rect(), rect()), None, &Interrupt::NONE, Tiles::Whole).expect("one tile"));
    for core in [64, 100, 257] {
        let tiled = pixels(&run(&blurred, &o, (rect(), rect()), None, &Interrupt::NONE, Tiles::Test { core, group: 3 }).expect("tiled"));
        let worst = tiled.iter().zip(&whole).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
        assert!(worst <= 1.0 / 255.0, "core {core}: worst difference {worst}");
    }
    // The automatic tiling of this image is one tile; its result is the whole-area run's.
    let auto = pixels(&run(&blurred, &o, (rect(), rect()), None, &Interrupt::NONE, Tiles::Auto).expect("auto"));
    assert!(auto.iter().zip(&whole).all(|(a, b)| (a - b).abs() <= 1.0 / 255.0));
}

#[test]
fn a_cancel_stops_between_tiles() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 15, false), SampleType::U8);
    let reported = AtomicBool::new(false);
    let asked = AtomicUsize::new(0);
    let cancel = || {
        asked.fetch_add(1, Ordering::Relaxed);
        reported.load(Ordering::Relaxed)
    };
    let progress = |f: f32| {
        assert!(f < 1.0, "the cancel comes before the last band");
        reported.store(true, Ordering::Relaxed);
    };
    let ctl = Interrupt::new(&cancel, &progress);
    let tiles = Tiles::Test { core: 64, group: 2 };
    assert_eq!(run(&blurred, &ShakeOptions::default(), (rect(), rect()), None, &ctl, tiles).err(), Some(Error::Cancelled));
    assert!(reported.load(Ordering::Relaxed));
    assert!(asked.load(Ordering::Relaxed) > 0);
    // Cancelled before it starts.
    let yes = || true;
    assert_eq!(apply_with(&blurred, &ShakeOptions::default(), rect(), rect(), None, &Interrupt::cancel_only(&yes)), Err(Error::Cancelled));
}

#[test]
fn one_region_over_the_image_is_the_plain_run() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 15, false), SampleType::U8);
    let plain = pixels(&apply(&blurred, &ShakeOptions::default()));
    // The plain run searches the area grown by the bounds, clipped to the domain: the whole image.
    let one = ShakeOptions { regions: vec![ShakeRegion { rect: [0, 0, W, H], bounds: 41.0 }], ..ShakeOptions::default() };
    assert_eq!(pixels(&apply(&blurred, &one)), plain);
}

#[test]
fn two_regions_each_get_their_own_trace() {
    // Two 384 px halves (each takes a 256 px cepstrum tile): horizontal 15 px on the left, vertical 9 px on the right.
    let (w, h) = (2 * W, H);
    let all = Rect::new(0, 0, w, h);
    let original = scene(w, h, 11);
    let left = motion(&original, w, h, 15, false);
    let right = motion(&original, w, h, 9, true);
    let mut data = left.clone();
    for y in 0..h {
        for x in w / 2..w {
            let i = ((y * w + x) * 4) as usize;
            data[i..i + 4].copy_from_slice(&right[i..i + 4]);
        }
    }
    let blurred = sized(&data, all, SampleType::U8);
    let o = ShakeOptions {
        regions: vec![ShakeRegion { rect: [0, 0, w / 2, h], bounds: 41.0 }, ShakeRegion { rect: [w / 2, 0, w / 2, h], bounds: 41.0 }],
        ..ShakeOptions::default()
    };
    let (found, _) = kernels(&blurred, &o, all, all, &Interrupt::NONE).expect("kernels");
    assert_eq!(found.len(), 2, "both regions found a trace");
    assert!(fold_180(found[0].2.angle) <= 5.0 && (found[0].2.length - 15.0).abs() <= 2.0, "left is horizontal 15: {:?}", (found[0].2.length, found[0].2.angle));
    assert!(
        (fold_180(found[1].2.angle) - 90.0).abs() <= 5.0 && (found[1].2.length - 9.0).abs() <= 2.0,
        "right is vertical 9: {:?}",
        (found[1].2.length, found[1].2.angle)
    );
    assert_eq!((found[0].0, found[0].1), (f64::from(w) / 4.0, f64::from(h) / 2.0), "the centres are the regions'");
    let out = apply_with(&blurred, &o, all, all, None, &Interrupt::NONE).expect("run").read_region(all);
    // Away from the seam each half comes closer to the original.
    for half in [Rect::new(16, 16, w / 2 - 64, h - 16), Rect::new(w / 2 + 64, 16, w - 16, h - 16)] {
        let (b, a) = (mse_in(&data, &original, w, half), mse_in(&out, &original, w, half));
        assert!(a < b, "{half:?}: {b} -> {a}");
    }
    // An empty or off-canvas region finds nothing; regions past MAX_REGIONS are ignored.
    let none = ShakeOptions { regions: vec![ShakeRegion { rect: [5000, 5000, 100, 100], bounds: 41.0 }], ..ShakeOptions::default() };
    assert_eq!(apply_with(&blurred, &none, all, all, None, &Interrupt::NONE).expect("run").read_region(all), blurred.read_region(all));
}

#[test]
fn the_selection_and_transparency_are_kept() {
    let mut data = motion(&scene(W, H, 5), W, H, 15, false);
    // A transparent stripe keeps its colours and its alpha.
    for y in 100..120 {
        for x in 0..W {
            data[((y * W + x) * 4 + 3) as usize] = 0.0;
        }
    }
    let blurred = surface(&data, SampleType::F32);
    let mut sel = Surface::new(PixelFormat::new(ColorMode::Grayscale, SampleType::U8, false));
    sel.fill_rect(Rect::new(0, 0, W / 2, H), &[1.0]);
    let out = apply_with(&blurred, &ShakeOptions::default(), rect(), rect(), Some(&sel), &Interrupt::NONE).expect("run");
    let (before, after) = (pixels(&blurred), pixels(&out));
    for y in 0..H {
        for x in 0..W {
            let i = ((y * W + x) * 4) as usize;
            assert_eq!(after[i + 3], before[i + 3], "alpha at {x},{y}");
            if x >= W / 2 || (100..120).contains(&y) {
                assert_eq!(after[i..i + 4], before[i..i + 4], "unselected or transparent {x},{y}");
            }
        }
    }
    assert_ne!(after, before);
}

#[test]
fn hostile_options_and_geometry_do_not_panic() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 15, false), SampleType::U8);
    let region = |rect: [i32; 4], bounds: f32| ShakeRegion { rect, bounds };
    let hostile = [
        ShakeOptions { trace_bounds: f32::NAN, smoothing: f32::INFINITY, artifact_suppression: -1e30, ..ShakeOptions::default() },
        ShakeOptions { trace_bounds: 1e30, smoothing: 1e9, artifact_suppression: f32::NAN, ..ShakeOptions::default() },
        ShakeOptions { regions: vec![region([i32::MIN, i32::MIN, i32::MAX, i32::MAX], f32::NAN); 1000], ..ShakeOptions::default() },
        ShakeOptions { regions: vec![region([10, 10, -5, -5], 41.0), region([W, H, 10, 10], 1e9), region([0, 0, 3, 3], -1.0)], ..ShakeOptions::default() },
    ];
    for o in &hostile {
        let out = apply(&blurred, o);
        assert!(pixels(&out).iter().all(|v| v.is_finite()), "{o:?}");
    }
    // Empty, inverted and tiny areas.
    assert_eq!(apply_with(&blurred, &ShakeOptions::default(), Rect::EMPTY, rect(), None, &Interrupt::NONE).map(|s| pixels(&s)), Ok(pixels(&blurred)));
    assert!(apply_with(&blurred, &ShakeOptions::default(), Rect::new(5, 5, 1, 1), rect(), None, &Interrupt::NONE).is_err());
    assert!(apply_with(&blurred, &ShakeOptions::default(), rect(), Rect::EMPTY, None, &Interrupt::NONE).is_err());
    assert!(apply_with(&blurred, &ShakeOptions::default(), Rect::new(0, 0, 8, 8), rect(), None, &Interrupt::NONE).is_ok());
    assert!(estimate_kernel(&blurred, Rect::new(0, 0, 20, 20), 41.0).is_none());
    assert!(estimate_kernel(&blurred, Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX), 41.0).is_none());
    assert_eq!(
        apply_with(
            &blurred,
            &ShakeOptions::default(),
            Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX),
            Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX),
            None,
            &Interrupt::NONE
        )
        .err(),
        Some(Error::WorkspaceLimit)
    );
}

#[test]
fn the_options_serialise_in_camel_case() {
    let o = ShakeOptions { regions: vec![ShakeRegion { rect: [1, 2, 30, 40], bounds: 25.0 }], source_noise: SourceNoise::High, ..ShakeOptions::default() };
    let p = FilterParams::ShakeReduction(o.clone());
    let v = serde_json::to_value(&p).expect("json");
    assert_eq!(v["filter"], "shakeReduction");
    assert_eq!(v["traceBounds"], 41.0);
    assert_eq!(v["sourceNoise"], "high");
    assert_eq!(v["artifactSuppression"], 30.0);
    assert_eq!(v["regions"][0]["rect"], serde_json::json!([1, 2, 30, 40]));
    assert_eq!(serde_json::from_value::<FilterParams>(v).expect("back"), p);
    // Missing fields take the defaults; no regions are not written.
    let d: ShakeOptions = serde_json::from_value(serde_json::json!({})).expect("defaults");
    assert_eq!(d, ShakeOptions::default());
    assert!(serde_json::to_value(FilterParams::ShakeReduction(d)).expect("json").get("regions").is_none());
    assert_eq!(p.label(), "Shake Reduction");
    assert!(p.is_global());
}

#[test]
fn working_bytes_admit_the_ffts() {
    let p = FilterParams::ShakeReduction(ShakeOptions::default());
    let r = Rect::new(0, 0, 6000, 4000);
    let plain = FilterParams::ChannelNoise(crate::channel_noise::Params {
        amounts: vec![1.0; 4],
        distribution: crate::Distribution::Uniform,
        monochromatic: false,
        relative: false,
        seed: 0,
    });
    assert!(crate::working_bytes(&p, r, r, 4) > crate::working_bytes(&plain, r, r, 4) + 6000 * 4000 * 4);
    let wide = FilterParams::ShakeReduction(ShakeOptions { trace_bounds: 199.0, regions: vec![ShakeRegion::default(); 3], ..ShakeOptions::default() });
    assert!(crate::working_bytes(&wide, r, r, 4) > crate::working_bytes(&p, r, r, 4));
}

#[test]
fn the_dispatcher_runs_it_as_a_checked_filter() {
    let blurred = surface(&motion(&scene(W, H, 5), W, H, 15, false), SampleType::U8);
    let p = FilterParams::ShakeReduction(ShakeOptions::default());
    let via = crate::try_apply_in_with(&blurred, &p, rect(), rect(), None, rect(), &Interrupt::NONE).expect("dispatch");
    assert_eq!(pixels(&via), pixels(&apply(&blurred, &ShakeOptions::default())));
    let tiled = crate::apply_tiled(&blurred, &p, rect(), rect(), None, 64, Some(rect()));
    assert_eq!(pixels(&tiled), pixels(&via));
}

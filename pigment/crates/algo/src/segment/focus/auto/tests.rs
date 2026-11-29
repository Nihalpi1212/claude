use super::super::{focus_area, focus_area_with};
use super::*;
use crate::segment::{ImageSampler, RgbImage};
use photocraft_geom::Rect;

fn hash(x: usize, y: usize, seed: u32) -> f32 {
    let mut v = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    (v & 0xFFFF) as f32 / 65535.0
}

/// Left half sharp texture, right half the same texture box-blurred, plus `grain` of noise.
fn half_sharp(w: usize, h: usize, grain: f32) -> RgbImage {
    let tex: Vec<f32> = (0..w * h).map(|i| hash(i % w, i / w, 7)).collect();
    let blurred = crate::matting::box_mean(&tex, w, h, 4);
    RgbImage::from_fn(w, h, |x, y| {
        let v = if x < w / 2 { tex[y * w + x] } else { blurred[y * w + x] };
        let n = grain * (hash(x, y, 9) - 0.5);
        [v + n, (v * 0.8 + n).clamp(0.0, 1.0), 0.3]
    })
}

fn iou_left(reg: &crate::selection::Region, w: usize, h: usize) -> f32 {
    let (mut inter, mut union) = (0usize, 0usize);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let a = reg.at(x, y) >= 0.5;
            let b = (x as usize) < w / 2;
            inter += usize::from(a && b);
            union += usize::from(a || b);
        }
    }
    inter as f32 / union.max(1) as f32
}

#[test]
fn ranges_and_thresholds_invert() {
    for r in [0.0f32, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        assert!((range_of(threshold_of(r)) - r).abs() < 1e-4, "{r}");
    }
    assert_eq!(range_of(0.0), 1.0);
    assert_eq!(range_of(2.0), 0.0);
}

#[test]
fn auto_range_selects_the_sharp_half() {
    let (w, h) = (160usize, 100usize);
    let img = half_sharp(w, h, 0.0);
    let s = ImageSampler { img: &img, origin: (0, 0) };
    let canvas = Rect::new(0, 0, w as i32, h as i32);
    let (reg, picked) = focus_area_with(&s, canvas, Threshold::Auto, Noise::Level(0.0));
    let reg = reg.expect("something is in focus");
    assert!(iou_left(&reg, w, h) > 0.8, "IoU {}", iou_left(&reg, w, h));
    assert!((0.0..=1.0).contains(&picked.range));
    // The picked range replays to the same selection.
    let again = focus_area(&s, canvas, picked.range, 0.0).expect("replayed");
    assert_eq!(again.mask, reg.mask);
}

#[test]
fn numbers_give_upstreams_result() {
    let (w, h) = (120usize, 80usize);
    let img = half_sharp(w, h, 0.05);
    let s = ImageSampler { img: &img, origin: (0, 0) };
    let canvas = Rect::new(0, 0, w as i32, h as i32);
    for (range, noise) in [(0.5, 0.0), (0.3, 0.2), (0.9, 0.6)] {
        let (reg, picked) = focus_area_with(&s, canvas, Threshold::Range(range), Noise::Level(noise));
        assert_eq!(reg.map(|r| r.mask), focus_area(&s, canvas, range, noise).map(|r| r.mask));
        assert_eq!(picked, Picked { range, noise });
    }
}

#[test]
fn auto_noise_finds_the_grain_and_replays() {
    let (w, h) = (160usize, 100usize);
    let canvas = Rect::new(0, 0, w as i32, h as i32);
    let clean = half_sharp(w, h, 0.0);
    let grainy = half_sharp(w, h, 0.25);
    let level = |img: &RgbImage| focus_area_with(&ImageSampler { img, origin: (0, 0) }, canvas, Threshold::Range(0.5), Noise::Auto).1.noise;
    let (lc, lg) = (level(&clean), level(&grainy));
    assert!(lg > lc, "grain {lg} <= clean {lc}");
    assert!((0.0..=0.8).contains(&lg));
    let s = ImageSampler { img: &grainy, origin: (0, 0) };
    let (reg, picked) = focus_area_with(&s, canvas, Threshold::Auto, Noise::Auto);
    let replay = focus_area_with(&s, canvas, Threshold::Range(picked.range), Noise::Level(picked.noise)).0;
    assert_eq!(reg.map(|r| r.mask), replay.map(|r| r.mask));
}

#[test]
fn a_flat_image_keeps_the_middle_range() {
    let img = RgbImage::from_fn(40, 30, |_, _| [0.5, 0.5, 0.5]);
    let s = ImageSampler { img: &img, origin: (0, 0) };
    let (_, picked) = focus_area_with(&s, Rect::new(0, 0, 40, 30), Threshold::Auto, Noise::Auto);
    assert_eq!(picked.range, 0.5);
    assert_eq!(estimate_noise(&[]), 0.0);
    assert_eq!(estimate_noise(&[f32::NAN; 10]), 0.0);
    // Too small a canvas finds nothing and reports what it was given.
    assert_eq!(focus_area_with(&s, Rect::new(0, 0, 3, 3), Threshold::Range(0.7), Noise::Level(0.1)), (None, Picked { range: 0.7, noise: 0.1 }));
}

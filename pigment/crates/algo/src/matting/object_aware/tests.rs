use super::scene::{H, W, digest, scene};
use super::*;
use crate::matting::{refine_buffer, refine_mask, region_reader};
use crate::segment::ImageSampler;
use crate::selection::Region;
use photocraft_geom::Rect;

/// Mean absolute alpha error over the pixels where the truth or the result is soft.
fn edge_error(out: &[f32], truth: &[f32], sel: &[f32]) -> f32 {
    let idx: Vec<usize> = (0..out.len()).filter(|i| (truth[*i] > 0.0 && truth[*i] < 1.0) || (sel[*i] - truth[*i]).abs() > 0.5).collect();
    idx.iter().map(|i| (out[*i] - truth[*i]).abs()).sum::<f32>() / idx.len().max(1) as f32
}

#[test]
fn modes_have_names_and_color_is_the_default() {
    assert_eq!(RefineMode::default(), RefineMode::Color);
    assert_eq!(RefineParams::default().mode, RefineMode::Color);
    for m in [RefineMode::Color, RefineMode::Object] {
        assert_eq!(RefineMode::parse(m.name()), Some(m));
    }
    assert_eq!(RefineMode::parse("Object"), None);
    // Stored params without a mode read as Color Aware.
    let p: RefineParams = serde_json::from_str(r#"{"radius":3}"#).unwrap();
    assert_eq!(p.mode, RefineMode::Color);
    let p: RefineParams = serde_json::from_str(r#"{"radius":3,"mode":"object"}"#).unwrap();
    assert_eq!(p.mode, RefineMode::Object);
}

#[test]
fn color_aware_is_unchanged() {
    // Digests of upstream's refinement of the scene, taken before Refine Mode was added.
    let (img, _, sel) = scene();
    let plain = RefineParams { radius: 6.0, ..Default::default() };
    let smart = RefineParams { radius: 6.0, smart_radius: true, feather: 1.0, ..Default::default() };
    assert_eq!(digest(&refine_buffer(Some(&img), &sel, W, H, &plain)), 0x1784_dbd6_b135_aaba);
    assert_eq!(digest(&refine_buffer(Some(&img), &sel, W, H, &smart)), 0x2083_68e7_cc2a_9d8b);
    assert_eq!(halo(&plain), 0);
    assert_eq!(plain.halo(), RefineParams { mode: RefineMode::Color, ..plain }.halo());
}

#[test]
fn object_aware_is_at_least_as_close_to_the_true_edge_and_differs() {
    let (img, truth, sel) = scene();
    for radius in [4.0, 6.0, 10.0] {
        let color = RefineParams { radius, ..Default::default() };
        let object = RefineParams { mode: RefineMode::Object, ..color };
        let c = refine_buffer(Some(&img), &sel, W, H, &color);
        let o = refine_buffer(Some(&img), &sel, W, H, &object);
        let (ec, eo) = (edge_error(&c, &truth, &sel), edge_error(&o, &truth, &sel));
        assert!(eo <= ec, "radius {radius}: object error {eo} > colour error {ec}");
        assert!(c.iter().zip(&o).any(|(a, b)| (a - b).abs() > 0.05), "radius {radius}: the modes agree");
        assert!(o.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
        // Far from the edge the selection is kept.
        assert_eq!(o[0], 0.0);
        assert_eq!(o[48 * W + 48], 1.0);
    }
}

#[test]
fn object_aware_needs_a_radius_and_is_deterministic() {
    let (img, _, sel) = scene();
    let off = RefineParams { mode: RefineMode::Object, ..Default::default() };
    assert_eq!(refine_buffer(Some(&img), &sel, W, H, &off), sel, "no edge detection without a radius");
    let on = RefineParams { radius: 6.0, mode: RefineMode::Object, ..Default::default() };
    assert_eq!(digest(&refine_buffer(Some(&img), &sel, W, H, &on)), digest(&refine_buffer(Some(&img), &sel, W, H, &on)));
    assert!(on.halo() >= halo(&on));
    assert_eq!(halo(&on), 2 * window(&on) as i32 + 2);
    assert_eq!(window(&RefineParams { radius: 250.0, ..on }), 96);
}

#[test]
fn object_aware_tiles_match_one_buffer() {
    // Tiled refinement (256-pixel tiles with the halo) equals the whole image at once.
    let (w, h) = (600usize, 300usize);
    let img = crate::segment::RgbImage::from_fn(w, h, |x, y| {
        let t = ((x * 7 + y * 13) % 17) as f32 / 17.0;
        if x < 300 { [0.8, 0.5 + 0.1 * t, 0.2] } else { [0.1 + 0.1 * t, 0.3, 0.7] }
    });
    let s = ImageSampler { img: &img, origin: (0, 0) };
    let mut mask = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 - 300.0, y as f32 - 150.0);
            mask[y * w + x] = if dx * dx * 0.2 + dy * dy < 110.0 * 110.0 { 255 } else { 0 };
        }
    }
    let reg = Region { bbox: Rect::new(0, 0, w as i32, h as i32), mask };
    let p = RefineParams { radius: 8.0, feather: 1.0, mode: RefineMode::Object, ..Default::default() };
    let canvas = reg.bbox;
    let out = refine_mask(&s, &region_reader(&reg), canvas, canvas, &p).unwrap();
    let whole: Vec<f32> = reg.mask.iter().map(|v| f32::from(*v) / 255.0).collect();
    let full = refine_buffer(Some(&img), &whole, w, h, &p);
    let mut maxd = 0.0f32;
    for y in 0..h {
        for x in 0..w {
            maxd = maxd.max((out.at(x as i32, y as i32) - full[y * w + x]).abs());
        }
    }
    assert!(maxd <= 1.5 / 255.0, "tiles differ by {maxd}");
}

#[test]
fn the_weighted_fit_ignores_untrusted_pixels() {
    // A two-colour image whose target is right on the trusted pixels and wrong on the others:
    // the fit learns the colour-to-alpha line from the trusted ones only.
    let (w, h) = (40usize, 20usize);
    let img = crate::segment::RgbImage::from_fn(w, h, |x, _| if x < 20 { [0.9, 0.2, 0.1] } else { [0.1, 0.3, 0.9] });
    let truth: Vec<f32> = (0..w * h).map(|i| if i % w < 20 { 1.0 } else { 0.0 }).collect();
    let mut p = truth.clone();
    let mut wt = vec![1.0f32; w * h];
    for y in 0..h {
        for x in 15..25 {
            p[y * w + x] = 1.0 - truth[y * w + x];
            wt[y * w + x] = 0.0;
        }
    }
    let q = weighted_guided_filter(&img, &p, &wt, 6, EPS_OBJECT);
    let plain = crate::matting::guided_filter_color(&img, &p, 6, EPS_OBJECT);
    let err = |v: &[f32]| (0..h).flat_map(|y| (15..25).map(move |x| y * w + x)).map(|i| (v[i].clamp(0.0, 1.0) - truth[i]).abs()).sum::<f32>() / (10 * h) as f32;
    let (ew, ep) = (err(&q), err(&plain));
    assert!(ew < 0.5 * ep && ew < 0.3, "weighted {ew}, plain {ep}");

    // With no weight anywhere the window mean of p stands in.
    let none = weighted_guided_filter(&img, &p, &vec![0.0; w * h], 3, EPS_OBJECT);
    let mean = crate::matting::box_mean(&p, w, h, 3);
    let back = crate::matting::box_mean(&mean, w, h, 3);
    for (a, b) in none.iter().zip(&back) {
        assert!((a - b.clamp(0.0, 1.0)).abs() < 1e-5);
    }
}

#[test]
fn hostile_buffers_stay_finite() {
    let (w, h) = (16usize, 16usize);
    let img = crate::segment::RgbImage::from_fn(w, h, |x, y| [f32::NAN, if x == y { f32::INFINITY } else { 0.5 }, -1e30]);
    let sel: Vec<f32> = (0..w * h).map(|i| if i % w < 8 { 1.0 } else { 0.0 }).collect();
    let p = RefineParams { radius: 4.0, mode: RefineMode::Object, ..Default::default() };
    let out = refine_buffer(Some(&img), &sel, w, h, &p);
    assert_eq!(out.len(), w * h);
    assert!(out.iter().all(|v| (0.0..=1.0).contains(v)), "{out:?}");
}

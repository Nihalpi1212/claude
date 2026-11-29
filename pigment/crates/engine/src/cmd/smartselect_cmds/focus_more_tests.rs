//! Pigment (B14): Focus Area's Auto range and noise, Soften Edge and Output To, and Select and
//! Mask's refineMode, through the engine commands.

use super::*;
use photocraft_algo::segment::Rng;

/// 160 × 100: the left half a sharp texture, the right half the same texture blurred (9 × 9 box),
/// at `depth`.
fn half_sharp(depth: u32) -> Session {
    let (w, h) = (160i32, 100i32);
    let mut rng = Rng::new(3);
    let nz: Vec<f32> = (0..w * h).map(|_| rng.normal()).collect();
    let mut blurred = vec![0.0f32; nz.len()];
    for y in 0..h {
        for x in 0..w {
            let mut a = 0.0;
            for dy in -4..=4 {
                for dx in -4..=4 {
                    a += nz[((y + dy).clamp(0, h - 1) * w + (x + dx).clamp(0, w - 1)) as usize];
                }
            }
            blurred[(y * w + x) as usize] = a / 81.0;
        }
    }
    let mut s = Session::new();
    s.execute("file.new", json!({"width": w, "height": h, "depth": depth})).unwrap();
    s.edit("paint", |doc, _| {
        let bg = doc.layers[0].surface_mut().unwrap();
        let n = bg.channels();
        let mut data = Vec::with_capacity((w * h) as usize * n);
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                let v = (0.5 + 0.15 * if x < 80 { nz[i] } else { blurred[i] * 3.0 }).clamp(0.0, 1.0);
                data.extend_from_slice(&[v, v, v][..n.min(3)]);
                if n == 4 {
                    data.push(1.0);
                }
            }
        }
        bg.write_region(Rect::new(0, 0, w, h), &data);
        Ok(())
    })
    .unwrap();
    s
}

fn cov(s: &Session, x: i32, y: i32) -> f32 {
    s.active().unwrap().doc.selection.as_ref().map_or(0.0, |m| m.sample_channel(x, y, 0))
}

fn sel_bytes(s: &Session) -> Vec<u8> {
    (0..100).flat_map(|y| (0..160).map(move |x| (cov(s, x, y) * 255.0).round() as u8)).collect()
}

fn iou_left(v: impl Fn(i32, i32) -> f32) -> f32 {
    let (mut i, mut u) = (0usize, 0usize);
    for y in 0..100 {
        for x in 0..160 {
            let (a, b) = (v(x, y) >= 0.5, x < 80);
            i += usize::from(a && b);
            u += usize::from(a || b);
        }
    }
    i as f32 / u.max(1) as f32
}

fn past(s: &Session) -> usize {
    s.active().unwrap().history.past_len()
}

#[test]
fn auto_range_selects_the_sharp_half_and_reports_the_range() {
    for depth in [8, 16, 32] {
        let mut s = half_sharp(depth);
        let before = past(&s);
        let r = s.execute("select.focusArea", json!({"autoRange": true})).unwrap();
        assert_eq!(past(&s), before + 1, "one history step");
        assert_eq!(s.active().unwrap().history.undo_label(), Some("Focus Area"));
        let iou = iou_left(|x, y| cov(&s, x, y));
        assert!(iou > 0.8, "depth {depth}: IoU {iou}");
        let range = r["range"].as_f64().unwrap();
        assert!((0.0..=1.0).contains(&range));
        assert_eq!(r["output"], "selection");
        assert_eq!(r["changed"], true);
        // Replaying the reported range gives the same selection, through upstream's path.
        let auto = sel_bytes(&s);
        s.execute("select.deselect", json!({})).unwrap();
        s.execute("select.focusArea", json!({"range": range})).unwrap();
        assert_eq!(sel_bytes(&s), auto, "depth {depth}");
    }
}

#[test]
fn params_without_the_new_keys_are_unchanged() {
    // The new path with the new keys at their defaults equals upstream's path.
    for p in [json!({}), json!({"range": 0.3, "noise": 0.2}), json!({"range": 7, "noise": -3, "mode": "add"})] {
        let mut a = half_sharp(8);
        a.execute("select.focusArea", p.clone()).unwrap();
        let mut b = half_sharp(8);
        let mut q = p.as_object().cloned().unwrap();
        q.extend([
            ("autoRange".into(), json!(false)),
            ("autoNoise".into(), json!(false)),
            ("softenEdge".into(), json!(false)),
            ("output".into(), json!("selection")),
        ]);
        let r = b.execute("select.focusArea", Value::Object(q)).unwrap();
        assert_eq!(sel_bytes(&a), sel_bytes(&b), "{p}");
        // The old keys keep their clamping.
        let range = p.get("range").and_then(Value::as_f64).unwrap_or(0.5).clamp(0.0, 1.0);
        assert!((r["range"].as_f64().unwrap() - range).abs() < 1e-6);
    }
    assert!(!focus_more::has_new_keys(&json!({"range": 0.5, "noise": 0.1, "sampleAllLayers": false, "mode": "add"})));
}

#[test]
fn soften_edge_gives_intermediate_alpha_on_the_edge() {
    let soft_pixels = |p: Value| {
        let mut s = half_sharp(8);
        s.execute("select.focusArea", p).unwrap();
        let sel = s.active().unwrap().doc.selection.clone().unwrap();
        (0..100).flat_map(|y| (60..100).map(move |x| (x, y))).filter(|(x, y)| (0.02..0.98).contains(&sel.sample_channel(*x, *y, 0))).count()
    };
    let (hard, soft) = (soft_pixels(json!({"softenEdge": false})), soft_pixels(json!({"softenEdge": true})));
    assert!(soft > hard, "soft {soft} <= hard {hard}");
    assert!(soft >= 100, "a soft rim along the 100-pixel edge: {soft}");
}

#[test]
fn output_new_layer_with_mask_makes_a_masked_layer_and_hides_the_source() {
    let mut s = half_sharp(8);
    let layers = s.active().unwrap().doc.layer_count();
    let before = past(&s);
    let r = s.execute("select.focusArea", json!({"output": "newLayerWithMask"})).unwrap();
    assert_eq!(r["output"], "newLayerWithMask");
    assert_eq!(past(&s), before + 1);
    let d = s.active().unwrap();
    assert_eq!(d.doc.layer_count(), layers + 1);
    let nid = photocraft_doc::LayerId(r["layer"].as_u64().unwrap());
    assert_eq!(d.active_layer, Some(nid));
    let mask = d.doc.layer(nid).unwrap().mask.as_ref().expect("a layer mask");
    assert!(iou_left(|x, y| mask.value(x, y)) > 0.8);
    assert!(!d.doc.layers[0].visible, "the source is hidden");
    assert!(d.doc.selection.is_none());
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(s.active().unwrap().doc.layer_count(), layers);
    assert!(s.active().unwrap().doc.layers[0].visible);
    s.execute("edit.redo", json!({})).unwrap();
    assert_eq!(s.active().unwrap().doc.layer_count(), layers + 1);
}

#[test]
fn every_output_works() {
    for out in ["selection", "layerMask", "newLayer", "newLayerWithMask", "newDocument", "newDocumentWithMask"] {
        let mut s = half_sharp(8);
        let docs = s.documents().len();
        let r = s.execute("select.focusArea", json!({"output": out, "autoNoise": true})).unwrap();
        assert_eq!(r["output"], out);
        assert!(r["noise"].as_f64().is_some_and(|n| (0.0..=1.0).contains(&n)), "{out}: {r}");
        match out {
            "selection" => assert!(iou_left(|x, y| cov(&s, x, y)) > 0.8),
            "layerMask" => {
                let d = s.active().unwrap();
                let id = photocraft_doc::LayerId(r["layer"].as_u64().unwrap());
                assert!(d.doc.layer(id).unwrap().mask.is_some());
                assert!(d.doc.selection.is_none());
            }
            "newLayer" => {
                let d = s.active().unwrap();
                let nl = d.doc.layer(photocraft_doc::LayerId(r["layer"].as_u64().unwrap())).unwrap();
                let surf = nl.surface().unwrap();
                assert!(surf.pixel(20, 50)[3] > 0.99 && surf.pixel(140, 50)[3] < 0.01);
            }
            "newLayerWithMask" => {
                let d = s.active().unwrap();
                let nl = d.doc.layer(photocraft_doc::LayerId(r["layer"].as_u64().unwrap())).unwrap();
                assert!(nl.mask.is_some());
            }
            _ => {
                assert_eq!(s.documents().len(), docs + 1, "{out}");
                let layer = &s.active().unwrap().doc.layers[0];
                assert_eq!(layer.mask.is_some(), out == "newDocumentWithMask", "{out}");
            }
        }
    }
}

#[test]
fn nothing_in_focus_changes_nothing() {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 60, "height": 40})).unwrap();
    let before = past(&s);
    for out in ["selection", "newLayerWithMask"] {
        let r = s.execute("select.focusArea", json!({"output": out, "autoRange": true})).unwrap();
        assert_eq!(r["changed"], false, "{out}");
    }
    assert_eq!(past(&s), before);
    assert_eq!(s.active().unwrap().doc.layer_count(), 1);
}

#[test]
fn bad_new_keys_are_errors() {
    for p in [
        json!({"autoRange": 1}),
        json!({"autoRange": "yes"}),
        json!({"autoNoise": null}),
        json!({"softenEdge": 0.5}),
        json!({"output": "bogus"}),
        json!({"output": 3}),
        json!({"output": null}),
        json!({"output": "Selection"}),
    ] {
        let mut s = half_sharp(8);
        let before = past(&s);
        assert!(matches!(s.execute("select.focusArea", p.clone()), Err(EngineError::BadParams { .. })), "{p}");
        assert_eq!(past(&s), before, "{p}");
    }
}

#[test]
fn refine_mode_reaches_the_refinement_and_is_strict() {
    let blurred = || {
        let mut s = Session::new();
        s.execute("file.new", json!({"width": 80, "height": 40})).unwrap();
        s.edit("paint", |doc, _| {
            let bg = doc.layers[0].surface_mut().unwrap();
            let n = bg.channels();
            let mut data = Vec::new();
            for _ in 0..40 {
                for x in 0..80 {
                    let t = 1.0 / (1.0 + ((x as f32 + 0.5 - 40.0) / 1.8).exp());
                    let px = [0.9 * t + 0.1 * (1.0 - t), 0.8 * t + 0.2 * (1.0 - t), 0.2 * t + 0.6 * (1.0 - t)];
                    data.extend_from_slice(&px[..n.min(3)]);
                    if n == 4 {
                        data.push(1.0);
                    }
                }
            }
            bg.write_region(Rect::new(0, 0, 80, 40), &data);
            Ok(())
        })
        .unwrap();
        s.execute("select.rect", json!({"x": 0, "y": 0, "width": 44, "height": 40})).unwrap();
        s
    };
    let run = |p: Value| {
        let mut s = blurred();
        s.execute("select.refineEdge", p).map(|_| (0..80).map(|x| (cov(&s, x, 20) * 255.0).round() as u8).collect::<Vec<_>>())
    };
    let plain = run(json!({"radius": 8})).unwrap();
    assert_eq!(run(json!({"radius": 8, "refineMode": "color"})).unwrap(), plain, "Color Aware is the default");
    let object = run(json!({"radius": 8, "refineMode": "object"})).unwrap();
    assert_ne!(object, plain, "Object Aware refines differently");
    assert!(object[2] == 255 && object[78] == 0);
    for bad in [json!("Object"), json!(1), json!(null), json!("auto")] {
        assert!(matches!(run(json!({"radius": 8, "refineMode": bad})), Err(EngineError::BadParams { .. })), "{bad}");
    }
}

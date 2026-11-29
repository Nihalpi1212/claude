//! Pigment: `filter.sharpen.shakeReduction` (Shake Reduction, PORTS-B row 28).

use super::*;
use crate::Session;
use photocraft_doc::LayerContent;
use photocraft_geom::Rect;
use serde_json::json;

const W: i32 = 384;
const H: i32 = 320;

/// The algo tests' scene: colour ramps and 20 flat discs.
fn scene(seed: u32) -> Vec<f32> {
    let mut d = vec![0.0f32; (W * H * 4) as usize];
    for y in 0..H {
        for x in 0..W {
            let i = ((y * W + x) * 4) as usize;
            let (fx, fy) = (x as f32 / W as f32, y as f32 / H as f32);
            d[i..i + 4].copy_from_slice(&[(60.0 + 120.0 * fx) / 255.0, (80.0 + 100.0 * fy) / 255.0, (140.0 - 60.0 * fx) / 255.0, 1.0]);
        }
    }
    let mut s = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s >> 8) as f32 / (1u32 << 24) as f32
    };
    for _ in 0..20 {
        let (cx, cy, r) = (rnd() * W as f32, rnd() * H as f32, 6.0 + rnd() * 40.0);
        let c = [rnd(), rnd(), rnd()];
        for y in 0..H {
            for x in 0..W {
                if (x as f32 - cx).powi(2) + (y as f32 - cy).powi(2) <= r * r {
                    let i = ((y * W + x) * 4) as usize;
                    d[i..i + 3].copy_from_slice(&c);
                }
            }
        }
    }
    d
}

/// A 15 px horizontal camera shake (box blur), edges repeated.
fn shaken(d: &[f32]) -> Vec<f32> {
    let mut o = d.to_vec();
    for y in 0..H {
        for x in 0..W {
            let mut acc = [0.0f32; 3];
            for k in -7..=7 {
                let i = ((y * W + (x + k).clamp(0, W - 1)) * 4) as usize;
                (0..3).for_each(|c| acc[c] += d[i + c]);
            }
            let j = ((y * W + x) * 4) as usize;
            (0..3).for_each(|c| o[j + c] = acc[c] / 15.0);
        }
    }
    o
}

fn session(data: &[f32]) -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": W, "height": H})).unwrap();
    s.execute("layer.new.layer", json!({})).unwrap();
    let data = data.to_vec();
    s.edit("scene", move |doc, active| {
        doc.layer_mut(active.unwrap()).unwrap().surface_mut().unwrap().write_region(Rect::new(0, 0, W, H), &data);
        Ok(())
    })
    .unwrap();
    s
}

fn blurred() -> Session {
    session(&shaken(&scene(5)))
}

fn pixels(s: &Session) -> Vec<f32> {
    let d = s.active().unwrap();
    d.doc.layer(d.active_layer.unwrap()).unwrap().surface().unwrap().read_region(Rect::new(0, 0, W, H))
}

#[test]
fn the_options_are_read_and_clamped() {
    assert_eq!(options(&json!({})), ShakeOptions::default());
    assert_eq!(options(&Value::Null), ShakeOptions::default());
    let o = options(&json!({"traceBounds": 1e9, "sourceNoise": "medium", "smoothing": -5, "artifactSuppression": "lots"}));
    assert_eq!((o.trace_bounds, o.source_noise, o.smoothing, o.artifact_suppression), (199.0, SourceNoise::Medium, 0.0, 30.0));
    assert_eq!(options(&json!({"traceBounds": 3, "sourceNoise": "huge"})).trace_bounds, 10.0);
    assert_eq!(options(&json!({"sourceNoise": 5})).source_noise, SourceNoise::Auto);
    // Regions: malformed ones dropped, at most 8 kept, coordinates and sizes clamped, bounds
    // defaulting to the trace bounds.
    let many: Vec<Value> = (0..20).map(|i| json!({"rect": [i, 0, 50, 50]})).collect();
    assert_eq!(options(&json!({"regions": many})).regions.len(), MAX_REGIONS);
    let o = options(&json!({"traceBounds": 25, "regions": [
        {"rect": [1e300, -1e300, 0, 1e300]},
        {"rect": [1, 2, 3]},
        {"rect": [1, 2, 3, "x"]},
        "nope",
        {"rect": [5.4, 6.6, 70, 80], "bounds": 500},
    ]}));
    assert_eq!(o.regions, vec![ShakeRegion { rect: [1 << 24, -(1 << 24), 1, 1 << 24], bounds: 25.0 }, ShakeRegion { rect: [5, 7, 70, 80], bounds: 199.0 }]);
    assert_eq!(params_for(ID, &json!({})), Some(FilterParams::ShakeReduction(ShakeOptions::default())));
    assert_eq!(params_for("filter.sharpen.sharpen", &json!({})), None);
    // The runner's chain reaches it.
    assert_eq!(crate::filters::params_for(ID, &json!({"smoothing": 10})), params_for(ID, &json!({"smoothing": 10})));
}

#[test]
fn new_invocations_are_validated() {
    for ok in [
        json!({}),
        Value::Null,
        json!({"traceBounds": 10, "sourceNoise": "high", "smoothing": 0, "artifactSuppression": 100, "layer": 3}),
        json!({"regions": [{"rect": [0, 0, 64, 64], "bounds": 30}, {"rect": [-5, 10, 1, 1]}]}),
        json!({"regions": []}),
    ] {
        assert!(validate(&ok).is_ok(), "{ok}");
    }
    let many: Vec<Value> = (0..9).map(|_| json!({"rect": [0, 0, 10, 10]})).collect();
    for wrong in [
        json!([]),
        json!({"traceBounds": 9}),
        json!({"traceBounds": "41"}),
        json!({"smoothing": 101}),
        json!({"artifactSuppression": -1}),
        json!({"sourceNoise": "loud"}),
        json!({"radius": 3}),
        json!({"regions": {}}),
        json!({"regions": many}),
        json!({"regions": [{"rect": [0, 0, 0, 10]}]}),
        json!({"regions": [{"rect": [0, 0, 10]}]}),
        json!({"regions": [{"rect": [1e300, 0, 10, 10]}]}),
        json!({"regions": [{"rect": [0, 0, 10, 10], "bounds": 5}]}),
        json!({"regions": [{"rect": [0, 0, 10, 10], "colour": 5}]}),
        json!({"regions": [3]}),
    ] {
        assert!(matches!(validate(&wrong), Err(EngineError::BadParams { .. })), "{wrong}");
    }
}

#[test]
fn the_command_is_one_history_step_that_replays_from_the_journal() {
    let mut s = blurred();
    let before = pixels(&s);
    let depth = s.active().unwrap().history.past_len();
    let p = json!({"traceBounds": 30, "smoothing": 20});
    s.execute(ID, p.clone()).unwrap();
    assert_eq!(s.active().unwrap().history.past_len(), depth + 1);
    let got = pixels(&s);
    assert_ne!(got, before, "the shake is reduced");
    // Closer to the unshaken scene.
    let sharp = scene(5);
    let err = |a: &[f32]| a.iter().zip(&sharp).map(|(a, b)| f64::from(a - b).powi(2)).sum::<f64>();
    assert!(err(&got) < err(&before) * 0.9, "{} -> {}", err(&before), err(&got));
    let (id, last) = s.journal.last().cloned().unwrap();
    assert_eq!(id, ID);
    assert_eq!(last["traceBounds"], 30);
    assert_eq!(last["smoothing"], 20);
    let mut replay = blurred();
    replay.execute(&id, last).unwrap();
    assert_eq!(pixels(&replay), got);
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(pixels(&s), before);
    s.execute("edit.redo", json!({})).unwrap();
    assert_eq!(pixels(&s), got);
}

#[test]
fn a_sharp_layer_is_left_as_it_is() {
    let mut s = session(&scene(5));
    let before = pixels(&s);
    s.execute(ID, json!({})).unwrap();
    assert_eq!(pixels(&s), before);
}

#[test]
fn regions_reach_the_algorithm() {
    let mut whole = blurred();
    whole.execute(ID, json!({})).unwrap();
    let mut one = blurred();
    one.execute(ID, json!({"regions": [{"rect": [0, 0, W, H], "bounds": 41}]})).unwrap();
    assert_eq!(pixels(&one), pixels(&whole), "one region over the canvas is the plain run");
    let mut off = blurred();
    let before = pixels(&off);
    off.execute(ID, json!({"regions": [{"rect": [5000, 5000, 64, 64]}]})).unwrap();
    assert_eq!(pixels(&off), before, "a region off the canvas finds no trace");
}

#[test]
fn a_smart_filter_keeps_the_settings() {
    let mut s = blurred();
    s.execute("filter.convertForSmartFilters", json!({})).unwrap();
    let plain = pixels(&s);
    s.execute(ID, json!({"sourceNoise": "medium", "artifactSuppression": 60})).unwrap();
    let rendered = pixels(&s);
    assert_ne!(rendered, plain);
    let stored = {
        let d = s.active().unwrap();
        let layer = d.doc.layer(d.active_layer.unwrap()).unwrap();
        let LayerContent::Smart(sm) = &layer.content else { panic!("expected a smart object") };
        sm.smart_filters.iter().find(|f| f.command == ID).expect("the smart filter").params.clone()
    };
    assert_eq!(stored["sourceNoise"], "medium");
    assert_eq!(stored["artifactSuppression"], 60);
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": false})).unwrap();
    assert_eq!(pixels(&s), plain);
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": true})).unwrap();
    assert_eq!(pixels(&s), rendered);
}

#[test]
fn the_spec_is_in_filter_sharpen_and_hostile_params_are_errors() {
    let spec = crate::command_specs().iter().find(|c| c.id == ID).expect("registered");
    assert_eq!((spec.label, spec.menu), ("Shake Reduction…", &["Filter", "Sharpen"][..]));
    assert!(spec.journal);
    assert!(spec.params.starts_with(
        r#"{"traceBounds":10..199=41,"sourceNoise":"auto|low|medium|high"="auto","smoothing":0..100=30,"artifactSuppression":0..100=30,"regions":json}"#
    ));
    let mut s = blurred();
    let before = pixels(&s);
    for p in [json!({"traceBounds": "x"}), json!({"regions": [{"rect": [0, 0, -4, 4]}]}), json!({"smoothing": 1e308}), json!(7)] {
        assert!(s.execute(ID, p.clone()).is_err(), "{p}");
    }
    assert_eq!(pixels(&s), before);
    // With no document the command is disabled, not a panic.
    let mut empty = Session::new();
    assert!(empty.execute(ID, json!({})).is_err());
}

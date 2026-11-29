use super::*;
use crate::Session;
use photocraft_algo::GalleryFx;
use photocraft_geom::Rect;
use serde_json::json;

const SIZE: i32 = 48;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": SIZE, "height": SIZE})).unwrap();
    s.execute("layer.new.layer", json!({})).unwrap();
    s.edit("pattern", |doc, active| {
        let surf = doc.layer_mut(active.unwrap()).unwrap().surface_mut().unwrap();
        for y in 0..SIZE {
            for x in 0..SIZE {
                let v = if (x / 6 + y / 6) % 2 == 0 { 0.95 } else { 0.1 };
                surf.write_pixel(x, y, &[v, v * 0.8, 1.0 - v, 1.0]);
            }
        }
        Ok(())
    })
    .unwrap();
    s
}

fn pixels(s: &Session) -> Vec<f32> {
    let d = s.active().unwrap();
    d.doc.layer(d.active_layer.unwrap()).unwrap().surface().unwrap().read_region(Rect::new(0, 0, SIZE, SIZE))
}

fn params(p: &Value) -> FilterParams {
    crate::filters::params_for(ID, p).expect("path blur")
}

fn wrapped(p: &Value) -> GalleryFx {
    match params(p) {
        FilterParams::GalleryFx(fx) => *fx,
        other => panic!("expected the wrapper for {p}, got {other:?}"),
    }
}

fn plain_paths(p: &Value) -> Vec<BlurPath> {
    match params(p) {
        FilterParams::PathBlur { paths } => paths,
        other => panic!("expected the plain Path Blur for {p}, got {other:?}"),
    }
}

#[test]
fn a_call_without_extras_keeps_the_plain_path_blur() {
    for p in [
        json!({}),
        json!({"speed": 30, "centered": true, "mode": "basic"}),
        json!({"paths": [{"points": [[0.1, 0.5], [0.9, 0.5]], "speed": 20, "endSpeeds": [20, 20]}]}),
        json!({"mode": "nonsense", "centeredBlur": true}),
    ] {
        plain_paths(&p);
    }
    // Corner knots are the polyline: their anchors become the points.
    let paths =
        plain_paths(&json!({"paths": [{"knots": [{"anchor": [0.1, 0.2]}, {"anchor": [0.5, 0.5], "in": [0.5, 0.5]}, {"anchor": [0.9, 0.2]}], "speed": 12}]}));
    assert_eq!(paths[0].points, vec![[0.1, 0.2], [0.5, 0.5], [0.9, 0.2]]);
    assert_eq!(paths[0].speed, 12.0);
}

#[test]
fn each_extra_builds_the_wrapper() {
    let fx = wrapped(&json!({"speed": 20, "centered": false}));
    assert!(!fx.path.as_ref().unwrap().centered);
    assert!(fx.effects == photocraft_algo::GalleryEffects::default());
    assert!(!wrapped(&json!({"centeredBlur": false})).path.unwrap().centered);
    assert_eq!(wrapped(&json!({"mode": "rearSyncFlash"})).path.unwrap().mode, PathMode::RearSyncFlash);
    let fx = wrapped(&json!({"paths": [{"knots": [{"anchor": [0.1, 0.5], "out": [0.3, 0.1]}, {"anchor": [0.9, 0.5], "in": [0.7, 0.9]}], "speed": 25}]}));
    let shape = &fx.path.unwrap().paths[0];
    assert_eq!(shape.knots[0].handle_out, Some([0.3, 0.1]));
    assert_eq!(shape.knots[1].handle_in, Some([0.7, 0.9]));
    let FilterParams::PathBlur { paths } = &fx.blur else { panic!() };
    assert_eq!(paths[0].points, vec![[0.1, 0.5], [0.9, 0.5]], "the anchors are the base's points");
    let fx = wrapped(&json!({"paths": [{"speed": 25, "endSpeeds": [40, 0], "endShapes": [[0, 1], [1, 0]]}]}));
    let shape = &fx.path.unwrap().paths[0];
    assert_eq!(shape.end_speeds, Some([40.0, 0.0]));
    assert_eq!(shape.end_shapes, Some([[0.0, 1.0], [1.0, 0.0]]));
    // With an effect too: one wrapper holds both.
    let fx = wrapped(&json!({"mode": "rearSyncFlash", "noiseAmount": 30}));
    assert!(fx.path.is_some() && fx.effects.noise.amount == 30.0);
    // Other Blur Gallery filters ignore Path Blur's keys.
    let iris = crate::filters::params_for("filter.blurGallery.irisBlur", &json!({"centered": false, "mode": "rearSyncFlash"})).unwrap();
    assert!(matches!(iris, FilterParams::IrisBlur { .. }));
}

#[test]
fn the_extras_follow_the_paths_the_base_kept() {
    // A path entry that is not an object is dropped by the base; the extras stay with their paths.
    let fx = wrapped(&json!({"paths": [7, {"speed": 10, "endSpeeds": [5, 30]}, {"speed": 9}]}));
    let FilterParams::PathBlur { paths } = &fx.blur else { panic!() };
    assert_eq!(paths.len(), 2);
    let extras = fx.path.unwrap();
    assert_eq!(extras.paths[0].end_speeds, Some([5.0, 30.0]));
    assert_eq!(extras.paths[1], PathShape::default());
}

#[test]
fn hostile_extras_are_clamped() {
    let knots: Vec<Value> = (0..1000).map(|i| json!({"anchor": [i as f64 / 1000.0, 1e30], "out": [1e30, -1], "in": "x"})).collect();
    let mut many_paths: Vec<Value> = (0..40).map(|_| json!({"endSpeeds": [1e9, -5]})).collect();
    many_paths[0] = json!({"knots": knots, "endSpeeds": [1e9, -5], "endShapes": [[1e9, 0], "bad"]});
    let fx = wrapped(&json!({"paths": many_paths}));
    let extras = fx.path.unwrap();
    assert_eq!(extras.paths.len(), MAX_EXTRA_PATHS);
    assert_eq!(extras.paths[0].knots.len(), MAX_KNOTS);
    assert!(extras.paths[0].knots.iter().all(|k| k.anchor[1] == REACH && k.handle_in.is_none() && k.handle_out == Some([REACH, -1.0])));
    assert_eq!(extras.paths[0].end_speeds, Some([MAX_SPEED, 0.0]));
    assert_eq!(extras.paths[0].end_shapes, None, "a bad shape drops the pair");
    // Anchors that are not numbers are left out; one anchor left is not a curve.
    let paths = plain_paths(&json!({"paths": [{"knots": [{"anchor": [0.5, "x"]}, {"anchor": [0.2, 0.2]}]}]}));
    assert_eq!(paths[0].points, BlurPath::default().points);
}

#[test]
fn the_extras_change_the_image_in_one_history_step_and_replay_from_the_journal() {
    for p in [
        json!({"speed": 12, "centered": false}),
        json!({"speed": 12, "mode": "rearSyncFlash"}),
        json!({"paths": [{"knots": [{"anchor": [0.1, 0.8], "out": [0.1, 0.1]}, {"anchor": [0.9, 0.8], "in": [0.9, 0.1]}], "speed": 14}]}),
        json!({"paths": [{"points": [[0.1, 0.5], [0.9, 0.5]], "speed": 14, "endSpeeds": [20, 0], "endShapes": [[0, 1], [0, 1]]}], "strobeStrength": 50}),
    ] {
        let mut s = session();
        let depth = s.active().unwrap().history.past_len();
        s.execute(ID, p.clone()).unwrap_or_else(|e| panic!("{p}: {e}"));
        assert_eq!(s.active().unwrap().history.past_len(), depth + 1, "{p} is one history step");
        let got = pixels(&s);
        let mut plain = session();
        let base: serde_json::Map<String, Value> =
            p.as_object().unwrap().iter().filter(|(k, _)| matches!(k.as_str(), "speed")).map(|(k, v)| (k.clone(), v.clone())).collect();
        plain.execute(ID, Value::Object(base)).unwrap();
        assert_ne!(got, pixels(&plain), "{p}: the extras change the result");
        let (last_id, last_p) = s.journal.last().cloned().unwrap();
        assert_eq!((last_id.as_str(), &last_p), (ID, &p));
        let mut replay = session();
        replay.execute(&last_id, last_p).unwrap();
        assert_eq!(pixels(&replay), got, "{p}: the journal replays");
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(pixels(&s), pixels(&session()), "{p}: undo");
        s.execute("edit.redo", json!({})).unwrap();
        assert_eq!(pixels(&s), got, "{p}: redo");
    }
}

#[test]
fn a_smart_filter_keeps_the_paths() {
    let mut s = session();
    let p = json!({"centered": false, "paths": [{"knots": [{"anchor": [0.2, 0.2], "out": [0.8, 0.2]}, {"anchor": [0.8, 0.8]}], "speed": 10, "endSpeeds": [10, 2]}]});
    s.execute("filter.convertForSmartFilters", json!({})).unwrap();
    s.execute(ID, p.clone()).unwrap();
    let rendered = pixels(&s);
    let stored = {
        let d = s.active().unwrap();
        let layer = d.doc.layer(d.active_layer.unwrap()).unwrap();
        let photocraft_doc::LayerContent::Smart(sm) = &layer.content else { panic!("expected a smart object") };
        sm.smart_filters.iter().find(|f| f.command == ID).expect("the smart filter").params.clone()
    };
    assert_eq!(stored["centered"], false);
    assert_eq!(stored["paths"][0]["knots"][0]["out"], json!([0.8, 0.2]));
    assert_eq!(stored["paths"][0]["endSpeeds"], json!([10, 2]));
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": false})).unwrap();
    assert_ne!(pixels(&s), rendered);
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": true})).unwrap();
    assert_eq!(pixels(&s), rendered);
}

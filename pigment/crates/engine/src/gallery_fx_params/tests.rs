use super::*;
use crate::Session;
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

fn params(id: &str, p: &Value) -> FilterParams {
    crate::filters::params_for(id, p).unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn a_call_without_effects_keeps_the_plain_blur() {
    for id in IDS {
        for p in [
            json!({}),
            Value::Null,
            json!({"noiseAmount": 0, "noiseSize": 80, "noiseType": "grain", "seed": 4}),
            json!({"bokehLight": 0, "bokehColor": 100, "strobeStrength": 0, "strobeFlashes": 9}),
        ] {
            assert!(!matches!(params(id, &p), FilterParams::GalleryFx(_)), "{id} {p}");
        }
    }
    // An effect from another blur's panel changes nothing: no wrapper.
    assert!(!matches!(params("filter.blurGallery.spinBlur", &json!({"bokehLight": 80})), FilterParams::GalleryFx(_)));
    assert!(!matches!(params("filter.blurGallery.irisBlur", &json!({"strobeStrength": 80})), FilterParams::GalleryFx(_)));
    // Only the Blur Gallery is wrapped.
    assert!(!matches!(params("filter.blur.lensBlur", &json!({"noiseAmount": 50})), FilterParams::GalleryFx(_)));
}

#[test]
fn each_blur_takes_its_panels_effects() {
    for (id, key) in [
        ("filter.blurGallery.tiltShift", "bokehLight"),
        ("filter.blurGallery.irisBlur", "bokehLight"),
        ("filter.blurGallery.fieldBlur", "bokehLight"),
        ("filter.blurGallery.spinBlur", "strobeStrength"),
        ("filter.blurGallery.pathBlur", "strobeStrength"),
    ] {
        for p in [json!({key: 40}), json!({"noiseAmount": 40})] {
            let FilterParams::GalleryFx(fx) = params(id, &p) else { panic!("{id} {p}") };
            // The inner blur is what the command makes without effects.
            assert_eq!(fx.blur, params(id, &json!({})), "{id}");
            assert_eq!(fx.blur.label(), params(id, &json!({})).label());
        }
    }
}

#[test]
fn nested_and_flat_forms_parse_alike() {
    let flat = json!({
        "bokehLight": 70, "bokehColor": 30, "lightRangeLow": 150, "lightRangeHigh": 240,
        "strobeStrength": 60, "strobeFlashes": 5, "strobeDuration": 45,
        "noiseType": "grain", "noiseAmount": 25, "noiseSize": 40, "noiseRoughness": 10, "noiseColor": 20,
        "noiseHighlights": 90, "monochromatic": true, "seed": 77
    });
    let nested = json!({
        "bokeh": {"light": 70, "color": 30, "range": [150, 240]},
        "strobe": {"strength": 60, "flashes": 5, "duration": 45},
        "noise": {"type": "grain", "amount": 25, "size": 40, "roughness": 10, "color": 20, "highlights": 90, "monochromatic": true, "seed": 77}
    });
    let e = effects(&flat);
    assert_eq!(e, effects(&nested));
    assert_eq!(e.bokeh, Bokeh { light: 70.0, color: 30.0, range: [150, 240] });
    assert_eq!(e.strobe, Strobe { strength: 60.0, flashes: 5, duration_deg: 45.0 });
    assert_eq!(
        e.noise,
        GalleryNoise { kind: NoiseKind::Grain, amount: 25.0, size: 40.0, roughness: 10.0, color: 20.0, highlights: 90.0, mono: true, seed: 77 }
    );
    // A flat key wins over its nested twin.
    assert_eq!(effects(&json!({"noiseAmount": 5, "noise": {"amount": 90}})).noise.amount, 5.0);
    assert_eq!(effects(&json!({})), GalleryEffects::default());
}

#[test]
fn hostile_values_are_clamped() {
    let e = effects(&json!({
        "bokehLight": 1e300, "bokehColor": -4, "lightRangeLow": 9999, "lightRangeHigh": -9999,
        "strobeStrength": "x", "strobeFlashes": 1e12, "strobeDuration": -1,
        "noiseType": 7, "noiseAmount": [], "noiseSize": 1e9, "monochromatic": "yes", "seed": -5,
        "strobe": {"flashes": 1e15}
    }));
    assert_eq!(e.bokeh, Bokeh { light: 100.0, color: 0.0, range: [255, 0] });
    assert_eq!(e.strobe, Strobe { strength: 0.0, flashes: MAX_FLASHES, duration_deg: 1.0 });
    assert_eq!(e.noise.kind, NoiseKind::Gaussian);
    assert_eq!((e.noise.amount, e.noise.size, e.noise.mono, e.noise.seed), (0.0, 100.0, false, 0));
    assert_eq!(effects(&json!({"seed": 1e20})).noise.seed, u32::MAX);
}

#[test]
fn the_effects_change_the_image_in_one_history_step_and_replay_from_the_journal() {
    for (id, p) in [
        ("filter.blurGallery.irisBlur", json!({"blur": 8, "noiseAmount": 60, "noiseType": "grain", "seed": 3})),
        ("filter.blurGallery.fieldBlur", json!({"blur": 6, "bokehLight": 100, "lightRangeLow": 150})),
        ("filter.blurGallery.spinBlur", json!({"blurAngle": 60, "strobeStrength": 100, "strobeFlashes": 3})),
        ("filter.blurGallery.pathBlur", json!({"speed": 20, "strobeStrength": 80, "noiseAmount": 30})),
        ("filter.blurGallery.tiltShift", json!({"blur": 10, "bokehLight": 60, "noiseAmount": 20, "noiseType": "uniform"})),
    ] {
        let mut plain = session();
        let blur_only: serde_json::Map<String, Value> =
            p.as_object().unwrap().iter().filter(|(k, _)| matches!(k.as_str(), "blur" | "blurAngle" | "speed")).map(|(k, v)| (k.clone(), v.clone())).collect();
        plain.execute(id, Value::Object(blur_only)).unwrap();
        let mut s = session();
        let depth = s.active().unwrap().history.past_len();
        s.execute(id, p.clone()).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(s.active().unwrap().history.past_len(), depth + 1, "{id} is one history step");
        let got = pixels(&s);
        assert_ne!(got, pixels(&plain), "{id}: the effects change the result");
        // The journal keeps the params, and replaying the entry gives the same pixels.
        let (last_id, last_p) = s.journal.last().cloned().unwrap();
        assert_eq!(last_id, id);
        assert_eq!(last_p, p, "{id}");
        let mut replay = session();
        replay.execute(&last_id, last_p).unwrap();
        assert_eq!(pixels(&replay), got, "{id}: the journal replays");
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(pixels(&s), pixels(&session()), "{id}: undo");
    }
}

#[test]
fn a_smart_filter_keeps_the_effects() {
    let mut s = session();
    let p = json!({"blur": 8, "noiseAmount": 50, "bokehLight": 80, "seed": 11});
    s.execute("filter.convertForSmartFilters", json!({})).unwrap();
    s.execute("filter.blurGallery.irisBlur", p.clone()).unwrap();
    let rendered = pixels(&s);
    let stored = {
        let d = s.active().unwrap();
        let layer = d.doc.layer(d.active_layer.unwrap()).unwrap();
        let photocraft_doc::LayerContent::Smart(sm) = &layer.content else { panic!("expected a smart object") };
        let f = sm.smart_filters.iter().find(|f| f.command == "filter.blurGallery.irisBlur").expect("the smart filter");
        f.params.clone()
    };
    assert_eq!(stored["noiseAmount"], 50);
    assert_eq!(stored["bokehLight"], 80);
    // Hiding and showing the filter renders it again from the stored params: the same pixels.
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": false})).unwrap();
    assert_ne!(pixels(&s), rendered);
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": true})).unwrap();
    assert_eq!(pixels(&s), rendered);
}

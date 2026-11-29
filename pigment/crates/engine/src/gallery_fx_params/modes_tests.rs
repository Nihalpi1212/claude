//! Pigment: group BR1's filters (Blur Gallery effects and Path Blur extras, Fix Green/Magenta Fringe, Shake
//! Reduction) in every colour mode and depth they run in, and their smart filters through a `.pigment` save and open
//! (group BR1's review).

use photocraft_doc::{LayerContent, LayerId};
use photocraft_geom::Rect;
use serde_json::{Value, json};

use crate::Session;

const W: i32 = 96;
const H: i32 = 64;

/// The filters with every new key on.
fn calls() -> Vec<(&'static str, Value)> {
    vec![
        (
            "filter.blurGallery.irisBlur",
            json!({"blur": 6, "bokehLight": 80, "bokehColor": 50, "lightRangeLow": 100, "noiseAmount": 40, "noiseType": "grain", "noiseSize": 30, "noiseColor": 50, "seed": 2}),
        ),
        ("filter.blurGallery.tiltShift", json!({"blur": 8, "bokehLight": 60, "noiseAmount": 30, "noiseType": "uniform", "noiseHighlights": 50})),
        (
            "filter.blurGallery.spinBlur",
            json!({"blurAngle": 40, "strobeStrength": 80, "strobeFlashes": 3, "strobeDuration": 20, "noiseAmount": 30, "monochromatic": true}),
        ),
        (
            "filter.blurGallery.pathBlur",
            json!({"paths": [{"points": [[0.2, 0.5], [0.8, 0.5]], "speed": 12, "taper": 10,
                "knots": [{"anchor": [0.2, 0.5], "out": [0.4, 0.2]}, {"anchor": [0.8, 0.5]}], "endSpeeds": [4, 16], "endShapes": [[0, 1], [1, 1]]}],
                "centered": false, "mode": "rearSyncFlash", "strobeStrength": 50, "noiseAmount": 20}),
        ),
        ("filter.lensCorrection", json!({"greenMagenta": 60, "redCyan": -20, "distortion": 10})),
        ("filter.sharpen.shakeReduction", json!({"traceBounds": 20, "sourceNoise": "low"})),
    ]
}

/// A `mode` document of `depth` bits with a layer of stripes and squares, shaken 9 px horizontally.
fn session(mode: &str, depth: u32) -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": W, "height": H, "depth": depth, "background": "white"})).unwrap();
    s.execute("layer.new.layer", json!({})).unwrap();
    s.edit("pattern", |doc, active| {
        let surf = doc.layer_mut(active.unwrap()).unwrap().surface_mut().unwrap();
        for y in 0..H {
            for x in 0..W {
                let v = if (x / 7 + y / 5) % 2 == 0 { 0.95 } else { 0.08 };
                surf.write_pixel(x, y, &[v, 1.0 - v * 0.7, (x as f32 / W as f32), 1.0]);
            }
        }
        Ok(())
    })
    .unwrap();
    s.execute("filter.blur.motionBlur", json!({"angle": 0, "distance": 9})).unwrap();
    match mode {
        "rgb" => {}
        "gray" => drop(s.execute("image.mode.grayscale", json!({})).unwrap()),
        "cmyk" => drop(s.execute("image.mode.cmyk", json!({})).unwrap()),
        "lab" => drop(s.execute("image.mode.lab", json!({})).unwrap()),
        other => panic!("no mode {other}"),
    }
    s
}

fn layer_pixels(s: &Session) -> Vec<f32> {
    let d = s.active().unwrap();
    d.doc.layer(d.active_layer.unwrap()).unwrap().surface().unwrap().read_region(Rect::new(0, 0, W, H))
}

#[test]
fn every_new_filter_runs_in_each_mode_and_depth_as_one_step_and_keeps_alpha() {
    for (mode, depth) in [("rgb", 8), ("rgb", 16), ("rgb", 32), ("gray", 8), ("gray", 16), ("cmyk", 8), ("lab", 8)] {
        for (id, p) in calls() {
            let mut s = session(mode, depth);
            let before = layer_pixels(&s);
            let ch = s.active().unwrap().doc.layer(s.active().unwrap().active_layer.unwrap()).unwrap().surface().unwrap().format().channels();
            let steps = s.active().unwrap().history.past_len();
            s.execute(id, p.clone()).unwrap_or_else(|e| panic!("{mode} {depth} {id}: {e}"));
            assert_eq!(s.active().unwrap().history.past_len(), steps + 1, "{mode} {depth} {id}: one history step");
            let after = layer_pixels(&s);
            assert_eq!(after.len(), before.len(), "{mode} {depth} {id}");
            assert!(after.iter().all(|v| v.is_finite()), "{mode} {depth} {id}: finite");
            if depth != 32 {
                assert!(after.iter().all(|v| (0.0..=1.0).contains(v)), "{mode} {depth} {id}: in range");
            }
            // Every layer pixel is opaque: alpha stays.
            assert!(after.chunks_exact(ch).all(|px| (px[ch - 1] - 1.0).abs() < 1e-6), "{mode} {depth} {id}: alpha");
            if id != "filter.sharpen.shakeReduction" {
                assert_ne!(after, before, "{mode} {depth} {id}: the filter changes the layer");
            }
            s.execute("edit.undo", json!({})).unwrap();
            assert_eq!(layer_pixels(&s), before, "{mode} {depth} {id}: undo");
            s.execute("edit.redo", json!({})).unwrap();
            assert_eq!(layer_pixels(&s), after, "{mode} {depth} {id}: redo");
        }
    }
}

#[test]
fn the_new_smart_filters_survive_a_pigment_save_and_open() {
    for depth in [8, 16] {
        let mut s = session("rgb", depth);
        s.execute("filter.convertForSmartFilters", json!({})).unwrap();
        for (id, p) in calls() {
            s.execute(id, p).unwrap_or_else(|e| panic!("{depth} {id}: {e}"));
        }
        let id = s.active().unwrap().active_layer.unwrap();
        let doc = s.active().unwrap().doc.clone();
        let smart = |d: &photocraft_doc::Document, id: LayerId| match &d.layer(id).unwrap().content {
            LayerContent::Smart(sm) => sm.smart_filters.clone(),
            _ => panic!("a smart object"),
        };
        let bytes = photocraft_format::save_to_bytes(&doc, &Default::default()).unwrap();
        let back = photocraft_format::load_from_bytes(&bytes).unwrap();
        let (a, b) = (smart(&doc, id), smart(&back, id));
        assert_eq!(a.len(), calls().len(), "{depth}");
        assert_eq!(a, b, "{depth}: the filters and their params come back");
        // Still live after opening: hiding the first filter renders the same as in the session it was saved from.
        let mut s2 = Session::new();
        s2.add_document(back, None);
        s2.select_layer(id).unwrap();
        s2.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": false})).unwrap();
        s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": false})).unwrap();
        assert_eq!(layer_pixels_of_doc(&s2), layer_pixels_of_doc(&s), "{depth}: the opened filters render alike");
    }
}

/// The flattened document, for comparing smart objects' renders.
fn layer_pixels_of_doc(s: &Session) -> Vec<[f32; 4]> {
    photocraft_compose::flatten(&s.active().unwrap().doc).into_px()
}

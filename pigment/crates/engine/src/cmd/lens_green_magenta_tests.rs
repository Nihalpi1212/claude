//! Pigment: `filter.lensCorrection` takes `greenMagenta` (Fix Green/Magenta Fringe, PORTS-B row 26).

use super::*;
use crate::Session;
use photocraft_geom::Rect;
use serde_json::json;

const W: i32 = 90;
const H: i32 = 60;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": W, "height": H})).unwrap();
    s.execute("layer.new.layer", json!({})).unwrap();
    s.edit("squares", |doc, active| {
        let surf = doc.layer_mut(active.unwrap()).unwrap().surface_mut().unwrap();
        for y in 0..H {
            for x in 0..W {
                let v = if (x / 9 + y / 9) % 2 == 0 { 1.0 } else { 0.0 };
                surf.write_pixel(x, y, &[v, v, v, 1.0]);
            }
        }
        Ok(())
    })
    .unwrap();
    s
}

fn pixels(s: &Session) -> Vec<f32> {
    let d = s.active().unwrap();
    d.doc.layer(d.active_layer.unwrap()).unwrap().surface().unwrap().read_region(Rect::new(0, 0, W, H))
}

#[test]
fn the_parser_reads_and_clamps_green_magenta() {
    let f = Rect::new(0, 0, W, H);
    assert_eq!(lens_params(LENS, &json!({}), f, None).unwrap().green_magenta, 0.0);
    assert_eq!(lens_params(LENS, &json!({"greenMagenta": 40}), f, None).unwrap().green_magenta, 40.0);
    assert_eq!(lens_params(LENS, &json!({"greenMagenta": 1e9}), f, None).unwrap().green_magenta, 100.0);
    assert_eq!(lens_params(LENS, &json!({"greenMagenta": -500}), f, None).unwrap().green_magenta, -100.0);
    assert_eq!(lens_params(LENS, &json!({"greenMagenta": "a lot"}), f, None).unwrap().green_magenta, 0.0);
    assert!(LENS_DOC.contains(r#""greenMagenta":-100..100=0"#));
}

#[test]
fn green_magenta_is_one_history_step_that_replays_from_the_journal() {
    let base = json!({"edge": "edgeExtension", "correctCA": false});
    let mut plain = session();
    plain.execute(LENS, base.clone()).unwrap();
    let p = json!({"edge": "edgeExtension", "correctCA": false, "greenMagenta": 80});
    let mut s = session();
    let depth = s.active().unwrap().history.past_len();
    s.execute(LENS, p.clone()).unwrap();
    assert_eq!(s.active().unwrap().history.past_len(), depth + 1);
    let got = pixels(&s);
    assert_ne!(got, pixels(&plain), "G/M changes the fringes");
    let (id, last) = s.journal.last().cloned().unwrap();
    assert_eq!(id, LENS);
    assert_eq!(last["greenMagenta"], 80);
    let mut replay = session();
    replay.execute(&id, last).unwrap();
    assert_eq!(pixels(&replay), got);
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(pixels(&s), pixels(&session()));
    s.execute("edit.redo", json!({})).unwrap();
    assert_eq!(pixels(&s), got);
}

#[test]
fn a_smart_filter_keeps_green_magenta() {
    let mut s = session();
    s.execute("filter.convertForSmartFilters", json!({})).unwrap();
    s.execute(LENS, json!({"greenMagenta": -60, "edge": "edgeExtension"})).unwrap();
    let rendered = pixels(&s);
    let stored = {
        let d = s.active().unwrap();
        let layer = d.doc.layer(d.active_layer.unwrap()).unwrap();
        let LayerContent::Smart(sm) = &layer.content else { panic!("expected a smart object") };
        sm.smart_filters.iter().find(|f| f.command == LENS).expect("the smart filter").params.clone()
    };
    assert_eq!(stored["greenMagenta"], -60);
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": false})).unwrap();
    assert_ne!(pixels(&s), rendered);
    s.execute("layer.smartFilter.setVisible", json!({"index": 0, "visible": true})).unwrap();
    assert_eq!(pixels(&s), rendered);
}

use serde_json::{Value, json};

use crate::jobs::{JobCtx, Started};
use crate::{EngineError, Session};

const CMD: &str = "edit.fill";

fn session(w: u32, h: u32, depth: u32) -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": w, "height": h, "background": "transparent", "depth": depth})).unwrap();
    s
}

fn pattern(s: &Session) -> String {
    s.patterns.items.first().map(|p| p.id.clone()).expect("a library pattern")
}

/// Every pixel of the active layer, as RGBA.
fn pixels(s: &Session) -> Vec<[f32; 4]> {
    let st = s.active().unwrap();
    let surf = st.doc.layer(st.active_layer.unwrap()).unwrap().surface().unwrap();
    let (w, h) = (st.doc.size.width as i32, st.doc.size.height as i32);
    (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| surf.rgba(x, y)).collect()
}

fn entries(s: &Session) -> Vec<String> {
    s.active().unwrap().history.entries()
}

fn scripted(s: &Session, script: Value) -> Value {
    json!({"contents": "pattern", "pattern": pattern(s), "script": script})
}

fn work_path(s: &mut Session) {
    s.execute("path.set", json!({"path": {"subpaths": [{"knots": [[4, 30], [56, 12], [60, 40]]}]}})).unwrap();
}

/// Each of the six scripts changes the pixels, as one "Fill" History state that undoes alone,
/// at 8, 16 and 32 bits.
#[test]
fn every_script_fills_as_one_step() {
    for depth in [8, 16, 32] {
        for id in ["brickFill", "crossWeave", "placeAlongPath", "randomFill", "spiral", "symmetryFill"] {
            let mut s = session(64, 48, depth);
            work_path(&mut s);
            let (before, steps) = (pixels(&s), entries(&s).len());
            let r = s.execute(CMD, scripted(&s, json!({"id": id, "seed": 5, "scale": 50}))).unwrap();
            assert_eq!(r["script"], json!(id));
            assert!(r["copies"].as_u64().unwrap() > 0, "{id}: {r}");
            let after = pixels(&s);
            assert_ne!(before, after, "{id} at {depth} bits changed nothing");
            assert_eq!(entries(&s).len(), steps + 1, "{id}");
            assert_eq!(entries(&s).last().map(String::as_str), Some("Fill"));
            assert!(s.undo());
            assert_eq!(pixels(&s), before, "{id}: undo");
            assert!(s.redo());
            assert_eq!(pixels(&s), after, "{id}: redo");
        }
    }
}

/// The same seed fills the same pixels twice; another seed fills others. A fill without a seed
/// journals the one it drew, and replaying the journaled step gives the same pixels.
#[test]
fn the_seed_is_journaled_and_replays_exactly() {
    let script = json!({"id": "randomFill", "seed": 42, "colorRandom": 60, "brightRandom": 40});
    let fill = |script: &Value| {
        let mut s = session(50, 40, 8);
        let p = scripted(&s, script.clone());
        s.execute(CMD, p).unwrap();
        pixels(&s)
    };
    assert_eq!(fill(&script), fill(&script));
    let mut other = script.clone();
    other["seed"] = json!(43);
    assert_ne!(fill(&script), fill(&other));

    let mut s = session(50, 40, 8);
    let r = s.execute(CMD, scripted(&s, json!({"id": "randomFill", "brightRandom": 50}))).unwrap();
    let seed = r["seed"].as_u64().expect("the drawn seed is reported");
    let (cmd, recorded) = s.journal.last().cloned().unwrap();
    assert_eq!(cmd, CMD);
    assert_eq!(recorded["script"]["seed"].as_u64(), Some(seed), "the journal holds the seed: {recorded}");
    let first = pixels(&s);
    let mut again = session(50, 40, 8);
    again.execute(&cmd, recorded).unwrap();
    assert_eq!(pixels(&again), first);
    // A null seed is drawn too; a given seed is journaled as given.
    let mut s = session(20, 20, 8);
    s.execute(CMD, scripted(&s, json!({"id": "spiral", "seed": null}))).unwrap();
    assert!(s.journal.last().unwrap().1["script"]["seed"].is_u64());
    s.execute(CMD, scripted(&s, json!({"id": "spiral", "seed": 9}))).unwrap();
    assert_eq!(s.journal.last().unwrap().1["script"]["seed"], json!(9));
}

/// Place Along Path needs a path: without one it is an error and nothing changes; a saved path
/// can be named; the copies sit along the path.
#[test]
fn place_along_path_needs_a_path() {
    let mut s = session(64, 48, 8);
    let (before, steps) = (pixels(&s), entries(&s).len());
    let e = s.execute(CMD, scripted(&s, json!({"id": "placeAlongPath"}))).unwrap_err().to_string();
    assert!(e.contains("Place Along Path needs a path"), "{e}");
    assert_eq!((pixels(&s), entries(&s).len()), (before, steps));
    let e = s.execute(CMD, scripted(&s, json!({"id": "placeAlongPath", "path": "Nowhere"}))).unwrap_err().to_string();
    assert!(e.contains("needs a path"), "{e}");
    // A saved path by name; the copies are near it and nowhere else.
    s.execute("path.set", json!({"name": "Line", "path": {"subpaths": [{"knots": [[0, 24], [64, 24]]}]}})).unwrap();
    s.execute(CMD, scripted(&s, json!({"id": "placeAlongPath", "path": "Line", "scale": 20}))).unwrap();
    let px = pixels(&s);
    let tile = s.patterns.items.first().map(|p| p.width.max(p.height) as f32 * 0.2).unwrap();
    for (i, c) in px.iter().enumerate() {
        let y = (i / 64) as f32 + 0.5;
        if c[3] > 0.0 {
            assert!((y - 24.0).abs() <= tile * 0.75 + 1.0, "a copy pixel at row {y} is far from the path");
        }
    }
    assert!(px.iter().any(|c| c[3] > 0.0));
}

/// The selection limits the fill and places the copies over its bounds; Preserve Transparency,
/// mode and opacity apply as to any fill.
#[test]
fn the_selection_and_blending_apply() {
    let mut s = session(40, 40, 8);
    s.execute("select.rect", json!({"x": 10, "y": 10, "width": 12, "height": 8})).unwrap();
    s.execute(CMD, scripted(&s, json!({"id": "brickFill", "seed": 1}))).unwrap();
    let px = pixels(&s);
    for (i, c) in px.iter().enumerate() {
        let (x, y) = ((i % 40) as i32, (i / 40) as i32);
        if !(10..22).contains(&x) || !(10..18).contains(&y) {
            assert_eq!(c[3], 0.0, "({x}, {y}) is outside the selection");
        }
    }
    assert!(px.iter().any(|c| c[3] > 0.0));
    // Preserve Transparency on an empty layer leaves it empty.
    let mut s = session(30, 30, 8);
    let mut p = scripted(&s, json!({"id": "crossWeave"}));
    p["preserveTransparency"] = json!(true);
    s.execute(CMD, p).unwrap();
    assert!(pixels(&s).iter().all(|c| c[3] == 0.0));
    // Half opacity over white gives a lighter result than full opacity.
    let fill_at = |opacity: f64| {
        let mut s = session(30, 30, 8);
        s.execute(CMD, json!({"contents": "white"})).unwrap();
        let mut p = scripted(&s, json!({"id": "symmetryFill", "seed": 2}));
        p["opacity"] = json!(opacity);
        s.execute(CMD, p).unwrap();
        pixels(&s).iter().map(|c| c[0] + c[1] + c[2]).sum::<f32>()
    };
    assert!(fill_at(50.0) > fill_at(100.0));
}

/// Bad keys and values are errors with no History state: unknown keys, wrong types, values out
/// of Photoshop's ranges, a script with other contents, too many copies.
#[test]
fn bad_keys_and_values_error() {
    let mut s = session(40, 30, 8);
    let steps = entries(&s).len();
    let cases = [
        json!(5),
        json!("brickFill"),
        json!([]),
        json!({}),
        json!({"id": "bricks"}),
        json!({"id": 3}),
        json!({"id": "brickFill", "colour": 3}),
        json!({"id": "brickFill", "scale": 5}),
        json!({"id": "brickFill", "scale": 1001}),
        json!({"id": "brickFill", "scale": "100"}),
        json!({"id": "brickFill", "spacing": -201}),
        json!({"id": "brickFill", "spacing": 401}),
        json!({"id": "brickFill", "offset": 101}),
        json!({"id": "brickFill", "colorRandom": -1}),
        json!({"id": "brickFill", "brightRandom": 100.5}),
        json!({"id": "placeAlongPath", "progression": 79}),
        json!({"id": "placeAlongPath", "progression": 121}),
        json!({"id": "spiral", "progression": 49}),
        json!({"id": "spiral", "progression": 201}),
        json!({"id": "placeAlongPath", "distance": 401}),
        json!({"id": "placeAlongPath", "alignment": "sideways"}),
        json!({"id": "placeAlongPath", "fit": "yes"}),
        json!({"id": "placeAlongPath", "path": 4}),
        json!({"id": "spiral", "angle": 181}),
        json!({"id": "randomFill", "density": 0.05}),
        json!({"id": "randomFill", "density": 11}),
        json!({"id": "randomFill", "minScale": 9}),
        json!({"id": "randomFill", "maxScale": 1e9}),
        json!({"id": "randomFill", "rotate": 1}),
        json!({"id": "symmetryFill", "symmetry": "rotate45"}),
        json!({"id": "symmetryFill", "translateX": 100.1}),
        json!({"id": "symmetryFill", "translateY": -101}),
        json!({"id": "brickFill", "seed": -1}),
        json!({"id": "brickFill", "seed": 4294967296u64}),
        json!({"id": "brickFill", "seed": 1.5}),
        json!({"id": "brickFill", "seed": "7"}),
    ];
    for script in cases {
        let p = scripted(&s, script.clone());
        let e = s.execute(CMD, p);
        assert!(matches!(e, Err(EngineError::BadParams { .. })), "{script}: {e:?}");
        assert_eq!(entries(&s).len(), steps, "{script}");
    }
    // A script needs Pattern contents.
    let e = s.execute(CMD, json!({"contents": "white", "script": {"id": "spiral"}}));
    assert!(matches!(e, Err(EngineError::BadParams { .. })), "{e:?}");
    // More copies than 50 000 is an error, not a silent cap.
    let mut big = session(3000, 3000, 8);
    let p = scripted(&big, json!({"id": "randomFill", "density": 10, "minScale": 10, "maxScale": 10}));
    let e = big.execute(CMD, p).unwrap_err().to_string();
    assert!(e.contains("more than 50000 copies"), "{e}");
    // A null script is no script: the plain tiled pattern.
    let mut p = scripted(&s, Value::Null);
    p["script"] = Value::Null;
    assert!(s.execute(CMD, p).is_ok());
}

/// Cancelled while it renders, the fill leaves the document as it was; in the background it
/// lands as one "Fill" state, journaled with its seed.
#[test]
fn cancelling_and_the_background() {
    let mut s = session(60, 40, 8);
    let (before, steps) = (pixels(&s), entries(&s).len());
    let ctx = JobCtx::new();
    ctx.cancel();
    s.set_inline_job_ctx(Some(ctx));
    let p = scripted(&s, json!({"id": "spiral", "seed": 3}));
    assert!(matches!(s.execute(CMD, p), Err(EngineError::Cancelled)));
    s.set_inline_job_ctx(None);
    assert_eq!((pixels(&s), entries(&s).len()), (before.clone(), steps));

    let p = scripted(&s, json!({"id": "spiral", "colorRandom": 30}));
    let Started::Job(id) = s.start(CMD, p).unwrap() else { panic!("a scripted fill is a job") };
    let r = s.wait_job(id).unwrap();
    assert!(r["copies"].as_u64().unwrap() > 0, "{r}");
    assert_eq!(entries(&s).len(), steps + 1);
    assert_eq!(entries(&s).last().map(String::as_str), Some("Fill"));
    assert_ne!(pixels(&s), before);
    let (cmd, recorded) = s.journal.last().cloned().unwrap();
    assert_eq!((cmd.as_str(), recorded["script"]["seed"].as_u64()), (CMD, r["seed"].as_u64()));
}

/// The working memory a fill would need is checked first: an area whose RGBA alone is over the
/// dense-buffer budget is refused with nothing allocated.
#[test]
fn the_working_memory_budget_is_checked_first() {
    let limit = crate::allocation::MAX_DENSE_BYTES;
    let side = ((limit / 16) as f64).sqrt() as u32 + 64;
    assert!(super::check_budget(photocraft_geom::Rect::from_xywh(0, 0, side, side), 16, 10).is_err());
    let e = super::check_budget(photocraft_geom::Rect::from_xywh(0, 0, side, side), 16, 10).unwrap_err().to_string();
    assert!(e.contains("working memory") && e.contains("Scripted Patterns"), "{e}");
    assert!(super::check_budget(photocraft_geom::Rect::from_xywh(0, 0, 100, 100), 64 * 64, 50_000).is_ok());
}

/// `with_seed` adds a seed to a scripted Fill only.
#[test]
fn with_seed_touches_scripted_fills_only() {
    let p = json!({"contents": "pattern", "script": {"id": "spiral"}});
    assert!(super::with_seed(CMD, p.clone())["script"]["seed"].is_u64());
    assert_eq!(super::with_seed("edit.stroke", p.clone()), p);
    let plain = json!({"contents": "pattern"});
    assert_eq!(super::with_seed(CMD, plain.clone()), plain);
    let odd = json!({"script": 5});
    assert_eq!(super::with_seed(CMD, odd.clone()), odd);
    let seeded = json!({"script": {"id": "spiral", "seed": 11}});
    assert_eq!(super::with_seed(CMD, seeded.clone()), seeded);
}

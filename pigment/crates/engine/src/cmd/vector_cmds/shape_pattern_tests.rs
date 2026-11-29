//! Pigment (B15): pattern paints on shapes and the polygon's smooth flags, through `shape.create`,
//! `shape.edit` and `shape.info`.

use photocraft_doc::{Fill, LayerContent, LayerId, LiveShape};
use serde_json::{Value, json};

use super::super::params::{fill_json, parse_fill};
use crate::Session;

fn session(depth: u32) -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 120, "height": 90, "background": "white", "depth": depth})).unwrap();
    s
}

fn shape(s: &Session, id: u64) -> photocraft_doc::ShapeLayer {
    match &s.active().unwrap().doc.layer(LayerId(id)).unwrap().content {
        LayerContent::Shape(sh) => sh.clone(),
        other => panic!("{}", other.kind_name()),
    }
}

fn steps(s: &Session) -> usize {
    s.active().unwrap().history.past_len()
}

#[test]
fn the_object_form_parses_and_round_trips_through_fill_json() {
    let f = Fill::Pattern { name: "Bricks".into(), scale: 0.5, id: "abc".into(), angle: -30.0, link: false, phase: (3.0, -4.5) };
    let v = fill_json(&f);
    assert_eq!(v, json!({"pattern": {"id": "abc", "name": "Bricks", "scale": 50.0, "angle": -30.0, "link": false, "phase": [3.0, -4.5]}}));
    assert_eq!(parse_fill(&v).unwrap(), Some(f));
    // Defaults: scale 100, angle 0, linked, no phase; a name alone is enough.
    assert_eq!(
        parse_fill(&json!({"pattern": {"name": "Dots"}})).unwrap(),
        Some(Fill::Pattern { name: "Dots".into(), scale: 1.0, id: String::new(), angle: 0.0, link: true, phase: (0.0, 0.0) })
    );
    // Upstream's string form keeps its defaults.
    assert_eq!(
        parse_fill(&json!({"pattern": "Dots", "scale": 25})).unwrap(),
        Some(Fill::Pattern { name: "Dots".into(), scale: 0.25, id: String::new(), angle: 0.0, link: true, phase: (0.0, 0.0) })
    );
}

#[test]
fn a_library_pattern_fills_a_new_shape_and_is_copied_into_the_document_in_one_step() {
    for depth in [8, 16, 32] {
        let mut s = session(depth);
        let bricks = crate::pattern_cmds::resolve(&s, "Bricks").expect("a Bricks library pattern");
        let before = s.active().unwrap().doc.clone();
        let n = steps(&s);
        let fill = json!({"pattern": {"name": "Bricks", "scale": 50, "angle": 30, "link": false, "phase": [2, 3]}});
        let r = s.execute("shape.create", json!({"kind": "ellipse", "rect": [10, 10, 100, 70], "fill": fill})).unwrap();
        let id = r["layer"].as_u64().unwrap();
        assert_eq!(steps(&s), n + 1, "{depth}: one history step");
        assert_eq!(
            shape(&s, id).fill,
            Some(Fill::Pattern { name: bricks.name.clone(), scale: 0.5, id: bricks.id.clone(), angle: 30.0, link: false, phase: (2.0, 3.0) })
        );
        assert!(s.active().unwrap().doc.patterns.iter().any(|p| p.id == bricks.id), "{depth}: the pattern is in the document");
        // shape.info writes the object form back, with the resolved id.
        assert_eq!(r["fill"]["pattern"]["id"], json!(bricks.id));
        assert_eq!(r["fill"]["pattern"]["angle"], json!(30.0));
        // It renders (a missing pattern would leave the shape transparent).
        let flat = photocraft_compose::flatten(&s.active().unwrap().doc);
        let centre = flat.px[(45 * 120 + 60) as usize];
        assert!(centre[..3].iter().any(|c| *c < 0.95), "{depth}: the pattern shows in the ellipse: {centre:?}");
        s.undo();
        assert_eq!(*s.active().unwrap().doc, *before, "{depth}: undo takes the layer and the pattern away");
        s.redo();
        assert_eq!(shape(&s, id).fill.as_ref().map(|f| matches!(f, Fill::Pattern { .. })), Some(true));
    }
}

#[test]
fn a_pattern_stroke_and_a_pattern_fill_edit_keep_the_other_settings() {
    let mut s = session(8);
    let id = s.execute("shape.create", json!({"rect": [10, 10, 100, 70], "fill": "#ff0000", "stroke": {"width": 8}})).unwrap()["layer"].as_u64().unwrap();
    let n = steps(&s);
    s.execute("shape.edit", json!({"layer": id, "stroke": {"fill": {"pattern": {"name": "Bricks", "scale": 200, "angle": 45}}}})).unwrap();
    assert_eq!(steps(&s), n + 1);
    let st = shape(&s, id).stroke.unwrap();
    assert!(matches!(&st.paint, Fill::Pattern { scale, angle, link: true, .. } if *scale == 2.0 && *angle == 45.0), "{:?}", st.paint);
    assert_eq!(st.width, 8.0, "the width is kept");
    // The stroke renders the pattern (compose's render_fill_with takes a pattern paint).
    let flat = photocraft_compose::flatten(&s.active().unwrap().doc);
    let edge: Vec<_> = (12..98).map(|x| flat.px[(10 * 120 + x) as usize]).collect();
    assert!(edge.iter().any(|p| p[0] < 0.9 || p[1] > 0.1), "the stroke is no longer the red fill or white");
    // shape.edit with the object form shape.info gave back changes nothing but what it says.
    let info = s.execute("shape.info", json!({"layer": id})).unwrap();
    let mut v = info["stroke"]["fill"].clone();
    v["pattern"]["angle"] = json!(-90);
    s.execute("shape.edit", json!({"layer": id, "stroke": {"fill": v}})).unwrap();
    let Fill::Pattern { scale, angle, .. } = shape(&s, id).stroke.unwrap().paint else { panic!() };
    assert_eq!((scale, angle), (2.0, -90.0));
    // The upstream string form still fills with the pattern, now copied into the document too.
    s.execute("shape.edit", json!({"layer": id, "fill": {"pattern": "Bricks", "scale": 75}})).unwrap();
    assert!(matches!(shape(&s, id).fill, Some(Fill::Pattern { scale, angle, .. }) if scale == 0.75 && angle == 0.0));
    // A string naming no pattern keeps upstream's behaviour: the name is kept as given.
    s.execute("shape.edit", json!({"layer": id, "fill": {"pattern": "No Such Pattern"}})).unwrap();
    assert!(matches!(shape(&s, id).fill, Some(Fill::Pattern { ref name, .. }) if name == "No Such Pattern"));
}

#[test]
fn a_bad_pattern_paint_is_an_error_with_no_step() {
    let mut s = session(8);
    let id = s.execute("shape.create", json!({"rect": [10, 10, 50, 40]})).unwrap()["layer"].as_u64().unwrap();
    let before = s.active().unwrap().doc.clone();
    let n = steps(&s);
    let bad: [Value; 12] = [
        json!({"pattern": {}}),
        json!({"pattern": {"id": "", "name": ""}}),
        json!({"pattern": {"name": "No Such Pattern"}}),
        json!({"pattern": {"name": 4}}),
        json!({"pattern": {"name": "Bricks", "scale": 0}}),
        json!({"pattern": {"name": "Bricks", "scale": 1e9}}),
        json!({"pattern": {"name": "Bricks", "scale": "50"}}),
        json!({"pattern": {"name": "Bricks", "angle": 400}}),
        json!({"pattern": {"name": "Bricks", "link": "yes"}}),
        json!({"pattern": {"name": "Bricks", "phase": [1]}}),
        json!({"pattern": {"name": "Bricks", "phase": [1, 1e300]}}),
        json!({"pattern": {"name": "Bricks", "phase": null}}),
    ];
    for v in bad {
        assert!(s.execute("shape.edit", json!({"layer": id, "fill": v})).is_err(), "fill {v}");
        assert!(s.execute("shape.edit", json!({"layer": id, "stroke": {"color": v}})).is_err(), "stroke {v}");
        assert!(s.execute("shape.create", json!({"rect": [1, 1, 5, 5], "fill": v})).is_err(), "create {v}");
        assert_eq!(*s.active().unwrap().doc, *before, "{v}");
        assert_eq!(steps(&s), n, "{v}");
    }
}

#[test]
fn an_id_wins_over_a_name_and_the_documents_pattern_over_the_librarys() {
    let mut s = session(8);
    let lib = crate::pattern_cmds::resolve(&s, "Bricks").unwrap();
    let id = s.execute("shape.create", json!({"rect": [10, 10, 50, 40], "fill": {"pattern": {"id": lib.id, "name": "Some Other Name"}}})).unwrap()["layer"]
        .as_u64()
        .unwrap();
    assert!(matches!(shape(&s, id).fill, Some(Fill::Pattern { id: ref pid, ref name, .. }) if *pid == lib.id && *name == lib.name));
    // Asking again does not copy it a second time.
    s.execute("shape.edit", json!({"layer": id, "stroke": {"width": 2, "color": {"pattern": {"name": "Bricks"}}}})).unwrap();
    assert_eq!(s.active().unwrap().doc.patterns.iter().filter(|p| p.id == lib.id).count(), 1);
}

#[test]
fn smooth_flags_parse_regenerate_the_path_and_are_kept_by_other_edits() {
    let mut s = session(8);
    let r = s.execute("shape.create", json!({"kind": "star", "rect": [10, 10, 70, 70], "sides": 5, "smoothIndents": true})).unwrap();
    let id = r["layer"].as_u64().unwrap();
    let flags = |s: &Session| match shape(s, id).live {
        Some(LiveShape::Polygon { smooth_corners, smooth_indents, .. }) => (smooth_corners, smooth_indents),
        other => panic!("{other:?}"),
    };
    assert_eq!(flags(&s), (false, true));
    assert_eq!(shape(&s, id).path.subpaths[0].knots.len(), 15, "five sharp points and five rounded indents");
    // Another edit keeps them; an edit of one keeps the other.
    s.execute("shape.edit", json!({"layer": id, "sides": 6})).unwrap();
    assert_eq!(flags(&s), (false, true));
    assert_eq!(shape(&s, id).path.subpaths[0].knots.len(), 18);
    let n = steps(&s);
    s.execute("shape.edit", json!({"layer": id, "smoothCorners": true})).unwrap();
    assert_eq!(steps(&s), n + 1);
    assert_eq!(flags(&s), (true, true));
    // In a square box every arc meets the next one: one smooth knot per edge.
    assert_eq!(shape(&s, id).path.subpaths[0].knots.len(), 12);
    // Scaling keeps them.
    s.execute("shape.edit", json!({"layer": id, "transform": [0.5, 0, 0, 0.5, 0, 0]})).unwrap();
    assert_eq!(flags(&s), (true, true));
    // A plain polygon with Smooth Corners; shape.info reports the flags.
    let r = s.execute("shape.create", json!({"kind": "polygon", "rect": [10, 10, 60, 60], "sides": 4, "smoothCorners": true})).unwrap();
    assert_eq!(r["live"]["smooth_corners"], json!(true));
    assert!(r["live"].get("smooth_indents").is_none(), "off flags are not written: {}", r["live"]);
    // Strict booleans, with no step.
    let before = s.active().unwrap().doc.clone();
    let n = steps(&s);
    for bad in [json!(1), json!("true"), json!(null), json!([])] {
        for key in ["smoothCorners", "smoothIndents"] {
            assert!(s.execute("shape.edit", json!({"layer": id, key: bad})).is_err(), "{key}: {bad}");
            assert!(s.execute("shape.create", json!({"kind": "star", "rect": [1, 1, 9, 9], key: bad})).is_err(), "{key}: {bad}");
        }
    }
    assert_eq!(*s.active().unwrap().doc, *before);
    assert_eq!(steps(&s), n);
}

/// Review BR2: Paste Fill and Paste Complete Stroke onto a shape in another document bring the
/// pattern into that document in the same step, so the pasted paint shows (and saves) there.
#[test]
fn pasting_a_pattern_paint_into_another_document_copies_the_pattern() {
    let mut s = session(8);
    let fill = json!({"pattern": {"name": "Bricks"}});
    s.execute("shape.create", json!({"rect": [10, 10, 100, 70], "fill": fill.clone(), "stroke": {"width": 6, "color": fill}})).unwrap();
    let bricks = s.active().unwrap().doc.patterns.first().cloned().expect("embedded");
    s.execute("path.style.copyFill", json!({})).unwrap();
    s.execute("path.style.copyStroke", json!({})).unwrap();
    for (paste, label) in [("path.style.pasteFill", "Paste Fill"), ("path.style.pasteStroke", "Paste Complete Stroke")] {
        s.execute("file.new", json!({"width": 120, "height": 90, "background": "white"})).unwrap();
        let id = s.execute("shape.create", json!({"rect": [10, 10, 100, 70], "fill": "#00ff00", "stroke": {"width": 6, "color": "#0000ff"}})).unwrap()["layer"]
            .as_u64()
            .unwrap();
        assert!(s.active().unwrap().doc.patterns.is_empty());
        let n = steps(&s);
        s.execute(paste, json!({})).unwrap_or_else(|e| panic!("{paste}: {e}"));
        assert_eq!(steps(&s), n + 1, "{paste}: one step");
        assert_eq!(s.active().unwrap().history.entries().last().map(ToString::to_string).as_deref(), Some(label));
        assert!(s.active().unwrap().doc.patterns.iter().any(|p| p.id == bricks.id), "{paste}: the pattern came along");
        let sh = shape(&s, id);
        let cache = sh.cache.as_ref().unwrap();
        // Inside the fill (Paste Fill) or on the stroke (Paste Complete Stroke): not the solid colour any more.
        let (x, y) = if paste.ends_with("Fill") { (55, 40) } else { (10, 40) };
        let px = cache.rgba(x, y);
        assert!(px[3] > 0.5 && px != [0.0, 1.0, 0.0, 1.0] && px != [0.0, 0.0, 1.0, 1.0], "{paste}: the pattern shows: {px:?}");
        s.undo();
        assert!(s.active().unwrap().doc.patterns.is_empty(), "{paste}: undo takes the pattern away");
    }
}

/// The active document's layer `id` is a shape whose cache is its render from the document's
/// patterns, and the pattern shows in it (BR2-H2: a copy landing in a document that lacked the
/// pattern was re-rendered before the pattern arrived, so it stayed transparent).
fn assert_pattern_shape_drawn(s: &Session, id: LayerId, what: &str) {
    let doc = &s.active().unwrap().doc;
    let LayerContent::Shape(sh) = &doc.layer(id).unwrap().content else { panic!("{what}: a shape") };
    let cache = sh.cache.as_ref().expect("a cache");
    assert!(!cache.content_bounds().is_empty(), "{what}: the copy is drawn");
    assert_eq!(cache, &photocraft_compose::shape_pattern::render_shape(doc, sh), "{what}: drawn from the document's patterns");
}

#[test]
fn a_pattern_shape_copied_or_pasted_into_a_document_without_its_pattern_is_drawn() {
    for (case, size, rect, how) in [
        ("another size", [200, 150], [10, 10, 60, 40], json!({"source": 0, "document": 1})),
        ("the same size, centred, at the edge", [120, 90], [0, 0, 60, 40], json!({"source": 0, "document": 1, "center": true})),
        ("paste into another size", [200, 150], [10, 10, 60, 40], Value::Null),
    ] {
        let mut s = session(8);
        let fill = json!({"pattern": {"name": "Bricks"}});
        let r = s.execute("shape.create", json!({"kind": "rect", "rect": rect, "fill": fill, "stroke": {"width": 2, "color": "#000000"}})).unwrap();
        let id = LayerId(r["layer"].as_u64().unwrap());
        if how.is_null() {
            s.active_mut().unwrap().selected_layers = vec![id];
            s.execute("edit.copy", json!({})).unwrap();
        }
        s.execute("file.new", json!({"width": size[0], "height": size[1], "background": "white"})).unwrap();
        assert!(s.active().unwrap().doc.patterns.is_empty(), "{case}: the destination lacks the pattern");
        if how.is_null() {
            s.execute("edit.paste", json!({})).unwrap();
        } else {
            s.execute("layer.copyToDocument", how).unwrap();
        }
        let landed = s.active().unwrap().active_layer.unwrap();
        assert_eq!(s.active().unwrap().doc.patterns.len(), 1, "{case}: the pattern came along");
        assert_pattern_shape_drawn(&s, landed, case);
    }
}

/// An unlinked pattern stays put in the document as its shape moves (Photoshop's Link with Layer
/// off, and what `refresh_shape` draws): a whole-pixel move must not translate the cached pattern
/// with the shape, or the next unrelated edit makes it jump back (BR2-H3).
#[test]
fn moving_a_shape_with_an_unlinked_pattern_leaves_the_pattern_in_place() {
    for link in [false, true] {
        let mut s = session(8);
        let fill = json!({"pattern": {"name": "Bricks", "link": link}});
        let id = s.execute("shape.create", json!({"kind": "rect", "rect": [20, 20, 50, 40], "fill": fill})).unwrap()["layer"].as_u64().unwrap();
        s.execute("layer.translate", json!({"dx": 7, "dy": 3})).unwrap();
        let doc = &s.active().unwrap().doc;
        let sh = shape(&s, id);
        let fresh = photocraft_compose::shape_pattern::render_shape(doc, &sh);
        assert_eq!(sh.cache.as_ref(), Some(&fresh), "link {link}: the moved cache is the shape's render");
        // A no-op edit leaves the pixels as they were.
        let before = sh.cache.clone();
        s.execute("shape.edit", json!({"layer": id, "stroke": {"width": 0}})).unwrap();
        assert_eq!(shape(&s, id).cache, before, "link {link}: nothing jumps on the next edit");
    }
}

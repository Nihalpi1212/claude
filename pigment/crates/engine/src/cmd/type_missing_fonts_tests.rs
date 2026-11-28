use super::*;
use photocraft_doc::TextLayer;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 300, "height": 120, "background": "white"})).unwrap();
    s
}

/// A layer "BoldReg": "Bold" in MissingSans-Bold, "Reg" in MissingSans-Regular (neither installed).
fn two_faces(s: &mut Session) -> LayerId {
    let r = s
        .execute("type.create", json!({"x": 20, "y": 70, "text": "BoldReg", "size": 24, "font": "MissingSans", "postscriptName": "MissingSans-Regular"}))
        .unwrap();
    let id = LayerId(r["layer"].as_u64().unwrap());
    s.execute("type.setStyle", json!({"layer": id.0, "range": [0, 4], "postscriptName": "MissingSans-Bold"})).unwrap();
    id
}

fn text(s: &Session, id: LayerId) -> TextLayer {
    match &s.active().unwrap().doc.layer(id).unwrap().content {
        LayerContent::Text(t) => t.clone(),
        c => panic!("not text: {}", c.kind_name()),
    }
}

fn label(s: &Session) -> String {
    s.active().unwrap().history.undo_label().unwrap_or_default().to_string()
}

fn steps(s: &Session) -> usize {
    s.active().unwrap().history.past_len()
}

/// The default family's face nearest `weight` (upright), as the list suggests it.
fn nearest_default(weight: u16) -> String {
    nearest_face(photocraft_text::fonts::DEFAULT_FAMILY, weight, false).unwrap().0
}

#[test]
fn the_list_has_one_entry_per_postscript_name_with_its_layers_and_a_suggestion() {
    let mut s = session();
    let id = two_faces(&mut s);
    let r = s.execute("type.resolveMissingFonts", json!({})).unwrap();
    assert_eq!(r["missing"], json!(["MissingSans"]), "the families, as before");
    let fonts = r["fonts"].as_array().unwrap();
    assert_eq!(fonts.len(), 2, "{fonts:?}");
    let by = |ps: &str| fonts.iter().find(|f| f["postscriptName"] == ps).unwrap_or_else(|| panic!("{ps} in {fonts:?}"));
    let (bold, regular) = (by("MissingSans-Bold"), by("MissingSans-Regular"));
    assert_eq!((bold["weight"].as_u64(), bold["italic"].as_bool()), (Some(700), Some(false)));
    assert_eq!((regular["weight"].as_u64(), regular["italic"].as_bool()), (Some(400), Some(false)));
    for (f, w) in [(bold, 700), (regular, 400)] {
        assert_eq!(f["family"], "MissingSans");
        assert_eq!(f["layers"], json!([id.0]));
        assert_eq!(f["suggested"]["family"], photocraft_text::fonts::DEFAULT_FAMILY);
        assert_eq!(f["suggested"]["style"], nearest_default(w));
    }
    assert_ne!(bold["suggested"]["style"], regular["suggested"]["style"], "the bold face gets a heavier suggestion");
    // A document without missing fonts lists nothing.
    s.execute("type.resolveMissingFonts", json!({"map": {"MissingSans": "Inter"}})).unwrap();
    assert_eq!(s.execute("type.resolveMissingFonts", json!({})).unwrap(), json!({"missing": [], "fonts": []}));
}

#[test]
fn a_postscript_key_replaces_only_its_runs_in_one_step() {
    let mut s = session();
    let id = two_faces(&mut s);
    let before = text(&s, id);
    let n = steps(&s);
    let r = s.execute("type.resolveMissingFonts", json!({"map": {"MissingSans-Bold": {"family": "Inter", "style": "Bold"}}})).unwrap();
    assert_eq!(r["replaced"], 1);
    assert_eq!((steps(&s), label(&s).as_str()), (n + 1, RESOLVE_LABEL), "one named history step");
    let runs = text(&s, id).char_runs();
    assert_eq!(runs.len(), 2);
    assert_eq!((runs[0].len, runs[0].style.font_family.as_str(), runs[0].style.font_style.as_str(), runs[0].style.weight), (4, "Inter", "Bold", 700));
    assert_eq!(runs[1].style, before.char_runs()[1].style, "the regular run is not touched");
    // One undo restores both runs.
    assert!(s.undo());
    assert_eq!(text(&s, id).char_runs(), before.char_runs());
    assert_eq!(steps(&s), n);
}

#[test]
fn a_family_key_replaces_every_face_keeping_its_weight() {
    let mut s = session();
    let id = two_faces(&mut s);
    s.execute("type.resolveMissingFonts", json!({"map": {"MissingSans": "Inter"}})).unwrap();
    let runs = text(&s, id).char_runs();
    assert!(runs.iter().all(|r| r.style.font_family == "Inter"), "{runs:?}");
    // The weight comes from each missing face's PostScript name.
    assert_eq!(runs.iter().map(|r| r.style.weight).collect::<Vec<_>>(), vec![700, 400]);
    assert!(runs.iter().all(|r| r.style.postscript_name.as_deref().is_none_or(|ps| !ps.starts_with("MissingSans"))));
    // A PostScript key wins over the family key for its own runs.
    let mut s = session();
    let id = two_faces(&mut s);
    s.execute("type.resolveMissingFonts", json!({"map": {"MissingSans": "Inter", "MissingSans-Regular": {"family": "JetBrains Mono"}}})).unwrap();
    let runs = text(&s, id).char_runs();
    assert_eq!(runs.iter().map(|r| r.style.font_family.as_str()).collect::<Vec<_>>(), vec!["Inter", "JetBrains Mono"]);
}

#[test]
fn bad_maps_are_refused_and_a_map_naming_nothing_missing_makes_no_step() {
    let mut s = session();
    let id = two_faces(&mut s);
    let (before, n) = (text(&s, id), steps(&s));
    for map in [
        json!(7),
        json!("Inter"),
        json!({"MissingSans": 5}),
        json!({"MissingSans": ""}),
        json!({"MissingSans": {}}),
        json!({"MissingSans": {"family": 3}}),
        json!({"MissingSans": {"family": "Inter", "style": false}}),
        json!({"MissingSans": {"family": " "}}),
    ] {
        assert!(s.execute("type.resolveMissingFonts", json!({"map": map})).is_err(), "{map}");
        assert_eq!((text(&s, id).char_runs(), steps(&s)), (before.char_runs(), n), "{map}");
    }
    let r = s.execute("type.resolveMissingFonts", json!({"map": {"Not In This Document": "Inter"}})).unwrap();
    assert_eq!((r["replaced"].as_u64(), steps(&s)), (Some(0), n));
    // Null lists, as no map.
    assert_eq!(s.execute("type.resolveMissingFonts", json!({"map": null})).unwrap()["fonts"].as_array().map(Vec::len), Some(2));
}

#[test]
fn replace_all_keeps_its_own_label() {
    let mut s = session();
    two_faces(&mut s);
    s.execute("type.replaceAllMissingFonts", json!({})).unwrap();
    assert_eq!(label(&s), "Replace Missing Fonts");
}

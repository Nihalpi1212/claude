//! Pigment (PORTS-B B6): the formatted paste's keys and `type.edit`'s `"paragraphs"`.

use photocraft_color::Color;
use photocraft_doc::text::{Composer, FontFeature, FontVariation, Hyphenation, Justification, ListKind, ListStyle, SingleWord};
use photocraft_doc::{LayerContent, LayerId};

use super::*;
use crate::Session;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 300, "height": 160, "depth": 8, "background": "white"})).unwrap();
    s
}

fn text(s: &Session, id: LayerId) -> &TextLayer {
    match &s.active().unwrap().doc.layer(id).unwrap().content {
        LayerContent::Text(t) => t,
        c => panic!("not text: {}", c.kind_name()),
    }
}

/// A character style with every field away from its default (but the applied style).
fn styled_char() -> CharStyle {
    CharStyle {
        font_family: "Inter".into(),
        font_style: String::new(),
        postscript_name: Some("Inter-BoldItalic".into()),
        weight: 700,
        italic: true,
        size_pt: 30.0,
        color: Color::rgba(0.75, 0.25, 0.5, 0.5),
        tracking: 50.0,
        leading_pt: Some(40.0),
        baseline_shift_pt: 2.5,
        horizontal_scale: 1.5,
        vertical_scale: 0.75,
        underline: true,
        strikethrough: true,
        faux_bold: true,
        faux_italic: true,
        kerning: Kerning::Off,
        kern: 25.0,
        caps: Caps::SmallCaps,
        baseline: FontBaseline::Superscript,
        ligatures: false,
        discretionary_ligatures: true,
        features: vec![FontFeature { tag: "ss01".into(), value: 1 }],
        variations: vec![FontVariation { axis: "wdth".into(), value: 90.0 }],
        language: Some("de".into()),
        rotate_roman: true,
        no_break: true,
        style_sheet: None,
    }
}

/// A paragraph style with every field away from its default (but the applied style).
fn styled_para() -> ParagraphStyle {
    ParagraphStyle {
        align: TextAlign::JustifyRight,
        first_line_indent_pt: 6.0,
        start_indent_pt: 12.0,
        end_indent_pt: 3.0,
        space_before_pt: 4.0,
        space_after_pt: 8.0,
        auto_leading: 1.5,
        direction: TextDirection::Rtl,
        hyphenate: true,
        hyphenation: Hyphenation {
            words_longer_than: 9,
            after_first: 3,
            before_last: 4,
            hyphen_limit: 2,
            zone_pt: 18.0,
            capitalized: false,
            last_word: false,
            across_column: false,
        },
        justification: Justification { word: [70.0, 90.0, 150.0], letter: [-5.0, 0.0, 10.0], glyph: [95.0, 100.0, 105.0], single_word: SingleWord::Center },
        composer: Composer::SingleLine,
        hanging_punctuation: true,
        list: Some(ListStyle { kind: ListKind::Number, marker: "lowerRoman".into(), start: 3, level: 1 }),
        style_sheet: None,
    }
}

#[test]
fn the_character_keys_with_exact_give_the_style_back_over_any_other() {
    let want = styled_char();
    let keys = char_props_json(&want);
    // Over a style with its own features, axes and settings, `exact` leaves none of them.
    let mut other = CharStyle {
        features: vec![FontFeature { tag: "tnum".into(), value: 1 }],
        variations: vec![FontVariation { axis: "wght".into(), value: 300.0 }],
        ..CharStyle::default()
    };
    other.size_pt = 9.0;
    let mut run = keys.clone();
    run["exact"] = json!(true);
    apply_run(&mut other, &run);
    assert_eq!(other, want);
    // The default style round-trips too.
    let mut back = styled_char();
    let mut plain = char_props_json(&CharStyle::default());
    plain["exact"] = json!(true);
    apply_run(&mut back, &plain);
    assert_eq!(back.features, Vec::new());
    assert_eq!((back.size_pt, back.weight, back.caps, back.rotate_roman), (12.0, 400, Caps::Normal, false));
    // Without `exact` the keys change the style they land on: its features stay.
    let mut merged = CharStyle { features: vec![FontFeature { tag: "tnum".into(), value: 1 }], ..CharStyle::default() };
    apply_run(&mut merged, &keys);
    assert!(merged.features.iter().any(|f| f.tag == "tnum"));
    // The keys pass `type.edit`'s checks.
    check_size_tracking(&keys).unwrap();
    crate::type_cmds::check_kerning(&keys).unwrap();
}

#[test]
fn the_paragraph_keys_give_the_style_back() {
    let want = styled_para();
    let keys = para_props_json(&want);
    let mut st = ParagraphStyle::default();
    assert!(apply_para_props(&mut st, &keys));
    assert_eq!(st, want);
    let mut st = styled_para();
    apply_para_props(&mut st, &para_props_json(&ParagraphStyle::default()));
    assert_eq!(st, ParagraphStyle::default());
    check_size_tracking(&keys).unwrap();
}

#[test]
fn a_formatted_paste_is_one_edit_with_its_runs_and_paragraphs() {
    let mut s = session();
    let r = s.execute("type.create", json!({"box": [10, 10, 260, 140], "text": "Target", "size": 14, "align": "left"})).unwrap();
    let id = LayerId(r["layer"].as_u64().unwrap());
    let before = s.active().unwrap().history.past_len();
    let (bold, centred, right) = (
        CharStyle { weight: 700, color: Color::rgb(1.0, 0.0, 0.0), ..CharStyle::default() },
        ParagraphStyle { align: TextAlign::Center, ..ParagraphStyle::default() },
        ParagraphStyle { align: TextAlign::Right, ..ParagraphStyle::default() },
    );
    let mut run = char_props_json(&bold);
    run["start"] = json!(0);
    run["end"] = json!(6);
    run["exact"] = json!(true);
    let para = |st: &ParagraphStyle, a: usize, b: usize| {
        let mut p = para_props_json(st);
        p["start"] = json!(a);
        p["end"] = json!(b);
        p["exact"] = json!(true);
        p
    };
    // "ab\ncd\n" pasted at the start: two whole paragraphs, centred then right; "Target" keeps its own.
    s.execute(
        "type.edit",
        json!({"layer": id.0, "replace": {"start": 0, "end": 0, "text": "ab\ncd\n"}, "runs": [run], "paragraphs": [para(&centred, 0, 3), para(&right, 3, 6)]}),
    )
    .unwrap();
    assert_eq!(s.active().unwrap().history.past_len(), before + 1, "one step");
    let t = text(&s, id);
    assert_eq!(t.text, "ab\ncd\nTarget");
    let runs = t.char_runs();
    assert_eq!(runs[0].len, 6);
    assert_eq!((runs[0].style.weight, runs[0].style.color), (700, Color::rgb(1.0, 0.0, 0.0)));
    assert_eq!(runs[1].style.size_pt, 14.0, "the text after the paste keeps its style");
    let aligns: Vec<_> = photocraft_text::layout::split_paragraphs(&t.text)
        .into_iter()
        .map(|p| {
            let mut at = 0;
            t.paragraph_runs().into_iter().find(|r| {
                at += r.len;
                at > p.start
            })
        })
        .map(|r| r.map(|r| r.style.align))
        .collect();
    assert_eq!(aligns, [Some(TextAlign::Center), Some(TextAlign::Right), Some(TextAlign::Left)]);
    assert!(s.undo());
    assert_eq!(text(&s, id).text, "Target");
}

#[test]
fn bad_paragraphs_are_refused_before_anything_changes() {
    let mut s = session();
    let r = s.execute("type.create", json!({"x": 20, "y": 70, "text": "One\nTwo"})).unwrap();
    let id = LayerId(r["layer"].as_u64().unwrap());
    let before = text(&s, id).clone();
    for bad in [
        json!({"paragraphs": {"start": 0}}),
        json!({"paragraphs": [3]}),
        json!({"paragraphs": [{"start": 4, "end": 2, "align": "center"}]}),
        json!({"paragraphs": [{"start": "x"}]}),
        json!({"paragraphs": [{"composer": "fast"}]}),
        json!({"paragraphs": [{"exact": 1}]}),
        json!({"paragraphs": [{"justification": {"wordSpacing": [120, 100, 80]}}]}),
    ] {
        let mut p = bad.clone();
        p["layer"] = json!(id.0);
        p["text"] = json!("changed");
        assert!(s.execute("type.edit", p).is_err(), "{bad}");
        assert_eq!(text(&s, id), &before, "{bad}");
    }
    // A paragraph range past the end styles the last paragraph, as `runs` do.
    s.execute("type.edit", json!({"layer": id.0, "paragraphs": [{"start": 6, "end": 99, "align": "right"}]})).unwrap();
    let p = text(&s, id).paragraph_runs();
    assert_eq!((p[0].style.align, p.last().unwrap().style.align), (TextAlign::Left, TextAlign::Right));
}

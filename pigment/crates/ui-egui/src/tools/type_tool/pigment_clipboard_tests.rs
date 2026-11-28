//! Pigment (PORTS-B B6, rows 11 and 12): formatted copy and paste between type layers through the canvas's text
//! editor, and Edit › Paste Special › Paste Without Formatting.

use egui::vec2;
use egui_kittest::Harness;
use photocraft_color::Color;
use photocraft_doc::text::TextAlign;
use photocraft_doc::{LayerContent, LayerId, TextLayer};
use serde_json::json;

use crate::PhotocraftApp;
use crate::app::framework::BuildApp;

type H = Harness<'static, Box<PhotocraftApp>>;

const PASTE_PLAIN: &str = "edit.pasteSpecial.pasteWithoutFormatting";

fn harness() -> H {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 800, "height": 500})).unwrap();
    app.sync_views();
    app.ui.extras.rulers = false;
    app.ui.tool = crate::state::Tool::Type;
    let mut h = Harness::builder().allow_missing_glyphs().with_context(app.ctx().clone()).with_size(vec2(1200.0, 800.0)).build_app(
        |ui, app: &mut PhotocraftApp| {
            egui::CentralPanel::default().show(ui, |ui| crate::canvas::document_area(app, ui));
        },
        app,
    );
    h.run_steps(4);
    h
}

fn text(h: &H, id: LayerId) -> TextLayer {
    match &h.state().session.active().unwrap().doc.layer(id).unwrap().content {
        LayerContent::Text(t) => t.clone(),
        other => panic!("{}", other.kind_name()),
    }
}

/// A paragraph box with `content` (the paragraphs' styles as `type.create` sets them, then `extra` edits).
fn layer(h: &mut H, content: &str, y: f64, extra: &[serde_json::Value]) -> LayerId {
    let app = h.state_mut();
    let id = LayerId(app.run("type.create", json!({"box": [40, y, 500, 120], "text": content, "size": 20})).unwrap()["layer"].as_u64().unwrap());
    for e in extra {
        let mut p = e.clone();
        p["layer"] = json!(id.0);
        app.run("type.setStyle", p).unwrap();
    }
    h.run_steps(2);
    id
}

/// Opens a session on `id` with characters `range` selected, its editor holding the keyboard.
fn edit(h: &mut H, id: LayerId, range: [usize; 2]) {
    let ctx = h.ctx.clone();
    let app = h.state_mut();
    app.session.select_layer(id).unwrap();
    crate::type_tool::edit_active(app, &ctx).unwrap();
    let ed = app.ui.text_edit.as_mut().unwrap();
    (ed.anchor, ed.caret) = (range[0], range[1]);
    h.run_steps(3);
}

fn copy(h: &mut H) {
    h.event(egui::Event::Copy);
    h.run_steps(2);
}

fn paste(h: &mut H, s: &str) {
    h.event(egui::Event::Paste(s.into()));
    h.run_steps(2);
}

fn commit(h: &mut H) {
    crate::type_tool::commit(h.state_mut());
    h.run_steps(2);
}

/// The character style of character `i`.
fn char_style(t: &TextLayer, i: usize) -> photocraft_doc::text::CharStyle {
    let byte = t.text.char_indices().nth(i).unwrap().0;
    let mut at = 0;
    t.char_runs()
        .into_iter()
        .find(|r| {
            at += r.len;
            at > byte
        })
        .unwrap()
        .style
}

/// Each paragraph's alignment.
fn aligns(t: &TextLayer) -> Vec<TextAlign> {
    photocraft_io::type_xmp::paragraph_styles(t).into_iter().map(|(_, st)| st.align).collect()
}

const RED: Color = Color::rgb(1.0, 0.0, 0.0);

/// "ab" bold and red in a layer of its own, copied in the editor.
fn copied_bold_red(h: &mut H) -> LayerId {
    let source = layer(h, "ab cd", 40.0, &[json!({"range": [0, 2], "fontStyle": "Bold", "color": "#ff0000"})]);
    edit(h, source, [0, 2]);
    copy(h);
    assert_eq!(h.state().ui.type_clip.text(), Some("ab"), "the copy keeps the in-app clip");
    commit(h);
    source
}

#[test]
fn copied_bold_red_type_pastes_bold_red_into_another_layer_as_one_step() {
    let mut h = harness();
    let source = copied_bold_red(&mut h);
    let bold = char_style(&text(&h, source), 0);
    assert_eq!((bold.weight, bold.color), (700, RED));
    let target = layer(&mut h, "xyz", 260.0, &[]);
    let steps = h.state().session.active().unwrap().history.past_len();
    edit(&mut h, target, [3, 3]);
    paste(&mut h, "ab");
    let t = text(&h, target);
    assert_eq!(t.text, "xyzab");
    for i in [3, 4] {
        let st = char_style(&t, i);
        assert_eq!((st.weight, st.color, st.font_family.as_str()), (700, RED, bold.font_family.as_str()), "character {i}");
        assert_eq!(st, bold, "the whole style comes along");
    }
    assert_eq!(char_style(&t, 2).weight, 400, "the text before keeps its own");
    assert_eq!(h.state().ui.text_edit.as_ref().map(|e| (e.anchor, e.caret)), Some((5, 5)), "the caret after the paste");
    commit(&mut h);
    assert_eq!(h.state().session.active().unwrap().history.past_len(), steps + 1, "the session's paste is one step");
    assert!(h.state_mut().session.undo());
    assert_eq!(text(&h, target).text, "xyz");
}

#[test]
fn other_clipboard_text_pastes_plain_in_the_style_at_the_caret() {
    let mut h = harness();
    copied_bold_red(&mut h);
    let target = layer(&mut h, "xyz", 260.0, &[]);
    edit(&mut h, target, [3, 3]);
    // Something else was copied since (here or in another application): the clipboard holds other text.
    paste(&mut h, "QQ");
    let t = text(&h, target);
    assert_eq!(t.text, "xyzQQ");
    assert_eq!(char_style(&t, 3), char_style(&t, 2), "the caret's style");
    assert_ne!(char_style(&t, 3).color, RED);
}

#[test]
fn copied_paragraphs_paste_with_their_alignment_and_one_paragraph_keeps_the_destinations() {
    let mut h = harness();
    // "Centre\nRight\n" ends both paragraphs it holds.
    let source = layer(&mut h, "Centre\nRight\nTail", 40.0, &[json!({"range": [0, 1], "align": "center"}), json!({"range": [7, 8], "align": "right"})]);
    assert_eq!(aligns(&text(&h, source)), [TextAlign::Center, TextAlign::Right, TextAlign::Left]);
    edit(&mut h, source, [0, 13]);
    copy(&mut h);
    assert_eq!(h.state().ui.type_clip.text(), Some("Centre\nRight\n"));
    commit(&mut h);

    // At a paragraph's start: both bring their alignment; the destination paragraph follows with its own.
    let start = layer(&mut h, "Target", 200.0, &[]);
    edit(&mut h, start, [0, 0]);
    paste(&mut h, "Centre\nRight\n");
    let t = text(&h, start);
    assert_eq!(t.text, "Centre\nRight\nTarget");
    assert_eq!(aligns(&t), [TextAlign::Center, TextAlign::Right, TextAlign::Left]);
    commit(&mut h);

    // Inside a paragraph: the first part joins the destination's paragraph and keeps its alignment.
    let inside = layer(&mut h, "Target", 340.0, &[]);
    edit(&mut h, inside, [3, 3]);
    paste(&mut h, "Centre\nRight\n");
    let t = text(&h, inside);
    assert_eq!(t.text, "TarCentre\nRight\nget");
    assert_eq!(aligns(&t), [TextAlign::Left, TextAlign::Right, TextAlign::Left]);
    commit(&mut h);

    // One paragraph's characters keep the destination paragraph's style.
    edit(&mut h, source, [0, 3]);
    copy(&mut h);
    commit(&mut h);
    let single = layer(&mut h, "Plain", 420.0, &[]);
    edit(&mut h, single, [5, 5]);
    paste(&mut h, "Cen");
    let t = text(&h, single);
    assert_eq!(t.text, "PlainCen");
    assert_eq!(aligns(&t), [TextAlign::Left]);
}

#[test]
fn paste_without_formatting_pastes_the_clip_plain_and_is_enabled_only_while_editing() {
    let mut h = harness();
    let row = crate::menu_catalog::CATALOG.iter().position(|r| r.3 == PASTE_PLAIN).unwrap();
    assert_eq!(crate::menu_catalog::CATALOG[row].1, "Paste Without Formatting");
    assert_eq!(crate::menu_catalog::CATALOG[row + 1].3, "edit.pasteSpecial.pasteInPlace", "first in Paste Special, as in Photoshop");
    assert!(crate::menus::is_live(PASTE_PLAIN));
    assert!(!crate::menus::is_enabled(h.state(), PASTE_PLAIN), "not while no type is edited");
    let ctx = h.ctx.clone();
    assert!(crate::menus::invoke(h.state_mut(), &ctx, PASTE_PLAIN, json!({})).is_err());

    copied_bold_red(&mut h);
    let target = layer(&mut h, "xyz", 260.0, &[]);
    edit(&mut h, target, [3, 3]);
    assert!(crate::menus::is_enabled(h.state(), PASTE_PLAIN));
    crate::menus::invoke(h.state_mut(), &ctx, PASTE_PLAIN, json!({})).unwrap();
    h.run_steps(1);
    // The platform answers the editor's paste request with the clipboard's text: the clip's own.
    paste(&mut h, "ab");
    let t = text(&h, target);
    assert_eq!(t.text, "xyzab");
    assert_eq!(char_style(&t, 3), char_style(&t, 2), "the caret's style, not the clip's");
    // The next paste formats again.
    paste(&mut h, "ab");
    assert_eq!(char_style(&text(&h, target), 5).color, RED);
}

#[test]
fn a_cut_keeps_the_formatting_of_the_text_it_removes() {
    let mut h = harness();
    let source = layer(&mut h, "ab cd", 40.0, &[json!({"range": [0, 2], "fontStyle": "Bold", "color": "#ff0000"})]);
    edit(&mut h, source, [0, 2]);
    h.event(egui::Event::Cut);
    h.run_steps(2);
    assert_eq!(text(&h, source).text, " cd", "Cut deletes");
    assert_eq!(h.state().ui.type_clip.text(), Some("ab"), "the clip was taken before the deletion");
    commit(&mut h);
    let target = layer(&mut h, "xyz", 260.0, &[]);
    edit(&mut h, target, [0, 0]);
    paste(&mut h, "ab");
    let t = text(&h, target);
    assert_eq!(t.text, "abxyz");
    assert_eq!((char_style(&t, 0).weight, char_style(&t, 1).color, char_style(&t, 2).weight), (700, RED, 400));
}

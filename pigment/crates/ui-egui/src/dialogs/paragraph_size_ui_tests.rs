//! Pigment (PORTS-B B6, row 13): ⌥-click and ⌥-drag with the Type tools ask for the paragraph box's size.

use craft::ui::dialog::dialog_id;
use egui::Modifiers;
use photocraft_doc::text::TextShape;
use photocraft_doc::{LayerContent, LayerId, TextLayer};

use super::*;
use crate::canvas::testing::{ToolEvent, tool_event};
use crate::state::Tool;

fn app_at(dpi: u32) -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 1600, "height": 900, "resolution": dpi})).unwrap();
    app.sync_views();
    app.ui.extras.rulers = false;
    app.ui.tool = Tool::Type;
    app
}

fn layers(app: &PhotocraftApp) -> usize {
    app.session.active().unwrap().doc.walk().len()
}

/// A press at `from` released at `to` with `mods` held, through the canvas.
fn press_release(app: &mut PhotocraftApp, from: [f64; 2], to: [f64; 2], mods: Modifiers) {
    tool_event(app, ToolEvent::Down { x: from[0], y: from[1], pressure: 1.0 }, mods);
    if from != to {
        tool_event(app, ToolEvent::Move { x: to[0], y: to[1], pressure: 1.0 }, mods);
    }
    tool_event(app, ToolEvent::Up { x: to[0], y: to[1] }, mods);
}

fn open_dialog(app: &PhotocraftApp) -> Option<DialogId> {
    let id = dialog_id(KIND);
    app.framework.dialogs.get_by_id::<craft::ui::patterns::form_dialogs::HostedParamDialog>(id).map(|_| id)
}

fn field(app: &PhotocraftApp, key: &str) -> f64 {
    let dialog = app.framework.dialogs.get_by_id::<craft::ui::patterns::form_dialogs::HostedParamDialog>(dialog_id(KIND)).unwrap();
    dialog.fields().number(key).unwrap()
}

fn set(app: &mut PhotocraftApp, dialog: DialogId, key: &str, v: f64) {
    let ctx = app.ctx().clone();
    app.framework.dialogs.set_json_field(&ctx, dialog, key, json!(v)).unwrap();
}

fn text(app: &PhotocraftApp, id: LayerId) -> TextLayer {
    match &app.session.active().unwrap().doc.layer(id).unwrap().content {
        LayerContent::Text(t) => t.clone(),
        other => panic!("{}", other.kind_name()),
    }
}

#[test]
fn an_alt_click_opens_paragraph_text_size_and_creates_nothing() {
    for tool in [Tool::Type, Tool::VerticalType, Tool::HorizontalTypeMask, Tool::VerticalTypeMask] {
        let mut app = app_at(72);
        app.ui.tool = tool;
        let before = layers(&app);
        press_release(&mut app, [300.0, 200.0], [300.0, 200.0], Modifiers::ALT);
        assert!(open_dialog(&app).is_some(), "{tool:?}: the dialog is open");
        assert_eq!(layers(&app), before, "{tool:?}: no layer yet");
        assert!(app.ui.text_edit.is_none());
        // A click opens with the JavaScript Pigment's default box, in points at 72 ppi.
        assert_eq!((field(&app, "width"), field(&app, "height")), (CLICK_BOX_PX[0], CLICK_BOX_PX[1]));
    }
    // Without Alt a click still makes point text at once.
    let mut app = app_at(72);
    press_release(&mut app, [300.0, 200.0], [300.0, 200.0], Modifiers::NONE);
    assert!(open_dialog(&app).is_none());
    assert!(app.ui.text_edit.is_some());
}

#[test]
fn ok_makes_the_typed_box_at_the_click_in_the_type_unit() {
    let mut app = app_at(144);
    let before = (layers(&app), app.session.active().unwrap().history.past_len());
    press_release(&mut app, [300.0, 200.0], [300.0, 200.0], Modifiers::ALT);
    let dialog = open_dialog(&app).unwrap();
    // 200 × 80 pt at 144 ppi is 400 × 160 px.
    set(&mut app, dialog, "width", 200.0);
    set(&mut app, dialog, "height", 80.0);
    let ctx = app.ctx().clone();
    crate::dialogs::confirm(&mut app, &ctx, dialog).unwrap();
    assert!(open_dialog(&app).is_none());
    assert_eq!(layers(&app), before.0 + 1);
    assert_eq!(app.session.active().unwrap().history.past_len(), before.1 + 1, "one step");
    let id = LayerId(app.ui.text_edit.as_ref().expect("the new text is edited").layer);
    let t = text(&app, id);
    assert_eq!(t.shape, TextShape::Box { x: 0.0, y: 0.0, width: 400.0, height: 160.0 });
    assert_eq!((t.transform.m[4], t.transform.m[5]), (300.0, 200.0), "at the click");
}

#[test]
fn an_alt_drag_opens_with_the_drag_and_cancel_creates_nothing() {
    let mut app = app_at(144);
    app.session.edit_prefs(|p| p.units_and_rulers.type_units = photocraft_engine::prefs::TypeUnit::Pixels);
    let before = layers(&app);
    press_release(&mut app, [500.0, 400.0], [200.0, 300.0], Modifiers::ALT);
    let dialog = open_dialog(&app).unwrap();
    assert_eq!((field(&app, "width"), field(&app, "height")), (300.0, 100.0), "the drag's size, in pixels");
    let ctx = app.ctx().clone();
    crate::dialogs::cancel(&mut app, &ctx, dialog).unwrap();
    assert!(open_dialog(&app).is_none());
    assert_eq!(layers(&app), before, "Cancel makes nothing");
    assert!(app.ui.text_edit.is_none());

    // OK after the drag: the box at its top-left corner.
    press_release(&mut app, [500.0, 400.0], [200.0, 300.0], Modifiers::ALT);
    let dialog = open_dialog(&app).unwrap();
    crate::dialogs::confirm(&mut app, &ctx, dialog).unwrap();
    let id = LayerId(app.ui.text_edit.as_ref().unwrap().layer);
    let t = text(&app, id);
    assert_eq!(t.shape, TextShape::Box { x: 0.0, y: 0.0, width: 300.0, height: 100.0 });
    assert_eq!((t.transform.m[4], t.transform.m[5]), (200.0, 300.0));
}

#[test]
fn ok_after_another_document_was_activated_is_refused() {
    let mut app = app_at(72);
    press_release(&mut app, [300.0, 200.0], [300.0, 200.0], Modifiers::ALT);
    let dialog = open_dialog(&app).unwrap();
    app.run("file.new", json!({"width": 200, "height": 200})).unwrap();
    let before = layers(&app);
    let ctx = app.ctx().clone();
    let _ = crate::dialogs::confirm(&mut app, &ctx, dialog);
    assert_eq!(layers(&app), before, "nothing made in the other document");
    assert!(app.ui.text_edit.is_none());
}

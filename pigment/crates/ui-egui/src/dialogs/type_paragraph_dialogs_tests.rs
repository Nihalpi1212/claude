//! Pigment (PORTS-B B5): the Hyphenation and Justification dialogs: OK runs one command with the changed settings,
//! Preview applies them while the dialog is open, Cancel leaves no history step, Justification's order rule.

use craft::ui::dialog::dialog_id;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photocraft_doc::text::{Justification, ParagraphStyle};
use photocraft_doc::{LayerContent, LayerId};
use serde_json::json;

use super::*;

fn app_with_layer() -> (Box<PhotocraftApp>, LayerId) {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 300, "height": 120})).unwrap();
    app.run("type.create", json!({"text": "One\nTwo", "font": "Inter", "size": 18})).unwrap();
    let id = app.session.active().unwrap().active_layer.unwrap();
    app.sync_views();
    (app, id)
}

fn paras(app: &PhotocraftApp, id: LayerId) -> Vec<ParagraphStyle> {
    match &app.session.active().unwrap().doc.layer(id).unwrap().content {
        LayerContent::Text(t) => t.paragraph_runs().into_iter().map(|r| r.style.clone()).collect(),
        other => panic!("{}", other.kind_name()),
    }
}

fn steps(app: &PhotocraftApp) -> usize {
    app.session.active().unwrap().history.past_len()
}

fn open_for(app: &mut PhotocraftApp, id: LayerId, which: Which) -> DialogId {
    let ps = paras(app, id)[0].clone();
    open(app, which, &ps, json!({"layers": [id.0]}))
}

fn set(app: &mut PhotocraftApp, dialog: DialogId, key: &str, value: serde_json::Value) {
    let ctx = app.ctx().clone();
    app.framework.dialogs.set_json_field(&ctx, dialog, key, value).unwrap();
}

/// One pass of the dialogs' takers (the Preview follows the fields).
fn pass(app: &mut PhotocraftApp) {
    let ctx = app.ctx().clone();
    crate::dialogs::take_results(app, &ctx);
}

#[test]
fn hyphenation_ok_runs_one_command_with_the_changed_settings() {
    let (mut app, id) = app_with_layer();
    app.run("type.setStyle", json!({"layer": id.0, "range": [4, 5], "hyphenation": {"afterFirst": 4}})).unwrap();
    let (before, journal) = (steps(&app), app.session.journal.len());
    let dialog = open_for(&mut app, id, Which::Hyphenation);
    set(&mut app, dialog, "hyphenate", json!(true));
    set(&mut app, dialog, "wordsLongerThan", json!(9));
    let ctx = app.ctx().clone();
    crate::dialogs::confirm(&mut app, &ctx, dialog).unwrap();
    assert!(app.framework.dialogs.is_empty());
    let ran = &app.session.journal[journal..];
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].0, "type.hyphenation");
    assert_eq!(ran[0].1["hyphenation"], json!({"wordsLongerThan": 9}), "only the changed settings");
    assert_eq!(steps(&app), before + 1);
    assert_eq!(app.session.active().unwrap().history.undo_label(), Some("Hyphenation"));
    let p = paras(&app, id);
    assert!(p.iter().all(|p| p.hyphenate && p.hyphenation.words_longer_than == 9));
    assert_eq!(p[1].hyphenation.after_first, 4, "each paragraph keeps its own unchanged settings");
}

#[test]
fn preview_applies_while_open_and_cancel_leaves_no_step() {
    let (mut app, id) = app_with_layer();
    let (before, journal) = (steps(&app), app.session.journal.len());
    let dialog = open_for(&mut app, id, Which::Justification);
    pass(&mut app);
    assert_eq!(steps(&app), before, "nothing changed yet: no preview");
    set(&mut app, dialog, "wordMax", json!(200));
    pass(&mut app);
    assert_eq!(paras(&app, id)[0].justification.word[2], 200.0, "the preview shows on the layer");
    set(&mut app, dialog, "letterMax", json!(10));
    pass(&mut app);
    assert_eq!(steps(&app), before + 1, "one preview step");
    let ctx = app.ctx().clone();
    crate::dialogs::cancel(&mut app, &ctx, dialog).unwrap();
    assert_eq!(steps(&app), before);
    assert_eq!(app.session.journal.len(), journal, "the preview leaves no journal entry");
    assert_eq!(paras(&app, id)[0].justification, Justification::default());
}

#[test]
fn ok_after_a_preview_is_one_step_and_one_journal_entry() {
    let (mut app, id) = app_with_layer();
    let (before, journal) = (steps(&app), app.session.journal.len());
    let dialog = open_for(&mut app, id, Which::Justification);
    set(&mut app, dialog, "autoLeading", json!(150));
    pass(&mut app);
    set(&mut app, dialog, "singleWord", json!("center"));
    pass(&mut app);
    let ctx = app.ctx().clone();
    crate::dialogs::confirm(&mut app, &ctx, dialog).unwrap();
    assert_eq!(steps(&app), before + 1);
    let ran: Vec<&str> = app.session.journal[journal..].iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ran, ["type.justification"]);
    assert_eq!(app.session.active().unwrap().history.undo_label(), Some("Justification"));
    let p = &paras(&app, id)[0];
    assert!((p.auto_leading - 1.5).abs() < 1e-6);
    assert_eq!(p.justification.single_word, photocraft_doc::text::SingleWord::Center);
}

#[test]
fn justification_refuses_a_minimum_above_the_desired_value_and_stays_open() {
    let (mut app, id) = app_with_layer();
    let before = steps(&app);
    let dialog = open_for(&mut app, id, Which::Justification);
    set(&mut app, dialog, "wordMin", json!(120));
    pass(&mut app);
    assert_eq!(steps(&app), before, "a disordered row previews nothing");
    let ctx = app.ctx().clone();
    let refused = crate::dialogs::confirm(&mut app, &ctx, dialog).unwrap_err();
    assert!(refused.contains("Word Spacing"), "{refused}");
    assert!(app.framework.dialogs.get_by_id::<HostedParamDialog>(dialog_id(JUSTIFICATION)).is_some(), "still open");
    set(&mut app, dialog, "wordMin", json!(80));
    crate::dialogs::confirm(&mut app, &ctx, dialog).unwrap();
    assert_eq!(steps(&app), before, "nothing changed: OK runs nothing");
}

#[test]
fn ok_with_nothing_changed_runs_nothing() {
    let (mut app, id) = app_with_layer();
    let (before, journal) = (steps(&app), app.session.journal.len());
    let dialog = open_for(&mut app, id, Which::Hyphenation);
    let ctx = app.ctx().clone();
    crate::dialogs::confirm(&mut app, &ctx, dialog).unwrap();
    assert_eq!((steps(&app), app.session.journal.len()), (before, journal));
}

#[test]
fn turning_preview_off_takes_the_preview_back() {
    let (mut app, id) = app_with_layer();
    let before = steps(&app);
    let dialog = open_for(&mut app, id, Which::Hyphenation);
    set(&mut app, dialog, "hyphenate", json!(true));
    pass(&mut app);
    assert!(paras(&app, id)[0].hyphenate);
    let _ = photocraft_text::shared();
    let mut h = Harness::builder()
        .with_context(app.ctx().clone())
        .with_size(vec2(1200.0, 900.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app| crate::dialogs::run(app, ui), app);
    h.run_steps(3);
    let preview = h.query_all_by_label("Preview").find(|n| n.accesskit_node().role() == egui::accesskit::Role::CheckBox).expect("the Preview check box");
    preview.click();
    h.run_steps(3);
    assert!(!paras(h.state(), id)[0].hyphenate, "Preview off shows the layer as it was");
    assert_eq!(steps(h.state()), before);
    let _ = dialog;
}

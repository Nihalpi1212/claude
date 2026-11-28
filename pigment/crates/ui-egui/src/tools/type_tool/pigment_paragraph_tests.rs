//! Pigment (PORTS-B B5): the Paragraph panel's Hyphenate check box and list row, the Paragraph panel menu, and the
//! Paragraph Style Options' Hyphenate row.

use craft::ui::menu::PanelRow;
use craft::ui::runtime::commands::{CommandRef, CommandState};
use egui::accesskit::{Role, Toggled};
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photocraft_doc::text::{Composer, ListKind, ParagraphStyle};
use photocraft_doc::{LayerContent, LayerId, TextLayer};
use serde_json::json;

use super::panel_menu::{PARAGRAPH_ITEMS, paragraph_rows, paragraph_states};
use crate::PhotocraftApp;
use crate::app::framework::BuildApp;

fn app_with_layer(text: &str) -> (Box<PhotocraftApp>, LayerId) {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 300, "height": 120})).unwrap();
    app.run("type.create", json!({"text": text, "font": "Inter", "size": 18})).unwrap();
    let id = app.session.active().unwrap().active_layer.unwrap();
    app.ui.tool = crate::state::Tool::Type;
    app.sync_views();
    (app, id)
}

fn text(app: &PhotocraftApp, id: LayerId) -> TextLayer {
    match &app.session.active().unwrap().doc.layer(id).unwrap().content {
        LayerContent::Text(t) => t.clone(),
        other => panic!("{}", other.kind_name()),
    }
}

fn para(app: &PhotocraftApp, id: LayerId) -> ParagraphStyle {
    text(app, id).paragraph_runs()[0].style.clone()
}

fn history(app: &PhotocraftApp) -> Vec<String> {
    app.session.active().unwrap().history.entries()
}

/// The Paragraph panel alone, as Window › Paragraph shows it.
fn panel_harness(app: Box<PhotocraftApp>) -> Harness<'static, Box<PhotocraftApp>> {
    let _ = photocraft_text::shared();
    let mut h = Harness::builder().with_context(app.ctx().clone()).with_size(vec2(900.0, 900.0)).with_max_steps(16).build_app(
        |ui, app: &mut PhotocraftApp| {
            ui.set_width(600.0);
            super::character_panel(app, ui, true);
        },
        app,
    );
    h.run_steps(4);
    h
}

#[test]
fn the_paragraph_panel_shows_hyphenate_and_it_sets_hyphenate() {
    let (app, id) = app_with_layer("internationalization");
    let mut h = panel_harness(app);
    let check = h.query_all_by_label("Hyphenate").find(|n| n.accesskit_node().role() == Role::CheckBox).expect("the Hyphenate check box");
    assert_eq!(check.accesskit_node().toggled(), Some(Toggled::False));
    check.click();
    h.run();
    assert!(para(h.state(), id).hyphenate);
}

fn toggle<'a>(h: &'a Harness<'static, Box<PhotocraftApp>>, label: &'a str) -> egui_kittest::Node<'a> {
    h.query_all_by_label(label).find(|n| n.accesskit_node().role() == Role::Button).unwrap_or_else(|| panic!("the {label} toggle"))
}

#[test]
fn the_list_row_turns_bullets_on_with_an_indent_and_shows_its_settings() {
    let (app, id) = app_with_layer("Apples");
    let mut h = panel_harness(app);
    assert!(h.query_by_label("List Marker").is_none(), "no marker select before a list is on");
    let journal = h.state().session.journal.len();
    toggle(&h, "Bulleted List").click();
    h.run();
    let p = para(h.state(), id);
    assert_eq!(p.list.as_ref().map(|l| l.kind), Some(ListKind::Bullet));
    assert_eq!(p.start_indent_pt, 27.0, "1.5 em of 18 pt at level 1");
    let ran: Vec<&str> = h.state().session.journal[journal..].iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ran, ["type.list"]);
    assert_eq!(history(h.state()).last().map(String::as_str), Some("Bullets"));
    assert_eq!(toggle(&h, "Bulleted List").accesskit_node().toggled(), Some(Toggled::True));
    assert!(h.query_by_label("List Marker").is_some());
    assert!(h.query_by_label("List Level").is_some());
    assert!(h.query_by_label("Start At").is_none(), "a bulleted list has no start number");
    // Numbering replaces the bullets and offers the start number.
    toggle(&h, "Numbered List").click();
    h.run();
    assert_eq!(para(h.state(), id).list.as_ref().map(|l| l.kind), Some(ListKind::Number));
    assert!(h.query_by_label("Start At").is_some());
    // A second click turns the list off; the indent stays (the JavaScript Pigment's listPatch).
    toggle(&h, "Numbered List").click();
    h.run();
    let p = para(h.state(), id);
    assert!(p.list.is_none());
    assert_eq!(p.start_indent_pt, 27.0);
}

#[test]
fn the_marker_select_sets_the_lists_marker() {
    let (mut app, id) = app_with_layer("Apples");
    app.run("type.list", json!({"layer": id.0, "type": "number"})).unwrap();
    let mut h = panel_harness(app);
    h.get_by_role_and_label(Role::ComboBox, "List Marker").click();
    h.run();
    h.get_by_label("i, ii, iii").click();
    h.run();
    assert_eq!(para(h.state(), id).list.map(|l| l.marker), Some("lowerRoman".to_string()));
}

// ---------------------------------------------------------------- the panel menu

fn row_ids(app: &PhotocraftApp) -> Vec<Option<String>> {
    paragraph_rows(app)
        .into_iter()
        .filter_map(|row| match row {
            PanelRow::Command(c) => Some(Some(c.id.clone())),
            PanelRow::Separator => Some(None),
            _ => None,
        })
        .collect()
}

fn state(app: &PhotocraftApp, id: &str) -> CommandState {
    paragraph_states(app).into_iter().find(|(c, _)| c.id == id).map(|(_, s)| s).unwrap_or_else(|| panic!("no state for {id}"))
}

fn fire(app: &mut PhotocraftApp, id: &str) {
    let ctx = app.ctx().clone();
    assert!(crate::panels::registry::run_fired(app, &ctx, &CommandRef::new(id)), "{id} is the Paragraph menu's");
}

#[test]
fn the_paragraph_menu_lists_photoshops_rows_in_order() {
    let (app, _) = app_with_layer("abc");
    let ids = row_ids(&app);
    let want: Vec<Option<String>> = PARAGRAPH_ITEMS.iter().map(|i| i.map(str::to_string)).collect();
    assert_eq!(ids, want);
    assert_eq!(
        ids.iter().flatten().map(String::as_str).collect::<Vec<_>>(),
        ["type.hangingPunctuation", "type.justification", "type.hyphenation", "type.composer.singleLine", "type.composer.everyLine", "type.resetParagraph"]
    );
    let entry = crate::panels::registry::entry("paragraph").expect("the Paragraph panel");
    assert_eq!((entry.rows)(&app).len(), ids.len());
    let specs = photocraft_engine::command_specs();
    for id in ids.iter().flatten() {
        let spec = specs.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("{id} is an engine command"));
        assert!(!spec.label.contains("Adobe"), "{id}: {}", spec.label);
    }
    let label = |id: &str| specs.iter().find(|s| s.id == id).map(|s| s.label).unwrap_or_default();
    assert_eq!(label("type.hyphenation"), "Hyphenation…");
    assert_eq!(label("type.justification"), "Justification…");
}

#[test]
fn hanging_punctuation_checks_and_the_composers_are_a_radio_pair() {
    let (mut app, id) = app_with_layer("abc");
    assert_eq!(state(&app, "type.hangingPunctuation"), CommandState::new().enabled(true).checked(false));
    fire(&mut app, "type.hangingPunctuation");
    assert!(para(&app, id).hanging_punctuation);
    assert_eq!(history(&app).last().map(String::as_str), Some("Roman Hanging Punctuation"));
    assert_eq!(state(&app, "type.hangingPunctuation"), CommandState::new().enabled(true).checked(true));
    // New text uses the Every-line Composer, as in Photoshop.
    assert_eq!(state(&app, "type.composer.everyLine"), CommandState::new().enabled(true).checked(true));
    assert_eq!(state(&app, "type.composer.singleLine"), CommandState::new().enabled(true).checked(false));
    fire(&mut app, "type.composer.singleLine");
    assert_eq!(para(&app, id).composer, Composer::SingleLine);
    assert_eq!(history(&app).last().map(String::as_str), Some("Composer"));
    assert_eq!(state(&app, "type.composer.singleLine"), CommandState::new().enabled(true).checked(true));
    assert_eq!(state(&app, "type.composer.everyLine"), CommandState::new().enabled(true).checked(false));
    // Picking the checked one again keeps it.
    fire(&mut app, "type.composer.singleLine");
    assert_eq!(para(&app, id).composer, Composer::SingleLine);
}

#[test]
fn reset_paragraph_from_the_menu() {
    let (mut app, id) = app_with_layer("abc");
    app.run("type.setStyle", json!({"layer": id.0, "align": "center", "startIndent": 12, "hyphenate": true, "hangingPunctuation": true})).unwrap();
    fire(&mut app, "type.resetParagraph");
    assert_eq!(para(&app, id), ParagraphStyle::default());
    assert_eq!(history(&app).last().map(String::as_str), Some("Reset Paragraph"));
}

#[test]
fn the_dialog_rows_open_their_dialogs() {
    use crate::dialogs::type_paragraph_dialogs::{HYPHENATION, JUSTIFICATION};
    let (mut app, _) = app_with_layer("abc");
    let steps = history(&app).len();
    fire(&mut app, "type.hyphenation");
    assert!(app.framework.dialogs.get_by_id::<craft::ui::patterns::form_dialogs::HostedParamDialog>(craft::ui::dialog::dialog_id(HYPHENATION)).is_some());
    assert_eq!(history(&app).len(), steps, "opening runs nothing");
    // A key the user gave the command opens it too (no settings in the params).
    let ctx = app.ctx().clone();
    crate::menus::invoke(&mut app, &ctx, "type.justification", json!({})).unwrap();
    assert!(app.framework.dialogs.get_by_id::<craft::ui::patterns::form_dialogs::HostedParamDialog>(craft::ui::dialog::dialog_id(JUSTIFICATION)).is_some());
}

#[test]
fn without_a_type_layer_hanging_and_the_composers_set_the_defaults() {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 64, "height": 64})).unwrap();
    for id in ["type.justification", "type.hyphenation", "type.resetParagraph"] {
        assert!(!state(&app, id).is_enabled(), "{id}");
    }
    let steps = history(&app).len();
    fire(&mut app, "type.hangingPunctuation");
    fire(&mut app, "type.composer.singleLine");
    assert_eq!(history(&app).len(), steps, "defaults are not a document edit");
    assert_eq!(state(&app, "type.hangingPunctuation"), CommandState::new().enabled(true).checked(true));
    assert_eq!(state(&app, "type.composer.singleLine"), CommandState::new().enabled(true).checked(true));
    // The next layer takes them.
    let mut create = super::default_style_params(&app);
    create["text"] = json!("abc");
    app.run("type.create", create).unwrap();
    let id = app.session.active().unwrap().active_layer.unwrap();
    let ps = para(&app, id);
    assert!(ps.hanging_punctuation);
    assert_eq!(ps.composer, Composer::SingleLine);
}

// ---------------------------------------------------------------- Paragraph Style Options

#[test]
fn paragraph_style_options_show_hyphenate() {
    let (mut app, _) = app_with_layer("abc");
    // The base paragraph style's Style Options, under the Paragraph Styles panel.
    app.ui.type_panels.options = Some((true, 0));
    let _ = photocraft_text::shared();
    let mut h = Harness::builder().with_context(app.ctx().clone()).with_size(vec2(900.0, 1600.0)).with_max_steps(16).build_app(
        |ui, app: &mut PhotocraftApp| {
            crate::panels::type_panels_ui::styles::panel(app, ui, true);
        },
        app,
    );
    h.run_steps(4);
    assert!(h.state().ui.type_panels.options.is_some(), "Style Options is open");
    assert!(h.query_all_by_label("Hyphenate").next().is_some(), "the editor offers Hyphenate");
}

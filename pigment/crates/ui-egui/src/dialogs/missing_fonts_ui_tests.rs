use craft::font_manager::missing::MissingFontsDialog;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photocraft_doc::{Document, LayerContent, LayerId};
use serde_json::json;

use crate::menus::{invoke as menu, is_enabled, is_live, menu_rows, row};
use crate::{PhotocraftApp, Services};

/// A session whose document has one type layer: "Bold" in MissingSans-Bold, "Reg" in MissingSans-Regular.
fn session_with_missing() -> (photocraft_engine::Session, LayerId) {
    let mut s = photocraft_engine::Session::new();
    s.execute("file.new", json!({"width": 200, "height": 80})).unwrap();
    let r = s
        .execute("type.create", json!({"x": 10, "y": 50, "text": "BoldReg", "size": 24, "font": "MissingSans", "postscriptName": "MissingSans-Regular"}))
        .unwrap();
    let id = LayerId(r["layer"].as_u64().unwrap());
    s.execute("type.setStyle", json!({"layer": id.0, "range": [0, 4], "postscriptName": "MissingSans-Bold"})).unwrap();
    (s, id)
}

fn app_with_missing() -> (Box<PhotocraftApp>, LayerId) {
    let (s, id) = session_with_missing();
    let mut app = PhotocraftApp::new(s, Services::default());
    app.sync_views();
    (app, id)
}

fn families(app: &PhotocraftApp, id: LayerId) -> Vec<String> {
    match &app.session.active().unwrap().doc.layer(id).unwrap().content {
        LayerContent::Text(t) => t.char_runs().into_iter().map(|r| r.style.font_family).collect(),
        _ => panic!("not text"),
    }
}

fn is_open(app: &PhotocraftApp) -> bool {
    app.framework.dialogs.is_open::<MissingFontsDialog>()
}

/// The menu bar and the dialog host, as a frame orders them.
fn harness(app: Box<PhotocraftApp>) -> Harness<'static, Box<PhotocraftApp>> {
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 900.0)).with_context(app.ctx().clone()).build_ui_state(
        |ui, app| {
            crate::menus::menu_bar(app, ui);
            crate::dialogs::run(app, ui);
        },
        app,
    );
    PhotocraftApp::setup_context(&h.ctx, crate::theme::AppTheme::pro());
    h.run_steps(2);
    h
}

#[test]
fn the_type_menu_opens_the_dialog_and_resolve_without_a_map_does_too() {
    let (mut app, _) = app_with_missing();
    let ctx = app.ctx().clone();
    let rows = menu_rows(&app);
    assert!(row(&rows, super::MANAGE).is_some(), "Type › Manage Missing Fonts… is in the menu");
    assert!(is_live(super::MANAGE) && is_enabled(&app, super::MANAGE));
    let journal = app.session.journal.len();
    let reply = menu(&mut app, &ctx, super::MANAGE, json!({})).unwrap();
    assert!(is_open(&app));
    assert_eq!(reply["fonts"].as_array().map(Vec::len), Some(2), "{reply}");
    let dialog = app.framework.dialogs.get::<MissingFontsDialog>().unwrap();
    assert_eq!(dialog.missing_count(), 2, "a row per PostScript name");
    assert_eq!(app.session.journal.len(), journal, "opening the dialog runs nothing");
    // Opening it again replaces it; Resolve Missing Fonts… from the menu opens it as well.
    app.framework.dialogs.cancel::<MissingFontsDialog>(&ctx);
    crate::dialogs::take_results(&mut app, &ctx);
    assert!(!is_open(&app));
    menu(&mut app, &ctx, "type.resolveMissingFonts", json!({})).unwrap();
    assert!(is_open(&app));
    assert_eq!(app.session.journal.len(), journal);
    // Don't Replace changes nothing.
    app.framework.dialogs.cancel::<MissingFontsDialog>(&ctx);
    crate::dialogs::take_results(&mut app, &ctx);
    assert_eq!(app.session.journal.len(), journal);
    // With a map, Resolve Missing Fonts is the engine command, not the dialog.
    menu(&mut app, &ctx, "type.resolveMissingFonts", json!({"map": {"MissingSans-Bold": "Inter"}})).unwrap();
    assert!(!is_open(&app));
}

#[test]
fn replace_fonts_journals_one_resolve_with_the_map() {
    let (app, id) = app_with_missing();
    let mut h = harness(app);
    let ctx = h.ctx.clone();
    let (journal, steps) = (h.state().session.journal.len(), h.state().session.active().unwrap().history.past_len());
    menu(h.state_mut(), &ctx, super::MANAGE, json!({})).unwrap();
    h.run_steps(3);
    h.get_by_label("Replace Fonts").click();
    h.run_steps(3);
    let app = h.state();
    assert!(!is_open(app), "Replace Fonts closes the dialog");
    let ran = &app.session.journal[journal..];
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].0, "type.resolveMissingFonts");
    let default = photocraft_text::fonts::DEFAULT_FAMILY;
    assert_eq!(ran[0].1["map"], json!({"MissingSans-Bold": default, "MissingSans-Regular": default}), "keyed by PostScript name");
    assert_eq!(app.session.active().unwrap().history.past_len(), steps + 1, "one history step");
    assert_eq!(app.session.active().unwrap().history.undo_label(), Some("Resolve Missing Fonts"));
    assert_eq!(families(app, id), vec![default.to_string(), default.to_string()]);
}

#[test]
fn a_document_without_missing_fonts_opens_no_dialog_and_no_type_disables_the_item() {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), Services::default());
    app.run("file.new", json!({"width": 100, "height": 80})).unwrap();
    app.sync_views();
    let ctx = app.ctx().clone();
    assert!(!is_enabled(&app, super::MANAGE), "no type layer");
    app.run("type.create", json!({"x": 10, "y": 50, "text": "Hi"})).unwrap();
    assert!(is_enabled(&app, super::MANAGE));
    menu(&mut app, &ctx, super::MANAGE, json!({})).unwrap();
    assert!(!is_open(&app));
    assert!(app.ui.status.contains("No fonts are missing"), "{}", app.ui.status);
}

#[test]
fn the_answer_is_dropped_when_another_document_became_active() {
    let (app, id) = app_with_missing();
    let mut h = harness(app);
    let ctx = h.ctx.clone();
    menu(h.state_mut(), &ctx, super::MANAGE, json!({})).unwrap();
    h.run_steps(3);
    h.state_mut().run("file.new", json!({"width": 50, "height": 50})).unwrap();
    let journal = h.state().session.journal.len();
    h.get_by_label("Replace Fonts").click();
    h.run_steps(3);
    assert_eq!(h.state().session.journal.len(), journal, "nothing ran on the other document");
    assert!(h.state().ui.status_error);
    h.state_mut().session.set_active(0);
    assert_eq!(families(h.state(), id), vec!["MissingSans".to_string(), "MissingSans".to_string()]);
}

/// The importer of `opening_a_file_with_missing_fonts_opens_the_dialog`: every name opens `doc`.
fn services_opening(doc: Document) -> Services {
    Services {
        import: Some(Box::new(move |_name: &str, _bytes: &[u8], _opts: &photocraft_io::ImportOptions| Ok((doc.clone(), Vec::new())))),
        ..Default::default()
    }
}

#[test]
fn opening_a_file_with_missing_fonts_opens_the_dialog_but_an_automation_open_does_not() {
    let (s, _) = session_with_missing();
    let doc = (*s.active().unwrap().doc).clone();
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), services_opening(doc.clone()));
    let warnings = app.open_bytes("poster.psd", b"x").unwrap();
    assert_eq!(warnings, vec!["font 'MissingSans' is not installed; text may render using a fallback face".to_string()], "the warning stays");
    assert_eq!(app.ui.notices.len(), 1);
    assert!(is_open(&app), "a user open shows Manage Missing Fonts");
    // An automation open (scripts, the MCP server) keeps the warning only.
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), services_opening(doc));
    app.open_automation_bytes("poster.psd", b"x").unwrap();
    assert!(!is_open(&app));
}

#[test]
fn the_none_row_sets_font_preview_off_and_is_checked() {
    use photocraft_engine::prefs::FontPreview;
    let (mut app, _) = app_with_missing();
    let ctx = app.ctx().clone();
    let rows = menu_rows(&app);
    let none = row(&rows, "type.fontPreviewSize.off").expect("Type › Font Preview Size › None");
    assert_eq!(none.kind.checked(), Some(false));
    menu(&mut app, &ctx, "type.fontPreviewSize.off", json!({})).unwrap();
    assert_eq!(app.session.prefs().type_.font_preview, FontPreview::Off);
    let rows = menu_rows(&app);
    assert_eq!(row(&rows, "type.fontPreviewSize.off").and_then(|r| r.kind.checked()), Some(true));
    assert_eq!(row(&rows, "type.fontPreviewSize.medium").and_then(|r| r.kind.checked()), Some(false));
    // The font picker shows no samples.
    let state = crate::type_tool::font_state(&app);
    assert_eq!(state.settings.preview, craft::font_manager::picker::FontPreviewSize::None);
    // Preferences › Type moves the menu's check.
    app.run("prefs.set", json!({"values": {"type.fontPreview": "large"}})).unwrap();
    let rows = menu_rows(&app);
    assert_eq!(row(&rows, "type.fontPreviewSize.large").and_then(|r| r.kind.checked()), Some(true));
    assert_eq!(row(&rows, "type.fontPreviewSize.off").and_then(|r| r.kind.checked()), Some(false));
}

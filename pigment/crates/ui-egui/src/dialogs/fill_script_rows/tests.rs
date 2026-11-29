use craft::ui::dialog::DialogId;
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog};
use serde_json::{Value, json};

use super::*;
use crate::PhotocraftApp;
use crate::dialogs::fill_ui;
use crate::smart_filter_dialog::tests::{confirm, open_count};

fn app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), Default::default());
    app.run("file.new", json!({"width": 48, "height": 36, "background": "transparent"})).unwrap();
    app
}

fn fields(app: &PhotocraftApp, id: DialogId) -> DialogFields {
    app.framework.dialogs.get_by_id::<HostedParamDialog>(id).expect("the Fill dialog").fields().clone()
}

fn set(app: &mut PhotocraftApp, id: DialogId, key: &str, value: Value) -> Result<(), String> {
    let ctx = app.ctx().clone();
    app.framework.dialogs.set_json_field(&ctx, id, key, value)
}

/// The rows shown with the dialog's fields, and those of them that take input.
fn shown(f: &DialogFields, has_path: bool) -> (Vec<String>, Vec<String>) {
    let rows = rows(has_path);
    let visible: Vec<&Param> = rows.iter().filter(|r| r.visible(f)).collect();
    (visible.iter().map(|r| r.key.clone()).collect(), visible.iter().filter(|r| r.enabled(f)).map(|r| r.key.clone()).collect())
}

fn pixels(app: &PhotocraftApp) -> Vec<[f32; 4]> {
    let st = app.session.active().unwrap();
    let surf = st.doc.layer(st.active_layer.unwrap()).unwrap().surface().unwrap();
    (0..36).flat_map(|y| (0..48).map(move |x| (x, y))).map(|(x, y)| surf.rgba(x, y)).collect()
}

fn history(app: &PhotocraftApp) -> Vec<String> {
    app.session.active().unwrap().history.entries()
}

/// Script shows under Pattern only; choosing a script shows its own rows and enables the shared
/// rows it has; another script swaps them.
#[test]
fn choosing_a_script_shows_its_rows() {
    let mut app = app();
    let id = fill_ui::open(&mut app);
    let (visible, _) = shown(&fields(&app, id), true);
    assert!(!visible.iter().any(|k| k == SCRIPT), "no Script row under Foreground Color: {visible:?}");
    set(&mut app, id, "contents", json!("pattern")).unwrap();
    let (visible, enabled) = shown(&fields(&app, id), true);
    assert!(visible.iter().any(|k| k == SCRIPT));
    assert_eq!(fields(&app, id).text(SCRIPT).unwrap_or(NONE), NONE, "Script shows None (its default once Contents dropped it)");
    for shared in ["scriptScale", "scriptSpacing", "scriptColorRandom", "scriptBrightRandom"] {
        assert!(visible.iter().any(|k| k == shared) && !enabled.iter().any(|k| k == shared), "{shared} shows greyed under None");
    }
    assert!(!visible.iter().any(|k| k == "spiralAngle" || k == "scriptOffset"));

    set(&mut app, id, SCRIPT, json!("spiral")).unwrap();
    let (visible, enabled) = shown(&fields(&app, id), true);
    for own in ["spiralAngle", "spiralProgression", "spiralRotate"] {
        assert!(enabled.iter().any(|k| k == own), "{own}: {enabled:?}");
    }
    for other in ["scriptOffset", "pathAngle", "scriptDensity", "scriptSymmetry"] {
        assert!(!visible.iter().any(|k| k == other), "{other} shows for Spiral");
    }
    assert!(enabled.iter().any(|k| k == "scriptScale") && enabled.iter().any(|k| k == "scriptSpacing"));

    set(&mut app, id, SCRIPT, json!("randomFill")).unwrap();
    let (visible, enabled) = shown(&fields(&app, id), true);
    assert!(enabled.iter().any(|k| k == "scriptDensity") && enabled.iter().any(|k| k == "randomRotate"));
    assert!(!enabled.iter().any(|k| k == "scriptScale" || k == "scriptSpacing"), "Random Fill has no Pattern Scale or Spacing");
    assert!(!visible.iter().any(|k| k == "spiralAngle"));
    // Every script's own rows exist, and each row key is a dialog row.
    let keys: Vec<String> = rows(true).iter().map(|r| r.key.clone()).collect();
    assert!(testing::keys().iter().all(|k| keys.iter().any(|r| r == k)));
}

/// OK journals `edit.fill` with the script, its options and the seed the engine drew, as one
/// "Fill" History state; the next OK draws another seed.
#[test]
fn ok_journals_the_script_with_a_seed() {
    let mut app = app();
    let steps = history(&app).len();
    let id = fill_ui::open(&mut app);
    set(&mut app, id, "contents", json!("pattern")).unwrap();
    set(&mut app, id, SCRIPT, json!("spiral")).unwrap();
    set(&mut app, id, "spiralAngle", json!(30)).unwrap();
    set(&mut app, id, "spiralRotate", json!(false)).unwrap();
    set(&mut app, id, "scriptScale", json!(50)).unwrap();
    set(&mut app, id, "scriptColorRandom", json!(25)).unwrap();
    confirm(&mut app, id);
    assert_eq!(open_count(&app), 0);
    assert_eq!(history(&app).len(), steps + 1);
    assert_eq!(history(&app).last().map(String::as_str), Some("Fill"));
    assert!(pixels(&app).iter().any(|c| c[3] > 0.0));
    let (cmd, p) = app.session.journal.last().cloned().unwrap();
    assert_eq!(cmd, fill_ui::COMMAND);
    let script = &p["script"];
    assert_eq!((script["id"].as_str(), script["angle"].as_f64(), script["rotate"].as_bool()), (Some("spiral"), Some(30.0), Some(false)));
    assert_eq!((script["scale"].as_f64(), script["colorRandom"].as_f64(), script["progression"].as_f64()), (Some(50.0), Some(25.0), Some(100.0)));
    assert!(script.get("offset").is_none() && script.get("density").is_none(), "only Spiral's options: {script}");
    let seed = script["seed"].as_u64().expect("a seed is journaled");
    // The dialog remembers the script; another OK journals a fresh seed.
    let id = fill_ui::open(&mut app);
    assert_eq!(fields(&app, id).text(SCRIPT), Some("spiral"));
    confirm(&mut app, id);
    let again = app.session.journal.last().unwrap().1["script"]["seed"].as_u64().unwrap();
    assert_ne!(again, seed);
}

/// Leaving Pattern drops the Script, so its rows hide and OK sends a plain fill.
#[test]
fn leaving_pattern_hides_the_script_rows() {
    let mut app = app();
    let id = fill_ui::open(&mut app);
    set(&mut app, id, "contents", json!("pattern")).unwrap();
    set(&mut app, id, SCRIPT, json!("brickFill")).unwrap();
    assert!(shown(&fields(&app, id), true).0.iter().any(|k| k == "scriptOffset"));
    set(&mut app, id, "contents", json!("white")).unwrap();
    let f = fields(&app, id);
    let (visible, _) = shown(&f, true);
    assert!(visible.iter().all(|k| !testing::keys().contains(&k.as_str()) && k != SCRIPT), "{visible:?}");
    assert!(script(&f, None).is_none());
    confirm(&mut app, id);
    let (_, p) = app.session.journal.last().cloned().unwrap();
    assert_eq!((p["contents"].as_str(), p.get("script")), (Some("white"), None));
    // Back to Pattern: Script is None again.
    let id = fill_ui::open(&mut app);
    set(&mut app, id, "contents", json!("pattern")).unwrap();
    assert_eq!(fields(&app, id).text(SCRIPT).unwrap_or(NONE), NONE, "Script shows None (its default once Contents dropped it)");
}

/// Place Along Path is greyed without a path; with the work path it fills along it, and with a
/// saved path selected in the Paths panel OK names that path.
#[test]
fn place_along_path_needs_and_names_a_path() {
    let mut app = app();
    let id = fill_ui::open(&mut app);
    set(&mut app, id, "contents", json!("pattern")).unwrap();
    assert!(set(&mut app, id, SCRIPT, json!("placeAlongPath")).is_err(), "greyed without a path");
    assert!(!rows(false)[0].option_enabled("placeAlongPath") && rows(true)[0].option_enabled("placeAlongPath"));
    crate::dialogs::testing::cancel(&mut app, id).ok();

    app.run("path.set", json!({"path": {"subpaths": [{"knots": [[2, 18], [46, 18]]}]}})).unwrap();
    let id = fill_ui::open(&mut app);
    set(&mut app, id, "contents", json!("pattern")).unwrap();
    set(&mut app, id, SCRIPT, json!("placeAlongPath")).unwrap();
    set(&mut app, id, "scriptScale", json!(20)).unwrap();
    set(&mut app, id, "scriptAlignment", json!("alternate")).unwrap();
    confirm(&mut app, id);
    assert!(pixels(&app).iter().any(|c| c[3] > 0.0));
    let (_, p) = app.session.journal.last().cloned().unwrap();
    assert_eq!((p["script"]["id"].as_str(), p["script"]["alignment"].as_str()), (Some("placeAlongPath"), Some("alternate")));

    app.run("path.set", json!({"name": "Line", "path": {"subpaths": [{"knots": [[2, 30], [46, 30]]}]}})).unwrap();
    app.ui.selected_path = Some("Line".into());
    let id = fill_ui::open(&mut app);
    confirm(&mut app, id);
    let (_, p) = app.session.journal.last().cloned().unwrap();
    assert_eq!(p["script"]["path"].as_str(), Some("Line"), "{p}");
}

/// `script` sends only the chosen script's options, with their engine keys.
#[test]
fn script_params_map_each_scripts_rows() {
    let mut f = DialogFields::new();
    f.set(SCRIPT, "symmetryFill");
    f.set("scriptSymmetry", "kaleidoscope");
    f.set("symmetryAngle", 45.0);
    f.set("spiralAngle", 10.0);
    f.set("scriptTranslateX", -20.0);
    f.set("scriptSpacing", 7.0);
    let s = script(&f, Some("work")).unwrap();
    assert_eq!(s, json!({"id": "symmetryFill", "symmetry": "kaleidoscope", "angle": 45.0, "translateX": -20.0}));
    f.set(SCRIPT, NONE);
    assert!(script(&f, None).is_none());
    f.set(SCRIPT, "placeAlongPath");
    f.set("scriptFit", false);
    f.set("pathProgression", 110.0);
    assert_eq!(script(&f, Some("work")).unwrap(), json!({"id": "placeAlongPath", "spacing": 7.0, "progression": 110.0, "fit": false, "path": "work"}));
    // The engine takes every value the rows allow at their ends.
    let mut s = photocraft_engine::Session::new();
    s.execute("file.new", json!({"width": 16, "height": 16})).unwrap();
    s.execute("path.set", json!({"path": {"subpaths": [{"knots": [[1, 8], [15, 8]]}]}})).unwrap();
    let pattern = s.patterns.items.first().map(|p| p.id.clone()).unwrap();
    for script_id in Script::ALL.map(Script::id) {
        for end in [0usize, 1] {
            let mut f = DialogFields::new();
            f.set(SCRIPT, script_id);
            for p in rows(true).iter().skip(1) {
                if let ParamKind::Range { min, max, .. } = p.kind {
                    f.set(p.key.clone(), if end == 0 { min } else { max });
                }
            }
            let mut params = json!({"contents": "pattern", "pattern": pattern, "script": script(&f, None).unwrap()});
            // The largest copies at the smallest spacing stay well under the copy limit here.
            params["script"]["seed"] = json!(1);
            let r = s.execute("edit.fill", params.clone());
            assert!(r.is_ok() || r.as_ref().is_err_and(|e| e.to_string().contains("copies")), "{script_id} {params}: {r:?}");
        }
    }
}

/// Review BR2: a remembered Place Along Path in a document without a path is not offered: the
/// framework drops a remembered choice its row greys, so the dialog shows None and OK fills the
/// plain pattern, with no engine error (B18 had recorded this as an open error case).
#[test]
fn a_remembered_place_along_path_without_a_path_falls_back_to_none() {
    let mut app = app();
    app.run("path.set", json!({"path": {"subpaths": [{"knots": [[2, 18], [46, 18]]}]}})).unwrap();
    let id = fill_ui::open(&mut app);
    set(&mut app, id, "contents", json!("pattern")).unwrap();
    set(&mut app, id, SCRIPT, json!("placeAlongPath")).unwrap();
    confirm(&mut app, id);
    assert_eq!(open_count(&app), 0, "with a path OK fills");
    // A new document without a path.
    app.run("file.new", json!({"width": 48, "height": 36, "background": "transparent"})).unwrap();
    let steps = history(&app).len();
    let id = fill_ui::open(&mut app);
    crate::dialogs::testing::show(&mut app);
    let f = fields(&app, id);
    assert_eq!(f.text("contents"), Some("pattern"), "Contents is remembered");
    assert_eq!(f.text(SCRIPT).unwrap_or(NONE), NONE, "the greyed Place Along Path is not restored");
    confirm(&mut app, id);
    assert_eq!(open_count(&app), 0);
    assert_eq!(history(&app).len(), steps + 1, "OK fills");
    let (_, p) = app.session.journal.last().cloned().unwrap();
    assert_eq!((p["contents"].as_str(), p.get("script")), (Some("pattern"), None), "{p}");
}

//! Pigment (B16): Object Selection's Mode (Rectangle or Lasso) and Object Subtract, through the canvas tool host and
//! the options bar.

use egui::Modifiers;
use egui::accesskit::Role;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::PhotocraftApp;
use crate::canvas::{ToolEvent, tool_event};
use crate::state::{ObjectMode, Tool, ToolOptions};

const RED: [f64; 2] = [200.0, 180.0];
const BLUE: [f64; 2] = [560.0, 300.0];
/// Inside [`around_red`] but off the red block.
const RED_MARGIN: [f64; 2] = [70.0, 180.0];

/// An 800 x 600 document with an opaque red block (80,80–320,280) and a blue disc (centre 560,300, radius 120) on one
/// layer, nothing selected, Object Selection in Lasso mode with Object Finder on.
fn app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 800, "height": 600})).unwrap();
    app.sync_views();
    app.run("layer.new.layer", json!({})).unwrap();
    app.run("select.rect", json!({"x": 80, "y": 80, "width": 240, "height": 200})).unwrap();
    app.run("edit.fill", json!({"contents": "color", "color": "#ff0000"})).unwrap();
    app.run("select.rect", json!({"x": 440, "y": 180, "width": 240, "height": 240, "ellipse": true})).unwrap();
    app.run("edit.fill", json!({"contents": "color", "color": "#0000ff"})).unwrap();
    app.run("select.deselect", json!({})).unwrap();
    app.ui.tool = Tool::ObjectSelection;
    app.ui.tool_options.object_finder = true;
    app.ui.tool_options.object_mode = ObjectMode::Lasso;
    app
}

/// A freehand outline through `path`, closed by the release.
fn lasso(app: &mut PhotocraftApp, path: &[[f64; 2]], mods: Modifiers) {
    let [x, y] = path[0];
    tool_event(app, ToolEvent::Down { x, y, pressure: 1.0 }, mods);
    for pair in path.windows(2) {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        for k in 1..=8 {
            let t = f64::from(k) / 8.0;
            tool_event(app, ToolEvent::Move { x: ax + (bx - ax) * t, y: ay + (by - ay) * t, pressure: 1.0 }, mods);
        }
    }
    let [x, y] = path[path.len() - 1];
    tool_event(app, ToolEvent::Up { x, y }, mods);
}

/// A loose outline around the red block, with background inside it.
fn around_red() -> Vec<[f64; 2]> {
    vec![[60.0, 60.0], [340.0, 60.0], [340.0, 300.0], [60.0, 300.0], [60.0, 62.0]]
}

fn around_blue() -> Vec<[f64; 2]> {
    vec![[420.0, 160.0], [700.0, 160.0], [700.0, 440.0], [420.0, 440.0], [420.0, 162.0]]
}

fn click(app: &mut PhotocraftApp, p: [f64; 2], mods: Modifiers) {
    tool_event(app, ToolEvent::Down { x: p[0], y: p[1], pressure: 1.0 }, mods);
    tool_event(app, ToolEvent::Up { x: p[0], y: p[1] }, mods);
}

fn selected(app: &PhotocraftApp, p: [f64; 2]) -> bool {
    app.session.active().and_then(|st| st.doc.selection.as_ref()).is_some_and(|s| s.sample_channel(p[0] as i32, p[1] as i32, 0) >= 0.5)
}

fn last(app: &PhotocraftApp) -> (String, Value) {
    app.session.journal.last().cloned().expect("a command ran")
}

fn steps(app: &PhotocraftApp) -> usize {
    app.session.active().unwrap().history.past_len()
}

#[test]
fn a_lasso_drag_journals_select_object_with_the_outline() {
    let mut app = app();
    let before = steps(&app);
    lasso(&mut app, &around_red(), Modifiers::NONE);
    let (command, params) = last(&app);
    assert_eq!(command, "select.object");
    let outline = params["lasso"].as_array().expect("the outline is sent as lasso");
    assert!(outline.len() >= 3, "{params}");
    assert!(params.get("rect").is_none() && params.get("point").is_none(), "{params}");
    assert_eq!(params["mode"], "replace");
    assert_eq!(params["objectSubtract"], true);
    assert_eq!(params["hardEdge"], app.ui.tool_options.object_hard_edge);
    assert_eq!(params["sampleAllLayers"], false);
    assert_eq!(steps(&app), before + 1, "one history step");
    assert!(selected(&app, RED), "the red block is found");
    assert!(!selected(&app, RED_MARGIN), "the background inside the outline is not");
    assert!(!selected(&app, BLUE));
}

#[test]
fn shift_adds_and_alt_subtracts_the_lassoed_object() {
    let mut app = app();
    lasso(&mut app, &around_red(), Modifiers::NONE);
    lasso(&mut app, &around_blue(), Modifiers::SHIFT);
    assert_eq!(last(&app).1["mode"], "add");
    assert!(selected(&app, RED) && selected(&app, BLUE), "Shift adds");
    lasso(&mut app, &around_red(), Modifiers::ALT);
    assert_eq!(last(&app).1["mode"], "subtract");
    assert!(!selected(&app, RED) && selected(&app, BLUE), "Alt subtracts the object");
}

#[test]
fn the_bar_mode_combines_the_lasso() {
    let mut app = app();
    app.ui.selection_mode = 1;
    lasso(&mut app, &around_red(), Modifiers::NONE);
    lasso(&mut app, &around_blue(), Modifiers::NONE);
    assert!(selected(&app, RED) && selected(&app, BLUE));
}

#[test]
fn object_subtract_off_removes_the_drawn_outline() {
    let mut app = app();
    app.run("select.all", json!({})).unwrap();
    app.ui.tool_options.object_subtract = false;
    lasso(&mut app, &around_red(), Modifiers::ALT);
    let (command, params) = last(&app);
    assert_eq!(command, "select.object");
    assert_eq!(params["objectSubtract"], false);
    assert!(!selected(&app, RED) && !selected(&app, RED_MARGIN), "the whole outline left the selection");
    assert!(selected(&app, BLUE) && selected(&app, [10.0, 10.0]));

    // With it on, only the object inside leaves.
    let mut app = self::app();
    app.run("select.all", json!({})).unwrap();
    lasso(&mut app, &around_red(), Modifiers::ALT);
    assert!(!selected(&app, RED) && selected(&app, RED_MARGIN));
}

#[test]
fn object_subtract_reaches_the_rectangle_mode() {
    let mut app = app();
    app.ui.tool_options.object_mode = ObjectMode::Rectangle;
    app.run("select.all", json!({})).unwrap();
    app.ui.tool_options.object_subtract = false;
    let m = Modifiers::ALT;
    tool_event(&mut app, ToolEvent::Down { x: 60.0, y: 60.0, pressure: 1.0 }, m);
    tool_event(&mut app, ToolEvent::Move { x: 200.0, y: 180.0, pressure: 1.0 }, m);
    tool_event(&mut app, ToolEvent::Move { x: 340.0, y: 300.0, pressure: 1.0 }, m);
    tool_event(&mut app, ToolEvent::Up { x: 340.0, y: 300.0 }, m);
    let (command, params) = last(&app);
    assert_eq!(command, "select.object");
    assert!(params.get("rect").is_some() && params.get("lasso").is_none(), "{params}");
    assert_eq!(params["objectSubtract"], false);
    assert!(!selected(&app, RED_MARGIN), "the rectangle itself left the selection");
}

#[test]
fn a_click_in_lasso_mode_is_still_the_object_finders() {
    let mut app = app();
    click(&mut app, RED, Modifiers::NONE);
    let (command, params) = last(&app);
    assert_eq!(command, "select.object");
    assert!(params.get("point").is_some(), "{params}");
    assert!(selected(&app, RED) && !selected(&app, BLUE));
    // ⇧-click adds the next object: the Add click still reaches the Object Finder.
    click(&mut app, BLUE, Modifiers::SHIFT);
    assert!(selected(&app, RED) && selected(&app, BLUE));
    // In New, a plain press inside the selection drags the outline, as in Rectangle mode (#12853).
    click(&mut app, RED, Modifiers::NONE);
    assert!(app.session.active().unwrap().doc.selection.is_none(), "the click inside deselects");
}

#[test]
fn a_click_with_object_finder_off_is_a_quick_selection_dab() {
    let mut app = app();
    app.ui.tool_options.object_finder = false;
    click(&mut app, RED, Modifiers::NONE);
    assert_eq!(last(&app).0, "select.quick");
    assert!(selected(&app, RED));
    // A press inside the selection draws an outline rather than moving the selection.
    let before = steps(&app);
    lasso(&mut app, &around_blue(), Modifiers::NONE);
    assert_eq!(last(&app).0, "select.object");
    assert_eq!(steps(&app), before + 1);
    let inside: Vec<[f64; 2]> = vec![[150.0, 150.0], [300.0, 150.0], [300.0, 270.0], [150.0, 270.0], [150.0, 152.0]];
    lasso(&mut app, &inside, Modifiers::NONE);
    assert_eq!(last(&app).0, "select.object", "Object Finder off: the press inside the selection draws");
}

#[test]
fn the_options_default_and_round_trip() {
    let o = ToolOptions::default();
    assert_eq!(o.object_mode, ObjectMode::Rectangle);
    assert!(o.object_subtract);
    // Stored options from before B16 read as the defaults.
    let mut old = serde_json::to_value(&o).unwrap();
    let map = old.as_object_mut().unwrap();
    map.remove("object_mode");
    map.remove("object_subtract");
    let back: ToolOptions = serde_json::from_value(old).unwrap();
    assert_eq!(back, o);
    let changed = ToolOptions { object_mode: ObjectMode::Lasso, object_subtract: false, ..ToolOptions::default() };
    let v = serde_json::to_value(&changed).unwrap();
    assert_eq!(v["object_mode"], "lasso");
    assert_eq!(serde_json::from_value::<ToolOptions>(v).unwrap(), changed);
}

#[test]
fn the_bar_shows_mode_and_object_subtract() {
    let mut app = app();
    app.ui.tool_options.object_mode = ObjectMode::Rectangle;
    let mut h =
        Harness::builder().with_size(vec2(1800.0, 200.0)).with_context(app.ctx().clone()).build_ui_state(|ui, app| crate::panels::options_bar(app, ui), app);
    h.run_steps(4);
    let _ = h.get_by_role_and_label(Role::ComboBox, "Mode");
    let _ = h.get_by_role_and_label(Role::CheckBox, "Object Subtract");
    let _ = h.get_by_label("Drag a rectangle around the object");
    h.state_mut().ui.tool_options.object_mode = ObjectMode::Lasso;
    h.run_steps(2);
    let _ = h.get_by_label("Draw a lasso around the object");
    h.get_by_role_and_label(Role::CheckBox, "Object Subtract").click();
    h.run_steps(2);
    assert!(!h.state().ui.tool_options.object_subtract, "the check box sets the option");
}

#[test]
fn reset_tool_sets_the_mode_and_object_subtract_back() {
    let ctx = egui::Context::default();
    let mut app = app();
    app.ui.tool_options.object_subtract = false;
    crate::menus::invoke(&mut app, &ctx, "tool.reset", json!({})).unwrap();
    assert_eq!(app.ui.tool_options.object_mode, ObjectMode::Rectangle);
    assert!(app.ui.tool_options.object_subtract);
    // Another tool's reset keeps them.
    app.ui.tool_options.object_mode = ObjectMode::Lasso;
    app.ui.tool = Tool::QuickSelection;
    crate::menus::invoke(&mut app, &ctx, "tool.reset", json!({})).unwrap();
    assert_eq!(app.ui.tool_options.object_mode, ObjectMode::Lasso);
}

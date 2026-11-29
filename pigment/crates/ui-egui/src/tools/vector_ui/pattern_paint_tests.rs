//! Pigment (B15): the Fill and Stroke chips' Pattern tab, and the Polygon and Star tools' gear, through the options
//! bar and the Shape Properties panel as a person uses them.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photocraft_doc::{Fill, LiveShape, ShapeLayer};

use super::*;

fn app(tool: Tool) -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), Default::default());
    app.run("file.new", json!({"width": 120, "height": 100})).unwrap();
    app.ui.tool = tool;
    app.sync_views();
    app
}

fn shape(app: &PhotocraftApp) -> &ShapeLayer {
    let st = app.session.active().unwrap();
    let LayerContent::Shape(shape) = &st.doc.layer(st.active_layer.unwrap()).unwrap().content else { panic!("expected a shape") };
    shape
}

fn history(app: &PhotocraftApp) -> usize {
    app.session.active().unwrap().history.past_len()
}

fn harness(app: Box<PhotocraftApp>, properties: bool) -> Harness<'static, Box<PhotocraftApp>> {
    let ctx = app.ctx().clone();
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 700.0)).with_step_dt(0.25).with_context(ctx).build_ui_state(
        move |ui, app: &mut Box<PhotocraftApp>| {
            if !ui.ctx().fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                return;
            }
            if properties {
                let id = app.session.active().unwrap().active_layer.unwrap();
                ui.set_max_width(320.0);
                shape_properties(app, ui, id);
            } else {
                let tool = app.ui.tool;
                ui.horizontal(|ui| options_bar(app, ui, tool));
            }
        },
        app,
    );
    PhotocraftApp::setup_context(&h.ctx, crate::theme::AppTheme::pro());
    h.run_steps(3);
    h
}

/// Opens the chip `label` and picks its kind button `kind`.
fn pick_kind(h: &mut Harness<'_, Box<PhotocraftApp>>, label: &str, kind: &str) {
    h.get_by_role_and_label(Role::ColorWell, label).click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::RadioButton, kind).click();
    h.run_steps(3);
}

#[test]
fn the_pattern_tab_fills_the_selected_shape_in_one_step() {
    let mut app = app(Tool::PathSelection);
    app.run("shape.create", json!({"rect": [20, 20, 80, 60], "fill": "#3270c0", "stroke": null})).unwrap();
    let before = history(&app);
    let mut h = harness(app, true);
    pick_kind(&mut h, "Fill", "Pattern");
    let Some(Fill::Pattern { id, scale, angle, link, .. }) = shape(h.state()).fill.clone() else { panic!("{:?}", shape(h.state()).fill) };
    assert_eq!((scale, angle, link), (1.0, 0.0, true), "the default pattern at 100 %, 0°, linked");
    assert_eq!(history(h.state()), before + 1, "one history step");
    assert!(h.state().session.active().unwrap().doc.patterns.iter().any(|p| p.id == id), "the pattern is in the document");
    // The editor shows Photoshop's fields.
    for name in ["Angle", "Scale", "Link with Layer"] {
        assert!(h.query_by_label_contains(name).is_some(), "{name}");
    }
    h.key_press(Key::Escape);
    h.run_steps(2);
    // The stroke too.
    pick_kind(&mut h, "Stroke", "Pattern");
    assert!(matches!(shape(h.state()).stroke.as_ref().map(|s| &s.paint), Some(Fill::Pattern { .. })));
    assert_eq!(history(h.state()), before + 2);
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.state_mut().run("edit.undo", json!({})).unwrap();
    assert!(matches!(shape(h.state()).fill, Some(Fill::Solid(_))));
}

#[test]
fn the_options_bars_pattern_tab_sets_the_next_shapes_fill() {
    let mut h = harness(app(Tool::Rectangle), false);
    pick_kind(&mut h, "Fill color", "Pattern");
    assert!(matches!(h.state().ui.tool_options.shape_fill_gradient, Some(Fill::Pattern { .. })), "the tool's paint is the pattern");
    assert!(h.state().ui.tool_options.shape_fill);
    assert_eq!(history(h.state()), 0, "tool defaults do not edit the document");
}

#[test]
fn the_star_tools_gear_sets_smooth_corners_and_indents() {
    let mut h = harness(app(Tool::Star), false);
    h.get_by_label("Polygon options").click();
    h.run_steps(3);
    assert_eq!(h.get_by_label("Smooth Star Indents").accesskit_node().toggled(), Some(Toggled::False));
    h.get_by_label("Smooth Star Indents").click();
    h.run_steps(3);
    assert!(h.state().ui.tool_options.polygon_smooth_indents);
    h.get_by_label("Smooth Corners").click();
    h.run_steps(3);
    assert!(h.state().ui.tool_options.polygon_smooth_corners);
    assert_eq!(history(h.state()), 0);
}

#[test]
fn the_polygon_tools_gear_greys_smooth_star_indents() {
    let mut h = harness(app(Tool::Polygon), false);
    h.get_by_label("Polygon options").click();
    h.run_steps(3);
    assert!(h.get_by_label("Smooth Star Indents").accesskit_node().is_disabled(), "a polygon has no indents");
    assert!(!h.get_by_label("Smooth Corners").accesskit_node().is_disabled());
    let h = harness(app(Tool::Rectangle), false);
    assert!(h.query_by_label("Polygon options").is_none(), "only the Polygon and Star tools have it");
}

#[test]
fn the_gear_edits_a_selected_star_from_path_selection() {
    let mut app = app(Tool::PathSelection);
    app.run("shape.create", json!({"kind": "star", "rect": [20, 20, 60, 60], "sides": 5})).unwrap();
    let before = history(&app);
    let mut h = harness(app, false);
    h.get_by_label("Polygon options").click();
    h.run_steps(3);
    h.get_by_label("Smooth Star Indents").click();
    h.run_steps(3);
    assert!(matches!(shape(h.state()).live, Some(LiveShape::Polygon { smooth_indents: true, smooth_corners: false, .. })));
    assert_eq!(history(h.state()), before + 1, "one shape.edit step");
    assert!(!h.state().ui.tool_options.polygon_smooth_indents, "the tool's own option is untouched");
}

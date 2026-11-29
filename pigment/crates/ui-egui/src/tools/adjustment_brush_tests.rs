//! Pigment (B17): the Adjustment Brush through the canvas tool host (press, drags, release), the
//! options bar and Reset Tool.

use egui::Modifiers;
use egui::accesskit::Role;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photocraft_doc::LayerContent;
use serde_json::json;

use super::BrushMode;
use crate::PhotocraftApp;
use crate::canvas::{ToolEvent, tool_event};
use crate::state::{Tool, ToolOptions};

/// A 200 x 120 grey document, the Adjustment Brush with a hard 16 px brush, Properties closed.
fn app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 200, "height": 120})).unwrap();
    app.sync_views();
    app.run("edit.fill", json!({"contents": "color", "color": "#808080"})).unwrap();
    app.run("tools.setColors", json!({"foreground": "#ff0000", "background": "#00ff00"})).unwrap();
    app.ui.tool = Tool::AdjustmentBrush;
    crate::paint_mouse::sync_tool_brush(&mut app);
    app.run("tools.setBrush", json!({"brush": {"size": 16.0, "hardness": 1.0, "opacity": 1.0, "flow": 1.0}})).unwrap();
    let _ = crate::panels::panel_docking::show_panel(&mut app, "properties", Some(false));
    app
}

/// A horizontal stroke at `y` from x 20 to x 180.
fn stroke(app: &mut PhotocraftApp, y: f64, mods: Modifiers) {
    tool_event(app, ToolEvent::Down { x: 20.0, y, pressure: 1.0 }, mods);
    for k in 1..=8 {
        tool_event(app, ToolEvent::Move { x: 20.0 + 20.0 * f64::from(k), y, pressure: 1.0 }, mods);
    }
    tool_event(app, ToolEvent::Up { x: 180.0, y }, mods);
}

/// The adjustment layers of the document, top first: (kind, has a mask).
fn adjustments(app: &PhotocraftApp) -> Vec<(String, bool)> {
    let st = app.session.active().unwrap();
    st.doc
        .layers
        .iter()
        .rev()
        .filter_map(|l| match &l.content {
            LayerContent::Adjustment(a) => Some((photocraft_engine::commands::adjustment_kind(a).to_string(), l.mask.is_some())),
            _ => None,
        })
        .collect()
}

/// The active layer's mask at (x, y).
fn mask(app: &PhotocraftApp, x: i32, y: i32) -> f32 {
    let st = app.session.active().unwrap();
    st.doc.layer(st.active_layer.unwrap()).unwrap().mask.as_ref().expect("a layer mask").value(x, y)
}

/// The pixel swatches (upstream keeps a pair for masks, shown while a mask is targeted).
fn pixel_swatches(app: &PhotocraftApp) -> [[f32; 4]; 2] {
    let t = &app.session.tools;
    if t.mask_targeted { t.other_colors } else { [t.foreground, t.background] }
}

fn steps(app: &PhotocraftApp) -> usize {
    app.session.active().unwrap().history.past_len()
}

fn last_step(app: &PhotocraftApp) -> String {
    app.session.active().unwrap().history.entries().last().map(ToString::to_string).unwrap_or_default()
}

#[test]
fn the_first_stroke_makes_one_masked_adjustment_layer_in_one_state() {
    let mut app = app();
    let (before, colors) = (steps(&app), pixel_swatches(&app));
    stroke(&mut app, 60.0, Modifiers::NONE);
    assert_eq!(adjustments(&app), [("brightnessContrast".to_string(), true)]);
    // White along the stroke, black elsewhere.
    assert!(mask(&app, 100, 60) > 0.99 && mask(&app, 25, 60) > 0.99, "{}", mask(&app, 100, 60));
    assert!(mask(&app, 100, 20) < 0.01 && mask(&app, 100, 100) < 0.01 && mask(&app, 195, 60) < 0.01);
    assert_eq!(steps(&app), before + 1, "the layer and its first stroke are one History state");
    assert_eq!(last_step(&app), "New Brightness/Contrast Layer");
    // The brush paints white without setting a swatch; the pixel pair is kept while the mask is targeted.
    assert_eq!(pixel_swatches(&app), colors, "the swatches stay");
    assert!(crate::panels::panel_docking::is_shown(&app, "properties"), "Properties opens after the first stroke");
    // One undo takes the layer away, one redo brings it back with its stroke.
    app.run("edit.undo", json!({})).unwrap();
    assert!(adjustments(&app).is_empty());
    app.run("edit.redo", json!({})).unwrap();
    assert!(mask(&app, 100, 60) > 0.99 && mask(&app, 100, 20) < 0.01);
}

#[test]
fn a_second_stroke_paints_the_same_mask_in_a_state_of_its_own() {
    let mut app = app();
    stroke(&mut app, 30.0, Modifiers::NONE);
    let _ = crate::panels::panel_docking::show_panel(&mut app, "properties", Some(false));
    let (after_first, colors) = (steps(&app), (app.session.tools.foreground, app.session.tools.background));
    stroke(&mut app, 90.0, Modifiers::NONE);
    assert_eq!((app.session.tools.foreground, app.session.tools.background), colors, "a stroke sets no swatch");
    assert_eq!(adjustments(&app).len(), 1, "no second layer");
    assert!(mask(&app, 100, 30) > 0.99 && mask(&app, 100, 90) > 0.99 && mask(&app, 100, 60) < 0.01);
    assert_eq!(steps(&app), after_first + 1);
    assert!(!crate::panels::panel_docking::is_shown(&app, "properties"), "only the stroke that made the layer opens Properties");
    app.run("edit.undo", json!({})).unwrap();
    assert!(mask(&app, 100, 30) > 0.99 && mask(&app, 100, 90) < 0.01, "undo takes back the second stroke alone");
}

#[test]
fn alt_and_subtract_paint_black_and_need_a_layer() {
    let mut app = app();
    // Nothing to subtract from yet: refused, nothing made.
    let before = steps(&app);
    stroke(&mut app, 60.0, Modifiers::ALT);
    assert!(adjustments(&app).is_empty() && steps(&app) == before);
    assert!(app.ui.status_error && app.ui.status.contains("subtract"), "{}", app.ui.status);
    // Paint a band, then ⌥ takes a stroke across it back out.
    tool_event(&mut app, ToolEvent::Down { x: 100.0, y: 10.0, pressure: 1.0 }, Modifiers::NONE);
    for k in 1..=10 {
        tool_event(&mut app, ToolEvent::Move { x: 100.0, y: 10.0 + 10.0 * f64::from(k), pressure: 1.0 }, Modifiers::NONE);
    }
    tool_event(&mut app, ToolEvent::Up { x: 100.0, y: 110.0 }, Modifiers::NONE);
    assert!(mask(&app, 100, 60) > 0.99 && mask(&app, 100, 30) > 0.99);
    stroke(&mut app, 60.0, Modifiers::ALT);
    assert!(mask(&app, 100, 60) < 0.01 && mask(&app, 100, 30) > 0.99, "{}", mask(&app, 100, 60));
    // The bar's Subtract does the same.
    app.ui.tool_options.adjustment_brush_mode = BrushMode::Subtract;
    tool_event(&mut app, ToolEvent::Down { x: 100.0, y: 30.0, pressure: 1.0 }, Modifiers::NONE);
    tool_event(&mut app, ToolEvent::Up { x: 100.0, y: 30.0 }, Modifiers::NONE);
    assert!(mask(&app, 100, 30) < 0.01);
    assert_eq!(adjustments(&app).len(), 1);
}

#[test]
fn another_kind_makes_another_layer() {
    let mut app = app();
    stroke(&mut app, 30.0, Modifiers::NONE);
    app.ui.tool_options.adjustment_brush_kind = "hueSaturation".into();
    stroke(&mut app, 90.0, Modifiers::NONE);
    assert_eq!(adjustments(&app), [("hueSaturation".to_string(), true), ("brightnessContrast".to_string(), true)]);
    assert!(mask(&app, 100, 90) > 0.99 && mask(&app, 100, 30) < 0.01, "the new layer has only its own stroke");
    assert_eq!(last_step(&app), "New Hue/Saturation Layer");
    // Back to Brightness/Contrast with the Hue/Saturation layer active: a third layer.
    app.ui.tool_options.adjustment_brush_kind = "brightnessContrast".into();
    stroke(&mut app, 60.0, Modifiers::NONE);
    assert_eq!(adjustments(&app).len(), 3);
    // A kind no command makes reads as the default.
    app.ui.tool_options.adjustment_brush_kind = "sparkle".into();
    assert_eq!(super::kind(&app), "brightnessContrast");
}

#[test]
fn a_selection_limits_the_paint_and_stays() {
    let mut app = app();
    app.run("select.rect", json!({"x": 0, "y": 0, "width": 100, "height": 120})).unwrap();
    stroke(&mut app, 60.0, Modifiers::NONE);
    assert!(mask(&app, 50, 60) > 0.99, "inside the selection");
    assert!(mask(&app, 150, 60) < 0.01, "outside the selection");
    let sel = app.session.active().unwrap().doc.selection.clone().expect("the selection stays");
    assert!(sel.sample_channel(50, 60, 0) > 0.99 && sel.sample_channel(150, 60, 0) < 0.01);
    app.run("edit.undo", json!({})).unwrap();
    assert!(adjustments(&app).is_empty());
}

#[test]
fn a_locked_or_hidden_layer_below_does_not_refuse_the_first_stroke() {
    let mut app = app();
    app.run("layer.new.layer", json!({})).unwrap();
    app.run("layer.setProps", json!({"visible": false})).unwrap();
    stroke(&mut app, 60.0, Modifiers::NONE);
    assert_eq!(adjustments(&app).len(), 1, "{}", app.ui.status);
    assert!(mask(&app, 100, 60) > 0.99);
}

#[test]
fn the_options_default_and_round_trip() {
    let o = ToolOptions::default();
    assert_eq!((o.adjustment_brush_kind.as_str(), o.adjustment_brush_mode), ("brightnessContrast", BrushMode::Add));
    let mut v = serde_json::to_value(&o).unwrap();
    let m = v.as_object_mut().unwrap();
    m.remove("adjustment_brush_kind");
    m.remove("adjustment_brush_mode");
    assert_eq!(serde_json::from_value::<ToolOptions>(v).unwrap(), o, "options saved before the tool read as the defaults");
    let mut changed = o.clone();
    changed.adjustment_brush_kind = "curves".into();
    changed.adjustment_brush_mode = BrushMode::Subtract;
    let v = serde_json::to_value(&changed).unwrap();
    assert_eq!(v["adjustment_brush_mode"], "subtract");
    assert_eq!(serde_json::from_value::<ToolOptions>(v).unwrap(), changed);
    // The kinds are the registry's adjustment layers.
    let kinds = super::kinds();
    assert!(kinds.iter().any(|(k, l)| k == "brightnessContrast" && l == "Brightness/Contrast"), "{kinds:?}");
    assert!(kinds.iter().any(|(k, _)| k == "curves") && kinds.iter().any(|(k, _)| k == "invert"));
    assert!(kinds.iter().all(|(_, l)| !l.ends_with('…')));
}

#[test]
fn the_tool_sits_in_the_brush_group() {
    assert_eq!(Tool::AdjustmentBrush.key(), 'B');
    assert!(Tool::AdjustmentBrush.is_brushlike());
    assert_eq!(Tool::from_name("adjustmentBrush"), Some(Tool::AdjustmentBrush));
    assert_eq!(Tool::from_name("Adjustment Brush Tool"), Some(Tool::AdjustmentBrush));
    let group = crate::panels::toolbar::TOOL_SECTIONS.iter().flat_map(|s| s.iter()).find(|g| g.contains(&Tool::Brush)).unwrap();
    assert!(group.contains(&Tool::AdjustmentBrush), "{group:?}");
}

#[test]
fn the_bar_shows_adjustment_mode_opacity_and_flow() {
    let app = app();
    let mut h =
        Harness::builder().with_size(vec2(1800.0, 200.0)).with_context(app.ctx().clone()).build_ui_state(|ui, app| crate::panels::options_bar(app, ui), app);
    h.run_steps(4);
    let _ = h.get_by_role_and_label(Role::ComboBox, "Adjustment");
    let _ = h.get_by_label("Opacity");
    let _ = h.get_by_label("Flow");
    h.get_by_label("Subtract").click();
    h.run_steps(2);
    assert_eq!(h.state().ui.tool_options.adjustment_brush_mode, BrushMode::Subtract, "the Mode buttons set the option");
}

#[test]
fn reset_tool_sets_the_kind_and_mode_back() {
    let ctx = egui::Context::default();
    let mut app = app();
    app.ui.tool_options.adjustment_brush_kind = "levels".into();
    app.ui.tool_options.adjustment_brush_mode = BrushMode::Subtract;
    crate::menus::invoke(&mut app, &ctx, "tool.reset", json!({})).unwrap();
    assert_eq!((app.ui.tool_options.adjustment_brush_kind.as_str(), app.ui.tool_options.adjustment_brush_mode), ("brightnessContrast", BrushMode::Add));
}

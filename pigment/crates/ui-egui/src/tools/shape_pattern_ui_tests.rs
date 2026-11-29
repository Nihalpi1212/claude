//! Pigment (B15): the shape chips' Pattern tab and the Polygon and Star tools' smoothing.

use craft::color_ui::ui::Paint;
use photocraft_doc::{Fill, LayerContent, LayerId, LiveShape};
use serde_json::json;

use super::*;
use crate::shape_paint_ui::{PaintChange, fill_param, paint_of, paint_param};
use craft::draw::geometry::ShapeGeometry;
use craft::draw::ui::shape_drag::ShapeKind;

fn app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 120, "height": 90, "background": "white"})).unwrap();
    app
}

fn shape(app: &PhotocraftApp, id: u64) -> photocraft_doc::ShapeLayer {
    match &app.session.active().unwrap().doc.layer(LayerId(id)).unwrap().content {
        LayerContent::Shape(sh) => sh.clone(),
        other => panic!("{}", other.kind_name()),
    }
}

fn steps(app: &PhotocraftApp) -> usize {
    app.session.active().unwrap().history.past_len()
}

fn bricks(app: &PhotocraftApp) -> Fill {
    let p = photocraft_engine::pattern_cmds::resolve(&app.session, "Bricks").expect("Bricks");
    Fill::Pattern { name: p.name, scale: 0.5, id: p.id, angle: 30.0, link: false, phase: (2.0, 3.0) }
}

#[test]
fn the_choices_offer_the_library_and_a_pattern_tab_default() {
    let app = app();
    let ctx = egui::Context::default();
    let choices = PatternChoices::of(&app.session, &ctx);
    assert!(choices.swatches.len() >= 5, "the library's patterns: {}", choices.swatches.len());
    let default = choices.pattern(0, None).expect("a default pattern");
    assert!(matches!(&default, Fill::Pattern { scale, angle, link: true, .. } if *scale == 1.0 && *angle == 0.0));
    // A chip's own pattern wins over the default, what its editor produced over both.
    let own = bricks(&app);
    assert_eq!(choices.pattern(1, Some(&own)), Some(own.clone()));
    let preview = choices.preview(&own);
    assert!(preview.texture.is_some(), "the chip draws the tile");
    assert_eq!(preview.name, "Bricks");
    // paint_of names a pattern, decorate adds its tile.
    let mut appearance = craft::draw::ui::shape::ShapeAppearance::new(paint_of(Some(&own)), paint_of(None), 0.0);
    assert!(matches!(&appearance.fill, Paint::Pattern(p) if p.texture.is_none()));
    choices.decorate(&mut appearance, Some(&own), None);
    assert!(matches!(&appearance.fill, Paint::Pattern(p) if p.texture.is_some()));
}

#[test]
fn the_pattern_paint_reaches_the_engine_in_the_object_form() {
    let app = app();
    let f = bricks(&app);
    let v = paint_param(&f);
    assert_eq!(v["pattern"]["angle"], json!(30.0));
    assert_eq!(v["pattern"]["scale"], json!(50.0));
    assert_eq!(v["pattern"]["link"], json!(false));
    assert_eq!(fill_param(&Paint::Pattern(Default::default()), &f), v, "a Pattern paint is laid over the chip's pattern");
}

#[test]
fn picking_a_pattern_in_properties_sets_the_shapes_fill_as_one_step() {
    let mut app = app();
    let id = app.run("shape.create", json!({"rect": [10, 10, 80, 60], "fill": "#ff0000"})).unwrap()["layer"].as_u64().unwrap();
    let f = bricks(&app);
    let n = steps(&app);
    // What the Shape Properties panel sends for a Pattern paint: edit_of over the chip's pattern.
    let patch = fill_param(&Paint::Pattern(Default::default()), &f);
    app.run("shape.edit", json!({"layer": id, "fill": patch})).unwrap();
    assert_eq!(steps(&app), n + 1, "one history step");
    let Some(Fill::Pattern { id: pid, scale, angle, link, phase, .. }) = shape(&app, id).fill else { panic!() };
    let Fill::Pattern { id: want, .. } = &f else { panic!() };
    assert_eq!((&pid, scale, angle, link, phase), (want, 0.5, 30.0, false, (2.0, 3.0)));
    assert!(app.session.active().unwrap().doc.patterns.iter().any(|p| p.id == pid), "the pattern is copied into the document");
}

#[test]
fn a_pattern_as_the_tool_default_fills_the_next_shape() {
    let mut app = app();
    let f = bricks(&app);
    crate::shape_options::set_tool_paint(&mut app, false, PaintChange::Pattern(f.clone())).unwrap();
    assert_eq!(app.ui.tool_options.shape_fill_gradient, Some(f.clone()));
    assert!(app.ui.tool_options.shape_fill);
    crate::shape_options::set_tool_paint(&mut app, true, PaintChange::Pattern(f.clone())).unwrap();
    let geometry = ShapeGeometry::Rect { rect: craft::behavior::kurbo::Rect::new(10.0, 10.0, 70.0, 50.0), radii: [0.0; 4] };
    let r = crate::vector_ui::shapes::create_geometry(&mut app, &geometry, ShapeKind::Rectangle, None).unwrap();
    let sh = shape(&app, r["layer"].as_u64().unwrap());
    assert!(matches!(sh.fill, Some(Fill::Pattern { angle, .. }) if angle == 30.0));
    assert!(matches!(sh.stroke.map(|s| s.paint), Some(Fill::Pattern { .. })));
    // A colour takes the pattern's place again.
    crate::shape_options::set_tool_paint(&mut app, false, PaintChange::Color([0.0, 0.0, 1.0, 1.0])).unwrap();
    assert_eq!(app.ui.tool_options.shape_fill_gradient, None);
}

#[test]
fn the_smooth_options_reach_the_next_polygon_and_star() {
    let mut app = app();
    app.ui.tool_options.polygon_smooth_corners = true;
    app.ui.tool_options.polygon_smooth_indents = true;
    let rect = craft::behavior::kurbo::Rect::new(10.0, 10.0, 70.0, 70.0);
    let star = crate::vector_ui::shapes::create_geometry(&mut app, &ShapeGeometry::Polygon { rect, sides: 5, star_ratio: 0.5 }, ShapeKind::Star, None).unwrap();
    assert!(matches!(shape(&app, star["layer"].as_u64().unwrap()).live, Some(LiveShape::Polygon { smooth_corners: true, smooth_indents: true, .. })));
    let poly =
        crate::vector_ui::shapes::create_geometry(&mut app, &ShapeGeometry::Polygon { rect, sides: 6, star_ratio: 1.0 }, ShapeKind::Polygon, None).unwrap();
    assert!(
        matches!(shape(&app, poly["layer"].as_u64().unwrap()).live, Some(LiveShape::Polygon { smooth_corners: true, smooth_indents: false, .. })),
        "a plain polygon has no indents"
    );
    // Off, the params are upstream's (no smooth keys).
    let mut p = json!({});
    smooth_params(&mut p, &crate::state::ToolOptions::default(), true);
    assert_eq!(p, json!({}));
}

#[test]
fn old_tool_options_load_without_the_smooth_fields_and_reset_tool_clears_them() {
    let mut v = serde_json::to_value(crate::state::ToolOptions::default()).unwrap();
    v.as_object_mut().unwrap().remove("polygon_smooth_corners");
    v.as_object_mut().unwrap().remove("polygon_smooth_indents");
    let o: crate::state::ToolOptions = serde_json::from_value(v).unwrap();
    assert!(!o.polygon_smooth_corners && !o.polygon_smooth_indents);
    let keys = crate::tools::tool_reset::option_keys(Tool::Star);
    assert!(keys.contains(&"polygon_smooth_corners") && keys.contains(&"polygon_smooth_indents"));
}

#[test]
fn the_gear_targets_the_tool_or_a_selected_polygon() {
    let star = LiveShape::Polygon { rect: [0.0; 4], sides: 5, star_ratio: 0.5, corner_radius: 0.0, smooth_corners: false, smooth_indents: true };
    let poly = LiveShape::Polygon { rect: [0.0; 4], sides: 5, star_ratio: 1.0, corner_radius: 0.0, smooth_corners: true, smooth_indents: false };
    let rect = LiveShape::Rect { rect: [0.0; 4], radii: [0.0; 4] };
    let l = LayerId(7);
    assert!(matches!(gear_target(Tool::Polygon, None), Some(GearTarget::Tool { star: false })));
    assert!(matches!(gear_target(Tool::Star, Some((l, Some(&rect)))), Some(GearTarget::Tool { star: true })));
    assert!(matches!(gear_target(Tool::PathSelection, Some((l, Some(&star)))), Some(GearTarget::Layer { corners: false, indents: true, star: true, .. })));
    assert!(matches!(gear_target(Tool::DirectSelection, Some((l, Some(&poly)))), Some(GearTarget::Layer { corners: true, star: false, .. })));
    assert!(gear_target(Tool::PathSelection, Some((l, Some(&rect)))).is_none());
    assert!(gear_target(Tool::Rectangle, None).is_none());
}

#[test]
fn the_editors_options_become_a_pattern_fill_and_back() {
    let app = app();
    let ctx = egui::Context::default();
    let choices = PatternChoices::of(&app.session, &ctx);
    let f = bricks(&app);
    let o = options_of(&f).unwrap();
    assert_eq!((o.scale, o.angle, o.link, o.phase), (50.0, 30.0, false, [2.0, 3.0]));
    assert_eq!(choices.fill_of(&o), Some(f));
    // Out-of-range or non-finite values are brought into range, never sent as they are.
    let mut wild = o.clone();
    wild.scale = f64::NAN;
    wild.angle = 900.0;
    let Some(Fill::Pattern { scale, angle, .. }) = choices.fill_of(&wild) else { panic!() };
    assert_eq!((scale, angle), (1.0, 180.0));
    wild.pattern = "no such id".into();
    assert_eq!(choices.fill_of(&wild), None);
}

/// A tool-default pattern that is in neither the library nor the active document (one a PSD
/// brought into another document, remembered across a restart) must not stop the Shape tools:
/// the next shape takes the foreground and background colours instead (BR2-H4).
#[test]
fn a_tool_default_pattern_no_longer_available_falls_back_to_the_colours() {
    let mut app = app();
    let gone = Fill::Pattern { name: "From a PSD".into(), scale: 1.0, id: "br2-h4-gone".into(), angle: 0.0, link: true, phase: (0.0, 0.0) };
    app.ui.tool_options.shape_fill = true;
    app.ui.tool_options.shape_fill_gradient = Some(gone.clone());
    app.ui.tool_options.shape_stroke_gradient = Some(gone);
    app.ui.tool_options.stroke_width = 2.0;
    let geometry = ShapeGeometry::Rect { rect: craft::behavior::kurbo::Rect::new(10.0, 10.0, 70.0, 50.0), radii: [0.0; 4] };
    let r = crate::vector_ui::shapes::create_geometry(&mut app, &geometry, ShapeKind::Rectangle, None).expect("the shape is drawn");
    let sh = shape(&app, r["layer"].as_u64().unwrap());
    assert!(matches!(sh.fill, Some(Fill::Solid(_))), "the foreground colour: {:?}", sh.fill);
    assert!(matches!(sh.stroke.map(|s| s.paint), Some(Fill::Solid(_))), "the background colour");
    // A pattern that is available still reaches the shape.
    let f = bricks(&app);
    app.ui.tool_options.shape_fill_gradient = Some(f);
    let r = crate::vector_ui::shapes::create_geometry(&mut app, &geometry, ShapeKind::Rectangle, None).unwrap();
    assert!(matches!(shape(&app, r["layer"].as_u64().unwrap()).fill, Some(Fill::Pattern { .. })));
}

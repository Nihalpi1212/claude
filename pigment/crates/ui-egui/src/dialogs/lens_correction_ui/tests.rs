//! Pigment: the Lens Correction workspace (PORTS-B rows 25–27).

use craft::behavior::kurbo::Point;
use craft::behavior::{CanvasView, PointerButton};
use craft::ui::canvas::{CanvasSpace, CanvasTool, ToolAction, ToolContext, ToolPointer};
use serde_json::json;

use super::tools::{DistortionTool, LensEdit, MoveGridTool, Picture, StraightenTool};
use super::*;

/// A 400 × 200 layer with a grid of lines, to open the workspace on.
fn app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), Default::default());
    app.run("file.new", json!({"width": 400, "height": 200})).unwrap();
    app.run("layer.new.layer", json!({})).unwrap();
    app.run("edit.fill", json!({"color": "#808080"})).unwrap();
    app.run("select.rect", json!({"x": 0, "y": 0, "width": 400, "height": 8})).unwrap();
    app.run("edit.fill", json!({"color": "#ffffff"})).unwrap();
    app.run("select.deselect", json!({})).unwrap();
    app
}

fn ui(app: &mut PhotocraftApp, v: Value) -> Result<Value, String> {
    let ctx = app.ctx().clone();
    crate::control::dialogs::workspace_ui(app, &ctx, KEY, &v)
}

fn open_menu(app: &mut PhotocraftApp) {
    let ctx = app.ctx().clone();
    menu(app, &ctx, KEY, &json!({})).expect("the menu opens the workspace").unwrap();
    assert!(app.lens_correction.is_some());
}

fn take_now(app: &mut PhotocraftApp) {
    let ctx = app.ctx().clone();
    take(app, &ctx);
}

fn workspace(app: &PhotocraftApp) -> &LensCorrectionWorkspace {
    let id = app.lens_correction.as_ref().unwrap().id;
    app.framework.dialogs.get_by_id::<Hosted>(id).unwrap().workspace()
}

/// A tool context over a 200 × 100 canvas shown at 100 % from the origin.
fn context() -> ToolContext<'static> {
    let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(200.0, 100.0));
    let view = CanvasView::new(rect, Point::new(100.0, 50.0), 1.0);
    ToolContext::new(rect, Some(CanvasSpace::new(view, 1.0)))
}

fn at(cx: &ToolContext<'_>, x: f64, y: f64) -> ToolPointer {
    let pos = cx.space().unwrap().view.to_screen(Point::new(x, y));
    ToolPointer::new(pos, PointerButton::Primary, 0.0)
}

fn drag(tool: &mut dyn CanvasTool, from: [f64; 2], to: [f64; 2]) {
    let mut cx = context();
    let press = at(&cx, from[0], from[1]);
    assert_eq!(tool.press(&press, &mut cx), ToolAction::Claimed);
    let mid = at(&cx, (from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    tool.drag(&mid, &mut cx);
    let end = at(&cx, to[0], to[1]);
    tool.drag(&end, &mut cx);
    tool.release(&end, &mut cx);
}

#[test]
fn a_straighten_line_at_ten_degrees_sets_the_angle_to_minus_ten() {
    // The canvas is a half-size proxy of a 400 × 200 document; the line is measured in document pixels.
    let mut tool = StraightenTool::default();
    tool.picture(Picture::new([200, 100], [400, 200]));
    let t = 10f64.to_radians();
    drag(&mut tool, [40.0, 30.0], [40.0 + 120.0 * t.cos(), 30.0 + 120.0 * t.sin()]);
    assert!(tool.draft().is_none(), "the line ends with the release");
    let edits = tool.take_edits();
    let [LensEdit::Straighten(tilt)] = edits[..] else { panic!("{edits:?}") };
    assert!((tilt + 10.0).abs() < 1e-6, "{tilt}");
    let mut w = LensCorrectionWorkspace::new("Layer 1".into(), [400, 200], LensFields::default(), GridPrefs::default(), Arc::default());
    w.apply(LensEdit::Straighten(tilt));
    assert!((w.fields.angle + 10.0).abs() < 0.01, "{}", w.fields.angle);
    // The line is drawn on the corrected preview, so a second line turns from there; the angle folds into ±180.
    w.fields.angle = 175.0;
    w.apply(LensEdit::Straighten(10.0));
    assert!((w.fields.angle + 175.0).abs() < 0.01, "{}", w.fields.angle);
    // A nearly vertical line straightens to upright; a click (no length) does nothing.
    let mut tool = StraightenTool::default();
    tool.picture(Picture::new([200, 100], [200, 100]));
    drag(&mut tool, [100.0, 10.0], [103.0, 90.0]);
    let [LensEdit::Straighten(tilt)] = tool.take_edits()[..] else { panic!() };
    assert!((tilt - (3f64 / 80.0).atan().to_degrees()).abs() < 1e-6, "{tilt}");
    drag(&mut tool, [50.0, 50.0], [51.0, 50.0]);
    assert!(tool.take_edits().is_empty());
}

#[test]
fn a_distortion_drag_away_from_the_centre_and_toward_it_have_opposite_signs() {
    let picture = Picture::new([200, 100], [400, 200]);
    let mut out = DistortionTool::default();
    out.picture(picture, 0.0);
    drag(&mut out, [130.0, 50.0], [180.0, 50.0]);
    let away = out.take_edits();
    let Some(LensEdit::Distortion(away)) = away.last().copied() else { panic!("{away:?}") };
    let mut inward = DistortionTool::default();
    inward.picture(picture, 0.0);
    drag(&mut inward, [180.0, 50.0], [130.0, 50.0]);
    let Some(LensEdit::Distortion(toward)) = inward.take_edits().last().copied() else { panic!() };
    // Toward the centre pinches (positive), away bulges (negative), ±100 over half the diagonal (111.8 px here).
    assert!(away < 0.0 && toward > 0.0, "{away} {toward}");
    assert_eq!(away, -toward);
    assert_eq!(toward, (50.0 / 111.803_398_874_989_5 * 100.0f64).round());
    // A drag starts from the current value and stays within ±100.
    let mut tool = DistortionTool::default();
    tool.picture(picture, 90.0);
    drag(&mut tool, [195.0, 95.0], [100.0, 50.0]);
    assert_eq!(tool.take_edits().last(), Some(&LensEdit::Distortion(100.0)));
    // A press off the picture is not the tool's.
    let mut cx = context();
    let off = at(&cx, 250.0, 50.0);
    assert_eq!(tool.press(&off, &mut cx), ToolAction::Ignored);
}

#[test]
fn move_grid_offsets_the_grid_from_the_centre() {
    let mut tool = MoveGridTool::default();
    tool.picture(Picture::new([200, 100], [400, 200]), [0.0, 0.0]);
    drag(&mut tool, [50.0, 50.0], [60.0, 45.0]);
    let Some(LensEdit::GridOffset(o)) = tool.take_edits().last().copied() else { panic!() };
    assert_eq!(o, [20.0, -10.0], "document pixels");
    let mut w = LensCorrectionWorkspace::new("L".into(), [400, 200], LensFields::default(), GridPrefs::default(), Arc::default());
    w.apply(LensEdit::GridOffset(o));
    let (spacing, origin) = w.grid_geometry([200, 100]);
    assert_eq!((spacing.x, spacing.y), (32.0, 32.0), "64 image px on a half-size canvas");
    assert_eq!((origin.x, origin.y), (110.0, 45.0));
}

#[test]
fn ok_journals_the_fields_as_one_history_step() {
    let mut app = app();
    let before = app.session.active().unwrap().history.past_len();
    open_menu(&mut app);
    let fields = ui(&mut app, json!({"set": {"greenMagenta": 30, "distortion": -20, "vertical": 15, "edge": "edgeExtension"}})).unwrap();
    assert_eq!(fields["greenMagenta"], 30.0);
    assert_eq!(fields["layer"], json!(app.lens_correction.as_ref().unwrap().layer.0));
    // Nothing reaches the document while the workspace is open.
    assert_eq!(app.session.active().unwrap().history.past_len(), before);
    ui(&mut app, json!({"commit": true})).unwrap();
    take_now(&mut app);
    assert!(app.lens_correction.is_none());
    assert_eq!(app.session.active().unwrap().history.past_len(), before + 1, "one history step");
    let (id, p) = app.session.journal.last().cloned().unwrap();
    assert_eq!(id, KEY);
    assert_eq!((p["greenMagenta"].as_f64(), p["distortion"].as_f64(), p["vertical"].as_f64()), (Some(30.0), Some(-20.0), Some(15.0)));
    assert_eq!(p["edge"], "edgeExtension");
    // Cancel runs nothing.
    open_menu(&mut app);
    ui(&mut app, json!({"set": {"distortion": 50}})).unwrap();
    ui(&mut app, json!({"cancel": true})).unwrap();
    take_now(&mut app);
    assert!(app.lens_correction.is_none());
    assert_eq!(app.session.active().unwrap().history.past_len(), before + 1);
}

#[test]
fn automation_sets_green_magenta_and_refuses_values_out_of_range() {
    let mut app = app();
    open_menu(&mut app);
    ui(&mut app, json!({"set": {"greenMagenta": -45}})).unwrap();
    assert_eq!(workspace(&app).fields.green_magenta, -45.0);
    assert_eq!(workspace(&app).fields.params()["greenMagenta"], -45.0);
    for bad in [json!({"greenMagenta": 101}), json!({"scale": 10}), json!({"edge": "rainbow"}), json!({"gridSize": 4}), json!({"gridColor": "red"})] {
        assert!(ui(&mut app, json!({"set": bad.clone()})).is_err(), "{bad}");
    }
    assert_eq!(workspace(&app).fields.green_magenta, -45.0);
    assert_eq!(workspace(&app).fields.scale, 100.0);
    // The Straighten tool's line, by automation, in document pixels.
    ui(&mut app, json!({"set": {"straighten": [[0, 0], [100, 100.0 * 5f64.to_radians().tan()]]}})).unwrap();
    assert!((workspace(&app).fields.angle + 5.0).abs() < 0.01);
    ui(&mut app, json!({"set": {"tab": "auto", "preview": false, "gridOffset": [4, -2]}})).unwrap();
    let w = workspace(&app);
    assert_eq!((w.tab, w.preview, w.grid_offset), (0, false, [4.0, -2.0]));
}

#[test]
fn the_grid_toggles_on_and_its_size_and_colour_persist_across_a_close_and_reopen() {
    let mut app = app();
    open_menu(&mut app);
    let fields = describe(&app).unwrap();
    assert_eq!((fields["grid"].as_bool(), fields["gridSize"].as_u64(), fields["gridColor"].as_str()), (Some(false), Some(64), Some("#808080")));
    ui(&mut app, json!({"set": {"grid": true, "gridSize": 128}})).unwrap();
    // The Grid Color swatch's picker answers through the workspace.
    let id = app.lens_correction.as_ref().unwrap().id;
    app.framework.dialogs.get_mut_by_id::<Hosted>(id).unwrap().workspace_mut().set_grid_color(craft::theme::Srgba::rgb(1.0, 0.0, 0.0));
    ui(&mut app, json!({"cancel": true})).unwrap();
    take_now(&mut app);
    assert_eq!(app.session.prefs().dialogs[PREFS_KEY], json!({"grid": true, "gridSize": 128, "gridColor": "#ff0000"}));
    open_menu(&mut app);
    let w = workspace(&app);
    assert!(w.grid.grid);
    assert_eq!((w.grid.grid_size, w.grid.grid_color.as_str()), (128, "#ff0000"));
    // Not in the document: the grid is a view setting.
    assert_eq!(w.fields, LensFields::default());
    // A hand-edited preference out of range opens in range.
    app.session.prefs.edit(|p| {
        p.dialogs.insert(PREFS_KEY.into(), json!({"grid": true, "gridSize": 9000, "gridColor": "?"}));
    });
    let g = remembered_grid(&app);
    assert_eq!((g.grid_size, g.grid_color.as_str()), (512, "#808080"));
}

#[test]
fn the_command_with_params_still_runs_without_opening_anything() {
    let mut app = app();
    let ctx = app.ctx().clone();
    let before = app.session.active().unwrap().history.past_len();
    assert!(menu(&mut app, &ctx, KEY, &json!({"greenMagenta": 20, "distortion": 10})).is_none(), "params pass through to the command");
    crate::menus::invoke(&mut app, &ctx, KEY, json!({"greenMagenta": 20, "distortion": 10})).unwrap();
    assert!(app.lens_correction.is_none());
    assert!(app.framework.dialogs.open_dialogs().iter().all(|d| d.key.as_deref() != Some(KEY)));
    assert_eq!(app.session.active().unwrap().history.past_len(), before + 1);
    assert_eq!(app.session.journal.last().unwrap().1["greenMagenta"], 20);
    // A workspace control while none is open is refused, not run with defaults.
    assert!(matches!(menu(&mut app, &ctx, KEY, &json!({"ui": {"commit": true}})), Some(Err(_))));
    assert_eq!(app.session.active().unwrap().history.past_len(), before + 1);
}

#[test]
fn the_preview_corrects_the_proxy_and_the_workspace_draws() {
    let mut app = app();
    open_menu(&mut app);
    let source = app.lens_correction.as_ref().unwrap().source.clone();
    assert!(source.corrected().is_none(), "nothing until the first job");
    // The workspace draws on the app's dialog host (tools, tabs, the grid on), starts its preview job and the job lands.
    ui(&mut app, json!({"set": {"grid": true, "greenMagenta": 40}})).unwrap();
    for _ in 0..3 {
        crate::canvas::testing::frame(&mut app);
    }
    ui(&mut app, json!({"waitPreview": true})).unwrap();
    crate::canvas::testing::frame(&mut app);
    assert!(source.corrected().is_some(), "the pass started the preview job");
    let id = app.lens_correction.as_ref().unwrap().id;
    let hosted = app.framework.dialogs.get_by_id::<Hosted>(id).unwrap();
    assert!(craft::ui::dialog::StackDialog::canvas(hosted).is_some(), "the workspace showed its canvas");
    // The job corrects the proxy with the fields.
    let params = LensFields { distortion: 60.0, green_magenta: 40.0, ..LensFields::default() }.params();
    source.state().run(&params).unwrap();
    let original = preview_surface(&source.proxy, source.pf, &source.target, None, &LensFields::default().params()).unwrap();
    let corrected = preview_surface(&source.proxy, source.pf, &source.target, None, &params).unwrap();
    assert_ne!(original.read_region(source.pf), corrected.read_region(source.pf));
    ui(&mut app, json!({"cancel": true})).unwrap();
    take_now(&mut app);
    assert!(app.lens_correction.is_none());
}

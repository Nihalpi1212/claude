use std::time::{Duration, Instant};

use craft::ui::patterns::form_dialogs::HostedParamDialog;
use egui::{PointerButton as Button, Pos2, vec2};
use egui_kittest::Harness;
use photocraft_algo::FilterParams;
use serde_json::json;

use super::*;
use crate::app::framework::BuildApp as _;

/// Bounds with power-of-two sides, so fractions and pixels convert exactly.
const BOUNDS: [f64; 4] = [0.0, 0.0, 128.0, 64.0];

fn app(width: u32, height: u32) -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": width, "height": height})).unwrap();
    app
}

fn rows_of(app: &mut PhotocraftApp) -> Vec<Param> {
    let spec = photocraft_engine::commands::find(PATH).unwrap();
    crate::filter_dialog::params(app, PATH, spec.params)
}

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// Two paths: a curve with end speeds and shapes, and a straight one.
fn sample() -> BlurPaths {
    let mut curve = BlurPath::new(
        vec![
            PathPoint { anchor: p(16.0, 32.0), handle_in: None, handle_out: Some(p(32.0, 8.0)) },
            PathPoint { anchor: p(96.0, 32.0), handle_in: Some(p(80.0, 56.0)), handle_out: None },
        ],
        24.0,
        10.0,
    );
    curve.end_speeds = Some([8.0, 40.0]);
    curve.end_shapes = Some([[0.0, 1.0], [1.0, 1.0]]);
    let straight = BlurPath::new(vec![PathPoint::corner(p(0.0, 0.0)), PathPoint::corner(p(64.0, 16.0))], 12.0, 0.0);
    BlurPaths { bounds: BOUNDS, paths: vec![curve, straight], selected: Some(1), drawing: false, edit_shapes: true }
}

fn fields_of(model: &BlurPaths) -> DialogFields {
    let mut fields = DialogFields::new();
    write_paths(model, |k, v| fields.set(k, v));
    fields
}

#[test]
fn the_dialog_shows_the_path_row_then_centered_blur_and_the_flash_mode() {
    let mut app = app(120, 90);
    let rows = rows_of(&mut app);
    let keys: Vec<&str> = rows.iter().map(|p| p.key.as_str()).collect();
    let at = |key: &str| keys.iter().position(|k| *k == key).unwrap_or_else(|| panic!("{key} in {keys:?}"));
    assert!(matches!(rows[at("paths")].kind, ParamKind::Custom(_)));
    assert_eq!(at("paths") + 1, at("centered"));
    assert_eq!(at("centered") + 1, at("mode"));
    assert_eq!(at("mode") + 1, at("section:Motion Effects"), "{keys:?}");
    for flat in FLAT {
        assert!(!keys.contains(&flat), "{flat} gave way to the path row: {keys:?}");
    }
    assert_eq!(rows[at("centered")].label.as_str(), "Centered Blur");
    assert!(matches!(rows[at("centered")].kind, ParamKind::Bool { default: true, .. }), "{:?}", rows[at("centered")].kind);
    let ParamKind::Choice { options, default, .. } = &rows[at("mode")].kind else { panic!("the flash mode is a menu") };
    let labels: Vec<&str> = options.iter().map(|(_, l)| l.as_str()).collect();
    assert_eq!(labels, ["Basic Blur", "Rear Sync Flash"]);
    assert_eq!(default.as_deref(), Some("basic"));
}

#[test]
fn the_paths_round_trip_through_the_fields() {
    let model = sample();
    let fields = fields_of(&model);
    assert_eq!(paths_of(&fields, BOUNDS), model);
    let Some(FieldValue::Json(Value::Array(list))) = fields.get("paths") else { panic!("paths are Json") };
    assert_eq!(list[0]["points"], json!([[0.125, 0.5], [0.75, 0.5]]));
    assert_eq!(list[0]["knots"][0], json!({"anchor": [0.125, 0.5], "out": [0.25, 0.125]}));
    assert_eq!(list[0]["endSpeeds"], json!([8.0, 40.0]));
    assert!(list[1].get("knots").is_none() && list[1].get("endSpeeds").is_none(), "a plain path stays plain: {}", list[1]);
    // A dialog without paths opens with one from the flat keys.
    let mut flat = DialogFields::new();
    flat.set("speed", FieldValue::Number(30.0));
    flat.set("startX", FieldValue::Number(0.25));
    let seeded = paths_of(&flat, BOUNDS);
    assert_eq!(seeded.paths.len(), 1);
    assert_eq!((seeded.paths[0].speed, seeded.paths[0].points[0].anchor, seeded.selected), (30.0, p(32.0, 32.0), Some(0)));
    // Hostile values are left out or clamped.
    let mut bad = DialogFields::new();
    bad.set("paths", FieldValue::Json(json!([7, {"points": [[0.5, "x"], [0.1, 0.1], [0.9, 0.9]], "speed": 1e9, "endSpeeds": [-4, 9e9]}])));
    let read = paths_of(&bad, BOUNDS);
    assert_eq!(read.paths.len(), 1);
    assert_eq!((read.paths[0].points.len(), read.paths[0].speed, read.paths[0].end_speeds), (2, MAX_SPEED, Some([0.0, MAX_SPEED])));
}

#[test]
fn the_row_writes_what_the_engine_takes() {
    let fields = fields_of(&sample());
    let params = crate::filter_dialog::command_params(PATH, &fields);
    let FilterParams::GalleryFx(fx) = photocraft_engine::filters::params_for(PATH, &params).unwrap() else { panic!("the extras build the wrapper: {params}") };
    let extras = fx.path.expect("path extras");
    assert_eq!(extras.paths[0].knots.len(), 2);
    assert_eq!(extras.paths[0].knots[0].handle_out, Some([0.25, 0.125]));
    assert_eq!(extras.paths[0].end_speeds, Some([8.0, 40.0]));
    assert_eq!(extras.paths[0].end_shapes, Some([[0.0, 1.0], [1.0, 1.0]]));
    let FilterParams::PathBlur { paths } = &fx.blur else { panic!() };
    assert_eq!((paths[1].points.clone(), paths[1].speed), (vec![[0.0, 0.0], [0.5, 0.25]], 12.0));
    // Straight paths with no extras are the plain Path Blur, as before.
    let mut plain = sample();
    plain.paths.remove(0);
    let params = crate::filter_dialog::command_params(PATH, &fields_of(&plain));
    assert!(matches!(photocraft_engine::filters::params_for(PATH, &params), Some(FilterParams::PathBlur { .. })), "{params}");
}

#[test]
fn the_proxy_halves_the_path_speeds_at_two() {
    let mut params = json!({"speed": 50.0, "paths": [{"speed": 40.0, "taper": 20.0, "endSpeeds": [10.0, 30.0]}, {"speed": 8.0}]});
    scale_for_proxy(PATH, &mut params, 2);
    assert_eq!(params["paths"][0]["speed"], 20.0);
    assert_eq!(params["paths"][0]["endSpeeds"], json!([5.0, 15.0]));
    assert_eq!(params["paths"][0]["taper"], 20.0, "taper is not pixels");
    assert_eq!(params["paths"][1]["speed"], 4.0);
    assert_eq!(params["speed"], 50.0, "the flat speed is the generic scaling's");
    let mut other = json!({"paths": [{"speed": 40.0}]});
    scale_for_proxy("filter.blurGallery.spinBlur", &mut other, 2);
    assert_eq!(other["paths"][0]["speed"], 40.0);
}

#[test]
fn editing_adds_points_curves_them_and_sets_end_speeds() {
    let mut m = BlurPaths { bounds: BOUNDS, paths: Vec::new(), selected: None, drawing: false, edit_shapes: false };
    assert_eq!(m.add_point(p(10.0, 10.0)), Some((0, 0)));
    assert!(m.drawing);
    assert_eq!(m.add_point(p(50.0, 10.0)), Some((0, 1)));
    // A handle drag from the new point mirrors the other handle.
    let start = m.clone();
    drag(&mut m, &start, Grab::Out { path: 0, point: 1 }, p(50.0, 10.0), p(60.0, 20.0), false);
    assert_eq!((m.paths[0].points[1].handle_out, m.paths[0].points[1].handle_in), (Some(p(60.0, 20.0)), Some(p(40.0, 0.0))));
    // ⌥ held: the handle moves alone.
    let start = m.clone();
    drag(&mut m, &start, Grab::In { path: 0, point: 1 }, p(40.0, 0.0), p(45.0, 0.0), true);
    assert_eq!((m.paths[0].points[1].handle_in, m.paths[0].points[1].handle_out), (Some(p(45.0, 0.0)), Some(p(60.0, 20.0))));
    // ⌥-click: corner, then smooth along the neighbours again.
    m.toggle_corner(0, 1);
    assert!(!m.paths[0].points[1].curves());
    m.toggle_corner(0, 0);
    assert_eq!((m.paths[0].points[0].handle_in, m.paths[0].points[0].handle_out), (None, Some(p(10.0 + 40.0 / 3.0, 10.0))));
    m.drawing = false;
    // The end arrow: the speed at that end is the drag's reach along the path.
    let start = m.clone();
    drag(&mut m, &start, Grab::Speed { path: 0, end: 1 }, p(60.0, 10.0), p(80.0, 13.0), false);
    assert_eq!(m.paths[0].end_speeds, Some([50.0, 30.0]));
    // A blur shape arrow.
    let start = m.clone();
    drag(&mut m, &start, Grab::Shape { path: 0, end: 0 }, p(0.0, 0.0), p(10.0, 30.0), false);
    let shapes = m.paths[0].end_shapes.unwrap();
    assert_eq!(shapes[0], [0.0, 20.0]);
    assert!((shapes[1][0] - 1.0).abs() < 1e-9 && shapes[1][1].abs() < 1e-9, "the other end keeps following the path: {shapes:?}");
    // Moving a path moves its points and handles; deleting it selects the next.
    let start = m.clone();
    drag(&mut m, &start, Grab::Line { path: 0 }, p(30.0, 10.0), p(31.0, 12.0), false);
    assert_eq!(m.paths[0].points[0].anchor, p(11.0, 12.0));
    assert!(m.delete_selected());
    assert_eq!((m.paths.len(), m.selected), (0, None));
    // The limits.
    for i in 0..MAX_PATHS {
        m.drawing = false;
        assert!(m.add_point(p(i as f64, 1.0)).is_some());
    }
    m.drawing = false;
    assert_eq!(m.add_point(p(1.0, 1.0)), None, "at most {MAX_PATHS} paths");
    m.drawing = true;
    for _ in 1..MAX_POINTS {
        assert!(m.add_point(p(3.0, 3.0)).is_some());
    }
    assert_eq!(m.add_point(p(3.0, 3.0)), None, "at most {MAX_POINTS} points");
    assert_eq!(m.add_point(p(f64::NAN, 3.0)), None);
}

#[test]
fn a_dialog_set_of_paths_reaches_the_command_on_ok() {
    let mut app = app(64, 48);
    let ctx = app.ctx().clone();
    let id = crate::filter_dialog::open(&mut app, PATH).unwrap();
    let paths = json!([{"points": [[0.1, 0.5], [0.9, 0.5]], "speed": 12, "taper": 0, "knots": [{"anchor": [0.1, 0.5], "out": [0.3, 0.1]}, {"anchor": [0.9, 0.5]}], "endSpeeds": [12, 3]}]);
    for (field, value) in [("paths", paths.clone()), ("centered", json!(false)), ("mode", json!("rearSyncFlash"))] {
        let (request, _reply) = crate::control::ControlRequest::new("ui.dialog.set", json!({"dialog": id, "field": field, "value": value}));
        let crate::control::Reply::Done(v) = crate::control::handle(&mut app, &ctx, &request) else { panic!("ui.dialog.set answers at once") };
        assert_eq!(v["ok"], true, "{field}: {v}");
    }
    let before = app.session.active().unwrap().history.past_len();
    crate::dialogs::confirm(&mut app, &ctx, id).unwrap();
    let t0 = Instant::now();
    loop {
        crate::jobs_ui::tick(&mut app, &ctx);
        if let Some((_, params)) = app.session.journal.last().filter(|(c, _)| c == PATH) {
            assert_eq!(params["paths"], paths, "{params}");
            assert_eq!((params["centered"].as_bool(), params["mode"].as_str()), (Some(false), Some("rearSyncFlash")));
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(60), "Path Blur never ran");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(app.session.active().unwrap().history.past_len(), before + 1, "one history step");
}

// --- Through the real canvas and dialog ------------------------------------------------------------------------

/// The canvas and the dialogs, as the window draws them, at 100 % with short steps so two clicks can be a double-click.
/// Document x `centre` shows in the middle of the window, so the points pressed (300 px left of it and more) are
/// left of the dialog.
fn harness(centre: f32) -> Harness<'static, Box<PhotocraftApp>> {
    let mut app = app(400, 300);
    app.sync_views();
    app.ui.extras.rulers = false;
    let mut h = Harness::builder().with_context(app.ctx().clone()).with_size(vec2(1400.0, 800.0)).with_step_dt(1.0 / 60.0).build_app(
        |ui, app: &mut PhotocraftApp| {
            let ctx = ui.ctx().clone();
            if !ctx.fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                return;
            }
            egui::CentralPanel::default().show(ui, |ui| crate::canvas::document_area(app, ui));
            crate::dialogs::run(app, ui);
        },
        app,
    );
    PhotocraftApp::setup_context(&h.ctx, crate::theme::AppTheme::pro());
    h.run_steps(4);
    let v = &mut h.state_mut().ui.views[0];
    v.zoom = 1.0;
    v.center = [centre, 150.0];
    v.clear_pending();
    h.run_steps(2);
    h
}

fn screen(h: &Harness<'static, Box<PhotocraftApp>>, x: f64, y: f64) -> Pos2 {
    crate::canvas::testing::to_screen(h.state(), [x, y])
}

fn click(h: &mut Harness<'static, Box<PhotocraftApp>>, x: f64, y: f64) {
    let at = screen(h, x, y);
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: at, button: Button::Primary, pressed, modifiers: egui::Modifiers::NONE });
        h.run_steps(1);
    }
}

fn dialog_paths(h: &Harness<'static, Box<PhotocraftApp>>) -> BlurPaths {
    let fields = h.state().framework.dialogs.get::<HostedParamDialog>().expect("the Path Blur dialog").fields().clone();
    paths_of(&fields, [0.0, 0.0, 400.0, 300.0])
}

#[test]
fn click_click_double_click_on_the_canvas_makes_a_two_point_path() {
    let mut h = harness(600.0);
    crate::filter_dialog::open(h.state_mut(), PATH).unwrap();
    h.run_steps(6);
    let seeded = dialog_paths(&h);
    assert_eq!(seeded.paths.len(), 1, "the dialog opens with one path");
    click(&mut h, 60.0, 60.0);
    click(&mut h, 140.0, 90.0);
    let drawn = dialog_paths(&h);
    assert_eq!(drawn.paths.len(), 2, "the first click starts a path: {drawn:?}");
    assert!(drawn.drawing);
    // Past the double-click time, then a double-click on the last point ends the path.
    h.run_steps(30);
    click(&mut h, 140.0, 90.0);
    click(&mut h, 140.0, 90.0);
    h.run_steps(2);
    let model = dialog_paths(&h);
    assert_eq!(model.paths.len(), 2, "{model:?}");
    let path = &model.paths[1];
    assert_eq!(path.points.len(), 2, "two points: {path:?}");
    let near = |a: Point, b: Point| a.distance(b) < 0.01;
    assert!(near(path.points[0].anchor, p(60.0, 60.0)) && near(path.points[1].anchor, p(140.0, 90.0)), "{path:?}");
    assert!(path.points.iter().all(|k| !k.curves()), "clicks make corners");
    assert!(!model.drawing, "the double-click ended the path");
    assert_eq!(model.selected, Some(1));
    // The dialog's field holds it as the command takes it.
    let fields = h.state().framework.dialogs.get::<HostedParamDialog>().unwrap().fields().clone();
    let params = crate::filter_dialog::command_params(PATH, &fields);
    let got: Vec<f64> =
        params["paths"][1]["points"].as_array().unwrap().iter().flat_map(|q| q.as_array().unwrap().iter().map(|v| v.as_f64().unwrap())).collect();
    for (g, w) in got.iter().zip([0.15, 0.2, 0.35, 0.3]) {
        assert!((g - w).abs() < 1e-4, "{got:?}");
    }
    // Nothing ran yet: the dialog is still open and the document untouched.
    assert!(h.state().session.journal.iter().all(|(c, _)| c != PATH));
}

fn press_drag_release(h: &mut Harness<'static, Box<PhotocraftApp>>, from: (f64, f64), to: (f64, f64)) {
    let at = screen(h, from.0, from.1);
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: at, button: Button::Primary, pressed: true, modifiers: egui::Modifiers::NONE });
    h.run_steps(1);
    for n in 1..=4 {
        let t = f64::from(n) / 4.0;
        h.event(egui::Event::PointerMoved(screen(h, from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)));
        h.run_steps(1);
    }
    let end = screen(h, to.0, to.1);
    h.event(egui::Event::PointerButton { pos: end, button: Button::Primary, pressed: false, modifiers: egui::Modifiers::NONE });
    h.run_steps(2);
}

#[test]
fn dragging_on_the_canvas_curves_a_new_point_and_sets_an_end_speed() {
    let mut h = harness(900.0);
    crate::filter_dialog::open(h.state_mut(), PATH).unwrap();
    h.run_steps(6);
    // The seeded path runs from (80, 150) to (320, 150) at speed 50: its end arrow's tip is at (370, 150).
    press_drag_release(&mut h, (370.0, 150.0), (390.0, 150.0));
    let model = dialog_paths(&h);
    assert_eq!(model.paths.len(), 1, "the arrow drag adds no path: {model:?}");
    let ends = model.paths[0].end_speeds.expect("the end speed was set");
    assert_eq!(ends[0], 50.0);
    assert!((ends[1] - 70.0).abs() <= 1.0, "{ends:?}");
    // A press on the image away from the path starts a new one; the drag from it pulls out the handles.
    press_drag_release(&mut h, (330.0, 60.0), (360.0, 60.0));
    let model = dialog_paths(&h);
    assert_eq!(model.paths.len(), 2, "{model:?}");
    let point = &model.paths[1].points[0];
    let near = |a: Option<Point>, b: Point| a.is_some_and(|a| a.distance(b) < 0.5);
    assert!(near(point.handle_out, p(360.0, 60.0)) && near(point.handle_in, p(300.0, 60.0)), "{point:?}");
    assert!(model.drawing && model.selected == Some(1));
    // The drags are dialog edits: no history step.
    assert_eq!(h.state().session.active().unwrap().history.past_len(), 0);
}

//! Pigment: the Blur Gallery pins edited through the real canvas and dialog (group BR1's review).
//!
//! The pins' overlay measures zero: shown with `.show(ui)` in a scope it got a zero rect, so a press on the image
//! never reached it and no pin could be added or dragged on the canvas.

use craft::imaging::ui::BlurKind;
use craft::ui::patterns::form_dialogs::HostedParamDialog;
use egui::{PointerButton as Button, Pos2, vec2};
use egui_kittest::Harness;
use serde_json::json;

use super::{COMMAND, IRIS, pins_of};
use crate::PhotocraftApp;
use crate::app::framework::BuildApp as _;

/// The canvas and the dialogs as the window draws them, at 100 %, with document x 600 in the middle of the window, so
/// the points pressed are left of the dialog.
fn harness() -> Harness<'static, Box<PhotocraftApp>> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 400, "height": 300})).unwrap();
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
    v.center = [600.0, 150.0];
    v.clear_pending();
    h.run_steps(2);
    h
}

fn screen(h: &Harness<'static, Box<PhotocraftApp>>, x: f64, y: f64) -> Pos2 {
    crate::canvas::testing::to_screen(h.state(), [x, y])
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

fn pins(h: &Harness<'static, Box<PhotocraftApp>>, kind: BlurKind) -> craft::imaging::ui::BlurPins {
    let fields = h.state().framework.dialogs.get::<HostedParamDialog>().expect("the Blur Gallery dialog").fields().clone();
    pins_of(&fields, kind, [0.0, 0.0, 400.0, 300.0])
}

#[test]
fn a_press_on_the_image_adds_a_field_blur_pin_and_a_drag_moves_it() {
    let mut h = harness();
    crate::filter_dialog::open(h.state_mut(), COMMAND).unwrap();
    h.run_steps(6);
    assert_eq!(pins(&h, BlurKind::Field).pins.len(), 1, "the dialog opens with one pin");
    // A press away from the pin adds one there; the drag from it moves the new pin.
    press_drag_release(&mut h, (60.0, 60.0), (80.0, 70.0));
    let got = pins(&h, BlurKind::Field);
    assert_eq!(got.pins.len(), 2, "a press on the image adds a pin: {got:?}");
    let p = &got.pins[1];
    assert!((p.x * 400.0 - 80.0).abs() < 1.0 && (p.y * 300.0 - 70.0).abs() < 1.0, "the drag moved the new pin: {p:?}");
    assert_eq!(got.selected, Some(1));
    assert_eq!(h.state().session.active().unwrap().history.past_len(), 0, "pin edits are dialog edits");
}

#[test]
fn the_iris_pin_drags_on_the_image() {
    let mut h = harness();
    crate::filter_dialog::open(h.state_mut(), IRIS).unwrap();
    h.run_steps(6);
    let start = pins(&h, BlurKind::Iris);
    assert_eq!(start.pins.len(), 1);
    let (x, y) = (start.pins[0].x * 400.0, start.pins[0].y * 300.0);
    press_drag_release(&mut h, (x, y), (x - 50.0, y + 20.0));
    let got = pins(&h, BlurKind::Iris);
    assert_eq!(got.pins.len(), 1, "{got:?}");
    let p = &got.pins[0];
    assert!((p.x * 400.0 - (x - 50.0)).abs() < 1.0 && (p.y * 300.0 - (y + 20.0)).abs() < 1.0, "the pin moved: {p:?}");
}

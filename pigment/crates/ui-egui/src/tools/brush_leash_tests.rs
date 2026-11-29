//! Pigment (B17): Preferences › Cursors › Brush Leash on the canvas.

use egui::{Color32, Modifiers};
use serde_json::json;

use super::{Look, SHOWN, look};
use crate::PhotocraftApp;
use crate::canvas::{ToolEvent, tool_event};
use crate::state::Tool;

#[test]
fn the_look_follows_the_preferences() {
    let theme = Color32::WHITE;
    assert_eq!(look(false, "#4080ff", theme), Look::Hidden);
    assert_eq!(look(true, "#4080ff", theme), Look::Own(Color32::from_rgb(0x40, 0x80, 0xff)));
    assert_eq!(look(true, "#ffffff", theme), Look::Theme, "the theme's own ink is the framework's line");
    assert_eq!(look(true, "not a colour", theme), Look::Theme);
}

/// A Brush stroke with strong smoothing, held mid-drag: the live stroke's brush end lags the pointer, so the canvas
/// shows the leash. Returns what the last pass drew.
fn smoothed_drag(app: &mut PhotocraftApp) -> Option<Look> {
    SHOWN.with(|s| s.set(None));
    tool_event(app, ToolEvent::Down { x: 20.0, y: 60.0, pressure: 1.0 }, Modifiers::NONE);
    for k in 1..=6 {
        tool_event(app, ToolEvent::Move { x: 20.0 + 25.0 * f64::from(k), y: 60.0, pressure: 1.0 }, Modifiers::NONE);
    }
    let shown = SHOWN.with(std::cell::Cell::get);
    tool_event(app, ToolEvent::Up { x: 170.0, y: 60.0 }, Modifiers::NONE);
    shown
}

fn app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 200, "height": 120})).unwrap();
    app.sync_views();
    app.ui.tool = Tool::Brush;
    crate::paint_mouse::sync_tool_brush(&mut app);
    app.run("tools.setBrush", json!({"brush": {"size": 10.0, "smoothing": {"enabled": true, "amount": 0.9, "pulledString": false, "catchUp": false}}}))
        .unwrap();
    app
}

#[test]
fn the_leash_shows_in_its_colour_and_not_when_off() {
    let mut app = app();
    // The default: the JavaScript Pigment's blue, drawn by Pigment.
    assert_eq!(smoothed_drag(&mut app), Some(Look::Own(Color32::from_rgb(0x40, 0x80, 0xff))));
    app.run("prefs.set", json!({"path": "cursors.brushLeashColor", "value": "#ff8800"})).unwrap();
    assert_eq!(smoothed_drag(&mut app), Some(Look::Own(Color32::from_rgb(0xff, 0x88, 0x00))), "the colour is applied");
    app.run("prefs.set", json!({"path": "cursors.showBrushLeash", "value": false})).unwrap();
    assert_eq!(smoothed_drag(&mut app), Some(Look::Hidden), "off: nothing is drawn");
}

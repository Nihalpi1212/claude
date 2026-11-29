//! Pigment: smart guide spacing (PORTS-B B9).

use super::*;
use crate::canvas::{ToolEvent, tool_event};
use crate::state::Tool;
use serde_json::json;

const A: [f64; 4] = [0.0, 0.0, 10.0, 10.0];
const B: [f64; 4] = [30.0, 0.0, 40.0, 10.0];

#[test]
fn a_box_after_two_snaps_to_their_gap_with_two_marks() {
    // 0–10 and 30–40 are 20 apart: a 10-wide box near 55 goes to 60–70.
    let (dx, dy, marks) = spacing([55.0, 0.0, 65.0, 10.0], &[A, B], 8.0);
    assert_eq!(dx, Some(5.0));
    assert_eq!(dy, None);
    assert_eq!(marks.len(), 2, "{marks:?}");
    assert!(marks.iter().all(|m| m.along == Axis::X && m.gap.1 - m.gap.0 == 20.0), "{marks:?}");
    assert_eq!(marks[0].gap, (10.0, 30.0));
    assert_eq!(marks[1].gap, (40.0, 60.0));
    assert_eq!(marks[1].at, 5.0, "the moved box's middle");
    // Before the pair too: a box near -25 goes to -30..-20.
    assert_eq!(spacing([-25.0, 0.0, -15.0, 10.0], &[A, B], 8.0).0, Some(-5.0));
    // Out of reach: nothing.
    assert_eq!(spacing([75.0, 0.0, 85.0, 10.0], &[A, B], 8.0), (None, None, Vec::new()));
}

#[test]
fn no_spacing_when_the_boxes_do_not_overlap_across() {
    let (dx, dy, marks) = spacing([55.0, 50.0, 65.0, 60.0], &[A, B], 8.0);
    assert_eq!((dx, dy), (None, None));
    assert!(marks.is_empty());
    // Touching across does not count either.
    assert_eq!(spacing([55.0, 10.0, 65.0, 20.0], &[A, B], 8.0).0, None);
}

#[test]
fn a_box_centres_between_two_with_equal_gaps() {
    // 0–10 and 50–60: a 20-wide box at 22–42 centres to 20–40, 10 px each side.
    let (dx, _, marks) = spacing([22.0, 0.0, 42.0, 10.0], &[A, [50.0, 0.0, 60.0, 10.0]], 8.0);
    assert_eq!(dx, Some(-2.0));
    assert_eq!(marks.iter().map(|m| m.gap).collect::<Vec<_>>(), vec![(10.0, 20.0), (40.0, 50.0)]);
}

#[test]
fn a_box_spanning_the_row_does_not_hide_the_pair() {
    // A full-width box (an artboard, a full-canvas layer) sorted between the pair.
    let wide = [0.0, -100.0, 400.0, 300.0];
    assert_eq!(spacing([55.0, 0.0, 65.0, 10.0], &[wide, A, B], 8.0).0, Some(5.0));
}

#[test]
fn columns_space_vertically_and_bad_boxes_are_ignored() {
    let (a, b) = ([0.0, 0.0, 10.0, 10.0], [0.0, 30.0, 10.0, 40.0]);
    let nan = [f64::NAN, 0.0, 10.0, 10.0];
    let (dx, dy, marks) = spacing([0.0, 57.0, 10.0, 67.0], &[a, b, nan, [5.0, 5.0, 5.0, 9.0]], 8.0);
    assert_eq!((dx, dy), (None, Some(3.0)));
    assert!(marks.iter().all(|m| m.along == Axis::Y), "{marks:?}");
    assert_eq!(spacing([0.0, 0.0, 1.0, 1.0], &[], 8.0), (None, None, Vec::new()));
}

/// A 400×300 document with `left` at x 20–60 and `right` at x 100–140 (both y 200–240), and the selected 30×40
/// `mover` at (300..330, 40..80), at 100% zoom, the Move tool current.
fn app_with_row() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 400, "height": 300})).unwrap();
    app.sync_views();
    app.ui.views[0].zoom = 1.0;
    app.ui.views[0].clear_pending();
    for (name, x, y, w, h) in [("left", 20, 200, 40, 40), ("right", 100, 200, 40, 40), ("mover", 300, 40, 30, 40)] {
        app.run("layer.new.layer", json!({"name": name})).unwrap();
        app.run("select.rect", json!({"x": x, "y": y, "width": w, "height": h})).unwrap();
        app.run("edit.fill", json!({"color": "#ff0000"})).unwrap();
    }
    app.run("select.deselect", json!({})).unwrap();
    app.ui.tool = Tool::Move;
    app.ui.tool_options.move_auto_select = false;
    app.ui.view.extras = true;
    app.ui.view.show.smart_guides = true;
    app
}

fn mover_x0(app: &PhotocraftApp) -> i32 {
    let st = app.session.active().unwrap();
    st.doc.layers.iter().find(|l| l.name == "mover").unwrap().surface().unwrap().content_bounds().x0
}

/// Presses on the mover, drags by `by` and returns the overlay while the button is down; then releases.
fn drag(app: &mut PhotocraftApp, by: [f64; 2]) -> Option<(Vec<SmartLine>, Vec<Measure>)> {
    let m = egui::Modifiers::NONE;
    let (x, y) = (315.0 + by[0], 60.0 + by[1]);
    tool_event(app, ToolEvent::Down { x: 315.0, y: 60.0, pressure: 1.0 }, m);
    tool_event(app, ToolEvent::Move { x, y, pressure: 1.0 }, m);
    let overlay = overlay(app, Mods::default());
    tool_event(app, ToolEvent::Up { x, y }, m);
    overlay
}

fn labels(o: &Option<(Vec<SmartLine>, Vec<Measure>)>) -> Vec<String> {
    o.as_ref().map(|(_, m)| m.iter().filter_map(|m| m.label.clone()).collect()).unwrap_or_default()
}

#[test]
fn the_move_tool_snaps_to_equal_spacing_and_labels_the_gaps() {
    let mut app = app_with_row();
    let steps = app.session.active().unwrap().history.past_len();
    // The mover's left edge lands at 177, 3 px short of 140 + 40; its right edge is 7 px from the canvas centre.
    let overlay = drag(&mut app, [-123.0, 160.0]);
    let (_, measures) = overlay.as_ref().unwrap();
    let gaps: Vec<_> = measures.iter().filter(|m| (m.a.y - m.b.y).abs() < 1e-9).map(|m| (m.a.x, m.b.x)).collect();
    assert_eq!(gaps, vec![(60.0, 100.0), (140.0, 180.0)], "{measures:?}");
    let l = labels(&overlay);
    assert_eq!(l.iter().filter(|s| s.as_str() == "40 px").count(), 2, "equal gaps carry equal labels: {l:?}");
    assert_eq!(mover_x0(&app), 180, "snapped to the equal gap, not the canvas centre");
    // One history step, as any move.
    assert_eq!(app.session.active().unwrap().history.past_len(), steps + 1);
}

#[test]
fn no_spacing_marks_labels_or_snap_with_smart_guides_or_extras_off() {
    for extras in [true, false] {
        let mut app = app_with_row();
        // Smart Guides off with Extras on, then Extras off with Smart Guides on.
        app.ui.view.extras = extras;
        app.ui.view.show.smart_guides = !extras;
        let overlay = drag(&mut app, [-123.0, 160.0]);
        assert!(overlay.is_none(), "extras {extras}");
        assert_eq!(mover_x0(&app), 170, "extras {extras}: the alignment snap only");
    }
    // Snap To Layers off: no spacing snap and no marks (the right edge snaps to the canvas centre, a document bound),
    // the distances still show.
    let mut app = app_with_row();
    app.ui.view.snap_to.layers = false;
    let overlay = drag(&mut app, [-123.0, 160.0]);
    assert_eq!(mover_x0(&app), 170);
    assert!(!labels(&overlay).iter().any(|s| s == "40 px"), "{:?}", labels(&overlay));
    assert!(labels(&overlay).contains(&"30 px".to_string()), "to the nearest layer, 140..170: {:?}", labels(&overlay));
}

#[test]
fn a_move_drag_labels_the_distance_to_the_nearest_layer() {
    let mut app = app_with_row();
    // The mover's left edge 12 px right of `right` (140), level with it.
    let overlay = drag(&mut app, [-148.0, 160.0]);
    assert_eq!(mover_x0(&app), 152);
    let (_, measures) = overlay.as_ref().unwrap();
    let across: Vec<_> = measures.iter().filter(|m| (m.a.y - m.b.y).abs() < 1e-9).collect();
    assert_eq!(across.len(), 1, "{measures:?}");
    assert_eq!((across[0].a.x, across[0].b.x, across[0].label.as_deref()), (140.0, 152.0, Some("12 px")));
    // Nothing above or below it: the distances to the canvas's top and bottom.
    let down: Vec<_> = measures.iter().filter(|m| (m.a.x - m.b.x).abs() < 1e-9).filter_map(|m| m.label.clone()).collect();
    assert_eq!(down, vec!["200 px".to_string(), "60 px".to_string()]);
    // No drag, no overlay.
    assert!(overlay_now(&mut app).is_none());
}

fn overlay_now(app: &mut PhotocraftApp) -> Option<(Vec<SmartLine>, Vec<Measure>)> {
    overlay(app, Mods::default())
}

#[test]
fn alignment_snapping_without_a_spacing_position_is_unchanged() {
    let mut app = app_with_row();
    // The left edge 3 px from the canvas centre, in no row with other layers: it snaps there as before.
    drag(&mut app, [-97.0, 0.0]);
    let st = app.session.active().unwrap();
    let b = st.doc.layers.iter().find(|l| l.name == "mover").unwrap().surface().unwrap().content_bounds();
    assert_eq!((b.x0, b.y0), (200, 40), "the mover's left edge on the canvas centre");
}

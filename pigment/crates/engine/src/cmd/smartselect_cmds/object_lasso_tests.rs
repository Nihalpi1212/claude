//! Pigment (B16): Object Selection's Lasso mode and Object Subtract (`select.object`'s `"lasso"`
//! and `"objectSubtract"`).

use super::*;
use photocraft_algo::segment::Rng;

const W: i32 = 200;
const H: i32 = 160;

/// The disc: centre (100, 80), radius 45.
fn in_disc(x: i32, y: i32) -> bool {
    let (dx, dy) = (x as f32 + 0.5 - 100.0, y as f32 + 0.5 - 80.0);
    dx * dx + dy * dy <= 45.0 * 45.0
}

/// A second object of the disc's colours in the top-left corner of [`ring`]'s bounding box,
/// outside the outline itself.
fn in_blob(x: i32, y: i32) -> bool {
    (42..58).contains(&x) && (22..38).contains(&y)
}

/// A textured red disc and the corner blob on a noisy blue background, at `depth`.
fn scene(depth: u32) -> Session {
    let mut rng = Rng::new(7);
    let nz: Vec<f32> = (0..W * H).map(|_| rng.normal()).collect();
    let mut s = Session::new();
    s.execute("file.new", json!({"width": W, "height": H, "depth": depth})).unwrap();
    s.edit("paint", |doc, _| {
        let bg = doc.layers[0].surface_mut().unwrap();
        let n = bg.channels();
        let mut data = Vec::with_capacity((W * H) as usize * n);
        for y in 0..H {
            for x in 0..W {
                let e = 0.05 * nz[(y * W + x) as usize];
                let c = if in_disc(x, y) || in_blob(x, y) {
                    let t = ((x + y) as f32 * 0.35).sin() * 0.5 + 0.5;
                    [0.85 + 0.05 * t + e, 0.2 + 0.3 * t + e, 0.15 + e]
                } else {
                    [0.25 + e, 0.45 + e, 0.7 + e]
                };
                data.extend_from_slice(&c.map(|v| v.clamp(0.0, 1.0))[..n.min(3)]);
                if n == 4 {
                    data.push(1.0);
                }
            }
        }
        bg.write_region(Rect::new(0, 0, W, H), &data);
        Ok(())
    })
    .unwrap();
    s
}

/// An octagon of radius 60 around the disc, as a lasso drag would draw it.
fn ring() -> Value {
    let pts: Vec<Value> = (0..8)
        .map(|k| {
            let a = (k as f64 + 0.5) * std::f64::consts::TAU / 8.0;
            json!([100.0 + 60.0 * a.cos(), 80.0 + 60.0 * a.sin()])
        })
        .collect();
    Value::Array(pts)
}

fn cov(s: &Session, x: i32, y: i32) -> f32 {
    s.active().unwrap().doc.selection.as_ref().map_or(0.0, |m| m.sample_channel(x, y, 0))
}

fn sel_bytes(s: &Session) -> Vec<u8> {
    (0..H).flat_map(|y| (0..W).map(move |x| (cov(s, x, y) * 255.0).round() as u8)).collect()
}

fn iou(s: &Session, inside: impl Fn(i32, i32) -> bool) -> f32 {
    let (mut i, mut u) = (0usize, 0usize);
    for y in 0..H {
        for x in 0..W {
            let (a, b) = (cov(s, x, y) >= 0.5, inside(x, y));
            i += (a && b) as usize;
            u += (a || b) as usize;
        }
    }
    i as f32 / u.max(1) as f32
}

fn past(s: &Session) -> usize {
    s.active().unwrap().history.past_len()
}

#[test]
fn a_lasso_around_the_disc_selects_the_disc_and_not_the_corner_blob() {
    for depth in [8, 16, 32] {
        let mut s = scene(depth);
        let before = past(&s);
        let r = s.execute("select.object", json!({"lasso": ring()})).unwrap();
        assert_eq!(r["changed"], true, "depth {depth}");
        let v = iou(&s, in_disc);
        assert!(v > 0.9, "depth {depth}: IoU {v}");
        assert_eq!(cov(&s, 50, 30), 0.0, "depth {depth}: the blob outside the outline stays out");
        assert_eq!(past(&s), before + 1, "depth {depth}: one history step");
        assert_eq!(s.active().unwrap().history.undo_label(), Some("Object Selection"));
    }
}

#[test]
fn a_lasso_shaped_like_the_rectangle_gives_the_rectangle_modes_bytes() {
    let mut by_rect = scene(8);
    by_rect.execute("select.object", json!({"rect": [40, 20, 120, 120]})).unwrap();
    let mut by_lasso = scene(8);
    by_lasso.execute("select.object", json!({"lasso": [[40, 20], [160, 20], [160, 140], [40, 140]]})).unwrap();
    assert_eq!(sel_bytes(&by_rect), sel_bytes(&by_lasso));
}

#[test]
fn object_subtract_off_removes_exactly_the_drawn_lasso() {
    let mut s = scene(8);
    s.execute("select.all", json!({})).unwrap();
    let before = past(&s);
    let r = s.execute("select.object", json!({"lasso": ring(), "mode": "subtract", "objectSubtract": false})).unwrap();
    assert_eq!(r["changed"], true);
    assert_eq!(past(&s), before + 1);
    assert_eq!(s.active().unwrap().history.undo_label(), Some("Object Selection"));
    // The Lasso tool's subtract of the same outline.
    let mut lasso = scene(8);
    lasso.execute("select.all", json!({})).unwrap();
    lasso.execute("select.lasso", json!({"points": ring(), "mode": "subtract"})).unwrap();
    assert_eq!(sel_bytes(&s), sel_bytes(&lasso));
    // Inside the outline but off the disc is gone too: no object was searched for.
    assert_eq!(cov(&s, 100, 27), 0.0);
    assert_eq!(cov(&s, 50, 30), 1.0);
}

#[test]
fn object_subtract_off_removes_exactly_the_drawn_rectangle() {
    let mut s = scene(8);
    s.execute("select.all", json!({})).unwrap();
    s.execute("select.object", json!({"rect": [40, 20, 120, 120], "mode": "subtract", "objectSubtract": false})).unwrap();
    for y in 0..H {
        for x in 0..W {
            let gone = (40..160).contains(&x) && (20..140).contains(&y);
            assert_eq!(cov(&s, x, y), if gone { 0.0 } else { 1.0 }, "({x}, {y})");
        }
    }
}

#[test]
fn object_subtract_on_removes_the_found_object() {
    for drawn in [json!({"lasso": ring()}), json!({"rect": [40, 20, 120, 120]})] {
        let mut on = scene(8);
        on.execute("select.all", json!({})).unwrap();
        let mut p = drawn.clone();
        p["mode"] = json!("subtract");
        on.execute("select.object", p.clone()).unwrap();
        // The disc left the selection; the background inside the outline did not.
        let left = (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).filter(|&(x, y)| in_disc(x, y) && cov(&on, x, y) >= 0.5).count();
        assert!(left < 200, "{drawn}: {left} disc pixels still selected");
        assert!(cov(&on, 100, 27) > 0.9, "{drawn}");
        // `objectSubtract: true` is the default.
        let mut explicit = scene(8);
        explicit.execute("select.all", json!({})).unwrap();
        p["objectSubtract"] = json!(true);
        explicit.execute("select.object", p).unwrap();
        assert_eq!(sel_bytes(&on), sel_bytes(&explicit), "{drawn}");
    }
}

#[test]
fn object_subtract_is_ignored_outside_subtract_and_for_a_point() {
    for m in ["replace", "add", "intersect"] {
        let run = |extra: Option<bool>| {
            let mut s = scene(8);
            s.execute("select.all", json!({})).unwrap();
            let mut p = json!({"rect": [40, 20, 120, 120], "mode": m});
            if let Some(v) = extra {
                p["objectSubtract"] = json!(v);
            }
            s.execute("select.object", p).unwrap();
            sel_bytes(&s)
        };
        assert_eq!(run(None), run(Some(false)), "mode {m}");
    }
    // The Object Finder's click has no drawn region: it subtracts the object under the point.
    let mut s = scene(8);
    s.execute("select.all", json!({})).unwrap();
    s.execute("select.object", json!({"point": [100, 80], "mode": "subtract", "objectSubtract": false})).unwrap();
    assert!(cov(&s, 100, 80) < 0.5);
    assert!(cov(&s, 5, 5) > 0.9);
}

#[test]
fn hard_edge_shapes_the_lassos_object() {
    let run = |hard: Option<bool>| {
        let mut s = scene(8);
        let mut p = json!({"lasso": ring()});
        if let Some(hard) = hard {
            p["hardEdge"] = json!(hard);
        }
        s.execute("select.object", p).unwrap();
        sel_bytes(&s)
    };
    let (default, on, off) = (run(None), run(Some(true)), run(Some(false)));
    assert_eq!(default, on, "Hard Edge is on by default");
    assert_ne!(on, off, "Hard Edge off changes the rim");
    let total = |m: &[u8]| m.iter().map(|v| u64::from(*v)).sum::<u64>();
    assert!(total(&off) > total(&on), "the soft rim reaches further out");
}

#[test]
fn a_plain_subtract_off_the_canvas_changes_nothing() {
    let mut s = scene(8);
    s.execute("select.all", json!({})).unwrap();
    let before = past(&s);
    let r = s.execute("select.object", json!({"lasso": [[-50, -50], [-10, -50], [-30, -10]], "mode": "subtract", "objectSubtract": false})).unwrap();
    assert_eq!(r["changed"], false);
    assert_eq!(r["selected"], true);
    assert_eq!(past(&s), before);
    // The object search off the canvas says there is nothing to sample, as a rectangle does.
    assert!(s.execute("select.object", json!({"lasso": [[-50, -50], [-10, -50], [-30, -10]]})).is_err());
    assert_eq!(past(&s), before);
}

#[test]
fn bad_lassos_and_object_subtract_values_are_refused() {
    let many: Vec<Value> = (0..=select_mask_edits::MAX_EDIT_POINTS).map(|k| json!([k % 100, k % 77])).collect();
    let bad_params = [
        json!({"lasso": [[1, 1], [20, 20]]}),
        json!({"lasso": []}),
        json!({"lasso": null}),
        json!({"lasso": "1,1 20,1 10,20"}),
        json!({"lasso": [[1, 1], [20, 1], [10]]}),
        json!({"lasso": [[1, 1], [20, 1], [10, 20, 3]]}),
        json!({"lasso": [[1, 1], [20, 1], ["10", 20]]}),
        json!({"lasso": [[1, 1], [20, 1], [10, 1e8]]}),
        json!({"lasso": [[1, 1], [20, 1], [10, 20]], "rect": [0, 0, 10, 10]}),
        json!({"lasso": [[1, 1], [20, 1], [10, 20]], "point": [5, 5]}),
        json!({"lasso": many}),
        json!({"rect": [0, 0, 10, 10], "mode": "subtract", "objectSubtract": "false"}),
        json!({"rect": [0, 0, 10, 10], "objectSubtract": 0}),
        json!({"point": [5, 5], "objectSubtract": null}),
    ];
    for p in bad_params {
        let mut s = scene(8);
        let before = past(&s);
        assert!(matches!(s.execute("select.object", p.clone()), Err(EngineError::BadParams { .. })), "{}", p.to_string().chars().take(120).collect::<String>());
        assert_eq!(past(&s), before);
    }
}

#[test]
fn inside_matches_the_lassos_unsmoothed_coverage() {
    // A self-crossing star: even-odd, as the Lasso fills it.
    let star: Vec<(f32, f32)> = (0..5)
        .map(|k| {
            let a = (k * 2) as f32 * std::f32::consts::TAU / 5.0 - std::f32::consts::FRAC_PI_2;
            (50.3 + 40.0 * a.cos(), 48.7 + 40.0 * a.sin())
        })
        .collect();
    let area = Rect::new(0, 0, 100, 100);
    let hard = photocraft_algo::selection::polygon(&star, area, false);
    let inside = object_lasso::Inside::new(&star);
    let mut on = 0;
    for y in 0..100 {
        for x in 0..100 {
            let want = hard[(y * 100 + x) as usize] >= 0.5;
            assert_eq!(inside.contains(x, y), want, "({x}, {y})");
            on += want as usize;
        }
    }
    assert!(on > 1000);
    assert!(!inside.contains(50, 50), "the star's middle is a hole (even-odd)");
}

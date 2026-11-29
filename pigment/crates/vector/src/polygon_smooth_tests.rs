//! Pigment (B15): Smooth Corners and Smooth Star Indents round a polygon's or a star's vertices as
//! far as their edges allow (the JavaScript Pigment's polygons, Photoshop's Polygon tool gear).

use super::*;

const RECT: [f64; 4] = [400.0, 300.0, 200.0, 100.0];

fn polygon_of(sides: u32, star_ratio: f64, corner_radius: f64, smooth_corners: bool, smooth_indents: bool) -> Path {
    let [x, y, w, h] = RECT;
    live_path(&LiveShape::Polygon { rect: [x, y, w, h], sides, star_ratio, corner_radius, smooth_corners, smooth_indents })
}

fn has_handles(k: &Knot) -> bool {
    k.in_ctrl != k.anchor || k.out_ctrl != k.anchor
}

fn sharp(sides: u32, star_ratio: f64) -> Vec<[f64; 2]> {
    let [x, y, w, h] = RECT;
    polygon(x, y, w, h, sides, star_ratio).subpaths[0].knots.iter().map(|k| [k.anchor.x, k.anchor.y]).collect()
}

fn mid(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

fn near(a: [f64; 2], b: Point) -> bool {
    (a[0] - b.x).abs() < 1e-9 && (a[1] - b.y).abs() < 1e-9
}

#[test]
fn smooth_star_indents_round_the_inner_points_and_leave_the_outer_ones_sharp() {
    let knots = &polygon_of(5, 0.5, 0.0, false, true).subpaths[0].knots;
    assert_eq!(knots.len(), 15);
    let v = sharp(5, 0.5);
    // Each outer point stays a corner exactly where the sharp star has it; each inner point
    // becomes an arc (two anchors with handles) rounded as far as its edges allow: its ends half
    // the shorter edge away from the point.
    for (n, chunk) in knots.chunks(3).enumerate() {
        let [outer, from, to] = chunk else { panic!("15 knots in threes") };
        assert!(!has_handles(outer), "outer point {n} is a corner");
        assert!(near(v[2 * n], outer.anchor), "outer point {n} stays put");
        assert!(has_handles(from) && has_handles(to), "inner point {n} is rounded");
        assert_ne!(from.in_ctrl, from.out_ctrl, "a curve knot, not a corner");
        let (prev, inner, next) = (v[2 * n], v[2 * n + 1], v[(2 * n + 2) % 10]);
        let f = fillet(prev, inner, next, f64::INFINITY).expect("a rounding");
        assert!(near(f.from, from.anchor) && near(f.to, to.anchor), "inner point {n}");
        let d = |a: [f64; 2], b: Point| (a[0] - b.x).hypot(a[1] - b.y);
        let half = (d(prev, Point::new(inner[0], inner[1]))).min(d(next, Point::new(inner[0], inner[1]))) / 2.0;
        assert!((d(inner, from.anchor) - half).abs() < 1e-9 && (d(inner, to.anchor) - half).abs() < 1e-9, "inner point {n}: half the shorter edge");
    }
    // On a square box the edges are equal, so the arcs meet the edges' midpoints.
    let square = live_path(&LiveShape::Polygon {
        rect: [0.0, 0.0, 100.0, 100.0],
        sides: 5,
        star_ratio: 0.5,
        corner_radius: 0.0,
        smooth_corners: false,
        smooth_indents: true,
    });
    let [x, y, w, h] = [0.0, 0.0, 100.0, 100.0];
    let sv: Vec<[f64; 2]> = polygon(x, y, w, h, 5, 0.5).subpaths[0].knots.iter().map(|k| [k.anchor.x, k.anchor.y]).collect();
    for n in 0..5 {
        assert!(near(mid(sv[2 * n], sv[2 * n + 1]), square.subpaths[0].knots[3 * n + 1].anchor), "square star, inner point {n}");
    }
}

#[test]
fn smooth_corners_round_every_vertex_of_a_plain_polygon_as_far_as_the_edges_allow() {
    // A regular hexagon (a square box): each corner's arc reaches the middle of both its edges, so
    // neighbouring arcs meet there and join into one smooth knot per edge, as the JavaScript
    // Pigment drew it.
    let square = |r: f64, sc: bool, si: bool| {
        live_path(&LiveShape::Polygon { rect: [0.0, 0.0, 200.0, 200.0], sides: 6, star_ratio: 1.0, corner_radius: r, smooth_corners: sc, smooth_indents: si })
    };
    let p = square(0.0, true, false);
    let knots = &p.subpaths[0].knots;
    assert_eq!(knots.len(), 6);
    let v: Vec<[f64; 2]> = polygon(0.0, 0.0, 200.0, 200.0, 6, 1.0).subpaths[0].knots.iter().map(|k| [k.anchor.x, k.anchor.y]).collect();
    for (i, k) in knots.iter().enumerate() {
        assert!(k.smooth && has_handles(k), "knot {i} is a smooth curve knot");
        // Knot i joins vertex i-1's arc to vertex i's, on the middle of the edge between them.
        let (a, b) = (v[(i + 5) % 6], v[i]);
        assert!(near(mid(a, b), k.anchor), "knot {i} sits on the middle of its edge");
        // Its handles run along the edge, on either side.
        let cross = |q: Point| (b[0] - a[0]) * (q.y - a[1]) - (b[1] - a[1]) * (q.x - a[0]);
        assert!(cross(k.in_ctrl).abs() < 1e-6 && cross(k.out_ctrl).abs() < 1e-6, "knot {i}: handles along the edge");
    }
    // Smooth Corners overrides the corner radius.
    assert_eq!(square(5.0, true, false), p);
    // Smooth Star Indents alone changes nothing on a plain polygon (it has no indents).
    assert_eq!(polygon_of(6, 1.0, 5.0, false, true), polygon_of(6, 1.0, 5.0, false, false));
    // In a wide box the edges differ: every corner is still rounded as far as its shorter edge
    // allows, and arcs join only where they meet.
    let wide = polygon_of(6, 1.0, 0.0, true, false);
    let sharp = sharp(6, 1.0);
    let ends: Vec<[f64; 2]> = (0..6)
        .flat_map(|i| {
            let f = fillet(sharp[(i + 5) % 6], sharp[i], sharp[(i + 1) % 6], f64::INFINITY).expect("a rounding");
            [f.from, f.to]
        })
        .collect();
    let anchors = &wide.subpaths[0].knots;
    assert!(anchors.iter().all(|k| ends.iter().any(|e| near(*e, k.anchor))), "every anchor is an arc's end");
    assert!(ends.iter().all(|e| anchors.iter().any(|k| near(*e, k.anchor))), "every arc's end is an anchor");
    assert!(anchors.iter().all(has_handles));
}

#[test]
fn smooth_corners_on_a_star_round_its_outer_points_and_both_round_everything() {
    let outer = polygon_of(5, 0.5, 3.0, true, false);
    let knots = &outer.subpaths[0].knots;
    assert_eq!(knots.len(), 15);
    for chunk in knots.chunks(3) {
        assert!(has_handles(&chunk[0]) && has_handles(&chunk[1]) && !has_handles(&chunk[2]));
    }
    // Both on a star in a square box: a wavy outline of ten smooth knots, one per edge.
    let both = live_path(&LiveShape::Polygon {
        rect: [0.0, 0.0, 100.0, 100.0],
        sides: 5,
        star_ratio: 0.5,
        corner_radius: 0.0,
        smooth_corners: true,
        smooth_indents: true,
    });
    assert_eq!(both.subpaths[0].knots.len(), 10);
    assert!(both.subpaths[0].knots.iter().all(|k| k.smooth && has_handles(k)));
    // A star with a corner radius and smooth indents: radius on the outer points, smooth inner
    // ones; the arcs don't meet, so each keeps its two anchors.
    let mixed = polygon_of(5, 0.5, 4.0, false, true);
    assert_eq!(mixed.subpaths[0].knots.len(), 20);
    let v = sharp(5, 0.5);
    let f = fillet(v[9], v[0], v[1], 4.0).unwrap();
    assert!(near(f.from, mixed.subpaths[0].knots[0].anchor), "the first outer point takes the 4 px radius");
}

#[test]
fn without_the_flags_the_geometry_is_upstreams() {
    for (sides, ratio, radius) in [(5, 0.5, 0.0), (5, 0.5, 10.0), (7, 1.0, 6.0), (3, 1.0, 0.0)] {
        let [x, y, w, h] = RECT;
        let upstream = round_corners_where(polygon(x, y, w, h, sides, ratio), radius, |i| polygon_rounds_vertex(ratio, i));
        assert_eq!(polygon_of(sides, ratio, radius, false, false), upstream, "{sides}/{ratio}/{radius}");
    }
}

#[test]
fn round_corners_by_matches_round_corners_where_and_takes_a_radius_per_vertex() {
    let [x, y, w, h] = RECT;
    let tri = triangle(x, y, w, h);
    assert_eq!(round_corners_by(tri.clone(), |_| 8.0), round_corners(tri.clone(), 8.0));
    assert_eq!(round_corners_by(tri.clone(), |_| 0.0), tri);
    let one = round_corners_by(tri.clone(), |i| if i == 1 { 8.0 } else { 0.0 });
    assert_eq!(one, round_corners_where(tri.clone(), 8.0, |i| i == 1));
    // Hostile radii never panic and leave the vertex sharp.
    for r in [f64::NAN, -1.0, f64::NEG_INFINITY] {
        assert_eq!(round_corners_by(tri.clone(), |_| r), tri, "{r}");
    }
}

#[test]
fn the_vertex_radius_rule() {
    // Outer (even) points of a star, every point of a polygon.
    assert_eq!(polygon_vertex_radius(0.5, 0, 3.0, false, false), 3.0);
    assert_eq!(polygon_vertex_radius(0.5, 0, 3.0, true, false), f64::INFINITY);
    assert_eq!(polygon_vertex_radius(0.5, 1, 3.0, false, false), 0.0);
    assert_eq!(polygon_vertex_radius(0.5, 1, 3.0, true, false), 0.0);
    assert_eq!(polygon_vertex_radius(0.5, 1, 3.0, false, true), f64::INFINITY);
    assert_eq!(polygon_vertex_radius(1.0, 1, 3.0, false, true), 3.0, "a plain polygon has no indents");
}

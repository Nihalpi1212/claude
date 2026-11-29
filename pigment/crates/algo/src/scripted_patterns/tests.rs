use super::*;

fn area(w: u32, h: u32) -> Rect {
    Rect::from_xywh(0, 0, w, h)
}

fn opts(script: Script) -> ScriptOptions {
    ScriptOptions::new(script)
}

fn place(o: &ScriptOptions, a: Rect, tile: usize) -> Vec<Placement> {
    placements(o, a, tile, tile, &[]).unwrap_or_else(unreachable_err)
}

#[allow(clippy::panic)]
fn unreachable_err(e: Error) -> Vec<Placement> {
    panic!("placements failed: {e}")
}

/// Brick Fill without an offset is a plain grid: 100 copies of a 10 px tile over 100 × 100.
#[test]
fn brick_fill_without_offset_is_a_grid_of_100() {
    let o = ScriptOptions { offset: 0.0, ..opts(Script::BrickFill) };
    let p = place(&o, area(100, 100), 10);
    assert_eq!(p.len(), 100);
    for (i, c) in p.iter().enumerate() {
        assert_eq!((c.x, c.y), (5.0 + 10.0 * (i % 10) as f64, 5.0 + 10.0 * (i / 10) as f64));
        assert_eq!((c.angle, c.scale, c.flip_x, c.flip_y, c.hue, c.bright), (0.0, 1.0, false, false, 0.0, 0.0));
    }
}

/// With the default 50 % offset the odd rows start half a brick to the left, so the area's left
/// edge stays covered: those rows take an eleventh brick (105 copies, as the JavaScript app placed;
/// the spec's "100" is the grid without the offset).
#[test]
fn brick_fill_offsets_odd_rows_by_half_a_brick() {
    let p = place(&opts(Script::BrickFill), area(100, 100), 10);
    assert_eq!(p.len(), 105);
    let rows: Vec<Vec<f64>> = (0..10).map(|r| p.iter().filter(|c| c.y == 5.0 + 10.0 * r as f64).map(|c| c.x).collect()).collect();
    for (r, xs) in rows.iter().enumerate() {
        let first = if r % 2 == 1 { 0.0 } else { 5.0 };
        assert_eq!(xs.len(), if r % 2 == 1 { 11 } else { 10 }, "row {r}");
        assert_eq!(xs.first().copied(), Some(first), "row {r}");
        assert!(xs.windows(2).all(|w| w[1] - w[0] == 10.0));
    }
    // Spacing and scale space the bricks out.
    let o = ScriptOptions { scale: 200.0, spacing: 5.0, offset: 0.0, ..opts(Script::BrickFill) };
    let p = place(&o, area(100, 100), 10);
    assert_eq!(p.len(), 16, "four 20 px bricks 25 px apart in each direction");
    assert!(p.iter().all(|c| c.scale == 2.0));
}

/// Cross Weave turns every other cell a quarter, in a checkerboard.
#[test]
fn cross_weave_alternates_quarter_turns() {
    let p = place(&opts(Script::CrossWeave), area(40, 40), 10);
    assert_eq!(p.len(), 16);
    for c in &p {
        let (i, j) = (((c.x - 5.0) / 10.0) as i32, ((c.y - 5.0) / 10.0) as i32);
        assert_eq!(c.angle, if (i + j) % 2 == 1 { 90.0 } else { 0.0 });
    }
}

/// The spiral's copies move outwards from the area's centre: their distance never shrinks.
#[test]
fn spiral_is_monotonic_in_radius() {
    for (spacing, progression) in [(0.0, 100.0), (4.0, 150.0), (-2.0, 60.0)] {
        let o = ScriptOptions { spacing, progression, angle: 30.0, ..opts(Script::Spiral) };
        let p = place(&o, area(200, 120), 10);
        assert!(p.len() > 20, "{}", p.len());
        let r: Vec<f64> = p.iter().map(|c| (c.x - 100.0).hypot(c.y - 60.0)).collect();
        assert!(r[0] < 1e-9, "starts at the centre");
        assert!(r.windows(2).all(|w| w[1] >= w[0] - 1e-9), "{r:?}");
        assert!(r.last().copied().unwrap_or(0.0) >= 100.0f64.hypot(60.0) - 20.0, "reaches the corners");
    }
    // Rotate Pattern off keeps every copy upright; on, each faces along the curve.
    let p = place(&ScriptOptions { rotate: false, ..opts(Script::Spiral) }, area(100, 100), 10);
    assert!(p.iter().all(|c| c.angle == 0.0));
    let p = place(&opts(Script::Spiral), area(100, 100), 10);
    assert_eq!(p.first().map(|c| c.angle), Some(90.0));
}

/// A 4-fold rotation set over a square area maps onto itself when turned 90° about the area's
/// centre: every copy lands on a copy with its angle turned by 90°.
#[test]
fn symmetry_rotate_90_is_invariant_under_a_quarter_turn() {
    for translate in [(0.0, 0.0), (20.0, -30.0)] {
        let o = ScriptOptions { symmetry: Symmetry::Rotate90, translate_x: translate.0, translate_y: translate.1, ..opts(Script::SymmetryFill) };
        let p = place(&o, area(100, 100), 10);
        assert!(p.len() >= 100);
        let norm = |a: f64| a.rem_euclid(360.0);
        for c in &p {
            let (x, y) = (50.0 - (c.y - 50.0), 50.0 + (c.x - 50.0));
            let found = p.iter().any(|d| (d.x - x).abs() < 1e-6 && (d.y - y).abs() < 1e-6 && (norm(d.angle) - norm(c.angle + 90.0)).abs() < 1e-6);
            assert!(found, "no image of {c:?} at ({x}, {y})");
        }
    }
}

/// Every symmetry type places its cell's copies, and the mirror types mirror.
#[test]
fn every_symmetry_type_places_its_motifs() {
    for t in Symmetry::ALL {
        let (unit, ops) = symmetry_ops(t);
        let p = place(&ScriptOptions { symmetry: t, ..opts(Script::SymmetryFill) }, area(60, 60), 10);
        assert!(!p.is_empty(), "{t:?}");
        assert!(p.len().is_multiple_of(ops.len()), "{t:?}: whole cells");
        assert!(unit >= 1.0);
        assert_eq!(Symmetry::from_id(t.id()), Some(t));
    }
    let p = place(&ScriptOptions { symmetry: Symmetry::Mirror, ..opts(Script::SymmetryFill) }, area(40, 40), 10);
    assert_eq!(p.iter().filter(|c| c.flip_x).count() * 2, p.len());
    // Glide reflection mirrors the odd rows, shifted half a cell.
    let p = place(&ScriptOptions { symmetry: Symmetry::Glide, ..opts(Script::SymmetryFill) }, area(40, 40), 10);
    assert!(p.iter().filter(|c| c.y == 0.0).all(|c| !c.flip_x));
    assert!(p.iter().filter(|c| c.y == 10.0).all(|c| c.flip_x && (c.x + 5.0).rem_euclid(10.0) == 0.0));
}

/// A fixed seed places the same copies; another seed places others. The random variations are
/// drawn for every copy, so turning Color Randomness on does not move the copies.
#[test]
fn a_fixed_seed_is_deterministic() {
    let o = ScriptOptions { seed: 77, color_random: 40.0, bright_random: 30.0, ..opts(Script::RandomFill) };
    let a = place(&o, area(120, 80), 10);
    assert_eq!(a, place(&o, area(120, 80), 10));
    assert_ne!(a, place(&ScriptOptions { seed: 78, ..o.clone() }, area(120, 80), 10));
    let plain = place(&ScriptOptions { color_random: 0.0, bright_random: 0.0, ..o.clone() }, area(120, 80), 10);
    assert_eq!(plain.len(), a.len());
    assert!(plain.iter().zip(&a).all(|(p, q)| (p.x, p.y, p.scale, p.angle) == (q.x, q.y, q.scale, q.angle)));
    assert!(a.iter().all(|c| c.hue.abs() <= 72.0 && c.bright.abs() <= 0.225));
    assert!(a.iter().any(|c| c.hue != 0.0) && plain.iter().all(|c| c.hue == 0.0 && c.bright == 0.0));
    // Random Fill places density × area / (tile area × mean scale²) copies inside the area.
    assert_eq!(a.len(), 288);
    assert!(a.iter().all(|c| (0.0..120.0).contains(&c.x) && (0.0..80.0).contains(&c.y) && (0.5..=1.5).contains(&c.scale)));
}

/// More than MAX_COPIES copies is an error, never a silent cap, for every script.
#[test]
fn more_than_max_copies_is_an_error() {
    let huge = area(20_000, 20_000);
    let path = [PathLine { points: vec![[0.0, 0.0], [5.0e6, 0.0]], closed: false }];
    for script in Script::ALL {
        let o = ScriptOptions { scale: 10.0, density: 10.0, min_scale: 10.0, max_scale: 10.0, ..opts(script) };
        assert_eq!(placements(&o, huge, 10, 10, &path), Err(Error::TooManyCopies), "{script:?}");
    }
    // Exactly at the limit is fine.
    let o = ScriptOptions { offset: 0.0, ..opts(Script::BrickFill) };
    assert_eq!(placements(&o, area(250, 200), 1, 1, &[]).map(|p| p.len()), Ok(MAX_COPIES));
    assert_eq!(placements(&o, area(250, 201), 1, 1, &[]), Err(Error::TooManyCopies));
}

/// Place Along Path: copies from end to end of an open path, the ends included, with Adjust
/// Spacing to Fit; Alternate puts every other copy on the far side, turned round.
#[test]
fn place_along_path_spaces_copies_to_fit() {
    let line = [PathLine { points: vec![[0.0, 50.0], [95.0, 50.0]], closed: false }];
    let p = placements(&opts(Script::PlaceAlongPath), area(100, 100), 10, 10, &line).unwrap_or_default();
    assert_eq!(p.len(), 10);
    assert!((p[0].x - 0.0).abs() < 1e-9 && (p[9].x - 95.0).abs() < 1e-9, "ends on the path's end: {p:?}");
    assert!(p.iter().all(|c| c.y == 50.0 && c.angle == 0.0));
    let no_fit = placements(&ScriptOptions { fit: false, ..opts(Script::PlaceAlongPath) }, area(100, 100), 10, 10, &line).unwrap_or_default();
    assert_eq!(no_fit.iter().map(|c| c.x).collect::<Vec<_>>(), (0..10).map(|i| f64::from(i) * 10.0).collect::<Vec<_>>());
    let o = ScriptOptions { alternate: true, distance: 8.0, angle: 15.0, ..opts(Script::PlaceAlongPath) };
    let p = placements(&o, area(100, 100), 10, 10, &line).unwrap_or_default();
    for (i, c) in p.iter().enumerate() {
        let (y, angle) = if i % 2 == 1 { (42.0, 195.0) } else { (58.0, 15.0) };
        assert!((c.y - y).abs() < 1e-9 && (c.angle - angle).abs() < 1e-9, "{i}: {c:?}");
    }
    // A closed square does not repeat its start; the copies follow its turns.
    let square = [PathLine { points: vec![[10.0, 10.0], [50.0, 10.0], [50.0, 50.0], [10.0, 50.0]], closed: true }];
    let p = placements(&opts(Script::PlaceAlongPath), area(100, 100), 10, 10, &square).unwrap_or_default();
    assert_eq!(p.len(), 16);
    assert!(p.iter().any(|c| (c.angle - 90.0).abs() < 1e-9) && p.iter().any(|c| (c.angle - 180.0).abs() < 1e-9));
    // No path, a single point and a zero-length path place nothing.
    let degenerate = [PathLine { points: vec![[3.0, 3.0]], closed: false }, PathLine { points: vec![[3.0, 3.0], [3.0, 3.0]], closed: true }];
    assert_eq!(placements(&opts(Script::PlaceAlongPath), area(100, 100), 10, 10, &degenerate), Ok(Vec::new()));
}

/// The recolouring keeps greys grey, turns red towards green at 120°, and moves brightness
/// towards white or black; alpha never changes.
#[test]
fn recolor_turns_hue_and_moves_brightness() {
    let grey = recolor([0.4, 0.4, 0.4, 0.5], 77.0, 0.0);
    assert!(grey[..3].iter().all(|v| (v - 0.4).abs() < 1e-3) && grey[3] == 0.5, "{grey:?}");
    let red = recolor([1.0, 0.0, 0.0, 1.0], 120.0, 0.0);
    assert!(red[1] > red[0] && red[1] > red[2], "{red:?}");
    let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
    assert!(near(recolor([0.2, 0.4, 0.6, 1.0], 0.0, 0.5), [0.6, 0.7, 0.8, 1.0]));
    assert!(near(recolor([0.2, 0.4, 0.6, 1.0], 0.0, -0.5), [0.1, 0.2, 0.3, 1.0]));
    assert_eq!(recolor([0.2, 0.4, 0.6, 0.25], 0.0, 0.0), [0.2, 0.4, 0.6, 0.25]);
}

fn checker(n: usize) -> Vec<[f32; 4]> {
    (0..n * n).map(|i| if (i % n + i / n).is_multiple_of(2) { [1.0, 0.0, 0.0, 1.0] } else { [0.0, 0.0, 1.0, 1.0] }).collect()
}

/// Copies on whole pixels at 100 % render the tile's own pixels; the area outside every copy
/// stays transparent; later copies draw over earlier ones.
#[test]
fn render_draws_copies_in_order() {
    let px = checker(4);
    let tile = Tile { pixels: &px, width: 4, height: 4 };
    let o = ScriptOptions { offset: 0.0, ..opts(Script::BrickFill) };
    let a = Rect::from_xywh(2, 3, 8, 8);
    let p = place(&o, a, 4);
    assert_eq!(p.len(), 4);
    let out = render(&p, tile, a, &Interrupt::NONE).unwrap_or_default();
    assert_eq!(out.len(), 64);
    for y in 0..8 {
        for x in 0..8 {
            assert_eq!(out[y * 8 + x], px[(y % 4) * 4 + x % 4], "({x}, {y})");
        }
    }
    // A copy beyond the tile's reach leaves transparent pixels; a second copy covers the first.
    let one = [Placement { x: 4.0, y: 4.0, angle: 0.0, scale: 1.0, flip_x: false, flip_y: false, hue: 0.0, bright: 0.0 }];
    let out = render(&one, tile, area(12, 12), &Interrupt::NONE).unwrap_or_default();
    assert_eq!(out[11 * 12 + 11], [0.0; 4]);
    assert_eq!(out[2 * 12 + 2], px[0]);
    let two = [one[0], Placement { bright: -1.0, ..one[0] }];
    let out = render(&two, tile, area(12, 12), &Interrupt::NONE).unwrap_or_default();
    assert_eq!(out[2 * 12 + 2], [0.0, 0.0, 0.0, 1.0], "the second, black copy is on top");
}

/// A quarter turn and the mirrors move the tile's pixels as they should; a half scale shrinks the
/// copy to half its size.
#[test]
fn render_turns_mirrors_and_scales() {
    // A tile with one white corner pixel (top left).
    let mut px = vec![[0.0, 0.0, 0.0, 1.0]; 16];
    px[0] = [1.0; 4];
    let tile = Tile { pixels: &px, width: 4, height: 4 };
    let at = |p: Placement| render(&[p], tile, area(4, 4), &Interrupt::NONE).unwrap_or_default();
    let base = Placement { x: 2.0, y: 2.0, angle: 0.0, scale: 1.0, flip_x: false, flip_y: false, hue: 0.0, bright: 0.0 };
    let white = |out: &[[f32; 4]]| out.iter().position(|c| c[0] > 0.99).map(|i| (i % 4, i / 4));
    assert_eq!(white(&at(base)), Some((0, 0)));
    assert_eq!(white(&at(Placement { angle: 90.0, ..base })), Some((3, 0)), "clockwise on screen");
    assert_eq!(white(&at(Placement { flip_x: true, ..base })), Some((3, 0)));
    assert_eq!(white(&at(Placement { flip_y: true, ..base })), Some((0, 3)));
    let half = at(Placement { scale: 0.5, ..base });
    assert!(half[0][3] == 0.0 && half[3 * 4 + 3][3] == 0.0 && half[5][3] > 0.99, "a 2 px copy in the middle");
}

/// Copies with Color and Brightness Randomness are recoloured; a translucent tile composites
/// over transparent with its own alpha.
#[test]
fn render_recolours_and_keeps_alpha() {
    let px = vec![[1.0, 0.0, 0.0, 0.5]; 4];
    let tile = Tile { pixels: &px, width: 2, height: 2 };
    let p = Placement { x: 1.0, y: 1.0, angle: 0.0, scale: 1.0, flip_x: false, flip_y: false, hue: 120.0, bright: 0.0 };
    let out = render(&[p], tile, area(2, 2), &Interrupt::NONE).unwrap_or_default();
    let want = recolor([1.0, 0.0, 0.0, 0.5], 120.0, 0.0);
    for c in &out {
        assert!(c.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-5), "{c:?} {want:?}");
    }
    let two = render(&[p, p], tile, area(2, 2), &Interrupt::NONE).unwrap_or_default();
    assert!((two[0][3] - 0.75).abs() < 1e-6, "{:?}", two[0]);
}

/// A tall area renders in bands that match one band; cancelling stops it; a bad tile is an error.
#[test]
fn render_bands_cancel_and_bad_tiles() {
    let px = checker(5);
    let tile = Tile { pixels: &px, width: 5, height: 5 };
    let o = ScriptOptions { seed: 3, color_random: 50.0, ..opts(Script::RandomFill) };
    let a = area(37, 300);
    let p = place(&o, a, 5);
    let full = render(&p, tile, a, &Interrupt::NONE).unwrap_or_default();
    // The same copies rendered over each band alone give the same rows.
    for y0 in (0..300).step_by(BAND) {
        let band = Rect::new(0, y0, 37, (y0 + BAND as i32).min(300));
        let part = render(&p, tile, band, &Interrupt::NONE).unwrap_or_default();
        assert_eq!(part.as_slice(), &full[y0 as usize * 37..(band.y1 as usize) * 37]);
    }
    let stop = || true;
    assert_eq!(render(&p, tile, a, &Interrupt::cancel_only(&stop)), Err(Error::Cancelled));
    assert_eq!(render(&p, Tile { pixels: &px, width: 4, height: 5 }, a, &Interrupt::NONE), Err(Error::InvalidTile));
    assert_eq!(render(&p, Tile { pixels: &[], width: 0, height: 0 }, a, &Interrupt::NONE), Err(Error::InvalidTile));
    assert!(extra_bytes(p.len(), 8) > 0);
}

/// Hostile options never panic: NaN and infinite numbers fall back to the defaults' ranges.
#[test]
fn hostile_options_never_panic() {
    for script in Script::ALL {
        let o = ScriptOptions {
            scale: f64::NAN,
            spacing: f64::INFINITY,
            offset: f64::NEG_INFINITY,
            color_random: f64::NAN,
            bright_random: 1e300,
            progression: f64::NAN,
            distance: f64::NAN,
            angle: f64::INFINITY,
            density: f64::NAN,
            min_scale: f64::NAN,
            max_scale: -1.0,
            translate_x: f64::NAN,
            translate_y: f64::INFINITY,
            ..opts(script)
        };
        let path = [PathLine { points: vec![[f64::NAN, 0.0], [0.0, 0.0], [1e308, 1e308], [-1e308, 3.0]], closed: true }];
        let r = placements(&o, area(30, 20), 3, 3, &path);
        if let Ok(p) = &r {
            let px = checker(3);
            let _ = render(p, Tile { pixels: &px, width: 3, height: 3 }, area(30, 20), &Interrupt::NONE);
        }
        assert_eq!(placements(&o, Rect::EMPTY, 3, 3, &path), Ok(Vec::new()));
        assert_eq!(placements(&o, area(30, 20), 0, 3, &path), Ok(Vec::new()));
        assert_eq!(Script::from_id(script.id()), Some(script));
    }
}

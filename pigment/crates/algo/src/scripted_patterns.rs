//! Pigment: Edit › Fill › Pattern › Script (PORTS-B row 37), Photoshop's Scripted Patterns.
//!
//! Ported from the JavaScript Pigment (`lib/scripted-patterns.js`: `scriptPlacements`,
//! `symmetryOps`, `recolorTile`, `drawPlacements`). Six scripts place copies of a pattern tile over
//! the filled area: Brick Fill, Cross Weave, Place Along Path, Random Fill, Spiral and Symmetry
//! Fill, each with Pattern Scale, Spacing, and the colour and brightness randomness of its copies.
//!
//! - [`placements`] is the JavaScript `scriptPlacements`, line for line, with two changes: one
//!   documented random number generator (the crate's SplitMix64, seeded with
//!   [`ScriptOptions::seed`]; the JavaScript app used mulberry32), and more than [`MAX_COPIES`]
//!   copies is an error ([`Error::TooManyCopies`]) where the JavaScript app stopped placing
//!   silently. Every copy draws its two random variations (hue, brightness) in the same order
//!   whether or not they are used, so moving one slider does not reshuffle the other choices.
//! - [`render`] is `drawPlacements`: each copy, turned, scaled, flipped and recoloured, is drawn
//!   over transparent in placement order, sampled bilinearly from the tile (transparent beyond its
//!   edges). The tile is recoloured per sample ([`recolor`], the CSS `hue-rotate()` matrix plus the
//!   brightness move), which is the same colour as recolouring the tile first: both are linear in
//!   the colour. The JavaScript app cached recoloured tiles in 5° and 2 % steps; nothing is cached
//!   here, so the colours are the exact ones.
//! - [`render`] works in bands of rows, in parallel, checking its [`Interrupt`] per band and per
//!   copy row; each band in flight holds only the indices of the copies that reach it
//!   ([`extra_bytes`] counts them for the caller's working-memory budget).

use photocraft_geom::Rect;
use photocraft_raster::Interrupt;

use crate::photo_util::Rng;

#[cfg(test)]
mod tests;

/// The most copies one fill places (the JavaScript app's `MAX_COPIES`).
pub const MAX_COPIES: usize = 50_000;

/// Rows of the output one worker renders at a time.
const BAND: usize = 64;

/// Why a scripted fill could not be placed or rendered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The script would place more than [`MAX_COPIES`] copies.
    TooManyCopies,
    /// The tile has no pixels, or its pixel buffer does not match its size.
    InvalidTile,
    /// The output buffer could not be had.
    Allocation,
    /// The [`Interrupt`] said stop.
    Cancelled,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::TooManyCopies => {
                write!(f, "the script would place more than {MAX_COPIES} copies of the pattern; use a larger Pattern Scale, Spacing or a lower Density")
            }
            Error::InvalidTile => f.write_str("the pattern is empty"),
            Error::Allocation => f.write_str("not enough memory for the scripted pattern"),
            Error::Cancelled => f.write_str("cancelled"),
        }
    }
}

impl std::error::Error for Error {}

/// Photoshop's six scripts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    BrickFill,
    CrossWeave,
    PlaceAlongPath,
    RandomFill,
    Spiral,
    SymmetryFill,
}

impl Script {
    /// Every script, in Photoshop's menu order.
    pub const ALL: [Script; 6] = [Script::BrickFill, Script::CrossWeave, Script::PlaceAlongPath, Script::RandomFill, Script::Spiral, Script::SymmetryFill];

    /// The script's id in `edit.fill`'s `script.id`.
    pub fn id(self) -> &'static str {
        match self {
            Script::BrickFill => "brickFill",
            Script::CrossWeave => "crossWeave",
            Script::PlaceAlongPath => "placeAlongPath",
            Script::RandomFill => "randomFill",
            Script::Spiral => "spiral",
            Script::SymmetryFill => "symmetryFill",
        }
    }

    /// The script whose [`id`](Self::id) is `id`.
    pub fn from_id(id: &str) -> Option<Script> {
        Script::ALL.into_iter().find(|s| s.id() == id)
    }

    /// Photoshop's name for the script.
    pub fn name(self) -> &'static str {
        match self {
            Script::BrickFill => "Brick Fill",
            Script::CrossWeave => "Cross Weave",
            Script::PlaceAlongPath => "Place Along Path",
            Script::RandomFill => "Random Fill",
            Script::Spiral => "Spiral",
            Script::SymmetryFill => "Symmetry Fill",
        }
    }
}

/// Symmetry Fill's nine symmetry types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Symmetry {
    Translation,
    Mirror,
    MirrorBoth,
    Glide,
    Rotate180,
    Rotate120,
    #[default]
    Rotate90,
    Rotate60,
    Kaleidoscope,
}

impl Symmetry {
    /// Every type, in the JavaScript app's order.
    pub const ALL: [Symmetry; 9] = [
        Symmetry::Translation,
        Symmetry::Mirror,
        Symmetry::MirrorBoth,
        Symmetry::Glide,
        Symmetry::Rotate180,
        Symmetry::Rotate120,
        Symmetry::Rotate90,
        Symmetry::Rotate60,
        Symmetry::Kaleidoscope,
    ];

    /// The type's id in `edit.fill`'s `script.symmetry`.
    pub fn id(self) -> &'static str {
        match self {
            Symmetry::Translation => "translation",
            Symmetry::Mirror => "mirror",
            Symmetry::MirrorBoth => "mirrorBoth",
            Symmetry::Glide => "glide",
            Symmetry::Rotate180 => "rotate180",
            Symmetry::Rotate120 => "rotate120",
            Symmetry::Rotate90 => "rotate90",
            Symmetry::Rotate60 => "rotate60",
            Symmetry::Kaleidoscope => "kaleidoscope",
        }
    }

    /// The type whose [`id`](Self::id) is `id`.
    pub fn from_id(id: &str) -> Option<Symmetry> {
        Symmetry::ALL.into_iter().find(|s| s.id() == id)
    }

    /// The JavaScript app's name for the type.
    pub fn name(self) -> &'static str {
        match self {
            Symmetry::Translation => "Translation",
            Symmetry::Mirror => "Mirror",
            Symmetry::MirrorBoth => "Mirror both ways",
            Symmetry::Glide => "Glide reflection",
            Symmetry::Rotate180 => "2-fold rotation",
            Symmetry::Rotate120 => "3-fold rotation",
            Symmetry::Rotate90 => "4-fold rotation",
            Symmetry::Rotate60 => "6-fold rotation",
            Symmetry::Kaleidoscope => "4-fold rotation with mirrors",
        }
    }
}

/// The options of a script. Every script reads the ones it has; the others are ignored. The
/// defaults are the JavaScript app's (the same for every script that has the option).
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptOptions {
    pub script: Script,
    /// Pattern Scale, in percent.
    pub scale: f64,
    /// Spacing between copies, in px.
    pub spacing: f64,
    /// Brick Fill's offset between rows, in percent of a brick.
    pub offset: f64,
    /// Color Randomness, 0–100 %.
    pub color_random: f64,
    /// Brightness Randomness, 0–100 %.
    pub bright_random: f64,
    /// Place Along Path: copies on alternate sides of the path instead of all along it.
    pub alternate: bool,
    /// Scale Progression, in percent per copy (Place Along Path) or per turn (Spiral).
    pub progression: f64,
    /// Place Along Path's distance from the path, in px.
    pub distance: f64,
    /// Place Along Path's Rotate Angle, Spiral's Starting Angle, Symmetry Fill's Pattern Rotate
    /// Angle, in degrees.
    pub angle: f64,
    /// Place Along Path: Adjust Spacing to Fit.
    pub fit: bool,
    /// Random Fill's density (copies per tile area).
    pub density: f64,
    /// Random Fill's minimum and maximum scale, in percent.
    pub min_scale: f64,
    pub max_scale: f64,
    /// Random Fill and Spiral: Rotate Pattern.
    pub rotate: bool,
    pub symmetry: Symmetry,
    /// Symmetry Fill's Pattern Translation, in percent of a cell.
    pub translate_x: f64,
    pub translate_y: f64,
    /// Drives every random choice: the same options and seed place the same copies.
    pub seed: u32,
}

impl ScriptOptions {
    /// `script` with the JavaScript app's defaults and seed 1 (its default seed).
    pub fn new(script: Script) -> Self {
        Self {
            script,
            scale: 100.0,
            spacing: 0.0,
            offset: 50.0,
            color_random: 0.0,
            bright_random: 0.0,
            alternate: false,
            progression: 100.0,
            distance: 0.0,
            angle: 0.0,
            fit: true,
            density: 3.0,
            min_scale: 50.0,
            max_scale: 150.0,
            rotate: true,
            symmetry: Symmetry::Rotate90,
            translate_x: 0.0,
            translate_y: 0.0,
            seed: 1,
        }
    }
}

/// One copy of the tile: its centre in document px, its turn (degrees, clockwise on screen), its
/// scale, its mirrors, and its recolouring (hue in degrees, brightness −1..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub scale: f64,
    pub flip_x: bool,
    pub flip_y: bool,
    pub hue: f64,
    pub bright: f64,
}

/// A flattened path for Place Along Path: its points in document px, and whether it closes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathLine {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
}

/// The tile's pixels: straight RGBA, row-major, `width × height`.
#[derive(Clone, Copy, Debug)]
pub struct Tile<'a> {
    pub pixels: &'a [[f32; 4]],
    pub width: usize,
    pub height: usize,
}

impl Tile<'_> {
    fn valid(&self) -> bool {
        self.width > 0 && self.height > 0 && self.width.checked_mul(self.height) == Some(self.pixels.len())
    }
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v.is_nan() { lo } else { v.clamp(lo, hi) }
}

/// The seeded `0..1` stream every random choice comes from.
struct Random(Rng);

impl Random {
    fn new(seed: u32) -> Self {
        Self(Rng(u64::from(seed)))
    }
    fn next(&mut self) -> f64 {
        (self.0.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The copies `o.script` places over `area` for a `tile_w × tile_h` tile; `paths` are Place Along
/// Path's polylines (the other scripts ignore them). Empty for an empty area or tile.
pub fn placements(o: &ScriptOptions, area: Rect, tile_w: usize, tile_h: usize, paths: &[PathLine]) -> Result<Vec<Placement>, Error> {
    let mut out = Placer {
        out: Vec::new(),
        rnd: Random::new(o.seed),
        color: clamp(o.color_random, 0.0, 100.0) / 100.0,
        bright: clamp(o.bright_random, 0.0, 100.0) / 100.0,
    };
    if area.is_empty() || tile_w == 0 || tile_h == 0 {
        return Ok(out.out);
    }
    let (ax, ay) = (f64::from(area.x0), f64::from(area.y0));
    let (aw, ah) = (f64::from(area.width()), f64::from(area.height()));
    let (right, bottom) = (ax + aw, ay + ah);
    let (tile_w, tile_h) = (tile_w as f64, tile_h as f64);
    let s = clamp(o.scale, 1.0, 10_000.0) / 100.0;
    let (tw, th) = (tile_w * s, tile_h * s);
    let spacing = if o.spacing.is_finite() { o.spacing } else { 0.0 };
    match o.script {
        Script::BrickFill => {
            let (sx, sy) = ((tw + spacing).max(1.0), (th + spacing).max(1.0));
            let shift = clamp(o.offset, 0.0, 100.0) / 100.0 * sx;
            let (mut row, mut y) = (0u64, ay + th / 2.0);
            while y - th / 2.0 < bottom {
                // Odd rows start half (or `offset`) a brick to the left, so the area's left edge stays covered.
                let mut x = ax + tw / 2.0 - if row % 2 == 1 { shift } else { 0.0 };
                while x - tw / 2.0 < right {
                    out.push(x, y, Shape { scale: s, ..Shape::default() })?;
                    x += sx;
                }
                row += 1;
                y += sy;
            }
        }
        Script::CrossWeave => {
            // Square cells; copies turn a quarter in a checkerboard, like strips woven over and under.
            let cell = (tw.max(th) + spacing).max(1.0);
            let (mut j, mut y) = (0u64, ay + cell / 2.0);
            while y - cell / 2.0 < bottom {
                let (mut i, mut x) = (0u64, ax + cell / 2.0);
                while x - cell / 2.0 < right {
                    out.push(x, y, Shape { scale: s, angle: if (i + j) % 2 == 1 { 90.0 } else { 0.0 }, ..Shape::default() })?;
                    i += 1;
                    x += cell;
                }
                j += 1;
                y += cell;
            }
        }
        Script::RandomFill => {
            let density = clamp(o.density, 0.0, 10.0);
            let lo = clamp(o.min_scale, 1.0, 10_000.0) / 100.0;
            let hi = lo.max(clamp(o.max_scale, 1.0, 10_000.0) / 100.0);
            let mean = (lo + hi) / 2.0;
            let count = (density * aw * ah / (tile_w * tile_h * mean * mean).max(1.0)).round();
            if count > MAX_COPIES as f64 {
                return Err(Error::TooManyCopies);
            }
            for _ in 0..count as usize {
                let x = ax + out.rnd.next() * aw;
                let y = ay + out.rnd.next() * ah;
                let k = lo + out.rnd.next() * (hi - lo);
                let a = out.rnd.next() * 360.0;
                out.push(x, y, Shape { scale: k, angle: if o.rotate { a } else { 0.0 }, ..Shape::default() })?;
            }
        }
        Script::Spiral => {
            // An Archimedean spiral r = a·θ from the area's centre: neighbouring turns sit one copy (plus spacing) apart.
            let (cx, cy) = (ax + aw / 2.0, ay + ah / 2.0);
            let gap = (tw.max(th) + spacing).max(1.0);
            let a = gap / std::f64::consts::TAU;
            let reach = aw.hypot(ah) / 2.0 + gap;
            let start = finite(o.angle).to_radians();
            let prog = clamp(o.progression, 1.0, 1000.0) / 100.0;
            let mut theta = 0.0f64;
            while a * theta <= reach {
                let r = a * theta;
                let turn = theta / std::f64::consts::TAU;
                let k = clamp(s * prog.powf(turn), 0.01, 100.0);
                let phi = theta + start;
                let angle = if o.rotate { phi.to_degrees() + 90.0 } else { 0.0 };
                out.push(cx + r * phi.cos(), cy + r * phi.sin(), Shape { scale: k, angle, ..Shape::default() })?;
                // The next copy one copy-width further along the curve (the arc length of a small step is about r·dθ).
                let step = tw.max(th) * (k / s) + spacing;
                theta += step.max(1.0) / r.max(gap / 2.0);
            }
        }
        Script::PlaceAlongPath => along_path(o, &mut out, paths, s, tw)?,
        Script::SymmetryFill => {
            let base = finite(o.angle);
            let cell = tw.max(th);
            let (tx, ty) = (finite(o.translate_x) / 100.0 * cell, finite(o.translate_y) / 100.0 * cell);
            // The copies of one motif in a unit cell: offsets in cell units from the cell's centre, a turn and mirrors.
            let (unit_cells, ops) = symmetry_ops(o.symmetry);
            let hex = matches!(o.symmetry, Symmetry::Rotate120 | Symmetry::Rotate60);
            let glide = o.symmetry == Symmetry::Glide;
            let unit = unit_cells * cell;
            let row_step = if hex { unit * 3f64.sqrt() / 2.0 } else { unit };
            let (mut j, mut cy) = (0u64, ay);
            while cy - unit < bottom {
                let odd = j % 2 == 1;
                let shift = if (hex || glide) && odd { unit / 2.0 } else { 0.0 };
                let mut cx = ax - shift;
                while cx - unit < right {
                    for op in &ops {
                        let flip_row = glide && odd;
                        let (ox, oy) = (op.dx * unit / 2.0 + tx, op.dy * unit / 2.0 + ty);
                        // The motif's own offset turns with the copy, so a rotation group spins around the cell's centre.
                        let t = op.angle.to_radians();
                        let (rx, ry) = (ox * t.cos() - oy * t.sin(), ox * t.sin() + oy * t.cos());
                        out.push(cx + rx, cy + ry, Shape { scale: s, angle: op.angle + base, flip_x: op.flip_x != flip_row, flip_y: op.flip_y })?;
                    }
                    cx += unit;
                }
                j += 1;
                cy += row_step;
            }
        }
    }
    Ok(out.out)
}

fn finite(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

/// A copy's geometry before its random variations.
#[derive(Clone, Copy)]
struct Shape {
    scale: f64,
    angle: f64,
    flip_x: bool,
    flip_y: bool,
}

impl Default for Shape {
    fn default() -> Self {
        Self { scale: 1.0, angle: 0.0, flip_x: false, flip_y: false }
    }
}

/// The copies placed so far and the random stream.
struct Placer {
    out: Vec<Placement>,
    rnd: Random,
    color: f64,
    bright: f64,
}

impl Placer {
    /// A copy at `(x, y)`, with its two random variations (always drawn, used or not).
    fn push(&mut self, x: f64, y: f64, shape: Shape) -> Result<(), Error> {
        let h = self.rnd.next() * 2.0 - 1.0;
        let b = self.rnd.next() * 2.0 - 1.0;
        if self.out.len() >= MAX_COPIES {
            return Err(Error::TooManyCopies);
        }
        self.out.try_reserve(1).map_err(|_| Error::Allocation)?;
        self.out.push(Placement {
            x,
            y,
            angle: shape.angle,
            scale: shape.scale,
            flip_x: shape.flip_x,
            flip_y: shape.flip_y,
            hue: if self.color > 0.0 { h * self.color * 180.0 } else { 0.0 },
            bright: if self.bright > 0.0 { b * self.bright * 0.75 } else { 0.0 },
        });
        Ok(())
    }
}

/// Place Along Path: copies one copy-width apart (growing by the progression) along each path.
fn along_path(o: &ScriptOptions, out: &mut Placer, paths: &[PathLine], s: f64, tw: f64) -> Result<(), Error> {
    let prog = clamp(o.progression, 1.0, 1000.0) / 100.0;
    let dist = finite(o.distance);
    let rot = finite(o.angle);
    let spacing = finite(o.spacing);
    let mut index = 0u64;
    for poly in paths {
        let mut pts: Vec<[f64; 2]> = poly.points.iter().copied().filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
        if pts.len() < 2 {
            continue;
        }
        if poly.closed
            && let Some(first) = pts.first().copied()
        {
            pts.push(first);
        }
        let mut cum = vec![0.0f64];
        for w in pts.windows(2) {
            let last = cum.last().copied().unwrap_or(0.0);
            cum.push(last + (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]));
        }
        let length = cum.last().copied().unwrap_or(0.0);
        if !(length.is_finite() && length > 0.0) {
            continue;
        }
        let at = |d: f64| -> (f64, f64, f64) {
            let mut i = 1;
            while i < cum.len() - 1 && cum[i] < d {
                i += 1;
            }
            let seg = cum[i] - cum[i - 1];
            let seg = if seg == 0.0 { 1.0 } else { seg };
            let t = clamp((d - cum[i - 1]) / seg, 0.0, 1.0);
            let ([x0, y0], [x1, y1]) = (pts[i - 1], pts[i]);
            (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, (y1 - y0).atan2(x1 - x0))
        };
        // The copies and the advance after each (their widths grow by the progression); an open
        // path takes a copy at each end, a closed one does not repeat its start.
        let mut advances: Vec<(f64, f64)> = Vec::new();
        let (mut k, mut d) = (s, 0.0f64);
        while if poly.closed { d < length - 1e-6 } else { d <= length + 1e-6 } {
            if out.out.len() + advances.len() >= MAX_COPIES {
                return Err(Error::TooManyCopies);
            }
            let step = (tw * (k / s) + spacing).max(1.0);
            advances.try_reserve(1).map_err(|_| Error::Allocation)?;
            advances.push((k, step));
            d += step;
            k = clamp(k * prog, 0.01, 100.0);
        }
        // Adjust Spacing to Fit: the advances stretch so the copies end exactly on the path's end.
        let counted = if poly.closed { advances.len() } else { advances.len().saturating_sub(1) };
        let span: f64 = advances.iter().take(counted).map(|a| a.1).sum();
        let stretch = if o.fit && span > 0.0 { length / span } else { 1.0 };
        let mut d = 0.0f64;
        for (k, step) in advances {
            let (x, y, dir) = at(d.min(length));
            let side = if o.alternate && index % 2 == 1 { -1.0 } else { 1.0 };
            let (nx, ny) = (-dir.sin(), dir.cos());
            let angle = dir.to_degrees() + rot + if side < 0.0 { 180.0 } else { 0.0 };
            out.push(x + nx * dist * side, y + ny * dist * side, Shape { scale: k, angle, ..Shape::default() })?;
            index += 1;
            d += step * stretch;
        }
    }
    Ok(())
}

/// One motif copy of a symmetry cell: its offset from the cell's centre (in half cells), its turn
/// and mirrors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SymmetryOp {
    pub dx: f64,
    pub dy: f64,
    pub angle: f64,
    pub flip_x: bool,
    pub flip_y: bool,
}

const fn op(dx: f64, dy: f64, angle: f64, flip_x: bool, flip_y: bool) -> SymmetryOp {
    SymmetryOp { dx, dy, angle, flip_x, flip_y }
}

/// The motif copies of one cell of a symmetry type, and the cell's size in motif sizes (the
/// JavaScript `symmetryOps`).
pub fn symmetry_ops(t: Symmetry) -> (f64, Vec<SymmetryOp>) {
    let turns = |n: usize| (0..n).map(|i| op(0.5, 0.5, 360.0 / n as f64 * i as f64, false, false)).collect::<Vec<_>>();
    match t {
        Symmetry::Translation | Symmetry::Glide => (1.0, vec![op(0.0, 0.0, 0.0, false, false)]),
        Symmetry::Mirror => (2.0, vec![op(-0.5, 0.0, 0.0, false, false), op(0.5, 0.0, 0.0, true, false)]),
        Symmetry::MirrorBoth => {
            (2.0, vec![op(-0.5, -0.5, 0.0, false, false), op(0.5, -0.5, 0.0, true, false), op(-0.5, 0.5, 0.0, false, true), op(0.5, 0.5, 0.0, true, true)])
        }
        Symmetry::Rotate180 => (2.0, turns(2)),
        Symmetry::Rotate120 => (2.0, turns(3)),
        Symmetry::Rotate60 => (2.0, turns(6)),
        Symmetry::Rotate90 => (2.0, turns(4)),
        Symmetry::Kaleidoscope => {
            let mut ops = turns(4);
            ops.extend(turns(4).into_iter().map(|c| SymmetryOp { angle: c.angle + 90.0, flip_x: true, ..c }));
            (2.0, ops)
        }
    }
}

/// The CSS `hue-rotate()` matrix for `hue` degrees (it keeps luminance; greys stay grey).
fn hue_matrix(hue: f64) -> [f32; 9] {
    let (s, c) = hue.to_radians().sin_cos();
    [
        0.213 + c * 0.787 - s * 0.213,
        0.715 - c * 0.715 - s * 0.715,
        0.072 - c * 0.072 + s * 0.928,
        0.213 - c * 0.213 + s * 0.143,
        0.715 + c * 0.285 + s * 0.140,
        0.072 - c * 0.072 - s * 0.283,
        0.213 - c * 0.213 - s * 0.787,
        0.715 - c * 0.715 + s * 0.715,
        0.072 + c * 0.928 + s * 0.072,
    ]
    .map(|v| v as f32)
}

/// A straight colour recoloured as the JavaScript `recolorTile` does: the hue turned by `hue`
/// degrees, then the brightness moved by `bright` (−1..1, towards black or white), clamped to
/// 0..1. Alpha is unchanged. With no hue and no brightness the colour is returned as it is.
pub fn recolor(c: [f32; 4], hue: f64, bright: f64) -> [f32; 4] {
    if hue == 0.0 && bright == 0.0 {
        return c;
    }
    recolor_with(c, (hue != 0.0).then(|| hue_matrix(hue)), bright as f32)
}

fn recolor_with(c: [f32; 4], m: Option<[f32; 9]>, bright: f32) -> [f32; 4] {
    let [r, g, b, a] = c;
    let [mut rr, mut gg, mut bb] = match m {
        Some(m) => [m[0] * r + m[1] * g + m[2] * b, m[3] * r + m[4] * g + m[5] * b, m[6] * r + m[7] * g + m[8] * b],
        None => [r, g, b],
    };
    let k = bright.abs();
    if k > 0.0 {
        let up = bright > 0.0;
        for v in [&mut rr, &mut gg, &mut bb] {
            *v = if up { *v + (1.0 - *v) * k } else { *v * (1.0 - k) };
        }
    }
    [rr.clamp(0.0, 1.0), gg.clamp(0.0, 1.0), bb.clamp(0.0, 1.0), a]
}

/// One copy prepared for drawing: its inverse mapping (document → tile), its recolouring and
/// the pixel rows and columns it reaches, clipped to the area.
struct Drawn {
    cx: f64,
    cy: f64,
    /// Document offset from the centre → tile offset from the tile's centre.
    inv: [f64; 4],
    recolor: Option<(Option<[f32; 9]>, f32)>,
    x0: i64,
    x1: i64,
    y0: i64,
    y1: i64,
}

fn prepare(p: &Placement, tile: &Tile<'_>, area: Rect) -> Option<Drawn> {
    let k = p.scale;
    if !(k.is_finite() && k > 0.0 && p.x.is_finite() && p.y.is_finite() && p.angle.is_finite()) {
        return None;
    }
    let (sx, sy) = (if p.flip_x { -k } else { k }, if p.flip_y { -k } else { k });
    let (sn, cs) = p.angle.to_radians().sin_cos();
    // Forward: d = R · S · t. Inverse: t = S⁻¹ · Rᵀ · d.
    let inv = [cs / sx, sn / sx, -sn / sy, cs / sy];
    let (hw, hh) = (tile.width as f64 / 2.0, tile.height as f64 / 2.0);
    let mut bounds = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for (tx, ty) in [(-hw, -hh), (hw, -hh), (-hw, hh), (hw, hh)] {
        let (u, v) = (tx * sx, ty * sy);
        let (dx, dy) = (u * cs - v * sn, u * sn + v * cs);
        bounds = (bounds.0.min(dx), bounds.1.min(dy), bounds.2.max(dx), bounds.3.max(dy));
    }
    let clip = |v: f64, lo: i32, hi: i32| (v.clamp(f64::from(lo), f64::from(hi))) as i64;
    let x0 = clip((p.x + bounds.0).floor() - 1.0, area.x0, area.x1);
    let x1 = clip((p.x + bounds.2).ceil() + 1.0, area.x0, area.x1);
    let y0 = clip((p.y + bounds.1).floor() - 1.0, area.y0, area.y1);
    let y1 = clip((p.y + bounds.3).ceil() + 1.0, area.y0, area.y1);
    if x0 >= x1 || y0 >= y1 {
        return None;
    }
    let recolor = (p.hue != 0.0 || p.bright != 0.0).then(|| ((p.hue != 0.0).then(|| hue_matrix(p.hue)), p.bright as f32));
    Some(Drawn { cx: p.x, cy: p.y, inv, recolor, x0, x1, y0, y1 })
}

/// The tile's premultiplied colour at tile position `(u, v)` (in pixels from its top-left
/// corner), bilinear, transparent beyond its edges.
fn sample(tile: &Tile<'_>, u: f64, v: f64) -> [f32; 4] {
    let (fx, fy) = (u - 0.5, v - 0.5);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = ((fx - x0) as f32, (fy - y0) as f32);
    let (x0, y0) = (x0 as i64, y0 as i64);
    let (w, h) = (tile.width as i64, tile.height as i64);
    let texel = |x: i64, y: i64| -> [f32; 4] {
        if x < 0 || y < 0 || x >= w || y >= h {
            return [0.0; 4];
        }
        let c = tile.pixels.get((y * w + x) as usize).copied().unwrap_or([0.0; 4]);
        let a = if c[3].is_finite() { c[3].clamp(0.0, 1.0) } else { 0.0 };
        let f = |v: f32| if v.is_finite() { v * a } else { 0.0 };
        [f(c[0]), f(c[1]), f(c[2]), a]
    };
    let (p00, p10, p01, p11) = (texel(x0, y0), texel(x0 + 1, y0), texel(x0, y0 + 1), texel(x0 + 1, y0 + 1));
    let mut out = [0.0f32; 4];
    for (c, o) in out.iter_mut().enumerate() {
        let top = p00[c] + (p10[c] - p00[c]) * tx;
        let bottom = p01[c] + (p11[c] - p01[c]) * tx;
        *o = top + (bottom - top) * ty;
    }
    out
}

/// Bytes [`render`] holds beyond its output (16 bytes a pixel of `area`): the prepared copies
/// and, per band in flight (`threads` at a time), the indices of the copies that reach it.
pub fn extra_bytes(copies: usize, threads: usize) -> u64 {
    let drawn = std::mem::size_of::<Option<Drawn>>() as u64;
    let copies = copies as u64;
    copies.saturating_mul(drawn).saturating_add(copies.saturating_mul(4).saturating_mul(threads.max(1) as u64))
}

/// The copies drawn over transparent in order, as straight RGBA over `area` (row-major): the
/// form Edit › Fill blends.
pub fn render(placements: &[Placement], tile: Tile<'_>, area: Rect, ctl: &Interrupt<'_>) -> Result<Vec<[f32; 4]>, Error> {
    if !tile.valid() {
        return Err(Error::InvalidTile);
    }
    let (w, h) = (area.width() as usize, area.height() as usize);
    let len = w.checked_mul(h).ok_or(Error::Allocation)?;
    let mut out: Vec<[f32; 4]> = Vec::new();
    out.try_reserve_exact(len).map_err(|_| Error::Allocation)?;
    out.resize(len, [0.0; 4]);
    if len == 0 || placements.is_empty() {
        return Ok(out);
    }
    if ctl.cancelled() {
        return Err(Error::Cancelled);
    }
    let mut drawn: Vec<Option<Drawn>> = Vec::new();
    drawn.try_reserve_exact(placements.len()).map_err(|_| Error::Allocation)?;
    drawn.extend(placements.iter().map(|p| prepare(p, &tile, area)));
    let bands = h.div_ceil(BAND);
    let progress = std::sync::atomic::AtomicUsize::new(0);
    let failed = std::sync::atomic::AtomicBool::new(false);
    crate::par::chunks_mut(&mut out, BAND * w, true, |band, rows| {
        if failed.load(std::sync::atomic::Ordering::Relaxed) || ctl.cancelled() {
            failed.store(true, std::sync::atomic::Ordering::Relaxed);
            return;
        }
        let y0 = i64::from(area.y0) + (band * BAND) as i64;
        let y1 = y0 + (rows.len() / w) as i64;
        if draw_band(&drawn, &tile, area, (y0, y1), rows, ctl).is_err() {
            failed.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let done = progress.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        ctl.progress(done as f32 / bands as f32);
    });
    if failed.load(std::sync::atomic::Ordering::Relaxed) || ctl.cancelled() {
        return Err(Error::Cancelled);
    }
    // Premultiplied → straight.
    for px in &mut out {
        let a = px[3];
        *px = if a > 0.0 { [px[0] / a, px[1] / a, px[2] / a, a.min(1.0)] } else { [0.0; 4] };
    }
    Ok(out)
}

/// The copies over rows `y0..y1` of the area, into `rows` (premultiplied, `area.width()` wide).
fn draw_band(drawn: &[Option<Drawn>], tile: &Tile<'_>, area: Rect, (y0, y1): (i64, i64), rows: &mut [[f32; 4]], ctl: &Interrupt<'_>) -> Result<(), Error> {
    let w = area.width() as usize;
    let mut here: Vec<u32> = Vec::new();
    for (i, d) in drawn.iter().enumerate() {
        if let Some(d) = d
            && d.y0 < y1
            && d.y1 > y0
        {
            here.try_reserve(1).map_err(|_| Error::Allocation)?;
            here.push(i as u32);
        }
    }
    let (hw, hh) = (tile.width as f64 / 2.0, tile.height as f64 / 2.0);
    for i in here {
        let Some(Some(d)) = drawn.get(i as usize) else { continue };
        for y in d.y0.max(y0)..d.y1.min(y1) {
            if ctl.cancelled() {
                return Err(Error::Cancelled);
            }
            let row = (y - y0) as usize * w;
            let dy = y as f64 + 0.5 - d.cy;
            for x in d.x0..d.x1 {
                let dx = x as f64 + 0.5 - d.cx;
                let u = d.inv[0] * dx + d.inv[1] * dy + hw;
                let v = d.inv[2] * dx + d.inv[3] * dy + hh;
                if u < -1.0 || v < -1.0 || u > tile.width as f64 + 1.0 || v > tile.height as f64 + 1.0 {
                    continue;
                }
                let mut c = sample(tile, u, v);
                if c[3] <= 0.0 {
                    continue;
                }
                if let Some((m, bright)) = d.recolor {
                    let a = c[3];
                    let straight = recolor_with([c[0] / a, c[1] / a, c[2] / a, a], m, bright);
                    c = [straight[0] * a, straight[1] * a, straight[2] * a, a];
                }
                let Some(dst) = rows.get_mut(row + (x - i64::from(area.x0)) as usize) else { continue };
                let k = 1.0 - c[3];
                *dst = [c[0] + dst[0] * k, c[1] + dst[1] * k, c[2] + dst[2] * k, c[3] + dst[3] * k];
            }
        }
    }
    Ok(())
}

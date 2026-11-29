//! Pigment: Path Blur's on-image extras (PORTS-B row 24, package B11): curve handles, End Point
//! Speed, Edit Blur Shapes, Centered Blur off and Rear Sync Flash.
//!
//! They ride on [`GalleryFx`](super::GalleryFx) (`path`), so `BlurPath` and
//! `FilterParams::PathBlur` stay as upstream has them. The engine builds the wrapper only when
//! an extra differs from today's blur; with the defaults ([`PathExtras::is_plain`]) the blur here
//! is `gallery::path`'s, bit for bit.
//!
//! - **Knots** (`anchor`, `in`, `out`, fractions of the bounds) make a path of cubic curves. A
//!   knot without handles (or with handles on its anchor) is a corner; a span between two such
//!   knots is the straight segment `points` would give.
//! - **End Point Speed** (`end_speeds`, px at the start and at the end) replaces the path's
//!   Speed; the length runs linearly between the two along the path, and Taper still applies.
//! - **Blur Shapes** (`end_shapes`, a direction at each end) bend the blur direction from the
//!   path's tangent toward the shape over the first and the last half of the path.
//! - **Centered Blur** off samples the whole length behind the pixel (0 … −length along the
//!   path, as the JavaScript Pigment did) instead of ±length/2.
//! - **Rear Sync Flash** gives the sample at the leading end of the blur (the pixel itself when
//!   not centred, +length/2 when centred) [`REAR_FLASH`] of the result: a sharp copy at the end
//!   of the motion.

use photocraft_geom::Rect;
use serde::{Deserialize, Serialize};

use crate::fxutil::{MAXC, add_sample_premul, smoothstep, unpremul_px, xy};
use crate::image::Image;
use crate::{BlurPath, Ctx};

#[cfg(test)]
mod tests;

/// Most knots a path keeps (the engine clamps to this).
pub const MAX_KNOTS: usize = 64;
/// Most paths that carry extras (the engine clamps to this).
pub const MAX_EXTRA_PATHS: usize = 16;
/// Most straight pieces all curves together flatten into.
const MAX_SEGMENTS: usize = 2048;
/// Most straight pieces one curve span flattens into.
const CURVE_STEPS: usize = 16;
/// Flattened pieces are about this long (px).
const CURVE_PIECE: f32 = 6.0;
/// The share of the result the Rear Sync Flash's end sample takes.
pub const REAR_FLASH: f32 = 0.5;

/// Path Blur's flash mode (Photoshop's Basic Blur and Rear Sync Flash).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PathMode {
    #[default]
    Basic,
    RearSyncFlash,
}

/// One anchor of a curved path with its handles, fractions of the bounds. A missing handle sits
/// on the anchor.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Knot {
    pub anchor: [f32; 2],
    /// The handle the curve arrives from.
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    pub handle_in: Option<[f32; 2]>,
    /// The handle the curve leaves toward.
    #[serde(rename = "out", skip_serializing_if = "Option::is_none")]
    pub handle_out: Option<[f32; 2]>,
}

impl Knot {
    /// A corner knot at `anchor`.
    pub fn corner(anchor: [f32; 2]) -> Self {
        Self { anchor, handle_in: None, handle_out: None }
    }

    fn incoming(&self) -> [f32; 2] {
        self.handle_in.unwrap_or(self.anchor)
    }

    fn outgoing(&self) -> [f32; 2] {
        self.handle_out.unwrap_or(self.anchor)
    }

    /// Whether a handle leaves the anchor (the knot curves the path).
    pub fn curves(&self) -> bool {
        self.incoming() != self.anchor || self.outgoing() != self.anchor
    }
}

/// One path's extras (same index as its `BlurPath`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PathShape {
    /// The curve; fewer than two knots keep the path's `points`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub knots: Vec<Knot>,
    /// End Point Speed at the start and the end, px; `None` is the path's Speed at both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_speeds: Option<[f32; 2]>,
    /// Blur Shapes: the blur direction at the start and the end; `None` follows the path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_shapes: Option<[[f32; 2]; 2]>,
}

impl PathShape {
    /// Whether this path blurs as its plain `BlurPath` does.
    fn is_plain(&self, path: &BlurPath) -> bool {
        let speed = path.speed.abs();
        self.knots.iter().all(|k| !k.curves())
            && self.end_speeds.is_none_or(|[a, b]| a.abs() == speed && b.abs() == speed)
            && self.end_shapes.is_none()
    }
}

/// Path Blur's extras (the [`GalleryFx`](super::GalleryFx) `path` field).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PathExtras {
    /// Centered Blur: samples ±length/2 around the pixel (on, today's blur) or the whole length
    /// behind it (off).
    pub centered: bool,
    pub mode: PathMode,
    /// Per path, in the order of `PathBlur`'s paths.
    pub paths: Vec<PathShape>,
}

impl Default for PathExtras {
    fn default() -> Self {
        Self { centered: true, mode: PathMode::Basic, paths: Vec::new() }
    }
}

impl PathExtras {
    /// Whether these extras leave `paths`' blur as the plain Path Blur draws it (the knots are
    /// then only the `points` polyline).
    pub fn is_plain(&self, paths: &[BlurPath]) -> bool {
        self.centered && self.mode == PathMode::Basic && self.paths.iter().zip(paths).all(|(s, p)| s.is_plain(p))
    }

    /// How far (px) the blur reads from a pixel.
    pub fn reach(&self, paths: &[BlurPath]) -> f32 {
        let longest = paths
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let ends = self.paths.get(i).and_then(|s| s.end_speeds).map_or(0.0, |[a, b]| finite_speed(a).max(finite_speed(b)));
                finite_speed(p.speed).max(ends)
            })
            .fold(0.0, f32::max);
        if self.centered { longest / 2.0 + 1.0 } else { longest + 1.0 }
    }
}

/// A speed as a usable length (0 when it is not a number).
fn finite_speed(v: f32) -> f32 {
    if v.is_finite() { v.abs() } else { 0.0 }
}

/// A unit vector, or `None` when `v` has no direction.
fn unit(v: [f32; 2]) -> Option<(f32, f32)> {
    let m = v[0].hypot(v[1]);
    (m.is_finite() && m > 1e-6).then(|| (v[0] / m, v[1] / m))
}

/// Path Blur's direction and length at a point: (unit x, unit y, length px).
pub(crate) type Flow = (f32, f32, f32);

/// A path's per-pixel settings, ready for the flow.
struct PathGeom {
    speed: f32,
    taper: f32,
    ends: Option<(f32, f32)>,
    shapes: Option<[(f32, f32); 2]>,
}

/// Path Blur's flow field, as `gallery::path` computes it (inverse-distance weighted path
/// tangents, the speed tapered along each path), with the extras when there are any.
pub(crate) struct PathFlow {
    geoms: Vec<PathGeom>,
    /// Segments in document space: (ax, ay, bx, by, path index, t0, t1 along the path).
    segs: Vec<(f32, f32, f32, f32, usize, f32, f32)>,
}

impl PathFlow {
    /// The plain flow of `paths`.
    pub(crate) fn new(paths: &[BlurPath], b: Rect) -> Self {
        Self::with_extras(paths, None, b)
    }

    /// The flow of `paths` with `extras` (knots, end speeds and blur shapes).
    pub(crate) fn with_extras(paths: &[BlurPath], extras: Option<&PathExtras>, b: Rect) -> Self {
        let (bw, bh) = (b.width() as f32, b.height() as f32);
        let doc = |q: [f32; 2]| (b.x0 as f32 + q[0] * bw, b.y0 as f32 + q[1] * bh);
        let shapes = |i: usize| extras.and_then(|e| e.paths.get(i)).filter(|_| i < MAX_EXTRA_PATHS);
        // The flattening budget per curve span, shared out over every span.
        let spans: usize = (0..paths.len()).filter_map(shapes).map(|s| s.knots.len().min(MAX_KNOTS).saturating_sub(1)).sum();
        let steps = if spans == 0 { CURVE_STEPS } else { (MAX_SEGMENTS / spans).clamp(1, CURVE_STEPS) };
        let mut segs = Vec::new();
        let mut geoms = Vec::with_capacity(paths.len());
        for (pi, p) in paths.iter().enumerate() {
            let shape = shapes(pi);
            let pts: Vec<(f32, f32)> = match shape {
                Some(s) if s.knots.len() >= 2 => flatten(&s.knots, &doc, steps),
                _ => p.points.iter().map(|&q| doc(q)).collect(),
            };
            let total: f32 = pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum::<f32>().max(1e-3);
            let mut run = 0.0;
            for w in pts.windows(2) {
                let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
                segs.push((w[0].0, w[0].1, w[1].0, w[1].1, pi, run / total, (run + l) / total));
                run += l;
            }
            geoms.push(PathGeom {
                speed: p.speed,
                taper: p.taper,
                ends: shape.and_then(|s| s.end_speeds).map(|[a, b]| (finite_speed(a), finite_speed(b))),
                shapes: shape.and_then(|s| s.end_shapes).and_then(|[a, b]| Some([unit(a)?, unit(b)?])),
            });
        }
        Self { geoms, segs }
    }

    /// The blur's direction and length at `(fx, fy)`, or `None` where it does not blur.
    pub(crate) fn at(&self, fx: f32, fy: f32) -> Option<Flow> {
        let (mut dx, mut dy, mut len, mut ws) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for &(ax, ay, bx, by, pi, t0, t1) in &self.segs {
            let (sx, sy) = (bx - ax, by - ay);
            let l2 = (sx * sx + sy * sy).max(1e-6);
            let t = (((fx - ax) * sx + (fy - ay) * sy) / l2).clamp(0.0, 1.0);
            let d2 = (fx - ax - sx * t).powi(2) + (fy - ay - sy * t).powi(2);
            let w = 1.0 / (d2 + 1.0);
            let l = l2.sqrt();
            let g = self.geoms.get(pi)?;
            let along = t0 + (t1 - t0) * t;
            match g.shapes {
                // The same expressions as `gallery::path`, so the plain flow is its bit for bit.
                None => {
                    dx += w * sx / l;
                    dy += w * sy / l;
                }
                Some([s0, s1]) => {
                    let (tx, ty) = (sx / l, sy / l);
                    let w0 = 1.0 - smoothstep(0.0, 0.5, along);
                    let w1 = smoothstep(0.5, 1.0, along);
                    let (mx, my) = (tx * (1.0 - w0 - w1) + s0.0 * w0 + s1.0 * w1, ty * (1.0 - w0 - w1) + s0.1 * w0 + s1.1 * w1);
                    let (ux, uy) = unit([mx, my]).unwrap_or((tx, ty));
                    dx += w * ux;
                    dy += w * uy;
                }
            }
            let base = match g.ends {
                None => g.speed.abs(),
                Some((e0, e1)) => e0 + (e1 - e0) * along,
            };
            len += w * base * (1.0 - g.taper.clamp(0.0, 100.0) / 100.0 * along);
            ws += w;
        }
        let m = (dx * dx + dy * dy).sqrt();
        let len = len / ws;
        if m.is_nan() || m < 1e-6 || len.is_nan() || len < 0.5 {
            return None;
        }
        Some((dx / m, dy / m, len))
    }
}

/// The knots as a polyline in document px: straight spans between corners, `steps` pieces (at
/// most, fewer for short curves) for a curved span. Knots that are not numbers are left out, and
/// so are handles that are not.
fn flatten(knots: &[Knot], doc: &impl Fn([f32; 2]) -> (f32, f32), steps: usize) -> Vec<(f32, f32)> {
    let finite = |q: [f32; 2]| q[0].is_finite() && q[1].is_finite();
    let knots: Vec<Knot> = knots
        .iter()
        .take(MAX_KNOTS)
        .filter(|k| finite(k.anchor))
        .map(|k| Knot { anchor: k.anchor, handle_in: k.handle_in.filter(|&h| finite(h)), handle_out: k.handle_out.filter(|&h| finite(h)) })
        .collect();
    if knots.is_empty() {
        return Vec::new();
    }
    let mut pts = vec![doc(knots[0].anchor)];
    for w in knots.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let (p0, p1, p2, p3) = (doc(a.anchor), doc(a.outgoing()), doc(b.incoming()), doc(b.anchor));
        let in_reach = |p: (f32, f32)| p.0.is_finite() && p.1.is_finite();
        if a.outgoing() == a.anchor && b.incoming() == b.anchor {
            pts.push(p3);
            continue;
        }
        let hull = (p1.0 - p0.0).hypot(p1.1 - p0.1) + (p2.0 - p1.0).hypot(p2.1 - p1.1) + (p3.0 - p2.0).hypot(p3.1 - p2.1);
        let n = if hull.is_finite() { ((hull / CURVE_PIECE).ceil() as usize).clamp(1, steps) } else { 1 };
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let u = 1.0 - t;
            let (c0, c1, c2, c3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            let p = (c0 * p0.0 + c1 * p1.0 + c2 * p2.0 + c3 * p3.0, c0 * p0.1 + c1 * p1.1 + c2 * p2.1 + c3 * p3.1);
            // Handles far out of float range overflow: keep the span's end then.
            pts.push(if in_reach(p) { p } else { p3 });
        }
    }
    pts
}

/// Path Blur with its extras.
pub(crate) fn run(src: &Image, out: Rect, ctx: &Ctx, paths: &[BlurPath], extras: &PathExtras) -> Vec<f32> {
    let n = src.ch;
    let mut res = src.crop(out);
    let clip = ctx.bounds.intersect(&src.rect);
    if paths.is_empty() || clip.is_empty() || n == 0 || n > MAXC {
        return res;
    }
    let flow = PathFlow::with_extras(paths, Some(extras), ctx.bounds);
    let rear = extras.mode == PathMode::RearSyncFlash;
    let mut acc = [0.0f32; MAXC];
    let mut end = [0.0f32; MAXC];
    for (i, px) in res.chunks_exact_mut(n).enumerate() {
        let (x, y) = xy(out, i);
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let Some((ux, uy, len)) = flow.at(fx, fy) else { continue };
        // Samples ~1.5 px apart (bilinear fills the gaps), capped for very long blurs.
        let steps = ((len / 1.5).ceil() as usize + 1).clamp(2, 64);
        acc[..n].fill(0.0);
        for j in 0..steps {
            let frac = j as f32 / (steps - 1) as f32;
            let o = if extras.centered { len * (frac - 0.5) } else { -len * frac };
            add_sample_premul(src, fx + ux * o, fy + uy * o, clip, ctx.alpha, &mut acc[..n]);
        }
        for v in acc.iter_mut().take(n) {
            *v /= steps as f32;
        }
        if rear {
            // The flash at the leading end of the blur.
            let o = if extras.centered { len / 2.0 } else { 0.0 };
            end[..n].fill(0.0);
            add_sample_premul(src, fx + ux * o, fy + uy * o, clip, ctx.alpha, &mut end[..n]);
            for c in 0..n {
                acc[c] += (end[c] - acc[c]) * REAR_FLASH;
            }
        }
        unpremul_px(&mut acc[..n], ctx.alpha);
        px.copy_from_slice(&acc[..n]);
    }
    res
}

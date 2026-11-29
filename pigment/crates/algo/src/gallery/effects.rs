//! Pigment: the Blur Gallery's Effects (Light Bokeh), Motion Effects (strobe) and Noise
//! panels (PORTS-B row 23, package B10), ported from the JavaScript Pigment
//! (`shared/pixels/blur-gallery.js`: `bokehLuts`, `addGrain`, the spin strobe).
//!
//! [`FilterParams::GalleryFx`] wraps one of the five gallery blurs with these effects, so the
//! blurs themselves (and every struct literal of them) stay as upstream has them. The engine
//! builds the wrapper only when an effect is on: with every effect off a gallery filter is
//! the plain variant, byte for byte.
//!
//! - **Light Bokeh** (Field, Iris, Tilt-Shift) boosts the highlights in the light range before
//!   the blur reads them, so they spread into bright discs; Bokeh Color raises their saturation.
//! - **Strobe** (Spin, Path) mixes `flashes` sharp copies, spread over the blur, into the
//!   continuous blur; each flash lasts `duration` degrees of the spin (for Path, that fraction
//!   of 360° of the blur length).
//! - **Noise** (all five) adds grain where the image was blurred, in proportion to the local blur
//!   (Photoshop restores the grain the blur removed). Every sample is a hash of the seed and the
//!   document position, so the result does not depend on the tiling.

use photocraft_color::ColorMode;
use photocraft_geom::Rect;
use serde::{Deserialize, Serialize};

use super::{PreparedIris, pin_distance, short_side, sigma_of};
use crate::fxutil::{MAXC, add_sample_premul, luma, ncol, smoothstep, unpremul_px, xy};
use crate::image::Image;
use crate::{BlurPath, Ctx, FieldPin, FilterParams, SpinPin};

#[cfg(test)]
mod tests;

/// Highlights in the light range are multiplied by up to `1 + BOKEH_GAIN` before the blur (the
/// JavaScript Pigment's constant: they clip back to white as discs).
const BOKEH_GAIN: f32 = 5.0;
/// Full-strength noise is this many levels of 255 (uniform: ±, gaussian: 2σ), as in the
/// JavaScript Pigment.
const GRAIN_LEVELS: f32 = 64.0;
/// Most flashes a strobe draws.
pub const MAX_FLASHES: u32 = 100;
/// Most samples a strobe reads per pixel, over all its flashes.
const MAX_FLASH_SAMPLES: usize = 256;
/// Local blurs (px) below this get no noise.
const NOISE_EPS: f32 = 0.02;

/// A Blur Gallery blur with its effects (the [`FilterParams::GalleryFx`] payload).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryFx {
    /// The blur: Tilt-Shift, Iris, Field, Spin or Path Blur.
    pub blur: FilterParams,
    #[serde(default)]
    pub effects: GalleryEffects,
}

/// The effect panels; the default is every effect off.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GalleryEffects {
    pub bokeh: Bokeh,
    pub strobe: Strobe,
    pub noise: GalleryNoise,
}

/// Effects › Light Bokeh, Bokeh Color and Light Range (Field, Iris and Tilt-Shift).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Bokeh {
    /// Light Bokeh, 0–100 %.
    pub light: f32,
    /// Bokeh Color, 0–100 %.
    pub color: f32,
    /// Light Range, levels 0–255 (low, high).
    pub range: [u8; 2],
}

impl Default for Bokeh {
    fn default() -> Self {
        Self { light: 0.0, color: 0.0, range: [191, 255] }
    }
}

/// Motion Effects › Strobe Strength, Strobe Flashes and Strobe Flash Duration (Spin and Path).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Strobe {
    /// Strobe Strength, 0–100 %: 0 is the continuous blur, 100 the flashes only.
    pub strength: f32,
    /// Strobe Flashes, 1–100.
    pub flashes: u32,
    /// Strobe Flash Duration, 1–360 degrees.
    pub duration_deg: f32,
}

impl Default for Strobe {
    fn default() -> Self {
        Self { strength: 0.0, flashes: 2, duration_deg: 10.0 }
    }
}

/// The Noise panel's type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NoiseKind {
    /// Per-pixel noise, uniform in ±amount.
    Uniform,
    /// Per-pixel noise, roughly normal (the JavaScript Pigment's default).
    #[default]
    Gaussian,
    /// Film grain: value noise in cells of Size, made patchy by Roughness.
    Grain,
}

/// Noise › Amount, Size, Roughness, Color, Highlights and Monochromatic (all five blurs).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GalleryNoise {
    pub kind: NoiseKind,
    /// Amount, 0–100 %.
    pub amount: f32,
    /// Size, 0–100 (Grain only): grain cells of `size / 10` px, at least one pixel.
    pub size: f32,
    /// Roughness, 0–100 % (Grain only): patchiness, from cells four times the grain's.
    pub roughness: f32,
    /// Color, 0–100 %: 0 is the same noise in every channel.
    pub color: f32,
    /// Highlights, 0–100 %: how much noise the highlights keep.
    pub highlights: f32,
    /// Monochromatic: the same noise in every channel, whatever Color says.
    pub mono: bool,
    pub seed: u32,
}

impl Default for GalleryNoise {
    fn default() -> Self {
        Self { kind: NoiseKind::Gaussian, amount: 0.0, size: 25.0, roughness: 50.0, color: 0.0, highlights: 0.0, mono: false, seed: 0 }
    }
}

/// A 0–100 % setting as a 0–1 fraction (0 when it is not a number).
fn unit(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 100.0) / 100.0 } else { 0.0 }
}

/// Whether `blur` is a lens blur (Field, Iris, Tilt-Shift: the ones with Effects).
fn is_lens(blur: &FilterParams) -> bool {
    matches!(blur, FilterParams::TiltShift { .. } | FilterParams::IrisBlur { .. } | FilterParams::FieldBlur { .. })
}

/// Whether `blur` is a motion blur (Spin, Path: the ones with Motion Effects).
fn is_motion(blur: &FilterParams) -> bool {
    matches!(blur, FilterParams::SpinBlur { .. } | FilterParams::PathBlur { .. })
}

impl GalleryEffects {
    /// Whether any effect changes `blur`'s output: Bokeh only on the lens blurs, the strobe only
    /// on Spin and Path, noise on all of them.
    pub fn active_for(&self, blur: &FilterParams) -> bool {
        let gallery = is_lens(blur) || is_motion(blur);
        (is_lens(blur) && unit(self.bokeh.light) > 0.0) || (is_motion(blur) && unit(self.strobe.strength) > 0.0) || (gallery && unit(self.noise.amount) > 0.0)
    }
}

/// Runs the blur with its effects: the bokeh boost of the source, the blur, the strobe, the noise.
pub(crate) fn run(src: &Image, out: Rect, ctx: &Ctx, fx: &GalleryFx) -> Vec<f32> {
    let e = &fx.effects;
    let boosted = if is_lens(&fx.blur) { bokeh_boost(src, ctx, &e.bokeh) } else { None };
    let mut res = blur(fx, boosted.as_ref().unwrap_or(src), out, ctx);
    let n = src.ch;
    let pixels = out.width() as usize * out.height() as usize;
    if n == 0 || res.len() != pixels.saturating_mul(n) {
        return res;
    }
    strobe(&fx.blur, src, out, ctx, &e.strobe, &mut res);
    add_noise(&fx.blur, out, ctx, &e.noise, &mut res);
    res
}

/// The blur itself (Path Blur's extras, package B11, plug in here).
fn blur(fx: &GalleryFx, src: &Image, out: Rect, ctx: &Ctx) -> Vec<f32> {
    crate::kernel(&fx.blur, src, out, ctx)
}

// ---- Bokeh ----

/// The source with its light-range highlights boosted (the JavaScript `bokehLuts` and
/// `loadRow`), or `None` when Light Bokeh is off or the colour model has no brightness to
/// boost (CMYK, Lab and Multichannel are left alone).
fn bokeh_boost(src: &Image, ctx: &Ctx, b: &Bokeh) -> Option<Image> {
    let amount = unit(b.light);
    if amount <= 0.0 {
        return None;
    }
    let rgb = match ctx.mode {
        ColorMode::Rgb | ColorMode::Indexed => true,
        ColorMode::Grayscale | ColorMode::Bitmap | ColorMode::Duotone => false,
        _ => return None,
    };
    let n = src.ch;
    let colors = if n == 0 { 0 } else { ncol(ctx, n) };
    if colors < if rgb { 3 } else { 1 } {
        return None;
    }
    let color = unit(b.color);
    let (lo, hi) = (f32::from(b.range[0].min(b.range[1])), f32::from(b.range[0].max(b.range[1])));
    let mut img = src.clone();
    for px in img.data.chunks_exact_mut(n) {
        let l = if rgb { 0.299 * px[0] + 0.587 * px[1] + 0.114 * px[2] } else { px[0] };
        let level = l * 255.0;
        // Soft edges, so the boost does not posterise at the range limits.
        let mut w = if lo <= 0.0 { 1.0 } else { smoothstep(lo - 8.0, lo + 8.0, level) };
        if hi < 255.0 {
            w *= 1.0 - smoothstep(hi - 8.0, hi + 8.0, level);
        }
        if w.is_nan() || w <= 0.0 {
            continue;
        }
        let gain = 1.0 + amount * BOKEH_GAIN * w;
        if rgb {
            let sat = 1.0 + color * 2.0 * w;
            for v in px.iter_mut().take(3) {
                *v = (l + (*v - l) * sat).max(0.0) * gain;
            }
        } else {
            px[0] *= gain;
        }
    }
    Some(img)
}

// ---- Strobe ----

/// Mixes the strobe's flashes into the continuous blur in `res`.
fn strobe(blur: &FilterParams, src: &Image, out: Rect, ctx: &Ctx, s: &Strobe, res: &mut [f32]) {
    let strength = unit(s.strength);
    if strength <= 0.0 {
        return;
    }
    let flashes = s.flashes.clamp(1, MAX_FLASHES) as usize;
    let duration = if s.duration_deg.is_finite() { s.duration_deg.clamp(1.0, 360.0) } else { 10.0 };
    match blur {
        FilterParams::SpinBlur { pins } => spin_flashes(src, out, ctx, pins, flashes, duration, strength, res),
        FilterParams::PathBlur { paths } => {
            let flow = PathFlow::new(paths, ctx.bounds);
            path_flashes(src, out, ctx, |x, y| flow.at(x, y), flashes, duration, strength, res);
        }
        _ => {}
    }
}

/// Centre of flash `f` of `count`, as a fraction of the blur from its middle (−½ … ½).
fn flash_centre(f: usize, count: usize) -> f32 {
    if count > 1 { f as f32 / (count - 1) as f32 - 0.5 } else { 0.0 }
}

/// Samples per flash: about one per `spacing` px of its `length`, within the per-pixel budget.
fn flash_samples(length: f32, spacing: f32, flashes: usize) -> usize {
    let budget = (MAX_FLASH_SAMPLES / flashes.max(1)).max(1);
    if length.is_finite() { ((length / spacing).ceil() as usize).clamp(1, budget) } else { 1 }
}

/// The geometry of a pixel inside a spin pin, as `gallery::spin` computes it.
struct SpinAt {
    /// Normalised ellipse coordinates of the pixel.
    u: f32,
    v: f32,
    /// The blur arc, radians.
    theta: f32,
    /// The pixel's distance from the centre along the larger radius, px.
    radius_px: f32,
    /// The rim feather (1 inside, 0 at the rim).
    k: f32,
    /// The pin's centre and rotation.
    cx: f32,
    cy: f32,
    sin: f32,
    cos: f32,
    rx: f32,
    ry: f32,
}

/// The first pin whose ellipse holds `(fx, fy)` (as `gallery::spin` picks it).
fn spin_at(fx: f32, fy: f32, b: Rect, ss: f32, pins: &[SpinPin]) -> Option<SpinAt> {
    pins.iter().find_map(|p| {
        let (e, u, v) = pin_distance(fx, fy, b, p.x, p.y, p.radius_x, p.radius_y, p.angle, 2.0);
        if !e.is_finite() || e >= 1.0 {
            return None;
        }
        let theta = p.blur_angle.clamp(0.0, 360.0).to_radians();
        let radius_px = (e * p.radius_x.max(p.radius_y) * ss).max(0.0);
        let angle_deg = if p.angle.is_finite() { p.angle } else { 0.0 };
        let (sin, cos) = angle_deg.to_radians().sin_cos();
        Some(SpinAt {
            u,
            v,
            theta: if theta.is_finite() { theta } else { 0.0 },
            radius_px,
            k: 1.0 - smoothstep(0.85, 1.0, e),
            cx: b.x0 as f32 + p.x * b.width() as f32,
            cy: b.y0 as f32 + p.y * b.height() as f32,
            sin,
            cos,
            rx: p.radius_x * ss,
            ry: p.radius_y * ss,
        })
    })
}

/// Spin Blur's strobe: each flash is a short arc of `duration` degrees centred on one of
/// `flashes` evenly spread positions of the blur arc.
#[allow(clippy::too_many_arguments)]
fn spin_flashes(src: &Image, out: Rect, ctx: &Ctx, pins: &[SpinPin], flashes: usize, duration: f32, strength: f32, res: &mut [f32]) {
    let n = src.ch;
    let b = ctx.bounds;
    let ss = short_side(b);
    let clip = b.intersect(&src.rect);
    if clip.is_empty() || n > MAXC {
        return;
    }
    let mut acc = [0.0f32; MAXC];
    let mut sharp = [0.0f32; MAXC];
    for (i, px) in res.chunks_exact_mut(n).enumerate() {
        let (x, y) = xy(out, i);
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let Some(at) = spin_at(fx, fy, b, ss, pins) else { continue };
        if at.theta <= 0.0 {
            continue;
        }
        let d = duration.to_radians().min(at.theta);
        let m = flash_samples(d * at.radius_px, 2.0, flashes);
        acc[..n].fill(0.0);
        for f in 0..flashes {
            let centre = at.theta * flash_centre(f, flashes);
            for j in 0..m {
                let phi = if m > 1 { centre + d * ((j as f32 + 0.5) / m as f32 - 0.5) } else { centre };
                let phi = phi.clamp(-at.theta / 2.0, at.theta / 2.0);
                let (sp, cp) = phi.sin_cos();
                let (ru, rv) = (at.u * cp - at.v * sp, at.u * sp + at.v * cp);
                let (lu, lv) = (ru * at.rx, rv * at.ry);
                let (sx, sy) = (at.cx + lu * at.cos - lv * at.sin, at.cy + lu * at.sin + lv * at.cos);
                add_sample_premul(src, sx, sy, clip, ctx.alpha, &mut acc[..n]);
            }
        }
        let count = (flashes * m) as f32;
        for v in acc.iter_mut().take(n) {
            *v /= count;
        }
        unpremul_px(&mut acc[..n], ctx.alpha);
        for (c, s) in sharp.iter_mut().enumerate().take(n) {
            *s = src.get(x, y, c);
        }
        for c in 0..n {
            // The flashes fade at the rim as the spin does, then replace part of the blur.
            let flash = sharp[c] + (acc[c] - sharp[c]) * at.k;
            px[c] += (flash - px[c]) * strength;
        }
    }
}

/// Path Blur's direction and length at a point: (unit x, unit y, length px).
pub(crate) type Flow = (f32, f32, f32);

/// Path Blur's strobe: `flashes` sharp copies spread along the blur, each `duration / 360` of
/// its length long. `flow` gives the blur's direction and length at a pixel centre.
#[allow(clippy::too_many_arguments)]
pub(crate) fn path_flashes(
    src: &Image,
    out: Rect,
    ctx: &Ctx,
    flow: impl Fn(f32, f32) -> Option<Flow>,
    flashes: usize,
    duration: f32,
    strength: f32,
    res: &mut [f32],
) {
    let n = src.ch;
    let clip = ctx.bounds.intersect(&src.rect);
    if clip.is_empty() || n > MAXC {
        return;
    }
    let mut acc = [0.0f32; MAXC];
    for (i, px) in res.chunks_exact_mut(n).enumerate() {
        let (x, y) = xy(out, i);
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let Some((ux, uy, len)) = flow(fx, fy) else { continue };
        if len.is_nan() || len < 0.5 {
            continue;
        }
        let dlen = len * duration / 360.0;
        let m = flash_samples(dlen, 1.5, flashes);
        acc[..n].fill(0.0);
        for f in 0..flashes {
            let centre = len * flash_centre(f, flashes);
            for j in 0..m {
                let o = if m > 1 { centre + dlen * ((j as f32 + 0.5) / m as f32 - 0.5) } else { centre };
                // Within the blur's own reach, so the halo stays the blur's.
                let o = o.clamp(-len / 2.0, len / 2.0);
                add_sample_premul(src, fx + ux * o, fy + uy * o, clip, ctx.alpha, &mut acc[..n]);
            }
        }
        let count = (flashes * m) as f32;
        for v in acc.iter_mut().take(n) {
            *v /= count;
        }
        unpremul_px(&mut acc[..n], ctx.alpha);
        for c in 0..n {
            px[c] += (acc[c] - px[c]) * strength;
        }
    }
}

/// Path Blur's flow field, computed as `gallery::path` does (inverse-distance weighted path
/// tangents, the speed tapered along each path).
pub(crate) struct PathFlow<'a> {
    paths: &'a [BlurPath],
    /// Segments in document space: (ax, ay, bx, by, path index, t0, t1 along the path).
    segs: Vec<(f32, f32, f32, f32, usize, f32, f32)>,
}

impl<'a> PathFlow<'a> {
    pub(crate) fn new(paths: &'a [BlurPath], b: Rect) -> Self {
        let (bw, bh) = (b.width() as f32, b.height() as f32);
        let mut segs = Vec::new();
        for (pi, p) in paths.iter().enumerate() {
            let pts: Vec<(f32, f32)> = p.points.iter().map(|q| (b.x0 as f32 + q[0] * bw, b.y0 as f32 + q[1] * bh)).collect();
            let total: f32 = pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum::<f32>().max(1e-3);
            let mut run = 0.0;
            for w in pts.windows(2) {
                let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
                segs.push((w[0].0, w[0].1, w[1].0, w[1].1, pi, run / total, (run + l) / total));
                run += l;
            }
        }
        Self { paths, segs }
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
            let p = self.paths.get(pi)?;
            let along = t0 + (t1 - t0) * t;
            dx += w * sx / l;
            dy += w * sy / l;
            len += w * p.speed.abs() * (1.0 - p.taper.clamp(0.0, 100.0) / 100.0 * along);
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

// ---- Noise ----

/// How much each pixel was blurred, in px: what the noise follows.
enum BlurAmount<'a> {
    None,
    TiltShift { blur: f32, cx: f32, cy: f32, nx: f32, ny: f32, ss: f32, f0: f32, f1: f32 },
    Iris(Vec<PreparedIris>),
    Field(Vec<(f32, f32, f32)>),
    Spin { pins: &'a [SpinPin], b: Rect, ss: f32 },
    Path(PathFlow<'a>),
}

impl<'a> BlurAmount<'a> {
    /// The geometry of `blur`, as its kernel in `gallery` computes it.
    fn new(blur: &'a FilterParams, b: Rect) -> Self {
        let ss = short_side(b);
        match blur {
            FilterParams::TiltShift { blur, center_x, center_y, angle, focus, transition } => {
                let (s, c) = angle.to_radians().sin_cos();
                BlurAmount::TiltShift {
                    blur: sigma_of(*blur).max(0.0) / 0.6,
                    cx: b.x0 as f32 + center_x * b.width() as f32,
                    cy: b.y0 as f32 + center_y * b.height() as f32,
                    nx: s,
                    ny: c,
                    ss,
                    f0: focus.max(0.0),
                    f1: focus.max(0.0) + transition.max(1e-3),
                }
            }
            FilterParams::IrisBlur { pins } => BlurAmount::Iris(pins.iter().map(|p| PreparedIris::new(p, b)).collect()),
            FilterParams::FieldBlur { pins } => BlurAmount::Field(field_points(pins, b)),
            FilterParams::SpinBlur { pins } => BlurAmount::Spin { pins, b, ss },
            FilterParams::PathBlur { paths } => BlurAmount::Path(PathFlow::new(paths, b)),
            _ => BlurAmount::None,
        }
    }

    /// The blur at the pixel centre `(x, y)`, px.
    fn at(&self, x: f32, y: f32) -> f32 {
        let px = match self {
            BlurAmount::None => 0.0,
            BlurAmount::TiltShift { blur, cx, cy, nx, ny, ss, f0, f1 } => {
                let d = ((x - cx) * nx + (y - cy) * ny).abs() / ss;
                blur * smoothstep(*f0, *f1, d)
            }
            BlurAmount::Iris(pins) if pins.is_empty() => 0.0,
            BlurAmount::Iris(pins) => pins.iter().map(|p| p.sigma(x, y)).fold(f32::MAX, f32::min) / 0.6,
            BlurAmount::Field(pts) if pts.is_empty() => 0.0,
            BlurAmount::Field(pts) => {
                let (mut ws, mut s) = (0.0f32, 0.0f32);
                for &(px, py, sg) in pts {
                    let w = 1.0 / ((x - px).powi(2) + (y - py).powi(2) + 1.0);
                    ws += w;
                    s += w * sg;
                }
                s / ws / 0.6
            }
            BlurAmount::Spin { pins, b, ss } => spin_at(x, y, *b, *ss, pins).map_or(0.0, |at| at.theta * at.radius_px * at.k),
            BlurAmount::Path(flow) => flow.at(x, y).map_or(0.0, |(_, _, len)| len),
        };
        if px.is_finite() { px } else { 0.0 }
    }
}

fn field_points(pins: &[FieldPin], b: Rect) -> Vec<(f32, f32, f32)> {
    pins.iter().map(|p| (b.x0 as f32 + p.x * b.width() as f32, b.y0 as f32 + p.y * b.height() as f32, sigma_of(p.blur))).collect()
}

/// A position-stable 32-bit hash (the JavaScript Pigment's `hash3`).
fn hash3(x: i32, y: i32, z: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d).wrapping_add((y as u32).wrapping_mul(0x1656_67b1)).wrapping_add(z.wrapping_mul(0x9e37_79b1));
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

/// A zero-mean noise value from a hash: uniform in −1…1, or roughly normal with σ ≈ 0.5 (four
/// bytes summed).
fn noise_value(h: u32, gaussian: bool) -> f32 {
    if gaussian {
        let sum = (h & 255) + ((h >> 8) & 255) + ((h >> 16) & 255) + (h >> 24);
        ((sum as f32) / 255.0 - 2.0) * 0.866
    } else {
        (f64::from(h) / 2_147_483_648.0 - 1.0) as f32
    }
}

/// Value noise: bilinear between the lattice values of cells of `cell` px.
fn value_noise(x: i32, y: i32, cell: f32, seed: u32, gaussian: bool) -> f32 {
    let (u, v) = (x as f32 / cell, y as f32 / cell);
    let (x0, y0) = (u.floor(), v.floor());
    let (fx, fy) = (u - x0, v - y0);
    let (x0, y0) = (x0 as i32, y0 as i32);
    let a = noise_value(hash3(x0, y0, seed), gaussian);
    let b = noise_value(hash3(x0.wrapping_add(1), y0, seed), gaussian);
    let c = noise_value(hash3(x0, y0.wrapping_add(1), seed), gaussian);
    let e = noise_value(hash3(x0.wrapping_add(1), y0.wrapping_add(1), seed), gaussian);
    // Bilinear mixing lowers the variance between lattice points; 1.5 brings the average back.
    (a + (b - a) * fx + (c - a + (a - b - c + e) * fx) * fy) * 1.5
}

/// The brightness the Highlights setting reads (0 where the model has none to read).
fn lightness(ctx: &Ctx, px: &[f32]) -> f32 {
    match ctx.mode {
        ColorMode::Rgb | ColorMode::Indexed if px.len() >= 3 => luma(ctx, px),
        ColorMode::Grayscale | ColorMode::Bitmap | ColorMode::Duotone | ColorMode::Lab if !px.is_empty() => px[0],
        ColorMode::Cmyk if px.len() >= 4 => luma(ctx, px),
        _ => 0.0,
    }
}

/// Adds the Noise panel's noise to `res`, where the image was blurred (the JavaScript `addGrain`).
fn add_noise(blur: &FilterParams, out: Rect, ctx: &Ctx, nz: &GalleryNoise, res: &mut [f32]) {
    let level = unit(nz.amount);
    let n = if out.is_empty() { 0 } else { res.len() / (out.width() as usize * out.height() as usize) };
    if level <= 0.0 || n == 0 {
        return;
    }
    let colors = ncol(ctx, n);
    // Lab's a and b are not intensities: only lightness gets noise there.
    let channels = if ctx.mode == ColorMode::Lab { colors.min(1) } else { colors };
    if channels == 0 {
        return;
    }
    let amplitude = level * GRAIN_LEVELS / 255.0;
    let grain = nz.kind == NoiseKind::Grain;
    let gaussian = nz.kind != NoiseKind::Uniform;
    let cell = if grain && nz.size.is_finite() { (nz.size.clamp(0.0, 100.0) / 10.0).max(1.0) } else { 1.0 };
    let white = cell <= 1.0;
    let rough = if grain { unit(nz.roughness) } else { 0.0 };
    let color = if nz.mono || channels < 2 { 0.0 } else { unit(nz.color) };
    let keep = unit(nz.highlights);
    let seed = nz.seed;
    let sample = |x: i32, y: i32, s: u32| if white { noise_value(hash3(x, y, s), gaussian) } else { value_noise(x, y, cell, s, gaussian) };
    let amount = BlurAmount::new(blur, ctx.bounds);
    for (i, px) in res.chunks_exact_mut(n).enumerate() {
        if ctx.alpha && (px[n - 1].is_nan() || px[n - 1] <= 0.0) {
            continue;
        }
        let (x, y) = xy(out, i);
        let blurred = amount.at(x as f32 + 0.5, y as f32 + 0.5);
        if blurred <= NOISE_EPS {
            continue;
        }
        let mut g = amplitude * if blurred >= 1.5 { 1.0 } else { smoothstep(0.0, 1.5, blurred) };
        if rough > 0.0 {
            let patch = value_noise(x, y, cell * 4.0, seed.wrapping_add(101), false);
            g *= (1.0 - rough + 2.0 * rough * (patch * 0.5 + 0.5)).max(0.0);
        }
        if keep < 1.0 {
            let l = lightness(ctx, px) * 255.0;
            if l > 128.0 {
                g *= 1.0 - (1.0 - keep) * smoothstep(128.0, 255.0, l);
            }
        }
        let mono = sample(x, y, seed);
        for (c, v) in px.iter_mut().enumerate().take(channels) {
            let noise = if color > 0.0 { mono * (1.0 - color) + color * sample(x, y, seed.wrapping_add(17 + 14 * c as u32)) } else { mono };
            *v = (*v + g * noise).max(0.0);
        }
    }
}

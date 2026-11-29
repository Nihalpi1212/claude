//! Pigment: Filter › Sharpen › Shake Reduction (PORTS-B row 28).
//!
//! Ported from the JavaScript Pigment (`filters-more-a.js`: `lineKernel`, `estimateShakeKernel`,
//! `noiseConstant`, `wienerDeconvolve`, `shakeReduction`):
//! 1. the blur trace is estimated once per apply from the cepstrum of the sharpest tiles (at most
//!    512 px) of the luma: a straight motion of L px puts a negative spike at quefrency L along
//!    the motion, and nothing is done when no spike stands clear of the image's own structure;
//! 2. every colour channel is deconvolved with a regularised Wiener filter (constrained least
//!    squares: the regulariser grows with the Laplacian, so the frequencies near the trace's
//!    spectral zeros ring less) in padded FFT tiles, so a large image never needs one whole-image
//!    FFT, and the tiles are independent of each other;
//! 3. Smoothing damps the ringing with a small bilateral pass; Artifact Suppression fades the
//!    result out where the original is flat.
//!
//! With trace regions (Photoshop's Advanced mode) each region gets its own trace, estimated in
//! the region with its own bounds, and the deconvolved results blend by inverse squared distance
//! to the region centres. Alpha is never changed, and transparent pixels keep their colours.

pub use crate::coverage::Error;
use crate::{Ctx, image::Image};
use photocraft_geom::Rect;
use photocraft_raster::{Interrupt, Surface};
use rustfft::{Fft, FftPlanner, num_complex::Complex};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[cfg(test)]
mod tests;

/// The most trace regions one apply estimates (each costs a kernel estimate and a deconvolution).
pub const MAX_REGIONS: usize = 8;
/// Blur Trace Bounds, in px: Photoshop's range.
pub const TRACE_BOUNDS: std::ops::RangeInclusive<f32> = 10.0..=199.0;

const TILE_MAX: usize = 512;
const TILE_MIN: usize = 32;
const SIGNIFICANCE: f64 = 6.0;
const LEAD: f64 = 1.35;
const ANISOTROPY: f64 = 1.6;
/// Noise-to-signal constants of the presets. Below about 1e-2 the restored ringing costs more
/// than the recovered detail gains, so Auto never goes under 1.2e-2 (JS).
const NOISE_LOW: f64 = 5e-3;
const NOISE_MEDIUM: f64 = 1.5e-2;
const NOISE_HIGH: f64 = 5e-2;
const CLS_A: f64 = 1.0;
const CLS_B: f64 = 4.0;
/// Reach of the Smoothing and Artifact Suppression passes around an output pixel.
const POST: usize = 3;
/// The largest FFT side of a deconvolution tile, and the smallest core it keeps.
const MAX_FFT: usize = 2048;
const MIN_CORE: usize = 512;
/// The bytes of deconvolution tiles in flight at once (each holds its window and its spectrum).
const TILE_BUDGET: usize = 768 << 20;
/// The most luma samples the estimate reads (a 64 MP region).
const MAX_PLANE: u64 = 64 * 1024 * 1024;

type Number = Complex<f64>;
/// A found trace and the centre of the region it was estimated in.
type Trace = (f64, f64, ShakeKernel);

/// Photoshop's Source Noise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceNoise {
    /// Measured from the image's luma (the median absolute 3×3 residual).
    #[default]
    Auto,
    Low,
    Medium,
    High,
}

/// One blur trace region: `rect` is `[x, y, width, height]` in document pixels, `bounds` its own
/// Blur Trace Bounds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ShakeRegion {
    pub rect: [i32; 4],
    pub bounds: f32,
}

impl Default for ShakeRegion {
    fn default() -> Self {
        Self { rect: [0; 4], bounds: 41.0 }
    }
}

impl ShakeRegion {
    /// The region as a document rectangle (empty when its size is not positive).
    pub fn area(&self) -> Rect {
        let [x, y, w, h] = self.rect;
        Rect::from_xywh(x, y, w.max(0) as u32, h.max(0) as u32)
    }
}

/// The settings of Shake Reduction (the [`crate::FilterParams::ShakeReduction`] payload).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ShakeOptions {
    /// The longest blur trace searched for, in px (10–199).
    pub trace_bounds: f32,
    pub source_noise: SourceNoise,
    /// 0–100: the bilateral ringing damper.
    pub smoothing: f32,
    /// 0–100: how far the result fades back to the original where the original is flat.
    pub artifact_suppression: f32,
    /// Advanced: trace regions. Empty: one trace for the whole area.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<ShakeRegion>,
}

impl Default for ShakeOptions {
    fn default() -> Self {
        Self { trace_bounds: 41.0, source_noise: SourceNoise::Auto, smoothing: 30.0, artifact_suppression: 30.0, regions: Vec::new() }
    }
}

fn clamp_or(v: f32, range: std::ops::RangeInclusive<f32>, default: f32) -> f32 {
    if v.is_finite() { v.clamp(*range.start(), *range.end()) } else { default }
}

/// Blur Trace Bounds in range (a non-finite value is the default 41).
pub fn trace_bounds(v: f32) -> f32 {
    clamp_or(v, TRACE_BOUNDS, 41.0)
}

/// An estimated (or given) straight blur trace: a normalised, anti-aliased line `size` px square,
/// centred on `(half, half)`.
#[derive(Clone, Debug, PartialEq)]
pub struct ShakeKernel {
    /// Trace length in px.
    pub length: f32,
    /// Trace direction in degrees (image axes, y down), in `(-180, 180]`.
    pub angle: f32,
    pub size: usize,
    pub half: usize,
    /// `size × size` weights, summing to 1.
    pub data: Vec<f32>,
}

/// The anti-aliased, normalised line kernel of `length` px at `angle` degrees (JS `lineKernel`).
pub fn line_kernel(length: f32, angle: f32) -> ShakeKernel {
    let length = if length.is_finite() { length.clamp(0.0, 2.0 * TRACE_BOUNDS.end()) } else { 0.0 };
    let angle = if angle.is_finite() { angle } else { 0.0 };
    let half = (length / 2.0).ceil() as usize + 1;
    let size = 2 * half + 1;
    let (uy, ux) = f64::from(angle).to_radians().sin_cos();
    let l2 = f64::from(length) / 2.0;
    let mut data = vec![0.0f32; size * size];
    let mut sum = 0.0f64;
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (x as f64 - half as f64, y as f64 - half as f64);
            let along = px * ux + py * uy;
            let across = (-px * uy + py * ux).abs();
            let w = (1.0 - across).clamp(0.0, 1.0) * (l2 - along.abs() + 0.5).clamp(0.0, 1.0);
            data[y * size + x] = w as f32;
            sum += w;
        }
    }
    if sum <= 0.0 {
        data[half * size + half] = 1.0;
        sum = 1.0;
    }
    for v in &mut data {
        *v = (f64::from(*v) / sum) as f32;
    }
    ShakeKernel { length, angle, size, half, data }
}

/// A luma plane (0–1, transparent pixels 0) over `rect`.
struct Plane {
    rect: Rect,
    w: usize,
    data: Vec<f32>,
}

impl Plane {
    /// The sample at document `(x, y)`, which must lie inside.
    fn at(&self, x: i32, y: i32) -> f32 {
        let i = (i64::from(y) - i64::from(self.rect.y0)) as usize * self.w + (i64::from(x) - i64::from(self.rect.x0)) as usize;
        self.data.get(i).copied().unwrap_or(0.0)
    }
}

fn pixel_luma(ctx: &Ctx, ch: usize, px: &[f32]) -> f32 {
    if ctx.alpha && px.get(ch - 1).is_none_or(|a| *a <= 0.0) {
        return 0.0;
    }
    let l = crate::fxutil::luma(ctx, px);
    if l.is_finite() { l } else { 0.0 }
}

fn checked_pixels(r: Rect) -> Result<usize, Error> {
    let n = r.size().area();
    if r.is_empty() || n > MAX_PLANE || r.width() > 65_536 || r.height() > 65_536 {
        return Err(Error::WorkspaceLimit);
    }
    Ok(n as usize)
}

/// The luma of `r`, read in strips so a large region never needs its float pixels at once.
fn luma_plane(s: &Surface, r: Rect, ctl: &Interrupt<'_>) -> Result<Plane, Error> {
    let n = checked_pixels(r)?;
    let fmt = s.format();
    let ch = s.channels();
    let ctx = Ctx { bounds: r, mode: fmt.mode, alpha: fmt.alpha };
    let mut data = Vec::new();
    data.try_reserve_exact(n).map_err(|_| Error::Allocation)?;
    let mut y = r.y0;
    while y < r.y1 {
        if ctl.cancelled() {
            return Err(Error::Cancelled);
        }
        let y1 = (i64::from(y) + 64).min(i64::from(r.y1)) as i32;
        let strip = s.try_read_region(Rect::new(r.x0, y, r.x1, y1)).map_err(|_| Error::Allocation)?;
        data.extend(strip.chunks_exact(ch).map(|px| pixel_luma(&ctx, ch, px)));
        photocraft_raster::scratch::give(strip);
        y = y1;
    }
    Ok(Plane { rect: r, w: r.width() as usize, data })
}

/// Square FFTs of one side, forward and inverse.
#[derive(Clone)]
struct Ffts {
    n: usize,
    forward: Arc<dyn Fft<f64>>,
    inverse: Arc<dyn Fft<f64>>,
}

impl Ffts {
    fn new(n: usize) -> Self {
        let mut planner = FftPlanner::<f64>::new();
        Self { n, forward: planner.plan_fft_forward(n), inverse: planner.plan_fft_inverse(n) }
    }

    /// The 2-D transform of the row-major `n × n` `buf` (unnormalised).
    fn run(&self, buf: &mut [Number], inverse: bool) {
        let fft = if inverse { &self.inverse } else { &self.forward };
        let mut scratch = vec![Number::default(); fft.get_inplace_scratch_len()];
        fft.process_with_scratch(buf, &mut scratch);
        transpose(buf, self.n);
        fft.process_with_scratch(buf, &mut scratch);
        transpose(buf, self.n);
    }
}

fn transpose(buf: &mut [Number], n: usize) {
    for y in 0..n {
        for x in y + 1..n {
            buf.swap(y * n + x, x * n + y);
        }
    }
}

/// Candidate tiles of side `n` on a half-tile grid over `g`, sharpest first (gradient energy).
fn candidates(plane: &Plane, g: Rect, n: usize) -> Vec<(f64, i32, i32)> {
    let stride = (n / 2).max(1);
    let (gw, gh) = (g.width() as usize, g.height() as usize);
    let mut out = Vec::new();
    for ty in (0..=gh - n).step_by(stride) {
        for tx in (0..=gw - n).step_by(stride) {
            let (x0, y0) = (g.x0 + tx as i32, g.y0 + ty as i32);
            let mut e = 0.0f64;
            for y in (y0..y0 + n as i32 - 1).step_by(2) {
                for x in (x0..x0 + n as i32 - 1).step_by(2) {
                    let v = plane.at(x, y);
                    e += f64::from((plane.at(x + 1, y) - v).abs() + (plane.at(x, y + 1) - v).abs());
                }
            }
            out.push((e, x0, y0));
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.2, a.1).cmp(&(b.2, b.1))));
    out
}

/// The averaged real cepstrum of the luma of the tiles at `starts` (each `n` px square).
fn cepstrum(plane: &Plane, starts: &[(i32, i32)], ffts: &Ffts) -> Vec<f64> {
    let n = ffts.n;
    let win: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * (i as f64 + 0.5) / n as f64).cos()).collect();
    let mut cep = vec![0.0f64; n * n];
    let mut buf = vec![Number::default(); n * n];
    for &(x0, y0) in starts {
        let mut mean = 0.0f64;
        for y in 0..n {
            for x in 0..n {
                mean += f64::from(plane.at(x0 + x as i32, y0 + y as i32));
            }
        }
        mean /= (n * n) as f64;
        for y in 0..n {
            for x in 0..n {
                let v = f64::from(plane.at(x0 + x as i32, y0 + y as i32)) - mean;
                buf[y * n + x] = Number::new(v * win[x] * win[y], 0.0);
            }
        }
        ffts.run(&mut buf, false);
        let power: Vec<f64> = buf.iter().map(|c| c.norm_sqr()).collect();
        let eps = power.iter().copied().fold(0.0, f64::max) * 1e-9 + 1e-30;
        for (b, p) in buf.iter_mut().zip(&power) {
            *b = Number::new((p + eps).ln(), 0.0);
        }
        ffts.run(&mut buf, true);
        for (c, b) in cep.iter_mut().zip(&buf) {
            *c += b.re / starts.len() as f64;
        }
    }
    cep
}

/// The cepstrum's annulus `3 ≤ |q| ≤ max_q` in the upper half plane: `(value, qx, qy)`.
fn annulus(cep: &[f64], n: usize, max_q: i32) -> Vec<(f64, i32, i32)> {
    let mut out = Vec::new();
    for qy in 0..=max_q {
        for qx in -max_q..=max_q {
            let q2 = qx * qx + qy * qy;
            if (qy == 0 && qx <= 0) || !(9..=max_q * max_q).contains(&q2) {
                continue;
            }
            let col = (qx + n as i32).rem_euclid(n as i32) as usize;
            out.push((cep[qy as usize * n + col], qx, qy));
        }
    }
    out
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// Gradient energy across the direction `(ux, uy)` over along it, in the `n`-px tile at `(x0, y0)`:
/// a linear blur flattens the gradients along its motion.
fn anisotropy(plane: &Plane, (x0, y0): (i32, i32), n: usize, (ux, uy): (f64, f64)) -> f64 {
    let (mut along, mut across) = (0.0f64, 0.0f64);
    for y in y0 + 1..y0 + n as i32 - 1 {
        for x in x0 + 1..x0 + n as i32 - 1 {
            let gx = f64::from(plane.at(x + 1, y) - plane.at(x - 1, y));
            let gy = f64::from(plane.at(x, y + 1) - plane.at(x, y - 1));
            let (ga, gc) = (gx * ux + gy * uy, -gx * uy + gy * ux);
            along += ga * ga;
            across += gc * gc;
        }
    }
    if along > 0.0 { across / along } else { f64::INFINITY }
}

/// The spike's sub-pixel length: a parabola through it and its neighbours on the dominant axis.
fn refine(cep: &[f64], n: usize, (bx, by): (i32, i32), best: f64) -> f64 {
    let at = |qx: i32, qy: i32| cep[qy.rem_euclid(n as i32) as usize * n + qx.rem_euclid(n as i32) as usize];
    let (ax, ay) = if bx.abs() >= by.abs() { (if bx < 0 { -1 } else { 1 }, 0) } else { (0, 1) };
    let (vm, vp) = (at(bx - ax, by - ay), at(bx + ax, by + ay));
    let den = vm - 2.0 * best + vp;
    let off = if den > 1e-12 { (0.5 * (vm - vp) / den).clamp(-0.5, 0.5) } else { 0.0 };
    (f64::from(bx) + off * f64::from(ax)).hypot(f64::from(by) + off * f64::from(ay))
}

/// The blur trace of `g` (inside `plane`), or `None` when no significant straight trace shorter
/// than `bounds` px is found (JS `estimateShakeKernel`).
fn estimate(plane: &Plane, g: Rect, bounds: f32) -> Option<ShakeKernel> {
    let g = g.intersect(&plane.rect);
    let mut n = TILE_MAX;
    while n > g.width().min(g.height()) as usize {
        n >>= 1;
    }
    if n < TILE_MIN {
        return None;
    }
    let cands = candidates(plane, g, n);
    let starts: Vec<(i32, i32)> = cands.iter().take(3).map(|c| (c.1, c.2)).collect();
    let first = *starts.first()?;
    let ffts = Ffts::new(n);
    let cep = cepstrum(plane, &starts, &ffts);
    let max_q = (trace_bounds(bounds) as i32).min(n as i32 / 2 - 2);
    let vals = annulus(&cep, n, max_q);
    if vals.len() < 8 {
        return None;
    }
    let &(best, bx, by) = vals.iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
    let med = median(vals.iter().map(|v| v.0).collect());
    let mad = (median(vals.iter().map(|v| (v.0 - med).abs()).collect()) * 1.4826).max(1e-12);
    // The runner-up at least 3 px from the winner and from its mirror: a real trace stands clear.
    let far = |qx: i32, qy: i32| (qx - bx).pow(2) + (qy - by).pow(2) >= 9 && (qx + bx).pow(2) + (qy + by).pow(2) >= 9;
    let second = vals.iter().filter(|v| far(v.1, v.2)).map(|v| v.0).fold(f64::INFINITY, f64::min);
    let significance = (med - best) / mad;
    let lead = if second < med { (med - best) / (med - second) } else { f64::INFINITY };
    let angle = f64::from(by).atan2(f64::from(bx));
    let aniso = anisotropy(plane, first, n, (angle.cos(), angle.sin()));
    if significance < SIGNIFICANCE || lead < LEAD || aniso < ANISOTROPY {
        return None;
    }
    let length = refine(&cep, n, (bx, by), best);
    Some(line_kernel(length as f32, angle.to_degrees() as f32))
}

/// The blur trace of `rect` in `surface`'s luma, searched up to `trace_bounds` px (10–199), or
/// `None` when the area shows no significant straight camera shake (too small an area included:
/// the estimate needs a 32 px square at least).
pub fn estimate_kernel(surface: &Surface, rect: Rect, trace_bounds: f32) -> Option<ShakeKernel> {
    let plane = luma_plane(surface, rect, &Interrupt::NONE).ok()?;
    estimate(&plane, rect, trace_bounds)
}

/// The Wiener noise-to-signal constant: a preset, or Auto from the median absolute residual of
/// the luma against its 8 neighbours, sampled at up to 4096 points of `g` (JS `noiseConstant`).
fn noise_constant(plane: &Plane, g: Rect, noise: SourceNoise) -> f64 {
    match noise {
        SourceNoise::Low => return NOISE_LOW,
        SourceNoise::Medium => return NOISE_MEDIUM,
        SourceNoise::High => return NOISE_HIGH,
        SourceNoise::Auto => {}
    }
    let g = g.intersect(&plane.rect);
    let (w, h) = (g.width() as usize, g.height() as usize);
    let inner = w.saturating_sub(2) * h.saturating_sub(2);
    let count = inner.min(4096);
    if count == 0 {
        return NOISE_LOW;
    }
    let step = (inner / count).max(1);
    let res: Vec<f64> = (0..count)
        .map(|k| {
            let q = k * step;
            let (x, y) = (g.x0 + 1 + (q % (w - 2)) as i32, g.y0 + 1 + (q / (w - 2)) as i32);
            let mut nb = 0.0f32;
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                nb += plane.at(x + dx, y + dy);
            }
            f64::from((plane.at(x, y) - nb / 8.0).abs())
        })
        .collect();
    let sigma = median(res) * 1.4826;
    (sigma * sigma * 16.0).clamp(1.2e-2, 5e-2)
}

/// `W = conj(H) / (|H|² + K (A + B P²))` for the kernel centred on (0, 0) with wrap, P the
/// discrete Laplacian's response (JS `wienerDeconvolve`).
fn wiener_filter(k: &ShakeKernel, ffts: &Ffts, noise: f64) -> Vec<Number> {
    let n = ffts.n;
    let mut h = vec![Number::default(); n * n];
    for y in 0..k.size {
        for x in 0..k.size {
            let v = f64::from(k.data[y * k.size + x]);
            let (yy, xx) = ((y as i64 - k.half as i64).rem_euclid(n as i64) as usize, (x as i64 - k.half as i64).rem_euclid(n as i64) as usize);
            h[yy * n + xx].re += v;
        }
    }
    ffts.run(&mut h, false);
    let lap: Vec<f64> = (0..n).map(|i| 2.0 - 2.0 * (std::f64::consts::TAU * i as f64 / n as f64).cos()).collect();
    for v in 0..n {
        for u in 0..n {
            let p = (lap[u] + lap[v]) / 8.0;
            let c = &mut h[v * n + u];
            let den = c.norm_sqr() + noise * (CLS_A + CLS_B * p * p);
            *c = c.conj() / den;
        }
    }
    h
}

/// The geometry of the deconvolution tiles: FFT side `n`, `pad` px of real neighbours read on
/// each side (the circular wrap only touches discarded borders), and the `core` written.
#[derive(Clone, Copy, Debug)]
struct Tiling {
    n: usize,
    pad: usize,
    core: usize,
}

impl Tiling {
    /// The regularised inverse of a trace rings on for about `1.4 × size / √K` px (measured: the
    /// response beyond it sums below 2e-3), so that much real neighbourhood makes a tile's core
    /// match a whole-image deconvolution within 1/255. Capped for the longest traces and the
    /// lowest noise, where the far tail is cut.
    fn for_kernels(kernels: &[Trace], noise: f64) -> Self {
        let size = kernels.iter().map(|k| k.2.size).max().unwrap_or(1) as f64;
        let reach = (1.4 * size / noise.max(1e-6).sqrt()).ceil().min(MAX_FFT as f64) as usize;
        let pad = (reach + 8 + POST).min((MAX_FFT - MIN_CORE) / 2);
        let mut n = 256;
        while n < 3 * pad && n < MAX_FFT {
            n <<= 1;
        }
        Self { n, pad, core: n - 2 * pad }
    }

    /// How many tiles may be in flight at once.
    fn parallel(self, ch: usize) -> usize {
        let per = self.n * self.n * (16 + 4 * ch) + (self.core + 2 * POST).pow(2) * 4 * (ch + 2);
        (TILE_BUDGET / per.max(1)).max(1)
    }

    /// The tiling `tiles` asks for: `self`, one tile covering all of `area`, or a given core.
    fn with(self, tiles: Tiles, area: Rect) -> Self {
        let core = match tiles {
            Tiles::Auto => return self,
            Tiles::Whole => area.width().max(area.height()) as usize,
            Tiles::Test { core, .. } => core.max(1),
        };
        Self { n: (core + 2 * self.pad).next_power_of_two(), pad: self.pad, core }
    }
}

/// Everything a tile needs, shared by all of them.
struct Plan {
    tiling: Tiling,
    ffts: Ffts,
    /// Per kernel: its centre and its Wiener filter.
    filters: Vec<(f64, f64, Vec<Number>)>,
    ctx: Ctx,
    ch: usize,
    colours: usize,
    domain: Rect,
    /// Bilateral radius and colour threshold (0–1).
    smoothing: Option<(i32, f32)>,
    /// The local standard deviation (0–1) at and above which the result is kept whole.
    suppression: Option<f32>,
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A plane of `rect`'s samples, row-major, one value per pixel.
struct Grid {
    rect: Rect,
    w: usize,
    data: Vec<f32>,
}

impl Grid {
    fn new(rect: Rect) -> Self {
        Self { rect, w: rect.width() as usize, data: vec![0.0; rect.width() as usize * rect.height() as usize] }
    }
    fn idx(&self, x: i32, y: i32) -> usize {
        (y - self.rect.y0) as usize * self.w + (x - self.rect.x0) as usize
    }
    fn at(&self, x: i32, y: i32) -> f32 {
        self.data[self.idx(x, y)]
    }
}

impl Plan {
    /// The deconvolved colour channels of `src` (the padded window) over `grown`, kernels blended.
    fn deconvolve(&self, src: &Image, grown: Rect) -> Vec<Grid> {
        let n = self.tiling.n;
        let scale = 1.0 / (n * n) as f64;
        let mut out: Vec<Grid> = (0..self.colours).map(|_| Grid::new(grown)).collect();
        let mut weights = Grid::new(grown);
        let mut buf = vec![Number::default(); n * n];
        for (cx, cy, filter) in &self.filters {
            let w = if self.filters.len() == 1 { None } else { Some(self.weights(grown, (*cx, *cy))) };
            for c in (0..self.colours).step_by(2) {
                let pair = c + 1 < self.colours;
                for (b, px) in buf.iter_mut().zip(src.data.chunks_exact(self.ch)) {
                    *b = Number::new(f64::from(px[c]), if pair { f64::from(px[c + 1]) } else { 0.0 });
                }
                self.ffts.run(&mut buf, false);
                for (b, f) in buf.iter_mut().zip(filter) {
                    *b *= f;
                }
                self.ffts.run(&mut buf, true);
                for y in grown.y0..grown.y1 {
                    for x in grown.x0..grown.x1 {
                        let v = buf[(y - src.rect.y0) as usize * n + (x - src.rect.x0) as usize] * scale;
                        let i = out[c].idx(x, y);
                        let k = w.as_ref().map_or(1.0, |w| w.data[i]);
                        out[c].data[i] += v.re as f32 * k;
                        if pair {
                            out[c + 1].data[i] += v.im as f32 * k;
                        }
                    }
                }
            }
            if let Some(w) = w {
                weights.data.iter_mut().zip(&w.data).for_each(|(a, b)| *a += b);
            }
        }
        if self.filters.len() > 1 {
            for g in &mut out {
                g.data.iter_mut().zip(&weights.data).for_each(|(v, w)| *v /= w.max(1e-12));
            }
        }
        out
    }

    /// Inverse squared distance weights to a region centre over `rect`.
    fn weights(&self, rect: Rect, (cx, cy): (f64, f64)) -> Grid {
        let mut g = Grid::new(rect);
        for y in rect.y0..rect.y1 {
            for x in rect.x0..rect.x1 {
                let d2 = (f64::from(x) + 0.5 - cx).powi(2) + (f64::from(y) + 0.5 - cy).powi(2);
                let i = g.idx(x, y);
                g.data[i] = (1.0 / (d2 + 1.0)) as f32;
            }
        }
        g
    }

    fn alpha_at(&self, src: &Image, x: i32, y: i32) -> f32 {
        if self.ctx.alpha { src.get(x, y, self.ch - 1) } else { 1.0 }
    }

    /// Bilateral smoothing of the deconvolved `dec` at `(x, y)` (JS `bilateral`), into `px`.
    fn smooth_at(&self, dec: &[Grid], src: &Image, (x, y): (i32, i32), (r, t): (i32, f32), px: &mut [f32]) {
        let (mut sum, mut sw) = ([0.0f32; 4], 0.0f32);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > (r * r) + r {
                    continue;
                }
                let xx = (x + dx).clamp(self.domain.x0, self.domain.x1 - 1);
                let yy = (y + dy).clamp(self.domain.y0, self.domain.y1 - 1);
                let a = self.alpha_at(src, xx, yy);
                if a <= 0.0 {
                    continue;
                }
                let m = (0..self.colours).map(|c| (dec[c].at(xx, yy) - dec[c].at(x, y)).abs()).fold(0.0, f32::max);
                let wt = (1.0 - m / t) * a;
                if wt > 0.0 {
                    (0..self.colours).for_each(|c| sum[c] += dec[c].at(xx, yy) * wt);
                    sw += wt;
                }
            }
        }
        if sw > 0.0 {
            (0..self.colours).for_each(|c| px[c] = sum[c] / sw);
        }
    }

    /// The 3×3-smoothed original luma over `rect` (inside the padded window `src`).
    fn smoothed_luma(&self, src: &Image, rect: Rect) -> Grid {
        let mut raw = Grid::new(rect.inflate(1));
        for y in raw.rect.y0..raw.rect.y1 {
            for x in raw.rect.x0..raw.rect.x1 {
                let i = raw.idx(x, y);
                raw.data[i] = pixel_luma(&self.ctx, self.ch, src.px(x, y));
            }
        }
        let mut g = Grid::new(rect);
        for y in rect.y0..rect.y1 {
            for x in rect.x0..rect.x1 {
                let mut s = 0.0;
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    s += raw.at(x + dx, y + dy);
                }
                let i = g.idx(x, y);
                g.data[i] = s / 9.0;
            }
        }
        g
    }

    /// How much of the deconvolution to keep at `(x, y)`: the smoothstep of the local deviation.
    fn keep_at(&self, luma: &Grid, (x, y): (i32, i32), threshold: f32) -> f32 {
        let (mut s, mut s2, mut n) = (0.0f32, 0.0f32, 0.0f32);
        for yy in y - 2..=y + 2 {
            for xx in x - 2..=x + 2 {
                if self.domain.contains(xx, yy) {
                    let v = luma.at(xx, yy);
                    s += v;
                    s2 += v * v;
                    n += 1.0;
                }
            }
        }
        let m = s / n.max(1.0);
        smoothstep(0.0, threshold, (s2 / n.max(1.0) - m * m).max(0.0).sqrt())
    }

    /// The finished pixels of one output `core` rectangle (before the selection mix).
    fn tile(&self, s: &Surface, core: Rect) -> Vec<f32> {
        let pad = self.tiling.pad as i32;
        let n = self.tiling.n as i32;
        let window = Rect::new(core.x0 - pad, core.y0 - pad, core.x0 - pad + n, core.y0 - pad + n);
        let src = Image::read_clamped(s, window, self.domain);
        let grown = core.inflate(POST as i32);
        let dec = self.deconvolve(&src, grown);
        let range = self.ranges(&src);
        let luma = self.suppression.map(|_| self.smoothed_luma(&src, core.inflate(2)));
        let mut out = Vec::with_capacity(core.width() as usize * core.height() as usize * self.ch);
        let mut px = [0.0f32; 5];
        for y in core.y0..core.y1 {
            for x in core.x0..core.x1 {
                let orig = src.px(x, y);
                px[..self.ch].copy_from_slice(orig);
                if self.alpha_at(&src, x, y) > 0.0 {
                    (0..self.colours).for_each(|c| px[c] = dec[c].at(x, y));
                    if let Some(st) = self.smoothing {
                        self.smooth_at(&dec, &src, (x, y), st, &mut px);
                    }
                    let keep = match (&luma, self.suppression) {
                        (Some(l), Some(t)) => self.keep_at(l, (x, y), t),
                        _ => 1.0,
                    };
                    for c in 0..self.colours {
                        let v = orig[c] + (px[c] - orig[c]) * keep;
                        px[c] = if v.is_finite() { v.clamp(range[c].0, range[c].1) } else { orig[c] };
                    }
                }
                out.extend_from_slice(&px[..self.ch]);
            }
        }
        out
    }

    /// Per colour channel, the range a result may take: the window's own range, at least 0–1.
    fn ranges(&self, src: &Image) -> [(f32, f32); 5] {
        let mut r = [(0.0f32, 1.0f32); 5];
        for px in src.data.chunks_exact(self.ch) {
            for (c, range) in r.iter_mut().enumerate().take(self.colours) {
                if px[c].is_finite() {
                    *range = (range.0.min(px[c]), range.1.max(px[c]));
                }
            }
        }
        r
    }
}

/// The traces of one apply: per region its centre and kernel, or one for the whole `area`.
fn kernels(s: &Surface, o: &ShakeOptions, area: Rect, domain: Rect, ctl: &Interrupt<'_>) -> Result<(Vec<Trace>, f64), Error> {
    let tb = trace_bounds(o.trace_bounds);
    let search = area.inflate(tb.ceil() as i32).intersect(&domain);
    let regions: Vec<Rect> = o.regions.iter().take(MAX_REGIONS).map(|r| r.area().intersect(&domain)).collect();
    let rect = regions.iter().fold(search, |a, r| a.union(r));
    let plane = luma_plane(s, rect, ctl)?;
    let centre = |r: Rect| ((f64::from(r.x0) + f64::from(r.x1)) / 2.0, (f64::from(r.y0) + f64::from(r.y1)) / 2.0);
    let mut found = Vec::new();
    if o.regions.is_empty() {
        let (cx, cy) = centre(area);
        found.extend(estimate(&plane, search, tb).map(|k| (cx, cy, k)));
    } else {
        for (r, region) in regions.iter().zip(&o.regions) {
            if ctl.cancelled() {
                return Err(Error::Cancelled);
            }
            let (cx, cy) = centre(*r);
            found.extend(estimate(&plane, *r, region.bounds).map(|k| (cx, cy, k)));
        }
    }
    let noise = noise_constant(&plane, area.inflate(8).intersect(&domain), o.source_noise);
    Ok((found, noise))
}

/// Bytes a Shake Reduction holds beyond the float windows `working_bytes` counts: the luma
/// plane of the search area, the estimate's cepstrum, the Wiener filters and the tiles of one
/// band in flight (`threads` at a time).
pub(crate) fn extra_bytes(o: &ShakeOptions, bounds: Rect, threads: u64) -> u64 {
    let tb = trace_bounds(o.trace_bounds);
    let kernel = line_kernel(tb, 0.0);
    let regions = o.regions.len().clamp(1, MAX_REGIONS) as u64;
    let noise = match o.source_noise {
        SourceNoise::Auto => 1.2e-2,
        SourceNoise::Low => NOISE_LOW,
        SourceNoise::Medium => NOISE_MEDIUM,
        SourceNoise::High => NOISE_HIGH,
    };
    let t = Tiling::for_kernels(&[(0.0, 0.0, kernel)], noise);
    let fft = (t.n * t.n * 16) as u64;
    let plane = bounds.size().area().saturating_mul(4);
    let cep = (TILE_MAX * TILE_MAX * 16 * 3) as u64;
    let in_flight = (t.parallel(5) as u64).min(threads.max(1));
    let tile = fft.saturating_add((t.n * t.n * 4 * 5) as u64);
    plane.saturating_add(cep).saturating_add(fft.saturating_mul(regions)).saturating_add(tile.saturating_mul(in_flight))
}

/// Shake Reduction of `area` (clipped to `domain`, whose edge pixels repeat beyond it), mixed by
/// the selection's coverage. Returns the surface unchanged when no trace is found.
pub fn apply_with(s: &Surface, o: &ShakeOptions, area: Rect, domain: Rect, selection: Option<&Surface>, ctl: &Interrupt<'_>) -> Result<Surface, Error> {
    run(s, o, (area, domain), selection, ctl, Tiles::Auto)
}

/// How [`run`] tiles: as [`Tiling::for_kernels`] says, in one tile, or (tests) with a given core
/// and at most `group` tiles in flight.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Tiles {
    Auto,
    #[cfg_attr(not(test), allow(dead_code))]
    Whole,
    #[cfg_attr(not(test), allow(dead_code))]
    Test {
        core: usize,
        group: usize,
    },
}

/// [`apply_with`], tiled as `tiles` says.
pub(crate) fn run(
    s: &Surface,
    o: &ShakeOptions,
    (area, domain): (Rect, Rect),
    selection: Option<&Surface>,
    ctl: &Interrupt<'_>,
    tiles: Tiles,
) -> Result<Surface, Error> {
    let ch = s.channels();
    if ch == 0 || ch > 5 || domain.is_empty() || area.x1 < area.x0 || area.y1 < area.y0 {
        return Err(Error::InvalidGeometry);
    }
    if ctl.cancelled() {
        return Err(Error::Cancelled);
    }
    let area = area.intersect(&domain);
    if area.is_empty() {
        return Ok(s.clone());
    }
    checked_pixels(area)?;
    let (found, noise) = kernels(s, o, area, domain, ctl)?;
    if found.is_empty() {
        return Ok(s.clone());
    }
    let tiling = Tiling::for_kernels(&found, noise).with(tiles, area);
    let plan = plan(s, o, tiling, &found, noise, domain);
    let step = tiling.core;
    let rects: Vec<Rect> = (area.y0..area.y1)
        .step_by(step)
        .flat_map(|y| (area.x0..area.x1).step_by(step).map(move |x| (x, y)))
        .map(|(x, y)| Rect::new(x, y, (i64::from(x) + step as i64).min(i64::from(area.x1)) as i32, (i64::from(y) + step as i64).min(i64::from(area.y1)) as i32))
        .collect();
    let group = match tiles {
        Tiles::Test { group, .. } => group.max(1),
        _ => tiling.parallel(ch).min(threads()),
    };
    let mut result = s.clone();
    for (done, chunk) in rects.chunks(group).enumerate() {
        if ctl.cancelled() {
            return Err(Error::Cancelled);
        }
        let out = crate::par::map(chunk.len(), true, |i| if ctl.cancelled() { None } else { Some(plan.tile(s, chunk[i])) });
        for (r, data) in chunk.iter().zip(out) {
            let mut data = data.ok_or(Error::Cancelled)?;
            if let Some(sel) = selection {
                let original = Image::read(s, *r);
                crate::mix_selection(&mut data, *r, sel, &original, s.format().alpha);
            }
            result.try_write_region(*r, &data).map_err(|_| Error::Allocation)?;
        }
        ctl.progress(((done + 1) * group) as f32 / rects.len() as f32);
    }
    Ok(result)
}

fn threads() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    return rayon::current_num_threads().max(1);
    #[cfg(target_arch = "wasm32")]
    1
}

fn plan(s: &Surface, o: &ShakeOptions, tiling: Tiling, found: &[Trace], noise: f64, domain: Rect) -> Plan {
    let fmt = s.format();
    let ch = s.channels();
    let ffts = Ffts::new(tiling.n);
    let filters = found.iter().map(|(cx, cy, k)| (*cx, *cy, wiener_filter(k, &ffts, noise))).collect();
    let smoothing = clamp_or(o.smoothing, 0.0..=100.0, 30.0);
    let suppression = clamp_or(o.artifact_suppression, 0.0..=100.0, 30.0);
    Plan {
        tiling,
        ffts,
        filters,
        ctx: Ctx { bounds: domain, mode: fmt.mode, alpha: fmt.alpha },
        ch,
        colours: if fmt.alpha { ch - 1 } else { ch },
        domain,
        smoothing: (smoothing > 0.0).then(|| (((1.0 + smoothing / 50.0).round() as i32).clamp(1, POST as i32), (2.0 + smoothing * 0.25) / 255.0)),
        suppression: (suppression > 0.0).then_some((1.0 + suppression * 0.12) / 255.0),
    }
}

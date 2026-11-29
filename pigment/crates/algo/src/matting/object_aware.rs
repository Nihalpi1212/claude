//! Pigment: Select and Mask's Refine Mode (Photoshop's Color Aware / Object Aware), the classical
//! approximation the JavaScript Pigment shipped (`pigment/src/shared/pixels/matte.js` `detectEdge`).
//!
//! Photoshop's Object Aware runs a learned segmentation model. Pigment has no model offline
//! (PhotoCraft #2788), so Object Aware here is the JavaScript app's blend, documented as an
//! approximation:
//!
//! * a **trusted-pixel weighted guided filter**: the linear model `α ≈ aᵀI + b` of He, Sun and Tang's
//!   guided filter is fitted only where the mask is known (weight 1 outside the edge band, 0.02 inside
//!   it, so a window that is all band still has a defined fit) and evaluated in the band;
//! * a **colour projection**: each band pixel's colour projected on the line between the mean
//!   colours of the trusted selected and unselected pixels around it, trusted by how far apart the
//!   two colours are;
//! * blended by the mode's colour weight ([`COLOR_WEIGHT_OBJECT`] for Object Aware: the weighted
//!   guided filter leads).
//!
//! Color Aware is upstream's plain guided filter, unchanged. When a local segmentation model is
//! added, [`RefineMode::Object`] switches to it with no API change.

use serde::{Deserialize, Serialize};

use super::{RefineParams, box_mean};
use crate::segment::RgbImage;

/// Select and Mask's Refine Mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RefineMode {
    /// Color Aware: upstream's guided-filter refinement (simple or high-contrast backgrounds).
    #[default]
    Color,
    /// Object Aware: the classical approximation of this module (hair on busy backgrounds).
    Object,
}

impl RefineMode {
    /// The engine and JSON name (`"color"` / `"object"`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Color => "color",
            Self::Object => "object",
        }
    }
    /// The mode named `s`, if any.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "color" => Some(Self::Color),
            "object" => Some(Self::Object),
            _ => None,
        }
    }
}

/// How much Object Aware moves the weighted guided filter's estimate towards the colour projection
/// (JavaScript `MODE_COLOR_WEIGHT.object`).
pub const COLOR_WEIGHT_OBJECT: f32 = 0.25;
/// Weight of a band pixel in the fit (JavaScript `detectEdge`).
pub const BAND_TRUST: f32 = 0.02;
/// Regulariser of the weighted fit (JavaScript `guidedFilter`'s `eps`, samples 0–1).
pub const EPS_OBJECT: f32 = 4e-4;

/// The fit's window radius for `p`: one and a half times the band, so the window reaches trusted
/// pixels from anywhere in the band (JavaScript `win`), at most 96 pixels.
pub fn window(p: &RefineParams) -> usize {
    (p.radius * 1.5).round().clamp(2.0, 96.0) as usize
}

/// Extra pixels a refined tile reads around itself in Object Aware: the weighted fit is two box
/// means of [`window`]. 0 in Color Aware, whose halo is upstream's.
pub fn halo(p: &RefineParams) -> i32 {
    if p.mode == RefineMode::Object && p.radius > 0.0 { 2 * window(p) as i32 + 2 } else { 0 }
}

/// Object Aware's coverage estimate for every pixel of the buffer: `m` is the soft mask (`w × h`, 0–1),
/// `dist` each pixel's distance to the mask's boundary, and the band is `dist < radius + 1`. The
/// caller blends it in with upstream's band weight, as it does the colour guided filter.
pub fn estimate(img: &RgbImage, m: &[f32], dist: &[f32], p: &RefineParams) -> Vec<f32> {
    let (w, h) = (img.w, img.h);
    let n = w * h;
    let band: Vec<bool> = dist.iter().map(|d| *d < p.radius + 1.0).collect();
    let mut target = vec![0.0f32; n];
    let mut trust = vec![0.0f32; n];
    let mut fg = vec![0.0f32; n];
    let mut bg = vec![0.0f32; n];
    for i in 0..n {
        let a = m[i].clamp(0.0, 1.0);
        if band[i] {
            target[i] = if a >= 0.5 { 1.0 } else { 0.0 };
            trust[i] = BAND_TRUST;
        } else {
            target[i] = a;
            trust[i] = 1.0;
            if a >= 0.99 {
                fg[i] = 1.0;
            } else if a <= 0.01 {
                bg[i] = 1.0;
            }
        }
    }
    let r = window(p);
    let q = weighted_guided_filter(img, &target, &trust, r, EPS_OBJECT);
    let c = color_line(img, &fg, &bg, r);
    (0..n)
        .map(|i| {
            let mut a = q[i];
            if band[i]
                && let Some(proj) = c.project(i, img.px[i])
            {
                let (proj, conf) = proj;
                a += (proj - a) * COLOR_WEIGHT_OBJECT * conf;
            }
            // A non-finite guide (NaN or infinite samples) keeps the selection.
            if a.is_finite() { a.clamp(0.0, 1.0) } else { m[i].clamp(0.0, 1.0) }
        })
        .collect()
}

/// The guided filter with a colour guide, fitted with per-pixel weights `wt` (JavaScript
/// `guidedFilter` with `weights`): every window mean is weighted, and where a window holds no
/// weight the plain window mean of `p` stands in.
pub fn weighted_guided_filter(guide: &RgbImage, p: &[f32], wt: &[f32], r: usize, eps: f32) -> Vec<f32> {
    let (w, h) = (guide.w, guide.h);
    let n = w * h;
    let ch = |c: usize| -> Vec<f32> { guide.px.iter().map(|q| q[c]).collect() };
    let chans = [ch(0), ch(1), ch(2)];
    let norm = box_mean(wt, w, h, r);
    let plain = box_mean(p, w, h, r);
    let wmean = |f: &dyn Fn(usize) -> f32| -> Vec<f32> {
        let v: Vec<f32> = (0..n).map(|i| wt[i] * f(i)).collect();
        let mut m = box_mean(&v, w, h, r);
        for (x, k) in m.iter_mut().zip(&norm) {
            *x = if *k > 1e-6 { *x / k } else { 0.0 };
        }
        m
    };
    let mi: Vec<Vec<f32>> = (0..3).map(|c| wmean(&|i| chans[c][i])).collect();
    let mp = wmean(&|i| p[i]);
    let mip: Vec<Vec<f32>> = (0..3).map(|c| wmean(&|i| chans[c][i] * p[i])).collect();
    let pairs = [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)];
    let mii: Vec<Vec<f32>> = pairs.iter().map(|&(a, b)| wmean(&|i| chans[a][i] * chans[b][i])).collect();
    let mut av = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    let mut bv = vec![0.0f32; n];
    let e = f64::from(eps);
    for i in 0..n {
        if norm[i] <= 1e-6 {
            bv[i] = plain[i];
            continue;
        }
        let mu = [f64::from(mi[0][i]), f64::from(mi[1][i]), f64::from(mi[2][i])];
        let s = |k: usize, a: usize, b: usize| f64::from(mii[k][i]) - mu[a] * mu[b];
        let (rr, rg, rb, gg, gb, bb) = (s(0, 0, 0) + e, s(1, 0, 1), s(2, 0, 2), s(3, 1, 1) + e, s(4, 1, 2), s(5, 2, 2) + e);
        let mpi = f64::from(mp[i]);
        let cov = [f64::from(mip[0][i]) - mu[0] * mpi, f64::from(mip[1][i]) - mu[1] * mpi, f64::from(mip[2][i]) - mu[2] * mpi];
        let i00 = gg * bb - gb * gb;
        let i01 = gb * rb - rg * bb;
        let i02 = rg * gb - gg * rb;
        let i11 = rr * bb - rb * rb;
        let i12 = rb * rg - rr * gb;
        let i22 = rr * gg - rg * rg;
        let det = rr * i00 + rg * i01 + rb * i02;
        let (a0, a1, a2) = if det.abs() > 1e-20 && det.is_finite() {
            (
                (i00 * cov[0] + i01 * cov[1] + i02 * cov[2]) / det,
                (i01 * cov[0] + i11 * cov[1] + i12 * cov[2]) / det,
                (i02 * cov[0] + i12 * cov[1] + i22 * cov[2]) / det,
            )
        } else {
            (0.0, 0.0, 0.0)
        };
        av[0][i] = a0 as f32;
        av[1][i] = a1 as f32;
        av[2][i] = a2 as f32;
        bv[i] = (mpi - a0 * mu[0] - a1 * mu[1] - a2 * mu[2]) as f32;
    }
    let ma: Vec<Vec<f32>> = av.iter().map(|a| box_mean(a, w, h, r)).collect();
    let mb = box_mean(&bv, w, h, r);
    (0..n).map(|i| (ma[0][i] * chans[0][i] + ma[1][i] * chans[1][i] + ma[2][i] * chans[2][i] + mb[i]).clamp(0.0, 1.0)).collect()
}

/// Window means of the trusted foreground and background colours (JavaScript `colorAlpha`).
struct ColorLine {
    fg: [Vec<f32>; 3],
    bg: [Vec<f32>; 3],
    fg_n: Vec<f32>,
    bg_n: Vec<f32>,
}

fn color_line(img: &RgbImage, fg: &[f32], bg: &[f32], r: usize) -> ColorLine {
    let (w, h) = (img.w, img.h);
    let fg_n = box_mean(fg, w, h, r);
    let bg_n = box_mean(bg, w, h, r);
    let mean = |wt: &[f32], norm: &[f32], c: usize| -> Vec<f32> {
        let v: Vec<f32> = img.px.iter().zip(wt).map(|(q, k)| q[c] * k).collect();
        let mut m = box_mean(&v, w, h, r);
        for (x, k) in m.iter_mut().zip(norm) {
            *x = if *k > 1e-5 { *x / k } else { 0.0 };
        }
        m
    };
    let fgc = [mean(fg, &fg_n, 0), mean(fg, &fg_n, 1), mean(fg, &fg_n, 2)];
    let bgc = [mean(bg, &bg_n, 0), mean(bg, &bg_n, 1), mean(bg, &bg_n, 2)];
    ColorLine { fg: fgc, bg: bgc, fg_n, bg_n }
}

impl ColorLine {
    /// Pixel `i`'s colour `px` projected on its window's background-to-foreground line, and the
    /// confidence of that (0 to 1: colours 0.1 apart are trusted by half). `None` where the window
    /// holds too little of either.
    fn project(&self, i: usize, px: [f32; 3]) -> Option<(f32, f32)> {
        if self.fg_n[i] <= 0.01 || self.bg_n[i] <= 0.01 {
            return None;
        }
        let d = [self.fg[0][i] - self.bg[0][i], self.fg[1][i] - self.bg[1][i], self.fg[2][i] - self.bg[2][i]];
        let len = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let dot = (px[0] - self.bg[0][i]) * d[0] + (px[1] - self.bg[1][i]) * d[1] + (px[2] - self.bg[2][i]) * d[2];
        let proj = (dot / (len + 1e-6)).clamp(0.0, 1.0);
        let conf = len / (len + 0.01);
        (proj.is_finite() && conf.is_finite()).then_some((proj, conf))
    }
}

#[cfg(test)]
mod scene;
#[cfg(test)]
mod tests;

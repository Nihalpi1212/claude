//! Pigment: Focus Area's Auto In-Focus Range and Auto Image Noise Level (B14).
//!
//! Upstream's [`super::focus_area`] takes both as numbers. Photoshop's dialog has an Auto check box
//! beside each, as the JavaScript Pigment had (`segment.js focusMeasure`):
//! * **Auto range** puts the threshold between the sharp and the blurred populations of the
//!   sharpness map: Otsu's threshold ([`crate::segment::subject::otsu`]), turned back into the
//!   In-Focus Range that gives it. An image without a clear split (all sharp or all blurred) keeps
//!   the middle range, 0.5, instead of cutting its noise in two.
//! * **Auto noise** takes the noise floor from the sharpness map itself: sensor noise is
//!   everywhere and detail is not, so the 20th percentile of the noise-free map, times 1.5, is
//!   the floor (the JavaScript app used 1.5 × the median Laplacian).

/// Where the threshold comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Threshold {
    /// Photoshop's In-Focus Range, 0–1 (higher keeps more).
    Range(f32),
    /// Picked from the image.
    Auto,
}

/// The noise floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Noise {
    /// Image Noise Level, 0–1.
    Level(f32),
    /// Estimated from the image.
    Auto,
}

/// What a Focus Area run used: the range and noise level it picked (or was given).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picked {
    pub range: f32,
    pub noise: f32,
}

/// The sharpness threshold upstream derives from a range.
pub fn threshold_of(range: f32) -> f32 {
    0.05 + 0.9 * (1.0 - range.clamp(0.0, 1.0)).powi(2)
}

/// The range whose threshold is `t` (the inverse of [`threshold_of`], clamped to 0–1).
pub fn range_of(t: f32) -> f32 {
    let x = ((t - 0.05) / 0.9).clamp(0.0, 1.0);
    (1.0 - x.sqrt()).clamp(0.0, 1.0)
}

/// The sharpness map and noise level for `noise`: upstream's map for a level, or the noise-free map
/// with the estimated floor taken off.
pub(super) fn sharpness_for(img: &crate::segment::RgbImage, noise: Noise) -> (Vec<f32>, f32) {
    match noise {
        Noise::Level(n) => {
            let n = if n.is_finite() { n.clamp(0.0, 1.0) } else { 0.0 };
            (super::sharpness(img, n), n)
        }
        Noise::Auto => {
            let clean = super::sharpness(img, 0.0);
            let n = estimate_noise(&clean);
            let floor = n * 0.5;
            let s = clean.iter().map(|v| (v - floor).max(0.0) / (1.0 - floor).max(1e-3)).collect();
            (s, n)
        }
    }
}

/// The Image Noise Level (0–1, as `noise` is given) estimated from the noise-free sharpness map.
pub fn estimate_noise(clean: &[f32]) -> f32 {
    if clean.is_empty() {
        return 0.0;
    }
    let mut v: Vec<f32> = clean.iter().map(|x| if x.is_finite() { *x } else { 0.0 }).collect();
    let k = ((v.len() as f32 * 0.2) as usize).min(v.len() - 1);
    let p20 = *v.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1;
    // The floor is noise / 2 (upstream's `sharpness`); cap it so a noisy image keeps its detail.
    (2.0 * 1.5 * p20).clamp(0.0, 0.8)
}

/// The threshold and range for `threshold` on the map `s`.
pub(super) fn threshold_for(s: &[f32], threshold: Threshold) -> (f32, f32) {
    match threshold {
        Threshold::Range(r) => {
            let r = if r.is_finite() { r.clamp(0.0, 1.0) } else { 0.5 };
            (threshold_of(r), r)
        }
        Threshold::Auto => {
            let (lo, hi) = s.iter().fold((1.0f32, 0.0f32), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
            if hi - lo <= 0.25 {
                return (threshold_of(0.5), 0.5);
            }
            let t = crate::segment::subject::otsu(s).clamp(0.05, 0.95);
            let r = range_of(t);
            (threshold_of(r), r)
        }
    }
}

#[cfg(test)]
mod tests;

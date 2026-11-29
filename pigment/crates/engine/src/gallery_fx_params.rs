//! Pigment: the Blur Gallery's Effects (Light Bokeh), Motion Effects (strobe) and Noise
//! parameters (PORTS-B row 23, package B10).
//!
//! The five `filter.blurGallery.*` commands take flat keys, one dialog row each:
//! - Field, Iris and Tilt-Shift: `bokehLight` 0–100, `bokehColor` 0–100, `lightRangeLow` and
//!   `lightRangeHigh` 0–255 (191 and 255);
//! - Spin and Path: `strobeStrength` 0–100, `strobeFlashes` 1–100 (2), `strobeDuration` 1–360°
//!   (10);
//! - all five: `noiseType` `uniform|gaussian|grain` (gaussian), `noiseAmount`, `noiseSize` (25),
//!   `noiseRoughness` (50), `noiseColor`, `noiseHighlights` (each 0–100), `monochromatic` and
//!   `seed`.
//!
//! The nested objects of the PORTS-B spec are read too, for scripts written against it:
//! `"bokeh":{"light","color","range":[low,high]}`, `"strobe":{"strength","flashes","duration"}`
//! and `"noise":{"type","amount","size","roughness","color","highlights","monochromatic","seed"}`.
//! A flat key wins over its nested twin.
//!
//! [`wrap`] turns a gallery blur into [`FilterParams::GalleryFx`] only when an effect changes
//! it, so a call without effect keys keeps the plain variant and today's output.
//!
//! Path Blur's on-image extras (package B11: curves, end speeds, blur shapes, Centered Blur and
//! Rear Sync Flash) are read in [`path`] and ride on the same wrapper.

use photocraft_algo::{Bokeh, FilterParams, GalleryEffects, GalleryFx, GalleryNoise, MAX_FLASHES, NoiseKind, Strobe};
use serde_json::Value;

/// The Blur Gallery commands that take effects.
pub const IDS: [&str; 5] = [
    "filter.blurGallery.tiltShift",
    "filter.blurGallery.irisBlur",
    "filter.blurGallery.fieldBlur",
    "filter.blurGallery.spinBlur",
    "filter.blurGallery.pathBlur",
];

// Pigment: Path Blur's on-image extras (PORTS-B B11)
pub mod path;

/// `base` with the effects `p` asks for, when `id` is a Blur Gallery command and an effect (or a
/// Path Blur extra) changes its blur; otherwise `base` unchanged.
pub(crate) fn wrap(id: &str, mut base: FilterParams, p: &Value) -> FilterParams {
    if !IDS.contains(&id) {
        return base;
    }
    let extras = if id == path::ID { path::extras(p, &mut base) } else { None };
    let effects = effects(p);
    if !effects.active_for(&base) && extras.is_none() {
        return base;
    }
    FilterParams::GalleryFx(Box::new(GalleryFx { blur: base, effects, path: extras }))
}

/// The flat key `flat`, else `nested` inside the object `group`.
fn get<'a>(p: &'a Value, flat: &str, group: &str, nested: &str) -> Option<&'a Value> {
    p.get(flat).filter(|v| !v.is_null()).or_else(|| p.get(group).and_then(|g| g.get(nested)).filter(|v| !v.is_null()))
}

/// A finite number clamped to `lo..=hi`, or `d`.
fn num(v: Option<&Value>, lo: f64, hi: f64, d: f64) -> f64 {
    v.and_then(Value::as_f64).filter(|n| n.is_finite()).map_or(d, |n| n.clamp(lo, hi))
}

/// A light range level, 0–255.
fn level(v: Option<&Value>, d: u8) -> u8 {
    num(v, 0.0, 255.0, f64::from(d)).round() as u8
}

/// The effects `p` asks for, every value clamped to its range (the panic hunt's contract).
pub fn effects(p: &Value) -> GalleryEffects {
    let bokeh_default = Bokeh::default();
    let range = p.get("bokeh").and_then(|b| b.get("range")).and_then(Value::as_array);
    let low = p.get("lightRangeLow").filter(|v| !v.is_null()).or_else(|| range.and_then(|r| r.first()));
    let high = p.get("lightRangeHigh").filter(|v| !v.is_null()).or_else(|| range.and_then(|r| r.get(1)));
    let bokeh = Bokeh {
        light: num(get(p, "bokehLight", "bokeh", "light"), 0.0, 100.0, 0.0) as f32,
        color: num(get(p, "bokehColor", "bokeh", "color"), 0.0, 100.0, 0.0) as f32,
        range: [level(low, bokeh_default.range[0]), level(high, bokeh_default.range[1])],
    };
    let strobe_default = Strobe::default();
    let strobe = Strobe {
        strength: num(get(p, "strobeStrength", "strobe", "strength"), 0.0, 100.0, 0.0) as f32,
        flashes: num(get(p, "strobeFlashes", "strobe", "flashes"), 1.0, f64::from(MAX_FLASHES), f64::from(strobe_default.flashes)).round() as u32,
        duration_deg: num(get(p, "strobeDuration", "strobe", "duration"), 1.0, 360.0, f64::from(strobe_default.duration_deg)) as f32,
    };
    let noise_default = GalleryNoise::default();
    let kind = match get(p, "noiseType", "noise", "type").and_then(Value::as_str) {
        Some("uniform") => NoiseKind::Uniform,
        Some("grain") => NoiseKind::Grain,
        Some("gaussian") => NoiseKind::Gaussian,
        _ => noise_default.kind,
    };
    let pct = |flat: &str, nested: &str, d: f32| num(get(p, flat, "noise", nested), 0.0, 100.0, f64::from(d)) as f32;
    let noise = GalleryNoise {
        kind,
        amount: pct("noiseAmount", "amount", noise_default.amount),
        size: pct("noiseSize", "size", noise_default.size),
        roughness: pct("noiseRoughness", "roughness", noise_default.roughness),
        color: pct("noiseColor", "color", noise_default.color),
        highlights: pct("noiseHighlights", "highlights", noise_default.highlights),
        mono: get(p, "monochromatic", "noise", "monochromatic").and_then(Value::as_bool).unwrap_or(noise_default.mono),
        seed: num(get(p, "seed", "noise", "seed"), 0.0, f64::from(u32::MAX), 0.0) as u32,
    };
    GalleryEffects { bokeh, strobe, noise }
}

#[cfg(test)]
mod tests;

// Pigment: group BR1's filters in every mode and through a .pigment save (group BR1's review)
#[cfg(test)]
mod modes_tests;

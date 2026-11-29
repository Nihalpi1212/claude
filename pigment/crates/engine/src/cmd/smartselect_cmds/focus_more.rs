//! Pigment (B14): Focus Area's Auto In-Focus Range, Auto Image Noise Level, Soften Edge and
//! Output To, Photoshop's dialog as the JavaScript Pigment had it, and Select and Mask's
//! `refineMode`.
//!
//! Upstream's `focus_area` keeps its body for calls without the new keys, so `.atn` playback and
//! old journals are byte-identical; a call with any new key runs [`run`]. The old keys keep their
//! clamping (`range`, `noise`); the new keys are strict: a wrong type or value is an error.

use photocraft_algo::matting::{self, RefineMode};
use photocraft_algo::segment::focus::{self, Noise, Threshold};
use photocraft_algo::selection::{Region, combine_region};
use photocraft_geom::Rect;
use serde_json::{Value, json};

use super::output::{OUTPUTS, output};
use crate::{EngineError, Result, Session};

const CMD: &str = "select.focusArea";
/// The keys Pigment added to `select.focusArea`.
pub(super) const NEW_KEYS: [&str; 4] = ["autoRange", "autoNoise", "softenEdge", "output"];

/// Whether `p` uses a key Pigment added (so [`run`] answers the call).
pub(super) fn has_new_keys(p: &Value) -> bool {
    NEW_KEYS.iter().any(|k| p.get(k).is_some())
}

fn strict_bool(p: &Value, k: &str, cmd: &str) -> Result<bool> {
    match p.get(k) {
        None => Ok(false),
        Some(v) => v.as_bool().ok_or_else(|| super::bad(cmd, &format!("{k} must be true or false"))),
    }
}

/// `select.refineEdge`'s `refineMode`: `"color"` (the default, upstream's refinement) or `"object"`.
pub(super) fn refine_mode(p: &Value) -> Result<RefineMode> {
    match p.get("refineMode") {
        None => Ok(RefineMode::Color),
        Some(v) => v.as_str().and_then(RefineMode::parse).ok_or_else(|| super::bad("select.refineEdge", "refineMode must be color|object")),
    }
}

/// Gaussian σ of Soften Edge, in pixels.
pub(super) const SOFTEN_SIGMA: f32 = 1.0;

/// Soften Edge: `region` feathered by a Gaussian of [`SOFTEN_SIGMA`] (about a pixel), which also
/// anti-aliases its steps. Pixels past `canvas` repeat the canvas edge, so an area that touches the
/// border stays selected there.
///
/// Not upstream's `soften_edge` (Object Selection's Hard Edge off): that one ramps a hard mask
/// into Photoshop's measured one-pixel rim, and on Focus Area's edge, which is soft already, its
/// ramp steepens the edge instead of softening it.
pub(super) fn soften(region: &Region, canvas: Rect) -> Option<Region> {
    let bbox = region.bbox.inflate(3).intersect(&canvas);
    if bbox.is_empty() {
        return None;
    }
    let (w, h) = (bbox.width() as usize, bbox.height() as usize);
    let buf: Vec<f32> = (bbox.y0..bbox.y1).flat_map(|y| (bbox.x0..bbox.x1).map(move |x| region.at(x, y))).collect();
    let mask = matting::gaussian_blur(&buf, w, h, SOFTEN_SIGMA).into_iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect();
    photocraft_algo::segment::trim_region(Region { bbox, mask })
}

/// The Focus Area parameters, checked.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FocusParams {
    pub range: f32,
    pub noise: f32,
    pub auto_range: bool,
    pub auto_noise: bool,
    pub soften_edge: bool,
    pub output: &'static str,
}

pub(super) fn params(p: &Value) -> Result<FocusParams> {
    let output = match p.get("output") {
        None => "selection",
        Some(v) => v
            .as_str()
            .and_then(|o| OUTPUTS.iter().copied().find(|k| *k == o))
            .ok_or_else(|| super::bad(CMD, "output must be selection|layerMask|newLayer|newLayerWithMask|newDocument|newDocumentWithMask"))?,
    };
    Ok(FocusParams {
        // The old keys keep upstream's clamping.
        range: super::f(p, "range", 0.5).clamp(0.0, 1.0),
        noise: super::f(p, "noise", 0.0).clamp(0.0, 1.0),
        auto_range: strict_bool(p, "autoRange", CMD)?,
        auto_noise: strict_bool(p, "autoNoise", CMD)?,
        soften_edge: strict_bool(p, "softenEdge", CMD)?,
        output,
    })
}

/// `select.focusArea` with Pigment's keys: one history step called "Focus Area". The reply adds
/// the In-Focus Range and Image Noise Level used (the ones Auto picked), so a dialog can show them
/// and a replay with them gives the same selection. Finding nothing changes nothing.
pub(super) fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let fp = params(p)?;
    let threshold = if fp.auto_range { Threshold::Auto } else { Threshold::Range(fp.range) };
    let noise = if fp.auto_noise { Noise::Auto } else { Noise::Level(fp.noise) };
    let (region, picked) = super::with_sampler(s, super::b(p, "sampleAllLayers", true), |smp, doc| {
        let canvas = doc.bounds();
        let (region, picked) = focus::focus_area_with(smp, canvas, threshold, noise);
        (if fp.soften_edge { region.and_then(|r| soften(&r, canvas)) } else { region }, picked)
    })?;
    let m = super::mode(p, "replace");
    let extra = |mut v: Value| {
        if let Some(o) = v.as_object_mut() {
            o.insert("output".into(), json!(fp.output));
            o.insert("range".into(), json!(picked.range));
            o.insert("noise".into(), json!(picked.noise));
        }
        v
    };
    if fp.output == "selection" {
        return super::apply(s, "Focus Area", region.as_ref(), m).map(extra);
    }
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let combined = region.as_ref().and_then(|r| combine_region(d.doc.selection.as_ref(), Some(r), m));
    if combined.is_none() {
        // Nothing in focus (or nothing left after the mode): leave the document alone.
        return Ok(extra(json!({ "selected": d.doc.selection.is_some(), "changed": false })));
    }
    let mut out = output(s, "Focus Area", fp.output, combined, |src, _| src.clone())?;
    if let Some(o) = out.as_object_mut() {
        o.insert("changed".into(), json!(true));
    }
    Ok(extra(out))
}

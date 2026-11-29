//! Pigment: Filter › Sharpen › Shake Reduction (PORTS-B row 28, package B13).
//!
//! `filter.sharpen.shakeReduction` runs through the shared filter runner (`filters::run_filter`):
//! one history step on the active pixel layer inside the selection, or a smart filter on a smart
//! object, journaled and recorded into Actions. The algorithm is [`photocraft_algo::shake`]. Its
//! params reach the runner through [`params_for`], hooked at the end of `filters_ext::params_for`.
//! Photoshop stores the filter in no PSD smart-filter descriptor this tree maps, so a smart filter
//! keeps it in Pigment's own JSON params, as Blur Gallery's effects do.

use photocraft_algo::FilterParams;
use photocraft_algo::shake::{MAX_REGIONS, ShakeOptions, ShakeRegion, SourceNoise, TRACE_BOUNDS};
use serde_json::Value;

use crate::commands::CommandSpec;
use crate::{EngineError, Result, Session};

#[cfg(test)]
mod tests;

pub const ID: &str = "filter.sharpen.shakeReduction";

/// The notation: the generic filter dialog's rows come from it (`regions` is JSON, set by scripts
/// and the dialog's trace region rows, not by a row of its own).
pub const NOTATION: &str = r##"{"traceBounds":10..199=41,"sourceNoise":"auto|low|medium|high"="auto","smoothing":0..100=30,"artifactSuppression":0..100=30,"regions":json} (Blur Trace Bounds in px: the longest straight camera shake searched for; Source Noise: how much the deconvolution is held back (auto measures it); Smoothing damps ringing; Artifact Suppression keeps flat areas as they were. regions: up to 8 blur trace regions [{"rect":[x,y,width,height],"bounds":10..199}], each with its own trace, blended by distance; without them one trace is estimated around the selection or the layer. An image with no shake to find is left as it is)"##;

/// Coordinates beyond this are clamped: far outside any canvas, and safe to add widths to.
const COORD: f64 = (1 << 24) as f64;

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec {
        id: ID,
        label: "Shake Reduction…",
        menu: &["Filter", "Sharpen"],
        shortcut: None,
        params: NOTATION,
        enabled: crate::filters::has_filterable_layer,
        run,
        journal: true,
    }]
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    validate(p)?;
    crate::filters::run_filter(s, ID, p)
}

fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: ID.into(), msg: msg.into() }
}

fn in_range(v: &Value, lo: f64, hi: f64) -> bool {
    v.as_f64().is_some_and(|n| n.is_finite() && (lo..=hi).contains(&n))
}

fn validate_region(i: usize, r: &Value) -> Result<()> {
    let o = r.as_object().ok_or_else(|| bad(format!("region {i} must be an object {{\"rect\":[x,y,width,height],\"bounds\":px}}")))?;
    let rect = o.get("rect").and_then(Value::as_array).filter(|a| a.len() == 4);
    let ok = rect.is_some_and(|a| a.iter().take(2).all(|v| in_range(v, -COORD, COORD)) && a.iter().skip(2).all(|v| in_range(v, 1.0, COORD)));
    if !ok {
        return Err(bad(format!("region {i}: `rect` must be [x, y, width, height] with a positive width and height")));
    }
    if let Some(b) = o.get("bounds")
        && !in_range(b, f64::from(*TRACE_BOUNDS.start()), f64::from(*TRACE_BOUNDS.end()))
    {
        return Err(bad(format!("region {i}: `bounds` must be a number in 10..199")));
    }
    match o.keys().find(|k| !matches!(k.as_str(), "rect" | "bounds")) {
        Some(k) => Err(bad(format!("region {i}: unknown key `{k}`"))),
        None => Ok(()),
    }
}

/// New invocations: every key known and in range, at most [`MAX_REGIONS`] regions. Stored smart
/// filters decode tolerantly through [`params_for`] instead.
pub fn validate(p: &Value) -> Result<()> {
    if p.is_null() {
        return Ok(());
    }
    let o = p.as_object().ok_or_else(|| bad("params must be a JSON object"))?;
    for (key, v) in o {
        let ok = match key.as_str() {
            "traceBounds" => in_range(v, f64::from(*TRACE_BOUNDS.start()), f64::from(*TRACE_BOUNDS.end())),
            "smoothing" | "artifactSuppression" => in_range(v, 0.0, 100.0),
            "sourceNoise" => v.as_str().is_some_and(|s| noise(s).is_some()),
            "regions" => {
                let list = v.as_array().ok_or_else(|| bad("`regions` must be a list"))?;
                if list.len() > MAX_REGIONS {
                    return Err(bad(format!("at most {MAX_REGIONS} regions")));
                }
                list.iter().enumerate().try_for_each(|(i, r)| validate_region(i, r))?;
                true
            }
            "layer" => v.as_u64().is_some() || v.is_string(),
            "target" | "coalesce" => true,
            _ => return Err(bad(format!("unknown parameter `{key}`"))),
        };
        if !ok {
            return Err(bad(format!("`{key}` is out of range: {v}")));
        }
    }
    Ok(())
}

fn noise(s: &str) -> Option<SourceNoise> {
    Some(match s {
        "auto" => SourceNoise::Auto,
        "low" => SourceNoise::Low,
        "medium" => SourceNoise::Medium,
        "high" => SourceNoise::High,
        _ => return None,
    })
}

fn num(p: &Value, key: &str, default: f64, lo: f64, hi: f64) -> f32 {
    p.get(key).and_then(Value::as_f64).filter(|v| v.is_finite()).unwrap_or(default).clamp(lo, hi) as f32
}

/// One region, clamped: its origin within ±2²⁴, its size 1..2²⁴, its bounds 10..199. `None` for
/// a malformed entry.
fn region(r: &Value, bounds: f32) -> Option<ShakeRegion> {
    let a = r.get("rect")?.as_array().filter(|a| a.len() == 4)?;
    let v: Vec<f64> = a.iter().map(|v| v.as_f64().filter(|n| n.is_finite())).collect::<Option<_>>()?;
    let at = |n: f64| n.clamp(-COORD, COORD).round() as i32;
    let size = |n: f64| n.clamp(1.0, COORD).round() as i32;
    let tb = f64::from(bounds);
    Some(ShakeRegion { rect: [at(v[0]), at(v[1]), size(v[2]), size(v[3])], bounds: num(r, "bounds", tb, 10.0, 199.0) })
}

/// The Shake Reduction settings in `p`, every value clamped into range and at most
/// [`MAX_REGIONS`] well-formed regions kept.
pub fn options(p: &Value) -> ShakeOptions {
    let trace_bounds = num(p, "traceBounds", 41.0, 10.0, 199.0);
    let regions = p
        .get("regions")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |list| list.iter().filter_map(|r| region(r, trace_bounds)).take(MAX_REGIONS).collect());
    ShakeOptions {
        trace_bounds,
        source_noise: p.get("sourceNoise").and_then(Value::as_str).and_then(noise).unwrap_or_default(),
        smoothing: num(p, "smoothing", 30.0, 0.0, 100.0),
        artifact_suppression: num(p, "artifactSuppression", 30.0, 0.0, 100.0),
        regions,
    }
}

/// The algorithm parameters of `filter.sharpen.shakeReduction`; `None` for any other id.
pub fn params_for(id: &str, p: &Value) -> Option<FilterParams> {
    (id == ID).then(|| FilterParams::ShakeReduction(options(p)))
}

//! Pigment: Edit › Fill › Pattern › Script (PORTS-B row 37, B18): Photoshop's Scripted Patterns.
//!
//! `edit.fill {"contents":"pattern","script":{"id":…, options…}}` places copies of the pattern
//! over the filled area with [`photocraft_algo::scripted_patterns`] (the JavaScript Pigment's
//! six scripts) and blends them like any other fill: mode, opacity, Preserve Transparency, the
//! selection, one "Fill" History state.
//!
//! - Every `script` key is checked: an unknown key, a wrong type or a value outside Photoshop's
//!   range is an error (no clamping).
//! - **The seed.** Photoshop has none, but a recorded Fill must replay the same copies. A `script`
//!   without a `seed` gets a fresh one in [`with_seed`], which the dispatcher calls before the
//!   command runs: the run and the journal (Actions, Last command) see the same params.
//! - Place Along Path follows `script.path` (`"work"`, `"layer"` or a saved path's name; by
//!   default the work path, else the active layer's shape path or vector mask, as Stroke Path
//!   reads it), flattened at half a pixel. Without one it is an error, as Photoshop greys it.
//! - The copies are placed on the calling thread (cheap, at most 50 000); rendering them is the
//!   whole-image part. It is a job ([`crate::jobs::run`]): in the background it can be
//!   cancelled, and the working memory it would need (the area at 16 bytes a pixel, the tile and
//!   the copies) is checked against the dense-buffer budget before anything is allocated.

use photocraft_algo::scripted_patterns::{self as sp, PathLine, Script, ScriptOptions, Symmetry};
use photocraft_doc::pattern::Pattern;
use photocraft_geom::Rect;
use serde_json::{Map, Value, json};

use super::{Blend, CMD, Source, bad, blend_into};
use crate::{EngineError, Result, Session};

#[cfg(test)]
mod tests;

/// The keys `script` takes.
pub const KEYS: [&str; 20] = [
    "id",
    "scale",
    "spacing",
    "offset",
    "colorRandom",
    "brightRandom",
    "alignment",
    "progression",
    "distance",
    "angle",
    "fit",
    "density",
    "minScale",
    "maxScale",
    "rotate",
    "symmetry",
    "translateX",
    "translateY",
    "seed",
    "path",
];

/// The `script` of `p`, unless it is absent or null.
pub(super) fn requested(p: &Value) -> Option<&Value> {
    p.get("script").filter(|v| !v.is_null())
}

/// A `script` with any contents but a pattern is a mistake.
pub(super) fn only_with_pattern(contents: &str, p: &Value) -> Result<()> {
    if requested(p).is_some() && contents != "pattern" {
        return Err(bad(format!("`script` fills with a pattern: it needs `\"contents\":\"pattern\"`, not `{contents}`")));
    }
    Ok(())
}

/// `p` with a fresh `script.seed` when `id` is `edit.fill` with a script object that has none.
/// The dispatcher calls it before the command runs, so the journal records the seed the fill ran
/// with. Anything else is returned as it is.
pub(crate) fn with_seed(id: &str, mut p: Value) -> Value {
    if id != CMD {
        return p;
    }
    if let Some(Value::Object(script)) = p.get_mut("script")
        && script.get("seed").is_none_or(Value::is_null)
    {
        script.insert("seed".into(), json!(fresh_seed()));
    }
    p
}

/// A seed nobody chose: the process's hash keys, new each call.
fn fresh_seed() -> u32 {
    use std::hash::BuildHasher;
    std::collections::hash_map::RandomState::new().hash_one(0x5eed_u32) as u32
}

/// A number of `o` at `key` within `lo..=hi`, or `None` when absent or null.
fn number(o: &Map<String, Value>, key: &str, lo: f64, hi: f64) -> Result<Option<f64>> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() && (lo..=hi).contains(&n) => Ok(Some(n)),
            _ => Err(bad(format!("`script.{key}` must be a number {lo}..{hi}, not {v}"))),
        },
    }
}

fn boolean(o: &Map<String, Value>, key: &str) -> Result<Option<bool>> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(v) => Err(bad(format!("`script.{key}` must be true or false, not {v}"))),
    }
}

fn text<'a>(o: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(t)) => Ok(Some(t)),
        Some(v) => Err(bad(format!("`script.{key}` must be a string, not {v}"))),
    }
}

/// Scale Progression's range for `script` (Photoshop's: tighter along a path).
pub fn progression_range(script: Script) -> (f64, f64) {
    if script == Script::PlaceAlongPath { (80.0, 120.0) } else { (50.0, 200.0) }
}

/// The options `script` asks for, and the path Place Along Path names (`None`: the default).
pub fn parse(script: &Value) -> Result<(ScriptOptions, Option<String>)> {
    let o = script.as_object().ok_or_else(|| bad(format!("`script` must be an object, not {script}")))?;
    if let Some(k) = o.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(bad(format!("unknown `script` key `{k}` ({})", KEYS.join(", "))));
    }
    let ids = || Script::ALL.map(Script::id).join("|");
    let id = text(o, "id")?.ok_or_else(|| bad(format!("`script.id` is required ({})", ids())))?;
    let kind = Script::from_id(id).ok_or_else(|| bad(format!("unknown script `{id}` ({})", ids())))?;
    let mut out = ScriptOptions::new(kind);
    let set = |slot: &mut f64, key: &str, lo: f64, hi: f64| -> Result<()> {
        if let Some(v) = number(o, key, lo, hi)? {
            *slot = v;
        }
        Ok(())
    };
    set(&mut out.scale, "scale", 10.0, 1000.0)?;
    set(&mut out.spacing, "spacing", -200.0, 400.0)?;
    set(&mut out.offset, "offset", 0.0, 100.0)?;
    set(&mut out.color_random, "colorRandom", 0.0, 100.0)?;
    set(&mut out.bright_random, "brightRandom", 0.0, 100.0)?;
    let (lo, hi) = progression_range(kind);
    set(&mut out.progression, "progression", lo, hi)?;
    set(&mut out.distance, "distance", -400.0, 400.0)?;
    set(&mut out.angle, "angle", -180.0, 180.0)?;
    set(&mut out.density, "density", 0.1, 10.0)?;
    set(&mut out.min_scale, "minScale", 10.0, 1000.0)?;
    set(&mut out.max_scale, "maxScale", 10.0, 1000.0)?;
    set(&mut out.translate_x, "translateX", -100.0, 100.0)?;
    set(&mut out.translate_y, "translateY", -100.0, 100.0)?;
    out.fit = boolean(o, "fit")?.unwrap_or(out.fit);
    out.rotate = boolean(o, "rotate")?.unwrap_or(out.rotate);
    out.alternate = match text(o, "alignment")? {
        None | Some("along") => false,
        Some("alternate") => true,
        Some(a) => return Err(bad(format!("unknown `script.alignment` `{a}` (along|alternate)"))),
    };
    if let Some(t) = text(o, "symmetry")? {
        out.symmetry = Symmetry::from_id(t).ok_or_else(|| bad(format!("unknown `script.symmetry` `{t}` ({})", Symmetry::ALL.map(Symmetry::id).join("|"))))?;
    }
    out.seed = match o.get("seed") {
        None | Some(Value::Null) => fresh_seed(),
        Some(v) => {
            v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(format!("`script.seed` must be a whole number 0..{}, not {v}", u32::MAX)))?
        }
    };
    let path = text(o, "path")?.map(str::to_string);
    Ok((out, path))
}

/// Place Along Path's polylines: the named path (or the default one) flattened at half a pixel.
fn path_lines(s: &Session, name: Option<&str>) -> Result<Vec<PathLine>> {
    let needs = || EngineError::Other("Place Along Path needs a path: draw one with the Pen tool or select one in the Paths panel".into());
    let path = crate::vector_cmds::resolve_path(s, name).map_err(|_| needs())?;
    let lines: Vec<PathLine> = photocraft_vector::flatten_path(&path, 0.5)
        .into_iter()
        .filter(|l| l.pts.len() >= 2)
        .map(|l| PathLine { points: l.pts.iter().map(|&(x, y)| [x, y]).collect(), closed: l.closed })
        .collect();
    if lines.is_empty() {
        return Err(needs());
    }
    Ok(lines)
}

fn algo_error(e: sp::Error) -> EngineError {
    match e {
        sp::Error::Cancelled => EngineError::Cancelled,
        sp::Error::Allocation => crate::allocation::error("the scripted pattern", "the buffer could not be had"),
        sp::Error::TooManyCopies | sp::Error::InvalidTile => bad(e.to_string()),
    }
}

/// What the rest of Edit › Fill already worked out.
pub(super) struct Fill {
    pub area: Rect,
    pub mode: photocraft_color::BlendMode,
    pub opacity: f32,
    pub keep_alpha: bool,
    pub id: Option<photocraft_doc::LayerId>,
    pub out: Value,
}

/// Fill `f.area` with the copies `script` places of `pat`.
pub(super) fn fill(s: &mut Session, p: &Value, pat: &Pattern, script: &Value, f: Fill) -> Result<Value> {
    let (o, path) = parse(script)?;
    let Fill { area, mode, opacity, keep_alpha, id, mut out } = f;
    out["pattern"] = json!(pat.id);
    out["script"] = json!(o.script.id());
    out["seed"] = json!(o.seed);
    let paths = if o.script == Script::PlaceAlongPath { path_lines(s, path.as_deref())? } else { Vec::new() };
    if area.is_empty() {
        return Ok(out);
    }
    let doc_mode = s.active().ok_or(EngineError::NoDocument)?.doc.mode;
    let tile = photocraft_compose::pattern::pattern_rgba(pat, doc_mode);
    let (tw, th) = (pat.width as usize, pat.height as usize);
    if tile.is_empty() || tw.checked_mul(th) != Some(tile.len()) {
        return Err(bad("the pattern is empty or too large to paint"));
    }
    let placements = sp::placements(&o, area, tw, th, &paths).map_err(algo_error)?;
    out["copies"] = json!(placements.len());
    check_budget(area, tile.len(), placements.len())?;
    let cmyk = crate::brush_cmds::doc_cmyk_space(s);
    let p = p.clone();
    crate::jobs::run(
        s,
        "Fill",
        true,
        move |ctx| {
            let cancelled = || ctx.cancelled();
            let progress = |fraction: f32| ctx.progress(fraction, "");
            let ctl = photocraft_raster::Interrupt::new(&cancelled, &progress);
            let tile = sp::Tile { pixels: &tile, width: tw, height: th };
            sp::render(&placements, tile, area, &ctl).map_err(algo_error)
        },
        move |s, rendered| {
            let source = Source::Pixels(area, rendered);
            photocraft_color::convert::with_cmyk_space(cmyk.as_ref(), || {
                s.edit("Fill", |doc, _| {
                    let sel = doc.selection.clone();
                    let (surf, lock) = crate::channel_cmds::target_surface(doc, id, &p)?;
                    blend_into(surf, area, &source, sel.as_ref(), Blend { mode, opacity, keep_alpha: keep_alpha || lock, restore: false })
                })
            })?;
            Ok(out)
        },
    )
}

/// Refuse, before anything is allocated, a fill whose rendering would hold more than the
/// dense-buffer budget: the area's RGBA (16 bytes a pixel), the tile's and the copies'.
fn check_budget(area: Rect, tile_px: usize, copies: usize) -> Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    let threads = rayon::current_num_threads();
    #[cfg(target_arch = "wasm32")]
    let threads = 1;
    let px = u64::from(area.width()).saturating_mul(u64::from(area.height()));
    let bytes = px.saturating_mul(16).saturating_add((tile_px as u64).saturating_mul(16)).saturating_add(sp::extra_bytes(copies, threads));
    let limit = crate::allocation::MAX_DENSE_BYTES;
    if bytes <= limit {
        return Ok(());
    }
    Err(EngineError::Other(format!(
        "Scripted Patterns would need {} MB of working memory for a {} x {} px area (limit {} MB); the document was not changed",
        bytes >> 20,
        area.width(),
        area.height(),
        limit >> 20
    )))
}

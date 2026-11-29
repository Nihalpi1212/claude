//! Pigment: pattern fills and strokes on shape layers (Photoshop's shape Fill and Stroke popover,
//! Pattern tab), and the polygon's Smooth Corners and Smooth Star Indents.
//!
//! `shape.create` and `shape.edit` take a pattern paint in two forms:
//! - upstream's `{"pattern":name,"scale":%}`, with its defaults (angle 0, linked, no phase);
//! - `{"pattern":{"id","name","scale":%,"angle":deg,"link":bool,"phase":[x,y]}}`, the form
//!   `shape.info` writes back and the shape swatches send.
//!
//! [`resolve`] runs first: it finds each pattern a call names (the document's, then the library's,
//! as Pattern Fill does), writes its id and name into the params, and returns the patterns to copy
//! into the document, so the shape renders, saves to PSD and pastes the pattern it shows.

use std::borrow::Cow;

use photocraft_doc::{LiveShape, Pattern};
use serde_json::{Map, Value, json};

use super::bad;
use crate::{Result, Session};

/// Photoshop's pattern Scale range (percent), as the Pattern Fill dialog has it.
const SCALE_RANGE: (f64, f64) = crate::cmd::pattern_fill_cmds::SCALE_RANGE;

/// The pattern object `v` carries (`{"pattern":{…}}`), if it is the object form.
fn object_form(v: &Value) -> Option<&Map<String, Value>> {
    v.get("pattern").and_then(Value::as_object)
}

/// Checks the object form's fields and returns `(id, name, scale 0..1, angle, link, phase)`.
/// A pattern paint's `(id, name, scale 0..1, angle, link, phase)`.
pub(super) type PatternParts = (String, String, f32, f32, bool, (f32, f32));

pub(super) fn parse_object(o: &Map<String, Value>) -> std::result::Result<PatternParts, String> {
    let text = |k: &str| match o.get(k) {
        None => Ok(String::new()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("pattern `{k}` must be a string")),
    };
    let (id, name) = (text("id")?, text("name")?);
    if id.is_empty() && name.is_empty() {
        return Err("a pattern paint needs an `id` or a `name`".into());
    }
    let num = |k: &str, fallback: f64, (min, max): (f64, f64)| match o.get(k) {
        None => Ok(fallback),
        Some(v) => v.as_f64().filter(|n| n.is_finite() && (min..=max).contains(n)).ok_or_else(|| format!("pattern `{k}` must be a number within {min}..{max}")),
    };
    let scale = num("scale", 100.0, SCALE_RANGE)? / 100.0;
    let angle = num("angle", 0.0, (-180.0, 180.0))?;
    let link = match o.get("link") {
        None => true,
        Some(v) => v.as_bool().ok_or("pattern `link` must be true or false")?,
    };
    let max = crate::cmd::pattern_fill_cmds::MAX_PHASE;
    let phase = match o.get("phase") {
        None => (0.0, 0.0),
        Some(v) => {
            let a = v.as_array().filter(|a| a.len() == 2).ok_or("pattern `phase` must be [x, y]")?;
            let c = |i: usize| a.get(i).and_then(Value::as_f64).filter(|n| n.is_finite() && n.abs() <= max);
            match (c(0), c(1)) {
                (Some(x), Some(y)) => (x as f32, y as f32),
                _ => return Err(format!("pattern `phase` needs finite coordinates within ±{max}")),
            }
        }
    };
    Ok((id, name, scale as f32, angle as f32, link, phase))
}

/// The JSON object form of a pattern paint.
pub(super) fn object_json(name: &str, id: &str, scale: f32, angle: f32, link: bool, phase: (f32, f32)) -> Value {
    json!({ "pattern": { "id": id, "name": name, "scale": f64::from(scale) * 100.0, "angle": angle, "link": link, "phase": [phase.0, phase.1] } })
}

/// The pattern paint `v` names, resolved: `v` rewritten with the pattern's id and name, and the
/// pattern. `None` when `v` is no pattern paint, or (upstream's string form only) names no pattern
/// the session knows: that form kept any name before, so it still does.
fn resolve_paint(s: &Session, cmd: &str, v: &Value) -> Result<Option<(Value, Pattern)>> {
    if let Some(o) = object_form(v) {
        let (id, name, scale, angle, link, phase) = parse_object(o).map_err(|e| bad(cmd, e))?;
        let (key, named) = if id.is_empty() { (name.as_str(), json!({})) } else { (id.as_str(), json!({ "patternName": name })) };
        let pat = crate::pattern_cmds::resolve_or_named(s, key, &named).map_err(|e| bad(cmd, e))?;
        if let Some(why) = pat.paint_problem() {
            return Err(bad(cmd, format!("pattern \"{}\" would paint nothing: {why}", pat.display_name())));
        }
        return Ok(Some((object_json(&pat.name, &pat.id, scale, angle, link, phase), pat)));
    }
    let Some(key) = v.get("pattern").and_then(Value::as_str).filter(|k| !k.is_empty()) else { return Ok(None) };
    let Ok(pat) = crate::pattern_cmds::resolve_or_named(s, key, &json!({})) else { return Ok(None) };
    if pat.paint_problem().is_some() {
        return Ok(None);
    }
    let mut out = v.clone();
    out["pattern"] = json!(pat.name);
    Ok(Some((out, pat)))
}

/// `p` with every pattern paint it gives (`fill`, and the stroke's `color` or `fill`) resolved to
/// a pattern's id and name, plus the patterns to copy into the document. A `p` without one comes
/// back unchanged with no patterns.
pub(super) fn resolve<'a>(s: &Session, cmd: &str, p: &'a Value) -> Result<(Cow<'a, Value>, Vec<Pattern>)> {
    let paints = [p.get("fill"), p.get("stroke").and_then(|st| st.get("color")), p.get("stroke").and_then(|st| st.get("fill"))];
    if !paints.iter().flatten().any(|v| v.get("pattern").is_some()) {
        return Ok((Cow::Borrowed(p), Vec::new()));
    }
    let mut out = p.clone();
    let mut pats = Vec::new();
    if let Some(v) = p.get("fill")
        && let Some((v, pat)) = resolve_paint(s, cmd, v)?
    {
        out["fill"] = v;
        pats.push(pat);
    }
    for key in ["color", "fill"] {
        if let Some(v) = p.get("stroke").and_then(|st| st.get(key))
            && let Some((v, pat)) = resolve_paint(s, cmd, v)?
        {
            out["stroke"][key] = v;
            pats.push(pat);
        }
    }
    Ok((Cow::Owned(out), pats))
}

/// The pattern a pasted paint `f` (Paste Fill, Paste Complete Stroke) needs in the active document, when it lacks
/// it: the document's the paint was copied from, else the library's. Empty for a colour or a gradient, or a pattern
/// found nowhere (it stays transparent, as before).
pub(super) fn pasted(s: &Session, f: &photocraft_doc::Fill) -> Vec<Pattern> {
    let photocraft_doc::Fill::Pattern { id, name, .. } = f else { return Vec::new() };
    let find = |pats: &[Pattern]| photocraft_doc::pattern::find(pats, id, name).cloned();
    if s.active().is_some_and(|st| find(&st.doc.patterns).is_some()) {
        return Vec::new();
    }
    let key = if id.is_empty() { name.as_str() } else { id.as_str() };
    let named = if id.is_empty() { json!({}) } else { json!({ "patternName": name }) };
    s.documents()
        .iter()
        .find_map(|st| find(&st.doc.patterns))
        .or_else(|| crate::pattern_cmds::resolve_or_named(s, key, &named).ok())
        .filter(|p| p.paint_problem().is_none())
        .into_iter()
        .collect()
}

/// Copies `pats` into the document's patterns (each once, by id).
pub(super) fn embed(doc: &mut photocraft_doc::Document, pats: &[Pattern]) {
    for pat in pats {
        crate::pattern_cmds::ensure_in_doc(doc, pat);
    }
}

/// The polygon's `smoothCorners` and `smoothIndents` (booleans, strict), each kept from the
/// polygon `prev` when absent.
pub(super) fn smooth_flags(cmd: &str, p: &Value, prev: Option<&LiveShape>) -> Result<(bool, bool)> {
    let (pc, pi) = match prev {
        Some(LiveShape::Polygon { smooth_corners, smooth_indents, .. }) => (*smooth_corners, *smooth_indents),
        _ => (false, false),
    };
    let flag = |k: &str, fallback: bool| match p.get(k) {
        None => Ok(fallback),
        Some(v) => v.as_bool().ok_or_else(|| bad(cmd, format!("`{k}` must be true or false"))),
    };
    Ok((flag("smoothCorners", pc)?, flag("smoothIndents", pi)?))
}

#[cfg(test)]
#[path = "shape_pattern_tests.rs"]
mod tests;

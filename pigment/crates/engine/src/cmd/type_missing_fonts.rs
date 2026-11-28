//! Pigment: Type › Manage Missing Fonts (PORTS-B B7, row 10), the engine half. The JavaScript
//! Pigment's `lib/type/missing-fonts.js` listed each missing font by PostScript name first, then
//! family, with a suggested replacement (the default family's face nearest the missing face's
//! weight and slant), and replaced them per font in one "Resolve Missing Fonts" history entry.
//!
//! `type.resolveMissingFonts` keeps PhotoCraft's two forms and widens them:
//! - without a map it lists: `"missing"` is the missing families (as before) and `"fonts"` one
//!   entry per missing font, `{"family","postscriptName","style","weight","italic","layers",
//!   "suggested":{"family","style","postscriptName"}}`;
//! - with `"map"` it replaces: a key is a missing font's PostScript name or its family (a run is
//!   matched by its PostScript name first), a value a family name or `{"family","style"?,
//!   "postscriptName"?}`. A family alone keeps the missing face's weight and slant (read from its
//!   PostScript name when it has one), so layout takes the new family's nearest face; a style picks
//!   that face. Runs no key matches are left alone.

use photocraft_doc::text::CharStyle;
use photocraft_doc::{Layer, LayerContent, LayerId};
use serde_json::{Map, Value, json};

use crate::type_cmds::{apply_char_props, refresh_at, style_range};
use crate::type_extra_cmds::{missing_fonts, style_font_missing};
use crate::{EngineError, Result, Session};

/// The history entry of a replacement by map, as the JavaScript Pigment named it.
pub const RESOLVE_LABEL: &str = "Resolve Missing Fonts";

/// The weight and slant of a missing face: its PostScript name's, else the run's own.
fn face_of(st: &CharStyle) -> (u16, bool) {
    match &st.postscript_name {
        Some(ps) => {
            let g = photocraft_text::fonts::guess_from_postscript(ps);
            (g.weight, g.italic)
        }
        None => (st.weight, st.italic),
    }
}

/// The face of `family` nearest `weight` and `italic` (slant first): (style, PostScript name).
fn nearest_face(family: &str, weight: u16, italic: bool) -> Option<(String, Option<String>)> {
    let faces = photocraft_text::shared().lock().unwrap_or_else(|e| e.into_inner()).fonts.faces(family);
    faces
        .into_iter()
        .min_by_key(|f| (f.italic != italic, (f.weight - f32::from(weight)).abs().round() as u32, f.weight.round() as u32))
        .map(|f| (f.style, f.postscript_name))
}

/// Whether the run's font is missing (the shared font database is locked only for the check).
fn run_missing(st: &CharStyle) -> bool {
    let mut engine = photocraft_text::shared().lock().unwrap_or_else(|e| e.into_inner());
    style_font_missing(&mut engine.fonts, st)
}

/// The missing fonts of the active document, one entry per PostScript name (or family, for runs
/// without one), in document order, with the layers that use each.
pub fn missing_font_list(s: &Session) -> Result<Vec<Value>> {
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let mut keys: Vec<(String, CharStyle, Vec<LayerId>)> = Vec::new();
    for (_, _, l) in d.doc.walk() {
        let LayerContent::Text(t) = &l.content else { continue };
        for r in t.char_runs() {
            if !run_missing(&r.style) {
                continue;
            }
            let key = r.style.postscript_name.clone().unwrap_or_else(|| r.style.font_family.clone());
            match keys.iter_mut().find(|(k, st, _)| *k == key && st.postscript_name == r.style.postscript_name) {
                Some((_, _, layers)) if !layers.contains(&l.id) => layers.push(l.id),
                Some(_) => {}
                None => keys.push((key, r.style.clone(), vec![l.id])),
            }
        }
    }
    let default = photocraft_text::fonts::DEFAULT_FAMILY;
    Ok(keys
        .into_iter()
        .map(|(_, st, layers)| {
            let (weight, italic) = face_of(&st);
            let (style, ps) = nearest_face(default, weight, italic).unwrap_or_default();
            json!({
                "family": st.font_family,
                "postscriptName": st.postscript_name,
                "style": st.font_style,
                "weight": weight,
                "italic": italic,
                "layers": layers.iter().map(|id| id.0).collect::<Vec<_>>(),
                "suggested": {"family": default, "style": style, "postscriptName": ps},
            })
        })
        .collect())
}

/// A checked replacement: the family, and the style or PostScript name when one was given.
#[derive(Clone, Debug, PartialEq)]
struct Replacement {
    family: String,
    style: Option<String>,
    postscript_name: Option<String>,
}

/// The map's values, checked before anything changes.
fn parse_map(map: &Map<String, Value>) -> Result<Vec<(String, Replacement)>> {
    let bad = |key: &str| {
        EngineError::Other(format!("the replacement for '{key}' must be a family name or {{\"family\":str,\"style\":str?,\"postscriptName\":str?}}"))
    };
    let text = |v: Option<&Value>, key: &str| -> Result<Option<String>> {
        match v {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) if !s.trim().is_empty() => Ok(Some(s.clone())),
            Some(_) => Err(bad(key)),
        }
    };
    map.iter()
        .map(|(key, value)| {
            let r = match value {
                Value::String(f) if !f.trim().is_empty() => Replacement { family: f.clone(), style: None, postscript_name: None },
                Value::Object(o) => Replacement {
                    family: text(o.get("family"), key)?.ok_or_else(|| bad(key))?,
                    style: text(o.get("style"), key)?,
                    postscript_name: text(o.get("postscriptName"), key)?,
                },
                _ => return Err(bad(key)),
            };
            Ok((key.clone(), r))
        })
        .collect()
}

/// The replacement for a run: by its PostScript name first, then by its family.
fn pick<'a>(map: &'a [(String, Replacement)], st: &CharStyle) -> Option<&'a Replacement> {
    let by = |k: &str| map.iter().find(|(key, _)| key == k).map(|(_, r)| r);
    st.postscript_name.as_deref().and_then(by).or_else(|| by(&st.font_family))
}

/// The character keys that give a run its replacement (see the module notes).
fn replacement_keys(r: &Replacement, st: &CharStyle) -> Value {
    let mut p = json!({"font": r.family});
    match (&r.style, &r.postscript_name) {
        (None, None) => {
            let (weight, italic) = face_of(st);
            p["weight"] = json!(weight);
            p["italic"] = json!(italic);
        }
        (style, ps) => {
            if let Some(style) = style {
                p["fontStyle"] = json!(style);
            }
            if let Some(ps) = ps {
                p["postscriptName"] = json!(ps);
            }
        }
    }
    p
}

/// Replaces the missing fonts `map` names, in one "Resolve Missing Fonts" step.
fn replace(s: &mut Session, map: &Map<String, Value>) -> Result<Value> {
    let map = parse_map(map)?;
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let missing = missing_fonts(&d.doc);
    let ids: Vec<LayerId> = d.doc.walk().into_iter().filter(|(_, _, l)| matches!(l.content, LayerContent::Text(_))).map(|(_, _, l)| l.id).collect();
    // Which layers have a run to replace: nothing to do makes no history step.
    let todo: Vec<LayerId> = ids
        .into_iter()
        .filter(|id| match d.doc.layer(*id).map(|l| &l.content) {
            Some(LayerContent::Text(t)) => t.char_runs().iter().any(|r| pick(&map, &r.style).is_some() && run_missing(&r.style)),
            _ => false,
        })
        .collect();
    if todo.is_empty() {
        return Ok(json!({"missing": missing, "replaced": 0}));
    }
    let mut n = 0;
    s.edit(RESOLVE_LABEL, |doc, _| {
        let (dpi, format) = (doc.resolution_dpi, doc.pixel_format());
        for id in &todo {
            let Some(Layer { content: LayerContent::Text(t), .. }) = doc.layer_mut(*id) else { continue };
            let mut changed = false;
            let mut at = 0;
            for r in t.char_runs() {
                if let Some(to) = pick(&map, &r.style).filter(|_| run_missing(&r.style)) {
                    let keys = replacement_keys(to, &r.style);
                    style_range(t, at, at + r.len, &|st| {
                        apply_char_props(st, &keys);
                    });
                    changed = true;
                }
                at += r.len;
            }
            if changed {
                refresh_at(dpi, format, t);
                n += 1;
            }
        }
        Ok(())
    })?;
    Ok(json!({"missing": missing, "replaced": n}))
}

/// `type.resolveMissingFonts`: lists without a map, replaces with one.
pub fn resolve_missing(s: &mut Session, p: &Value) -> Result<Value> {
    match p.get("map") {
        None | Some(Value::Null) => {
            let missing = missing_fonts(&s.active().ok_or(EngineError::NoDocument)?.doc);
            Ok(json!({"missing": missing, "fonts": missing_font_list(s)?}))
        }
        Some(Value::Object(m)) => replace(s, &m.clone()),
        Some(_) => Err(EngineError::Other("map must be an object of missing font → replacement".into())),
    }
}

#[cfg(test)]
#[path = "type_missing_fonts_tests.rs"]
mod tests;

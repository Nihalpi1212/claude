//! Pigment: formatted paste between type layers (PORTS-B B6, row 11). The Type tool's in-app clip
//! keeps the copied characters' and paragraphs' styles; a paste sends them back through `type.edit`
//! as character keys (`"runs"`) and paragraph keys (`"paragraphs"`), so the paste is one journaled
//! edit that records into Actions and runs from the CLI and MCP like any other.
//!
//! [`char_props_json`] and [`para_props_json`] are the inverses of `type_cmds::apply_char_props`
//! and `apply_para_props`: every key they write, read back with `"exact": true`, gives the style
//! they were made from. What the keys cannot carry: the applied character or paragraph style
//! (`style_sheet`, an id of the source document's style list, which another document does not
//! share), a manual kern on top of Metrics or Optical kerning (the `"kerning"` key sets one or the
//! other), and a colour outside RGB (the `"color"` key is RGB; it is sent as its RGB equivalent).

use photocraft_color::ColorMode;
use photocraft_doc::TextLayer;
use photocraft_doc::text::{Caps, CharStyle, FontBaseline, Kerning, ParagraphStyle, TextAlign, TextDirection};
use serde_json::{Map, Value, json};

use crate::type_cmds::{apply_char_props, apply_para_props, check_size_tracking, style_paragraphs};

/// The character keys of `s`: everything `type.edit`'s `"runs"` and `type.setStyle` read, so a run
/// sent with them and `"exact": true` takes exactly `s` (but its applied style, see the module notes).
pub fn char_props_json(s: &CharStyle) -> Value {
    let mut o = Map::new();
    o.insert("font".into(), json!(s.font_family));
    if !s.font_style.is_empty() {
        o.insert("fontStyle".into(), json!(s.font_style));
    }
    o.insert("weight".into(), json!(s.weight));
    o.insert("italic".into(), json!(s.italic));
    if let Some(ps) = &s.postscript_name {
        o.insert("postscriptName".into(), json!(ps));
    }
    o.insert("size".into(), json!(s.size_pt));
    let rgb = if s.color.mode == ColorMode::Rgb { s.color } else { s.color.in_mode(ColorMode::Rgb) };
    o.insert("color".into(), json!([rgb.c[0], rgb.c[1], rgb.c[2], rgb.alpha]));
    o.insert("tracking".into(), json!(s.tracking));
    o.insert("leading".into(), s.leading_pt.map_or(Value::Null, |l| json!(l)));
    o.insert("baselineShift".into(), json!(s.baseline_shift_pt));
    // `apply_char_props` divides the scales by 100 in f32: multiplying in f32 gives the same value back.
    o.insert("horizontalScale".into(), json!(s.horizontal_scale * 100.0));
    o.insert("verticalScale".into(), json!(s.vertical_scale * 100.0));
    for (k, v) in [
        ("underline", s.underline),
        ("strikethrough", s.strikethrough),
        ("fauxBold", s.faux_bold),
        ("fauxItalic", s.faux_italic),
        ("ligatures", s.ligatures),
        ("discretionaryLigatures", s.discretionary_ligatures),
        ("noBreak", s.no_break),
        ("rotateRoman", s.rotate_roman),
    ] {
        o.insert(k.into(), json!(v));
    }
    let kerning = match s.kerning {
        Kerning::Off if s.kern != 0.0 => json!(s.kern),
        Kerning::Off => json!("off"),
        Kerning::Optical => json!("optical"),
        Kerning::Metrics => json!("metrics"),
    };
    o.insert("kerning".into(), kerning);
    let caps = match s.caps {
        Caps::Normal => "normal",
        Caps::SmallCaps => "smallCaps",
        Caps::AllCaps => "allCaps",
    };
    o.insert("caps".into(), json!(caps));
    let baseline = match s.baseline {
        FontBaseline::Normal => "normal",
        FontBaseline::Superscript => "superscript",
        FontBaseline::Subscript => "subscript",
    };
    o.insert("baseline".into(), json!(baseline));
    o.insert("features".into(), s.features.iter().map(|f| (f.tag.clone(), json!(f.value))).collect::<Map<_, _>>().into());
    o.insert("variations".into(), s.variations.iter().map(|v| (v.axis.clone(), json!(v.value))).collect::<Map<_, _>>().into());
    o.insert("language".into(), s.language.as_ref().map_or(Value::Null, |l| json!(l)));
    Value::Object(o)
}

/// The paragraph keys of `s`: everything `apply_para_props` reads (the applied style aside).
pub fn para_props_json(s: &ParagraphStyle) -> Value {
    let align = match s.align {
        TextAlign::Left => "left",
        TextAlign::Center => "center",
        TextAlign::Right => "right",
        TextAlign::JustifyLeft => "justifyLeft",
        TextAlign::JustifyCenter => "justifyCenter",
        TextAlign::JustifyRight => "justifyRight",
        TextAlign::JustifyAll => "justifyAll",
    };
    let direction = match s.direction {
        TextDirection::Auto => "auto",
        TextDirection::Ltr => "ltr",
        TextDirection::Rtl => "rtl",
    };
    json!({
        "align": align,
        "firstLineIndent": s.first_line_indent_pt,
        "startIndent": s.start_indent_pt,
        "endIndent": s.end_indent_pt,
        "spaceBefore": s.space_before_pt,
        "spaceAfter": s.space_after_pt,
        "autoLeading": s.auto_leading * 100.0,
        "direction": direction,
        "hyphenate": s.hyphenate,
        // B1 named these structs' fields as the command keys, so their JSON is the keys' JSON.
        "hyphenation": serde_json::to_value(&s.hyphenation).unwrap_or(Value::Null),
        "justification": serde_json::to_value(&s.justification).unwrap_or(Value::Null),
        "composer": serde_json::to_value(s.composer).unwrap_or(Value::Null),
        "hangingPunctuation": s.hanging_punctuation,
        "list": s.list.as_ref().and_then(|l| serde_json::to_value(l).ok()).unwrap_or(Value::Null),
    })
}

/// Whether a run or paragraph object asks to start from the default style.
fn exact(r: &Value) -> bool {
    r.get("exact").and_then(Value::as_bool) == Some(true)
}

/// One `type.edit` run: with `"exact": true` the run starts from the default style, so its keys
/// make a complete style (a formatted paste); without it the keys change the style it has.
pub(crate) fn apply_run(st: &mut CharStyle, r: &Value) {
    if exact(r) {
        *st = CharStyle::default();
    }
    apply_char_props(st, r);
}

/// Validates `type.edit`'s `"paragraphs"`: an array of objects with `start` ≤ `end` and valid keys.
pub(crate) fn check_paragraphs(p: &Value) -> std::result::Result<(), String> {
    let Some(v) = p.get("paragraphs") else { return Ok(()) };
    let list = v.as_array().ok_or("paragraphs must be an array of {\"start\":char,\"end\":char,…paragraph keys}")?;
    for (i, r) in list.iter().enumerate() {
        if !r.is_object() {
            return Err(format!("paragraphs[{i}] must be an object"));
        }
        if r.get("exact").is_some_and(|v| !v.is_boolean()) {
            return Err(format!("paragraphs[{i}]: exact must be true or false"));
        }
        let start = r.get("start").map_or(Some(0), Value::as_u64).ok_or_else(|| format!("paragraphs[{i}]: start must be a character index"))?;
        if let Some(end) = r.get("end") {
            let end = end.as_u64().ok_or_else(|| format!("paragraphs[{i}]: end must be a character index"))?;
            if end < start {
                return Err(format!("paragraphs[{i}]: `end` ({end}) is before `start` ({start})"));
            }
        }
        check_size_tracking(r).map_err(|m| format!("paragraphs[{i}]: {m}"))?;
    }
    Ok(())
}

/// Applies `type.edit`'s `"paragraphs"`: each object's paragraph keys to every paragraph its
/// `start..end` characters touch (after the edit's `replace` and `runs`).
pub(crate) fn apply_paragraphs(t: &mut TextLayer, p: &Value) {
    let Some(list) = p.get("paragraphs").and_then(Value::as_array) else { return };
    for r in list {
        let at = |key: &str, default: usize| r.get(key).and_then(Value::as_u64).map_or(default, |c| usize::try_from(c).unwrap_or(usize::MAX));
        let byte = |c: usize| t.text.char_indices().nth(c).map_or(t.text.len(), |(i, _)| i);
        let (a, b) = (byte(at("start", 0)), byte(at("end", usize::MAX)));
        style_paragraphs(t, a, b.max(a), &|st| {
            if exact(r) {
                *st = ParagraphStyle::default();
            }
            apply_para_props(st, r);
        });
    }
}

#[cfg(test)]
#[path = "type_paste_cmds_tests.rs"]
mod tests;

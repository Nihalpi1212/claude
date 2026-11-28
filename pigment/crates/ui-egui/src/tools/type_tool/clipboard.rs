//! Pigment (PORTS-B B6, rows 11 and 12): formatted copy and paste between type layers, and Edit ›
//! Paste Special › Paste Without Formatting.
//!
//! The framework's text editor owns Copy, Cut and Paste: it puts the plain selection on the system
//! clipboard (so other applications get plain text, as before) and pastes the clipboard's text
//! through `LayerHost::replace`. Pigment keeps beside it an in-app clip with the copied characters'
//! and paragraphs' styles, as the JavaScript Pigment did (`lib/type/clipboard.js`):
//!
//! - [`note`] (before the editor's pass) slices the selection, and [`remember`] (after it) keeps
//!   that slice when the pass put the same text on the clipboard: a Copy or a Cut of this editor;
//! - a paste whose text is still the clip's text (nothing else was copied since, here or in another
//!   application) inserts the clip's runs and paragraph styles ([`paste_formatted`]); any other paste
//!   is plain, with the style at the insertion point, as today;
//! - Paste Without Formatting ([`paste_without_formatting`]) asks the editor for a paste and marks it
//!   plain.
//!
//! The paragraph rule is the JavaScript Pigment's (`model.js insertContent`) and Photoshop's: a
//! paste within one paragraph keeps the destination paragraph's style; a paste with line breaks
//! brings the style of each paragraph it ends, the first one only when the paste starts a paragraph,
//! and the text after the last break joins the destination paragraph.

use craft::text::ui::editor::EditKind;
use photocraft_doc::TextLayer;
use photocraft_doc::text::{CharStyle, ParagraphStyle};
use photocraft_engine::type_paste_cmds::{char_props_json, para_props_json};
use serde_json::{Value, json};

use super::{LayerId, PhotocraftApp, byte_range, text_layer};

/// The formatted clip and the pending Paste Without Formatting, kept in `UiState::type_clip`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipState {
    clip: Option<TypeClip>,
    /// The editing session whose next paste is plain (Paste Without Formatting asked for it).
    plain: Option<String>,
}

impl ClipState {
    /// The kept clip's text, if any.
    pub fn text(&self) -> Option<&str> {
        self.clip.as_ref().map(|c| c.text.as_str())
    }
}

/// Copied type: its text with line endings as `\n` (as the editor pastes them), its character runs
/// (`chars`, style) and the style of each paragraph it touches, in order.
#[derive(Clone, Debug, PartialEq)]
struct TypeClip {
    text: String,
    runs: Vec<(usize, CharStyle)>,
    paragraphs: Vec<ParagraphStyle>,
}

/// Characters `a..b` of `t` as a clip.
fn slice(t: &TextLayer, a: usize, b: usize) -> TypeClip {
    let (ba, bb) = byte_range(&t.text, a, b);
    // Each character of the slice with its style, then CR LF and CR as LF.
    let mut chars: Vec<(char, &CharStyle)> = Vec::new();
    let runs = t.char_runs();
    let mut at = 0;
    for r in &runs {
        let (rs, re) = (at, at + r.len);
        at = re;
        let (s, e) = (ba.max(rs), bb.min(re));
        if s < e {
            chars.extend(t.text.get(s..e).unwrap_or("").chars().map(|c| (c, &r.style)));
        }
    }
    let mut text = String::new();
    let mut out: Vec<(usize, CharStyle)> = Vec::new();
    for (i, &(c, st)) in chars.iter().enumerate() {
        let c = match c {
            '\r' if chars.get(i + 1).is_some_and(|n| n.0 == '\n') => continue,
            '\r' => '\n',
            c => c,
        };
        text.push(c);
        match out.last_mut() {
            Some((n, last)) if last == st => *n += 1,
            _ => out.push((1, st.clone())),
        }
    }
    let paragraphs = photocraft_io::type_xmp::paragraph_styles(t).into_iter().filter(|(p, _)| p.start < bb && p.end > ba).map(|(_, st)| st).collect();
    TypeClip { text, runs: out, paragraphs }
}

/// What [`note`] saw before the editor's pass.
pub(super) struct Noted {
    clip: Option<TypeClip>,
    copies: usize,
}

/// The texts this pass has put on the clipboard so far.
fn copied_texts(ctx: &egui::Context) -> Vec<String> {
    ctx.output(|o| o.commands.iter().filter_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None }).collect())
}

/// Before the editor's pass: the selection of layer `id` as a clip (a Cut deletes it in the pass).
pub(super) fn note(app: &PhotocraftApp, id: LayerId, ctx: &egui::Context) -> Noted {
    let clip = super::selected_range(app).and_then(|[a, b]| Some(slice(text_layer(&app.session.active()?.doc, id)?, a, b)));
    Noted { copies: if clip.is_some() { copied_texts(ctx).len() } else { 0 }, clip }
}

/// After the editor's pass: keeps the noted clip when the pass copied its text (Copy or Cut).
pub(super) fn remember(app: &mut PhotocraftApp, ctx: &egui::Context, noted: Noted) {
    let Some(clip) = noted.clip else { return };
    let texts = copied_texts(ctx);
    if let Some(t) = texts.get(noted.copies..).and_then(<[String]>::last)
        && normalise(t) == clip.text
    {
        app.ui.type_clip.clip = Some(clip);
    }
}

/// Line endings as the editor pastes them.
fn normalise(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Edit › Paste Special › Paste Without Formatting while type is edited: the next paste of this
/// session is plain, and the editor is asked for a paste (the clipboard's text arrives as one).
pub(crate) fn paste_without_formatting(app: &mut PhotocraftApp, ctx: &egui::Context) -> Result<Value, String> {
    let Some(session) = app.ui.text_edit.as_ref().map(|ed| ed.session.clone()) else {
        return Err("Paste Without Formatting pastes into type being edited".into());
    };
    app.ui.type_clip.plain = Some(session);
    use craft::ui::runtime::commands::{CommandRef, CommandSet, EditCommands, FireSource, fire};
    fire(ctx, CommandRef::new(EditCommands::Paste.id()), FireSource::Menu);
    Ok(Value::Null)
}

/// The `type.edit` of a formatted paste of `text` over characters `start..end`: the clip's runs
/// and, for a paste with line breaks, its paragraph styles. `None` when the paste is plain: not a
/// paste, Paste Without Formatting, no clip, or other text than the clip's.
fn formatted_params(app: &mut PhotocraftApp, start: usize, end: usize, text: &str, kind: EditKind) -> Option<Value> {
    if kind != EditKind::Pasted {
        return None;
    }
    let ed = app.ui.text_edit.clone()?;
    let plain = app.ui.type_clip.plain.take();
    if plain.as_deref() == Some(ed.session.as_str()) {
        return None;
    }
    let clip = app.ui.type_clip.clip.as_ref().filter(|c| !c.text.is_empty() && c.text == text)?;
    let mut runs = Vec::with_capacity(clip.runs.len());
    let mut at = start;
    for (n, st) in &clip.runs {
        let mut r = char_props_json(st);
        r["start"] = json!(at);
        r["end"] = json!(at + n);
        r["exact"] = json!(true);
        runs.push(r);
        at += n;
    }
    let mut params = json!({"layer": ed.layer, "replace": {"start": start, "end": end, "text": text}, "runs": runs, "coalesce": ed.session});
    let breaks = clip.text.matches('\n').count();
    if breaks > 0 {
        let dest = text_layer(&app.session.active()?.doc, LayerId(ed.layer))?;
        let before = start.checked_sub(1).and_then(|i| dest.text.chars().nth(i));
        let starts_paragraph = before.is_none_or(|c| c == '\n' || c == '\r');
        let mut paragraphs = Vec::new();
        let mut from = start;
        for (i, piece) in clip.text.split_inclusive('\n').take(breaks).enumerate() {
            let to = from + piece.chars().count();
            if let Some(st) = clip.paragraphs.get(i).filter(|_| i > 0 || starts_paragraph) {
                let mut p = para_props_json(st);
                p["start"] = json!(from);
                p["end"] = json!(to);
                p["exact"] = json!(true);
                paragraphs.push(p);
            }
            from = to;
        }
        if !paragraphs.is_empty() {
            params["paragraphs"] = Value::Array(paragraphs);
        }
    }
    Some(params)
}

/// A formatted paste, from `insertion_style::replace`: `Some(done)` when it ran (or failed with a
/// status), `None` to paste plain as before.
pub(super) fn paste_formatted(app: &mut PhotocraftApp, start: usize, end: usize, text: &str, kind: EditKind) -> Option<bool> {
    let params = formatted_params(app, start, end, text, kind)?;
    // A style the clip holds that `type.edit` refuses (a value out of range, read from a file) pastes plain.
    app.run("type.edit", params).ok()?;
    let caret = start + text.chars().count();
    if let Some(ed) = app.ui.text_edit.as_mut() {
        ed.caret = caret;
        ed.anchor = caret;
    }
    app.ui.type_insertion_style = None;
    Some(true)
}

#[cfg(test)]
#[path = "pigment_clipboard_tests.rs"]
mod tests;

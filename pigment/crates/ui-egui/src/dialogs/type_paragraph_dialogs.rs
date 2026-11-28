//! Pigment (PORTS-B B5, rows 15 and 18): the Paragraph panel menu's Hyphenation… and Justification… dialogs.
//!
//! Each is a form on the dialog host over the first targeted paragraph's settings. OK runs `type.hyphenation` or
//! `type.justification` (B1/B5 engine commands, one history step named "Hyphenation" / "Justification") on the
//! Paragraph panel's targets with only the settings the user changed, so every paragraph keeps its own values for the
//! rest (the JavaScript Pigment's `mergeChanged`). Justification refuses a Minimum above the Desired value or a Desired
//! above the Maximum and stays open, as Photoshop's alert does.
//!
//! Preview (the dialog's check box, on when it opens) applies the changed settings as they are edited, as one history
//! step under the dialog's own coalescing key; Cancel, turning Preview off, and OK take that step back again (and the
//! journal entries it made), so OK leaves exactly one step and one journal entry, and Cancel none. **Choice recorded:**
//! while type is being edited the dialog's step is its own, not folded into the typing session's step, so Cancel can
//! take it back without touching the typing.

use craft::ui::contract::Bind;
use craft::ui::dialog::{DialogId, dialog_id};
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamResult};
use craft::ui::runtime::env::{Label, UnitKind};
use photocraft_doc::text::{Hyphenation, Justification, ParagraphStyle, SingleWord};
use serde_json::{Map, Value, json};

use super::params::{self, ParamFamily};
use crate::PhotocraftApp;

/// The Hyphenation dialog's key.
pub const HYPHENATION: &str = "pigment.hyphenation";
/// The Justification dialog's key.
pub const JUSTIFICATION: &str = "pigment.justification";

/// The history-coalescing key of a dialog's preview step.
const COALESCE: &str = "pigment.paragraphDialogPreview";

/// Which of the two dialogs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    Hyphenation,
    Justification,
}

impl Which {
    fn key(self) -> &'static str {
        match self {
            Which::Hyphenation => HYPHENATION,
            Which::Justification => JUSTIFICATION,
        }
    }

    fn of(key: &str) -> Option<Which> {
        match key {
            HYPHENATION => Some(Which::Hyphenation),
            JUSTIFICATION => Some(Which::Justification),
            _ => None,
        }
    }

    /// The engine command OK runs.
    fn command(self) -> &'static str {
        match self {
            Which::Hyphenation => "type.hyphenation",
            Which::Justification => "type.justification",
        }
    }
}

/// Whether the hosted dialog with `key` is one of the two.
pub(crate) fn owns(key: &str) -> bool {
    Which::of(key).is_some()
}

/// The justification triples: field prefix, the command key, the field's range.
const TRIPLES: [(&str, &str, std::ops::RangeInclusive<f32>); 3] =
    [("word", "wordSpacing", Justification::WORD), ("letter", "letterSpacing", Justification::LETTER), ("glyph", "glyphScaling", Justification::GLYPH)];
const TIERS: [&str; 3] = ["Min", "Desired", "Max"];

fn single_word_id(s: SingleWord) -> &'static str {
    match s {
        SingleWord::Justify => "justify",
        SingleWord::Left => "left",
        SingleWord::Center => "center",
        SingleWord::Right => "right",
    }
}

/// The dialog's fields for paragraph style `ps`.
pub(crate) fn fields_of(which: Which, ps: &ParagraphStyle) -> DialogFields {
    let mut f = DialogFields::new();
    match which {
        Which::Hyphenation => {
            let h = &ps.hyphenation;
            f.set("hyphenate", ps.hyphenate);
            f.set("wordsLongerThan", i64::from(h.words_longer_than));
            f.set("afterFirst", i64::from(h.after_first));
            f.set("beforeLast", i64::from(h.before_last));
            f.set("hyphenLimit", i64::from(h.hyphen_limit));
            f.set("zone", f64::from(h.zone_pt));
            f.set("capitalized", h.capitalized);
            f.set("lastWord", h.last_word);
            f.set("acrossColumn", h.across_column);
        }
        Which::Justification => {
            let j = &ps.justification;
            for ((prefix, _, _), values) in TRIPLES.iter().zip([j.word, j.letter, j.glyph]) {
                for (tier, v) in TIERS.iter().zip(values) {
                    f.set(format!("{prefix}{tier}"), f64::from(v));
                }
            }
            f.set("autoLeading", f64::from((ps.auto_leading * 100.0).round()));
            f.set("singleWord", single_word_id(j.single_word));
        }
    }
    f
}

/// The dialog's rows, opening with the values of `ps`.
fn rows(which: Which, ps: &ParagraphStyle) -> Vec<Param> {
    let int = |key: &str, label: &str, range: std::ops::RangeInclusive<u8>, v: u8| {
        Param::new(key, label.to_string(), ParamKind::int(Some(i64::from(*range.start())), Some(i64::from(*range.end())), i64::from(v)))
    };
    match which {
        Which::Hyphenation => {
            let h = &ps.hyphenation;
            vec![
                Param::new("hyphenate", tl!("Hyphenation"), ParamKind::bool(ps.hyphenate)),
                int("wordsLongerThan", tl!("Words Longer Than (letters)"), Hyphenation::WORDS_LONGER_THAN, h.words_longer_than),
                int("afterFirst", tl!("After First (letters)"), Hyphenation::AFTER_FIRST, h.after_first),
                int("beforeLast", tl!("Before Last (letters)"), Hyphenation::BEFORE_LAST, h.before_last),
                int("hyphenLimit", tl!("Hyphen Limit (hyphens)"), Hyphenation::HYPHEN_LIMIT, h.hyphen_limit),
                Param::new(
                    "zone",
                    tl!("Hyphenation Zone"),
                    ParamKind::number(
                        Some(f64::from(*Hyphenation::ZONE_PT.start())),
                        Some(f64::from(*Hyphenation::ZONE_PT.end())),
                        f64::from(h.zone_pt),
                        1.0,
                        1,
                    ),
                )
                .unit(UnitKind::Points),
                Param::new("capitalized", tl!("Hyphenate Capitalized Words"), ParamKind::bool(h.capitalized)),
                Param::new("lastWord", tl!("Hyphenate Last Word"), ParamKind::bool(h.last_word)),
                Param::new("acrossColumn", tl!("Hyphenate Across Column"), ParamKind::bool(h.across_column)),
            ]
        }
        Which::Justification => {
            let j = &ps.justification;
            let mut rows = Vec::new();
            let names = [tl!("Word Spacing"), tl!("Letter Spacing"), tl!("Glyph Scaling")];
            let tiers = [tl!("Minimum"), tl!("Desired"), tl!("Maximum")];
            for (((prefix, _, range), values), name) in TRIPLES.iter().zip([j.word, j.letter, j.glyph]).zip(names) {
                rows.push(Param::section(name));
                for ((tier, label), v) in TIERS.iter().zip(tiers).zip(values) {
                    let kind = ParamKind::number(Some(f64::from(*range.start())), Some(f64::from(*range.end())), f64::from(v), 1.0, 0);
                    rows.push(Param::new(format!("{prefix}{tier}"), label, kind).unit(UnitKind::Percent));
                }
            }
            rows.push(Param::section(tl!("Leading")));
            let auto = ParamKind::number(Some(0.0), Some(500.0), f64::from((ps.auto_leading * 100.0).round()), 1.0, 0);
            rows.push(Param::new("autoLeading", tl!("Auto Leading"), auto).unit(UnitKind::Percent));
            let options = vec![
                ("justify".to_string(), Label::from(tl!("Full Justify"))),
                ("left".to_string(), Label::from(tl!("Align Left"))),
                ("center".to_string(), Label::from(tl!("Align Center"))),
                ("right".to_string(), Label::from(tl!("Align Right"))),
            ];
            rows.push(Param::new("singleWord", tl!("Single Word Justification"), ParamKind::choice(options, Some(single_word_id(j.single_word).to_string()))));
            rows
        }
    }
}

/// Every setting the fields hold, as the command's keys.
fn all_props(which: Which, f: &DialogFields) -> Value {
    let int = |key: &str| f.int(key).unwrap_or(0);
    match which {
        Which::Hyphenation => json!({
            "hyphenate": f.bool("hyphenate").unwrap_or(false),
            "hyphenation": {
                "wordsLongerThan": int("wordsLongerThan"),
                "afterFirst": int("afterFirst"),
                "beforeLast": int("beforeLast"),
                "hyphenLimit": int("hyphenLimit"),
                "zone": f.number("zone").unwrap_or(0.0),
                "capitalized": f.bool("capitalized").unwrap_or(false),
                "lastWord": f.bool("lastWord").unwrap_or(false),
                "acrossColumn": f.bool("acrossColumn").unwrap_or(false),
            },
        }),
        Which::Justification => {
            let mut j = Map::new();
            for (prefix, key, _) in TRIPLES {
                let t: Vec<f64> = TIERS.iter().map(|tier| f.number(&format!("{prefix}{tier}")).unwrap_or(0.0)).collect();
                j.insert(key.into(), json!(t));
            }
            j.insert("singleWord".into(), json!(f.text("singleWord").unwrap_or("justify")));
            json!({ "justification": j, "autoLeading": f.number("autoLeading").unwrap_or(0.0) })
        }
    }
}

/// The settings of `now` that differ from `opened` (both [`all_props`]): a nested object keeps only its changed keys.
fn changed(now: &Value, opened: &Value) -> Value {
    let mut out = Map::new();
    let (Some(now), Some(opened)) = (now.as_object(), opened.as_object()) else { return Value::Object(out) };
    for (key, v) in now {
        let before = opened.get(key);
        match (v.as_object(), before.and_then(Value::as_object)) {
            (Some(inner), Some(old)) => {
                let diff: Map<String, Value> = inner.iter().filter(|(k, x)| old.get(*k) != Some(*x)).map(|(k, x)| (k.clone(), x.clone())).collect();
                if !diff.is_empty() {
                    out.insert(key.clone(), Value::Object(diff));
                }
            }
            _ if before != Some(v) => {
                out.insert(key.clone(), v.clone());
            }
            _ => {}
        }
    }
    Value::Object(out)
}

/// The Justification rows' rule: each row's Minimum, Desired and Maximum in order and in range.
fn check_fields(which: Which, f: &DialogFields) -> Result<(), String> {
    if which != Which::Justification {
        return Ok(());
    }
    let names = [tl!("Word Spacing"), tl!("Letter Spacing"), tl!("Glyph Scaling")];
    for ((prefix, _, range), name) in TRIPLES.iter().zip(names) {
        let t: Vec<f64> = TIERS.iter().map(|tier| f.number(&format!("{prefix}{tier}")).unwrap_or(0.0)).collect();
        if !t.iter().all(|v| range.contains(&(*v as f32))) {
            return Err(crate::i18n::fmt(
                tl!("{name}: enter values from {min}% to {max}%."),
                &[("name", name), ("min", &range.start().to_string()), ("max", &range.end().to_string())],
            ));
        }
        if !(t[0] <= t[1] && t[1] <= t[2]) {
            return Err(crate::i18n::fmt(
                tl!("{name}: the Minimum must not be more than the Desired value, nor the Desired more than the Maximum."),
                &[("name", name)],
            ));
        }
    }
    Ok(())
}

/// Opens the dialog for the Paragraph panel's `targets` (`type_tool::formatting_params`), showing paragraph style `ps`.
pub(crate) fn open(app: &mut PhotocraftApp, which: Which, ps: &ParagraphStyle, targets: Value) -> DialogId {
    let mut targets = targets;
    if let Some(o) = targets.as_object_mut() {
        // The dialog's step is its own (see the module notes).
        o.remove("coalesce");
    }
    let fields = fields_of(which, ps);
    let opened = all_props(which, &fields);
    let captured = json!({
        "targets": targets,
        "opened": opened,
        "applied": {},
        "previewed": false,
        "journal": app.session.journal.len(),
    });
    let rows = rows(which, ps);
    let title = match which {
        Which::Hyphenation => tl!("Hyphenation"),
        Which::Justification => tl!("Justification"),
    };
    let key = which.key();
    params::open_param_unsaved(app, key, fields, captured, move |fields: &mut DialogFields| {
        ParamDialog::command(key, title, rows.clone()).values(Bind::bound(fields)).previews(true)
    })
}

/// The command's params: the targets with `props` (and the preview's coalescing key).
fn command_params(captured: &Value, props: &Value, preview: bool) -> Value {
    let mut p = captured.get("targets").cloned().unwrap_or_else(|| json!({}));
    if let (Some(o), Some(props)) = (p.as_object_mut(), props.as_object()) {
        for (k, v) in props {
            o.insert(k.clone(), v.clone());
        }
        if preview {
            o.insert("coalesce".into(), json!(COALESCE));
        }
    }
    p
}

/// Takes back the preview step of dialog `key`, if it made one, and the journal entries it made.
fn revert(app: &mut PhotocraftApp, key: &str) {
    let mut captured = params::captured(app, key);
    if captured.get("previewed").and_then(Value::as_bool) != Some(true) {
        return;
    }
    app.session.undo();
    if let Some(n) = captured.get("journal").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()) {
        app.session.journal.truncate(n);
    }
    captured["previewed"] = json!(false);
    captured["applied"] = json!({});
    app.framework.captured.insert(key.to_owned(), captured);
}

/// Each pass (`dialogs::TAKERS`): while a dialog is open with Preview on, its changed settings are applied to the
/// targets; with Preview off, a preview it made is taken back.
pub(crate) fn take(app: &mut PhotocraftApp, _ctx: &egui::Context) {
    for which in [Which::Hyphenation, Which::Justification] {
        let key = which.key();
        let Some(dialog) = app.framework.dialogs.get_by_id::<HostedParamDialog>(dialog_id(key)) else { continue };
        let (previewing, fields) = (dialog.is_previewing(), dialog.fields().clone());
        let captured = params::captured(app, key);
        if captured.is_null() {
            continue;
        }
        let props = changed(&all_props(which, &fields), &captured["opened"]);
        let empty = props.as_object().is_none_or(Map::is_empty);
        if !previewing || empty {
            revert(app, key);
            continue;
        }
        if props == captured["applied"] || check_fields(which, &fields).is_err() {
            continue;
        }
        // A setting the engine refuses previews nothing; OK reports it.
        if app.run(which.command(), command_params(&captured, &props, true)).is_ok() {
            let mut captured = captured;
            captured["applied"] = props;
            captured["previewed"] = json!(true);
            app.framework.captured.insert(key.to_owned(), captured);
        }
    }
}

/// Held OK: the Justification rows must be in order.
fn check(_app: &mut PhotocraftApp, result: &ParamResult) -> Result<(), Label> {
    let Some(which) = Which::of(&result.key) else { return Ok(()) };
    check_fields(which, &result.fields).map_err(Label::from)
}

/// OK: the preview goes, then the changed settings run as one step (nothing changed: nothing runs).
fn run(app: &mut PhotocraftApp, _ctx: &egui::Context, result: ParamResult) {
    let Some(which) = Which::of(&result.key) else { return };
    revert(app, &result.key);
    let captured = params::captured(app, &result.key);
    let props = changed(&all_props(which, &result.fields), &captured["opened"]);
    if props.as_object().is_none_or(Map::is_empty) {
        return;
    }
    let outcome = app.run(which.command(), command_params(&captured, &props, false));
    super::alerts::report(app, outcome);
}

/// Cancel: the preview goes.
fn cancel(app: &mut PhotocraftApp, _ctx: &egui::Context, id: DialogId) {
    for which in [Which::Hyphenation, Which::Justification] {
        if dialog_id(which.key()) == id {
            revert(app, which.key());
        }
    }
}

/// The dialogs' result handler (`dialogs::params::PARAM_FAMILIES`).
pub(crate) const FAMILY: ParamFamily = ParamFamily { check: Some(check), cancel: Some(cancel), ..ParamFamily::new(owns, run) };

#[cfg(test)]
#[path = "type_paragraph_dialogs_tests.rs"]
mod tests;

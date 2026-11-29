//! Pigment (PORTS-B B5, row 14): the Paragraph panel's list row, after the framework's paragraph controls (which
//! have no list controls and take no rows): Bulleted List and Numbered List toggles, then, while every targeted
//! paragraph is a list of one kind, the marker, the start number (numbered lists) and the level (shown 1 to 9).
//! Every change runs `type.list` (B1) on the panel's target; turning a list on gives a paragraph with no left indent
//! 1.5 em per level, as the JavaScript Pigment's `listPatch` did (the command does it). The row shows only with a
//! type target: list defaults for the next layer are not offered. **Choice recorded:** the toggles are text buttons,
//! as the icon contract has no numbered-list icon.

use craft::ui::buttons::ToggleButton;
use craft::ui::contract::{Bind, Entry, Show as _};
use craft::ui::pickers::Select;
use craft::ui::text::NumberField;
use photocraft_doc::text::{ListKind, ListStyle};
use serde_json::{Value, json};

use super::defaults::formatting_params;
use super::{PhotocraftApp, values};

/// The bullets offered (the JavaScript Pigment's `LIST_MARKERS.bullet`).
pub(crate) const BULLETS: [&str; 6] = ["\u{2022}", "\u{25E6}", "\u{25AA}", "\u{2013}", "\u{2713}", "\u{2605}"];

/// The numbering styles offered, with how they count.
fn number_styles() -> [(&'static str, &'static str); 5] {
    [
        ("decimal", tl!("1, 2, 3")),
        ("lowerAlpha", tl!("a, b, c")),
        ("upperAlpha", tl!("A, B, C")),
        ("lowerRoman", tl!("i, ii, iii")),
        ("upperRoman", tl!("I, II, III")),
    ]
}

/// The list every targeted paragraph has, when they all are lists of one kind (the first one's settings), and
/// whether all are bulleted or all numbered.
fn shown(app: &PhotocraftApp) -> (Option<ListStyle>, bool, bool) {
    let (_, paras) = values::target_styles(app);
    let all = |k: ListKind| !paras.is_empty() && paras.iter().all(|p| p.list.as_ref().is_some_and(|l| l.kind == k));
    let (bullets, numbers) = (all(ListKind::Bullet), all(ListKind::Number));
    let first = paras.iter().find_map(|p| p.list.clone()).filter(|_| bullets || numbers);
    (first, bullets, numbers)
}

/// Runs `type.list` with `props` on the panel's target.
fn dispatch(app: &mut PhotocraftApp, props: Value) {
    let Some(mut p) = formatting_params(app) else { return };
    if let (Some(o), Some(props)) = (p.as_object_mut(), props.as_object()) {
        for (k, v) in props {
            o.insert(k.clone(), v.clone());
        }
    }
    if let Err(e) = app.run("type.list", p) {
        app.ui.status = e;
        app.ui.status_error = true;
    }
}

/// The list row of the Paragraph controls (the Paragraph panel and the Properties type section).
pub(super) fn list_row(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
    if formatting_params(app).is_none() {
        return;
    }
    let (list, was_bullets, was_numbers) = shown(app);
    let (mut bullets, mut numbers) = (was_bullets, was_numbers);
    ui.horizontal(|ui| {
        ToggleButton::new(tl!("Bulleted List"), Bind::bound(&mut bullets)).show(ui);
        ToggleButton::new(tl!("Numbered List"), Bind::bound(&mut numbers)).show(ui);
    });
    if bullets != was_bullets {
        dispatch(app, json!({"type": if bullets { "bullet" } else { "none" }}));
        return;
    }
    if numbers != was_numbers {
        dispatch(app, json!({"type": if numbers { "number" } else { "none" }}));
        return;
    }
    let Some(list) = list else { return };
    let kind = if list.kind == ListKind::Number { "number" } else { "bullet" };
    let entries: Vec<Entry<String>> = match list.kind {
        ListKind::Bullet => BULLETS.iter().map(|b| Entry::new(b.to_string(), b.to_string())).collect(),
        ListKind::Number => number_styles().iter().map(|(id, name)| Entry::new(id.to_string(), name.to_string())).collect(),
    };
    let mut start = Some(f64::from(list.start));
    let mut level = Some(f64::from(list.level) + 1.0);
    let mut picked = None;
    ui.horizontal(|ui| {
        picked = Select::new(tl!("List Marker"), Bind::given(list.marker.clone()), &entries).show(ui).value().cloned();
        if list.kind == ListKind::Number {
            NumberField::new(tl!("Start At"), Bind::bound(&mut start)).range(0.0..=f64::from(ListStyle::MAX_START)).commit_decimals(0).show(ui);
        }
        NumberField::new(tl!("List Level"), Bind::bound(&mut level)).range(1.0..=f64::from(ListStyle::MAX_LEVEL) + 1.0).commit_decimals(0).show(ui);
    });
    if let Some(marker) = picked.filter(|m| *m != list.marker) {
        dispatch(app, json!({"type": kind, "marker": marker}));
    } else if let Some(n) = start.filter(|n| n.round() as u32 != list.start) {
        dispatch(app, json!({"type": kind, "start": n.round().clamp(0.0, f64::from(ListStyle::MAX_START)) as u32}));
    } else if let Some(n) = level.filter(|n| n.round() as u8 != list.level.saturating_add(1)) {
        dispatch(app, json!({"type": kind, "level": (n.round().clamp(1.0, f64::from(ListStyle::MAX_LEVEL) + 1.0) as u8) - 1}));
    }
}

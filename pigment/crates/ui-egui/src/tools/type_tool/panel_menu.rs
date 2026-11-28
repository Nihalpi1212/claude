//! Pigment (PORTS-B B2, row 19): the Character panel menu, in Photoshop's order: Faux Bold, Faux
//! Italic, All Caps, Small Caps, Superscript, Subscript, Underline, Strikethrough (checked while
//! on); Fractional Widths, System Layout, No Break; Reset Character. Every row is an engine
//! command (B1's `type.character.*`, `type.fractionalWidths`, `type.systemLayout`,
//! `type.noBreak`, `type.resetCharacter`), run on the Character panel's target: the edited
//! layer's selected characters (or its whole text), else every selected type layer. Without a
//! type target the character toggles set the defaults of the next Type-tool layer, as the panel's
//! buttons do.
//!
//! Photoshop's superscript, subscript and small caps chords (⇧⌘=, ⌥⇧⌘=, ⇧⌘H) work only while type
//! is edited, and there the framework text editor holds the keys: a command of its `textEditor`
//! scope reaches only a component that takes it, never the app, and the editor takes only its own
//! (`pigment_character_tests::a_text_editor_scope_chord_never_reaches_the_app`). So the three
//! commands have no default chord (Edit › Keyboard Shortcuts can give them one); the chords wait for
//! craft-libs' `CharToggle` to gain them.
//!
//! Pigment (PORTS-B B5, row 19): the Paragraph panel menu, in Photoshop's order: Roman Hanging
//! Punctuation (checked while on); Justification…, Hyphenation… (their dialogs,
//! `dialogs::type_paragraph_dialogs`); Single-line Composer, Every-line Composer (a radio pair; the
//! catalogue drops Photoshop's "Adobe", which the neutral-names test bans); Reset Paragraph. Without
//! a type target the hanging punctuation and the composers set the next layer's defaults; the
//! dialogs and Reset Paragraph need a target.

use craft::ui::menu::PanelRow;
use craft::ui::runtime::commands::{CommandRef, CommandState};
use serde_json::{Value, json};

use super::defaults::{apply_defaults, formatting_params, target_text};
use super::{PhotocraftApp, values};

/// The menu's rows: a command id, or `None` for a separator.
pub(crate) const CHARACTER_ITEMS: &[Option<&str>] = &[
    Some("type.character.fauxBold"),
    Some("type.character.fauxItalic"),
    Some("type.character.allCaps"),
    Some("type.character.smallCaps"),
    Some("type.character.superscript"),
    Some("type.character.subscript"),
    Some("type.character.underline"),
    Some("type.character.strikethrough"),
    None,
    Some(FRACTIONAL_WIDTHS),
    Some(SYSTEM_LAYOUT),
    Some(NO_BREAK),
    None,
    Some(RESET_CHARACTER),
];

/// The Paragraph panel menu's rows (B5).
pub(crate) const PARAGRAPH_ITEMS: &[Option<&str>] =
    &[Some(HANGING), None, Some(JUSTIFICATION), Some(HYPHENATION), None, Some(SINGLE_LINE), Some(EVERY_LINE), None, Some(RESET_PARAGRAPH)];

const HANGING: &str = "type.hangingPunctuation";
const JUSTIFICATION: &str = "type.justification";
const HYPHENATION: &str = "type.hyphenation";
const SINGLE_LINE: &str = "type.composer.singleLine";
const EVERY_LINE: &str = "type.composer.everyLine";
const RESET_PARAGRAPH: &str = "type.resetParagraph";

const FRACTIONAL_WIDTHS: &str = "type.fractionalWidths";
const SYSTEM_LAYOUT: &str = "type.systemLayout";
const NO_BREAK: &str = "type.noBreak";
const RESET_CHARACTER: &str = "type.resetCharacter";

/// Whether `id` is one of the menu's commands: a click or a chord without a target gets the
/// Character panel's (`menus::invoke`'s type arm).
pub(crate) fn takes_panel_target(id: &str) -> bool {
    CHARACTER_ITEMS.iter().chain(PARAGRAPH_ITEMS).flatten().any(|&item| item == id)
}

/// Whether `id` with `params` opens its Paragraph panel menu dialog (Hyphenation…, Justification…)
/// instead of running: a row, or a key the user gave the command, carries none of its settings.
pub(crate) fn opens_dialog(id: &str, params: &Value) -> bool {
    let settings = ["hyphenate", "hyphenation", "justification", "autoLeading"];
    matches!(id, HYPHENATION | JUSTIFICATION) && !settings.iter().any(|key| params.get(*key).is_some())
}

/// Opens the dialog of `id` (Hyphenation… or Justification…) for the Paragraph panel's target,
/// showing its first paragraph's settings.
pub(crate) fn open_dialog(app: &mut PhotocraftApp, id: &str) -> Result<Value, String> {
    use crate::dialogs::type_paragraph_dialogs::{Which, open};
    let targets = formatting_params(app).ok_or("no type layer is selected")?;
    let (_, paras) = values::target_styles(app);
    let ps = paras.into_iter().next().unwrap_or_default();
    let which = if id == HYPHENATION { Which::Hyphenation } else { Which::Justification };
    open(app, which, &ps, targets);
    Ok(Value::Null)
}

/// Whether the toggle `id` is on at the target (a mixed selection is off), or `None` for a row
/// that is no toggle.
fn checked(app: &PhotocraftApp, id: &str) -> Option<bool> {
    use craft::text::ui::character::{BaselinePosition, Caps};
    let v = values::character_values(app);
    Some(match id {
        "type.character.fauxBold" => v.faux_bold == Some(true),
        "type.character.fauxItalic" => v.faux_italic == Some(true),
        "type.character.allCaps" => v.caps == Some(Caps::AllCaps),
        "type.character.smallCaps" => v.caps == Some(Caps::SmallCaps),
        "type.character.superscript" => v.position == Some(BaselinePosition::Superscript),
        "type.character.subscript" => v.position == Some(BaselinePosition::Subscript),
        "type.character.underline" => v.underline == Some(true),
        "type.character.strikethrough" => v.strikethrough == Some(true),
        NO_BREAK => {
            let (chars, _) = values::target_styles(app);
            !chars.is_empty() && chars.iter().all(|c| c.no_break)
        }
        FRACTIONAL_WIDTHS => target_text(app).is_some_and(|t| t.fractional_widths),
        SYSTEM_LAYOUT => target_text(app).is_some_and(|t| t.system_layout),
        HANGING | SINGLE_LINE | EVERY_LINE => {
            let (_, paras) = values::target_styles(app);
            paras.iter().all(|p| match id {
                HANGING => p.hanging_punctuation,
                SINGLE_LINE => p.composer == photocraft_doc::text::Composer::SingleLine,
                _ => p.composer == photocraft_doc::text::Composer::EveryLine,
            })
        }
        _ => return None,
    })
}

/// The style key a character toggle sets on the defaults of the next layer (no type target).
fn default_props(id: &str, on: bool) -> Option<Value> {
    Some(match id {
        "type.character.fauxBold" => json!({"fauxBold": on}),
        "type.character.fauxItalic" => json!({"fauxItalic": on}),
        "type.character.allCaps" => json!({"caps": if on { "allCaps" } else { "normal" }}),
        "type.character.smallCaps" => json!({"caps": if on { "smallCaps" } else { "normal" }}),
        "type.character.superscript" => json!({"baseline": if on { "superscript" } else { "normal" }}),
        "type.character.subscript" => json!({"baseline": if on { "subscript" } else { "normal" }}),
        "type.character.underline" => json!({"underline": on}),
        "type.character.strikethrough" => json!({"strikethrough": on}),
        NO_BREAK => json!({"noBreak": on}),
        HANGING => json!({"hangingPunctuation": on}),
        // A radio row picks its composer whatever the check shows.
        SINGLE_LINE => json!({"composer": "singleLine"}),
        EVERY_LINE => json!({"composer": "everyLine"}),
        _ => return None,
    })
}

/// Whether row `id` can run: every row on a type target; without one, the character toggles (the
/// defaults); Fractional Widths not while System Layout is on (Photoshop greys it).
fn enabled(app: &PhotocraftApp, has_target: bool, id: &str) -> bool {
    if !has_target {
        return default_props(id, true).is_some();
    }
    id != FRACTIONAL_WIDTHS || !checked(app, SYSTEM_LAYOUT).unwrap_or(false)
}

/// The Character panel menu's rows: labels and chords from the command catalogue.
pub(crate) fn character_rows(_app: &PhotocraftApp) -> Vec<PanelRow> {
    CHARACTER_ITEMS.iter().map(|item| item.map_or(PanelRow::Separator, |id| PanelRow::Command(CommandRef::new(id)))).collect()
}

/// Each row's state: enabled, and checked for the toggles that are on.
pub(crate) fn character_states(app: &PhotocraftApp) -> Vec<(CommandRef, CommandState)> {
    states(app, CHARACTER_ITEMS)
}

/// The Paragraph panel menu's rows (B5).
pub(crate) fn paragraph_rows(_app: &PhotocraftApp) -> Vec<PanelRow> {
    PARAGRAPH_ITEMS.iter().map(|item| item.map_or(PanelRow::Separator, |id| PanelRow::Command(CommandRef::new(id)))).collect()
}

/// The Paragraph panel menu's states: the hanging check and the composer radio follow the target.
pub(crate) fn paragraph_states(app: &PhotocraftApp) -> Vec<(CommandRef, CommandState)> {
    states(app, PARAGRAPH_ITEMS)
}

fn states(app: &PhotocraftApp, items: &[Option<&str>]) -> Vec<(CommandRef, CommandState)> {
    let has_target = formatting_params(app).is_some();
    items
        .iter()
        .flatten()
        .map(|&id| {
            let mut state = CommandState::new().enabled(enabled(app, has_target, id));
            if let Some(on) = checked(app, id) {
                state = state.checked(on);
            }
            (CommandRef::new(id), state)
        })
        .collect()
}

/// Runs row (or chord) `id` on the panel's target. A toggle is set to the opposite of what the
/// menu shows, so it follows the checkmark the user saw.
pub(crate) fn run_item(app: &mut PhotocraftApp, id: &str) {
    let shown = checked(app, id);
    let Some(mut params) = formatting_params(app) else {
        if let Some(props) = default_props(id, !shown.unwrap_or(false)) {
            apply_defaults(app, &props);
        }
        return;
    };
    if !enabled(app, true, id) {
        return;
    }
    if matches!(id, HYPHENATION | JUSTIFICATION) {
        if let Err(e) = open_dialog(app, id) {
            app.ui.status = e;
            app.ui.status_error = true;
        }
        return;
    }
    // The composer rows are a radio pair: they take no "on".
    if let Some(on) = shown.filter(|_| !matches!(id, SINGLE_LINE | EVERY_LINE)) {
        params["on"] = json!(!on);
    }
    if let Err(e) = app.run(id, params) {
        app.ui.status = e;
        app.ui.status_error = true;
    }
}

/// Runs a fired row of the Character or Paragraph panel menu (or the same command from a key the
/// user gave it); `false` for another panel's command.
pub(crate) fn run_fired(app: &mut PhotocraftApp, _ctx: &egui::Context, command: &CommandRef) -> bool {
    if !takes_panel_target(&command.id) {
        return false;
    }
    let id = command.id.clone();
    run_item(app, &id);
    true
}

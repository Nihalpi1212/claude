//! Pigment: Type › Manage Missing Fonts… (PORTS-B B7, row 10). The framework's `MissingFontsDialog`
//! on the dialog host: a row per missing font with a family picker for its replacement (the default
//! family unless the user picks another), Replace Fonts / Don't Replace. Replace Fonts runs one
//! `type.resolveMissingFonts` with the map (key: the missing font's PostScript name when it has one,
//! else its family), so the replacement is one "Resolve Missing Fonts" history step that records
//! into Actions. The dialog picks a family only; the engine keeps each missing face's weight and
//! slant, so the new family's nearest face draws it (the JavaScript Pigment's `defaultReplacement`).
//!
//! It opens from the Type menu (Manage Missing Fonts…, and Resolve Missing Fonts… without
//! parameters) and when the user opens a file whose type uses fonts that are not installed, as
//! Photoshop does; Batch and automation opens keep the warning line only.

use craft::font_manager::missing::{DocumentFont, MissingFontsDialog, MissingFontsResult, document_fonts};
use craft::ui::dialog::DialogResult;
use photocraft_doc::DocId;
use serde_json::{Map, Value, json};

use crate::PhotocraftApp;

/// The Type menu's command that opens the dialog.
pub const MANAGE: &str = "type.manageMissingFonts";

/// Whether `id` with `params` opens the dialog: Manage Missing Fonts…, or Resolve Missing Fonts…
/// without a map (the menu click; scripts that call the engine command directly still get the list).
pub(crate) fn opens(id: &str, params: &Value) -> bool {
    id == MANAGE || (id == "type.resolveMissingFonts" && params.get("map").is_none_or(Value::is_null))
}

/// The document the open dialog replaces fonts in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MissingFontsState {
    document: Option<DocId>,
}

/// Opens the dialog over the active document's missing fonts. With none missing it says so and
/// opens nothing.
pub fn open(app: &mut PhotocraftApp) -> Result<Value, String> {
    let document = app.session.active().map(|st| st.doc.id).ok_or("no document is open")?;
    let list = photocraft_engine::type_missing_fonts::missing_font_list(&app.session).map_err(|e| e.to_string())?;
    if list.is_empty() {
        app.ui.status = tl!("No fonts are missing in this document.").to_string();
        app.ui.status_error = false;
        return Ok(json!({"fonts": []}));
    }
    let fonts: Vec<DocumentFont> = list
        .iter()
        .map(|f| DocumentFont::new(f["family"].as_str().unwrap_or(""), f["style"].as_str().unwrap_or(""), f["postscriptName"].as_str()))
        .collect();
    let catalog = photocraft_text::fonts::catalog();
    let rows = document_fonts(catalog, &fonts);
    let dialog = MissingFontsDialog::new(catalog.clone(), rows).default_family(photocraft_text::fonts::DEFAULT_FAMILY);
    // Opening over an open one replaces it; the replaced dialog's Cancel is not this one's.
    let replaced = app.framework.dialogs.is_open::<MissingFontsDialog>();
    app.framework.dialogs.open(dialog);
    if replaced {
        let _ = app.framework.dialogs.take::<MissingFontsDialog>();
    }
    app.ui.missing_fonts = MissingFontsState { document: Some(document) };
    Ok(json!({"fonts": list}))
}

/// After a file the user opened is admitted: the dialog, when its type uses missing fonts.
pub(crate) fn after_open(app: &mut PhotocraftApp) {
    let has_missing = app.session.active().is_some_and(|st| !photocraft_engine::type_extra_cmds::missing_fonts(&st.doc).is_empty());
    if has_missing && let Err(e) = open(app) {
        app.ui.status = e;
        app.ui.status_error = true;
    }
}

/// The `type.resolveMissingFonts` map for the dialog's answer.
fn map_of(result: &MissingFontsResult) -> Map<String, Value> {
    result.replacements.iter().map(|(font, family)| (font.postscript_name.clone().unwrap_or_else(|| font.family.clone()), json!(family))).collect()
}

/// Takes the dialog's answer: Replace Fonts runs the replacement on the document it opened for.
pub(crate) fn take(app: &mut PhotocraftApp, _ctx: &egui::Context) {
    let Some(result) = app.framework.dialogs.take::<MissingFontsDialog>() else { return };
    let MissingFontsState { document } = std::mem::take(&mut app.ui.missing_fonts);
    let DialogResult::Ok(answer) = result else { return };
    if document.is_none() || app.session.active().map(|st| st.doc.id) != document {
        app.ui.status = tl!("The fonts were not replaced: another document is active.").to_string();
        app.ui.status_error = true;
        return;
    }
    match app.run("type.resolveMissingFonts", json!({"map": map_of(&answer)})) {
        Ok(r) => {
            let n = r["replaced"].as_u64().unwrap_or(0).to_string();
            app.ui.status = crate::i18n::fmt(tl!("Replaced the missing fonts in {n} layers"), &[("n", &n)]);
            app.ui.status_error = false;
        }
        Err(e) => {
            app.ui.status = e;
            app.ui.status_error = true;
        }
    }
}

#[cfg(test)]
#[path = "missing_fonts_ui_tests.rs"]
mod tests;

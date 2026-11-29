//! Pigment (PORTS-B B8, row 7 spelling): Check Spelling in each run's language.
//!
//! The words of a type layer are spelled in the language of their run (`CharStyle.language`,
//! a BCP 47 tag; no language is en-US, the default of new text before B2) through craft-libs'
//! craft-proof (`craft::proof`): American, British, Canadian and Australian English from its
//! embedded SCOWL dictionaries (craft-i18n's language data, `CRAFT_I18N_DIR` at build time; the
//! Moby word list without it), every other language from a Hunspell `.aff`/`.dic` pair in
//! Preferences › Type › Dictionaries Folder or installed on the system. A run in a language with
//! no dictionary (Japanese, a language whose dictionary is not installed) is not checked, as in
//! Photoshop: no word of it is listed.
//!
//! Only spelling is checked (craft-proof's grammar rules stay off): Photoshop's Check Spelling
//! has no grammar. The user dictionary (`userDictionary`) and the dialog's Ignore All words still
//! come from the engine, as before.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::Mutex;

use craft::proof::{self, ProofLang};
use photocraft_doc::TextLayer;

use crate::prefs::Preferences;

/// A misspelled word of a layer's text: byte range, the word, the language it was checked in
/// and its run's tag (`None`: the run has no language, checked as en-US).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Found {
    pub start: usize,
    pub end: usize,
    pub word: String,
    pub lang: ProofLang,
    pub tag: Option<String>,
}

/// Whether Pigment has a spelling dictionary for the language `tag`: English always does
/// (craft-proof's embedded dictionaries); another language when a Hunspell `.aff`/`.dic` pair for
/// it is found in the dictionaries folder, an installed Language pack or the system's folders.
/// The Character panel's language list marks the others. This only looks for the files (it
/// reads no dictionary, so listing every language stays cheap); a file that turns out unreadable
/// still checks nothing.
pub fn has_dictionary(tag: &str) -> bool {
    let lang = ProofLang::from_tag(Some(tag));
    if lang.is_english() {
        return true;
    }
    if lang == ProofLang::Other {
        return false;
    }
    let names = hunspell_names(tag);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    proof::hunspell::find(&names).is_some()
}

/// The Hunspell file names a dictionary of `tag` goes by, the regional one first: `nl-NL` →
/// `nl_NL`, `nl-NL`, `nl`; `zh-Hant` → `zh_Hant`, `zh-Hant`, `zh`.
fn hunspell_names(tag: &str) -> Vec<String> {
    let mut parts = tag.trim().split(['-', '_']).filter(|p| !p.is_empty());
    let Some(primary) = parts.next().map(str::to_ascii_lowercase) else { return Vec::new() };
    let mut out = Vec::new();
    for part in parts {
        let sub = if part.len() == 4 && part.chars().all(|c| c.is_ascii_alphabetic()) {
            let mut c = part.chars();
            c.next().map(|f| f.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase()).unwrap_or_default()
        } else if part.len() == 2 || (part.len() == 3 && part.chars().all(|c| c.is_ascii_digit())) {
            part.to_ascii_uppercase()
        } else {
            continue;
        };
        out.push(format!("{primary}_{sub}"));
        out.push(format!("{primary}-{sub}"));
    }
    out.push(primary);
    out
}

/// A number that changes whenever the dictionaries do (the folder, the user dictionary of
/// craft-proof, its Language packs): a cache of [`has_dictionary`] answers is stale when it moves.
pub fn dictionaries_generation() -> u64 {
    proof::dictionary_generation()
}

/// The dictionaries folder last handed to craft-proof ("" = none). craft-proof's folder is
/// process-wide; a session that never names one leaves it alone.
static APPLIED_FOLDER: Mutex<String> = Mutex::new(String::new());

/// Hands Preferences › Type › Dictionaries Folder (`type.dictionariesFolder`) to craft-proof when
/// it changed since the last call, so its Hunspell dictionaries are searched before the system's.
/// Every spelling check calls this first; so does the Character panel's language list.
pub fn sync_dictionaries_folder(prefs: &Preferences) {
    let wanted = prefs.type_.dictionaries_folder.trim();
    let mut applied = APPLIED_FOLDER.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if *applied == wanted {
        return;
    }
    proof::set_dictionaries_folder((!wanted.is_empty()).then(|| std::path::PathBuf::from(wanted)));
    *applied = wanted.to_string();
}

/// The proofing language of a run's tag (no tag: en-US).
pub(crate) fn proof_lang(tag: Option<&str>) -> ProofLang {
    ProofLang::from_tag(tag)
}

/// Is `word` one the user accepted (`accepted` holds lowercase words), also with a possessive
/// `'s` dropped, as the English-only checker had it?
fn is_accepted(word: &str, accepted: &HashSet<String>) -> bool {
    let lower = word.to_lowercase().replace(['\u{2019}', '\u{2018}', '\u{02BC}'], "'");
    accepted.contains(&lower) || lower.strip_suffix("'s").is_some_and(|base| !base.is_empty() && accepted.contains(base))
}

/// The misspelled words of `layer`'s text in order, each spelled in its run's language.
pub(crate) fn misspellings(layer: &TextLayer, accepted: &HashSet<String>) -> Vec<Found> {
    let text = layer.text.as_str();
    let mut runs: Vec<(Range<usize>, Option<String>)> = Vec::new();
    let mut at = 0;
    for run in layer.char_runs() {
        let end = (at + run.len).min(text.len());
        runs.push((at..end, run.style.language.clone().filter(|t| !t.trim().is_empty())));
        at = end;
    }
    let spans: Vec<(Range<usize>, ProofLang)> = runs.iter().map(|(r, tag)| (r.clone(), proof_lang(tag.as_deref()))).collect();
    let tag_at = |i: usize| runs.iter().find(|(r, _)| r.start <= i && i < r.end).and_then(|(_, t)| t.clone());
    proof::check_text_with(text, &spans, &proof::Options::default(), false, false)
        .into_iter()
        .filter(|issue| matches!(issue.kind, proof::IssueKind::Spelling))
        .filter_map(|issue| {
            let word = text.get(issue.start..issue.end)?.to_string();
            (!is_accepted(&word, accepted)).then(|| Found { start: issue.start, end: issue.end, tag: tag_at(issue.start), lang: issue.lang, word })
        })
        .collect()
}

/// Is `word` spelled right in `lang` (or accepted by the user)?
pub(crate) fn is_correct(word: &str, lang: ProofLang, accepted: &HashSet<String>) -> bool {
    is_accepted(word, accepted) || proof::is_correct_in(word, lang)
}

/// Up to `max` suggestions for `word` in `lang`, best first.
pub(crate) fn suggest(word: &str, max: usize, lang: ProofLang) -> Vec<String> {
    proof::suggest_in(word, max, lang)
}

/// The words of `text` as the checker splits them (byte ranges), for Change All.
pub(crate) fn words(text: &str) -> Vec<(usize, usize)> {
    proof::words(text)
}

#[cfg(test)]
mod tests;

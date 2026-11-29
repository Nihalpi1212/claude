//! Pigment (B8): Check Spelling by run language.

use std::sync::{Mutex, MutexGuard, PoisonError};

use craft::proof::{EnglishSource, ProofLang};
use serde_json::{Value, json};

use super::*;
use crate::Session;

/// craft-proof's dictionaries folder is process-wide: the tests that change it, or that check
/// spelling in a language it serves, hold this.
static FOLDER: Mutex<()> = Mutex::new(());

fn hold() -> MutexGuard<'static, ()> {
    FOLDER.lock().unwrap_or_else(PoisonError::into_inner)
}

fn session(text: &str) -> (Session, u64) {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 400, "height": 100, "background": "white"})).unwrap();
    let r = s.execute("type.create", json!({"x": 10, "y": 50, "text": text, "size": 12})).unwrap();
    (s, r["layer"].as_u64().unwrap())
}

fn language(s: &mut Session, id: u64, range: [usize; 2], tag: &str) {
    s.execute("type.setStyle", json!({"layer": id, "range": range, "language": tag})).unwrap();
}

fn listed(s: &mut Session) -> Vec<(String, Value)> {
    let r = s.execute("edit.checkSpelling", json!({})).unwrap();
    r["misspellings"].as_array().unwrap().iter().map(|m| (m["word"].as_str().unwrap().to_string(), m["language"].clone())).collect()
}

/// Has this build craft-i18n's British English (CRAFT_I18N_DIR when it was built, as CI and the
/// brief's test runs have it)? Without it English falls back to one word list for every English.
fn british_data() -> bool {
    craft::proof::english_source(ProofLang::EnGb) == Some(EnglishSource::Embedded)
}

#[test]
fn colour_is_flagged_in_us_english_and_not_in_british_english() {
    if !british_data() {
        eprintln!("skipped: built without craft-i18n's English dictionaries (CRAFT_I18N_DIR)");
        return;
    }
    let _folder = hold();
    let (mut s, id) = session("colour colour");
    language(&mut s, id, [0, 6], "en-US");
    language(&mut s, id, [7, 13], "en-GB");
    let found = listed(&mut s);
    assert_eq!(found, vec![("colour".to_string(), json!("en-US"))]);
    let r = s.execute("edit.checkSpelling", json!({})).unwrap();
    assert_eq!((r["misspellings"][0]["start"].as_u64(), r["misspellings"][0]["end"].as_u64()), (Some(0), Some(6)));
    // The American spelling is suggested first in American English.
    assert_eq!(r["misspellings"][0]["suggestions"][0], "color");
    // And the other way round: "color" is British English's mistake.
    let (mut s, id) = session("color color");
    language(&mut s, id, [6, 11], "en-GB");
    assert_eq!(listed(&mut s), vec![("color".to_string(), json!("en-GB"))]);
    // The headless lookup takes the language too.
    let r = s.execute("edit.checkSpelling", json!({"action": "suggest", "word": "colour", "language": "en-GB"})).unwrap();
    assert_eq!(r["correct"], true);
    let r = s.execute("edit.checkSpelling", json!({"action": "suggest", "word": "colour"})).unwrap();
    assert_eq!(r["correct"], false);
    assert_eq!(r["suggestions"][0], "color");
}

#[test]
fn a_run_without_a_language_is_us_english_and_one_without_a_dictionary_is_not_checked() {
    let _folder = hold();
    let (mut s, id) = session("Teh brwon fox");
    // No language: checked as en-US, as before the port.
    assert_eq!(listed(&mut s).iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["Teh", "brwon"]);
    assert_eq!(listed(&mut s)[0].1, Value::Null);
    // Japanese has no spelling dictionary: its words are not listed.
    language(&mut s, id, [0, 3], "ja-JP");
    assert_eq!(listed(&mut s), vec![("brwon".to_string(), Value::Null)]);
    // A tag that is no language at all checks nothing either.
    language(&mut s, id, [4, 13], "zxx");
    assert!(listed(&mut s).is_empty());
}

#[test]
fn user_words_and_ignored_words_count_in_every_language() {
    let _folder = hold();
    let (mut s, id) = session("Pigmentish Pigmentish's brwon");
    language(&mut s, id, [11, 23], "en-GB");
    assert_eq!(listed(&mut s).len(), 3);
    s.execute("edit.checkSpelling", json!({"action": "addToDictionary", "word": "Pigmentish"})).unwrap();
    assert_eq!(listed(&mut s).iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["brwon"]);
    let r = s.execute("edit.checkSpelling", json!({"ignore": ["BRWON"]})).unwrap();
    assert_eq!(r["count"], 0);
}

/// A tiny Dutch Hunspell dictionary in its own folder.
fn dutch_folder() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("nl_NL.aff"), "SET UTF-8\nTRY abcdefghijklmnopqrstuvwxyz\n").unwrap();
    std::fs::write(dir.path().join("nl_NL.dic"), "3\nfiets\nboek\npigmentwoord\n").unwrap();
    dir
}

#[test]
fn the_dictionaries_folder_spells_its_languages() {
    let _folder = hold();
    let dir = dutch_folder();
    let (mut s, id) = session("fiets fietz pigmentwoord");
    language(&mut s, id, [0, 24], "nl-NL");
    s.execute("prefs.set", json!({"path": "type.dictionariesFolder", "value": dir.path().to_str().unwrap()})).unwrap();
    assert_eq!(s.prefs().type_.dictionaries_folder, dir.path().to_str().unwrap());
    // The folder reaches craft-proof when something checks (or lists languages) next.
    sync_dictionaries_folder(s.prefs());
    assert!(has_dictionary("nl-NL"));
    let r = s.execute("edit.checkSpelling", json!({})).unwrap();
    let found = &r["misspellings"];
    assert_eq!(r["count"], 1, "{r}");
    assert_eq!((found[0]["word"].as_str(), found[0]["language"].as_str()), (Some("fietz"), Some("nl-NL")));
    assert_eq!(found[0]["suggestions"][0], "fiets");
    // The folder's words are not English: an English run still flags them.
    language(&mut s, id, [12, 24], "en-US");
    let words: Vec<String> = listed(&mut s).into_iter().map(|f| f.0).collect();
    assert_eq!(words, ["fietz", "pigmentwoord"]);
    // Clearing the folder hands craft-proof no folder again.
    let before = dictionaries_generation();
    s.execute("prefs.set", json!({"path": "type.dictionariesFolder", "value": ""})).unwrap();
    s.execute("edit.checkSpelling", json!({})).unwrap();
    assert_ne!(dictionaries_generation(), before);
    let again = dictionaries_generation();
    s.execute("edit.checkSpelling", json!({})).unwrap();
    assert_eq!(dictionaries_generation(), again, "an unchanged folder reloads nothing");
}

#[test]
fn english_always_has_a_dictionary_and_unknown_languages_do_not() {
    let _folder = hold();
    for tag in ["en-US", "en-GB", "en-CA", "en-AU", "en", ""] {
        assert!(has_dictionary(tag), "{tag}");
    }
    for tag in ["zxx", "x-none", "qaa-QM"] {
        assert!(!has_dictionary(tag), "{tag}");
    }
    assert_eq!(hunspell_names("nl-NL"), ["nl_NL", "nl-NL", "nl"]);
    assert_eq!(hunspell_names("zh-hant"), ["zh_Hant", "zh-Hant", "zh"]);
    assert_eq!(hunspell_names("es-419"), ["es_419", "es-419", "es"]);
    assert_eq!(hunspell_names(" de "), ["de"]);
    assert!(hunspell_names("").is_empty());
}

#[test]
fn change_all_takes_the_words_the_checker_lists_and_undoes_in_one_step() {
    let _folder = hold();
    let (mut s, id) = session("brwon-brwon brwon's brwon");
    // craft-proof keeps a hyphenated compound and a possessive as one word, as it lists them.
    let words: Vec<String> = listed(&mut s).into_iter().map(|f| f.0).collect();
    assert_eq!(words, ["brwon-brwon", "brwon's", "brwon"]);
    let r = s.execute("edit.checkSpelling", json!({"action": "changeAll", "word": "brwon", "replace": "brown"})).unwrap();
    assert_eq!(r["changed"], 1, "{r}");
    let r = s.execute("edit.checkSpelling", json!({"action": "changeAll", "word": "brwon-brwon", "replace": "brown-brown"})).unwrap();
    assert_eq!(r["changed"], 1, "{r}");
    let text = |s: &mut Session| s.execute("type.info", json!({"layer": id})).unwrap()["text"].as_str().unwrap().to_string();
    assert_eq!(text(&mut s), "brown-brown brwon's brown");
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(text(&mut s), "brwon-brwon brwon's brown");
}

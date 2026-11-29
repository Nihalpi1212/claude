# PKG-port-B8: Check Spelling in each run's language, Preferences › Type › Dictionaries Folder (group BT, package 8)

Spec: PORTS-B.md row 7 (spelling), section 0.1 and package B8; REBASE-BT.md "B8" (wins where they differ).
Tree: `claude/pigment-photocraft` on top of 9f78f223 (B7). CI before starting: the newest finished run (9cb12319, B7
engine) was `cancelled` (superseded by B7's second push); the one before it (09f0c351, B6) green; B7's last run
(9f78f223) was still running. Nothing red, so nothing to fix first. REBASE-BT's B8 places were checked against the
tree: `type_spell_cmds.rs` list 94, change 119, changeAll 146, add 177, `check_spelling` 219, specs 279 (all as
REBASE says), `TypePrefs` at prefs.rs 1103, `user_dictionary` 1576, engine Cargo.toml craft line 51 (as REBASE).

## What was built

### Engine (`crates/engine/src/cmd/type_spell_cmds/lang.rs`, new; hooks in `type_spell_cmds.rs`)
- `edit.checkSpelling` spells each word in its run's language (`CharStyle.language`; a run without one is en-US, as
  before) through craft-libs' craft-proof via the facade (`craft::proof`; `"proof"` added to the engine's `craft`
  features; Cargo.lock gains only `craft-proof`, every dependency was already there):
  `check_text_with(text, spans, Options::default(), grammar = false, list_item = false)`. Spans come from
  `TextLayer::char_runs()`.
  **Choice (recorded):** grammar off (REBASE says `check_text`, which also runs craft-proof's grammar rules;
  Photoshop's Check Spelling is spelling only, and the dialog has no place for grammar issues).
- English: SCOWL 2026 en-US/en-GB/en-CA/en-AU embedded from craft-i18n (`CRAFT_I18N_DIR` at build time; CI and the
  brief's test runs set it); without it craft-proof's Moby list for every English (then colour/color are both right).
  Other languages: a Hunspell `.aff`/`.dic` in the dictionaries folder, a Language pack or the system's folders.
  A run in a language without a dictionary (Japanese; Polish with no `pl_PL` installed) is not checked: no marks.
- Each `list` entry now has `"language"` (the run's tag, `null` = en-US); suggestions come from that language
  (`suggest_in`). `"action":"suggest"` takes `"language"` (default en-US). The user dictionary and Ignore All still
  come from the engine (`accepted`, lowercase, also with a possessive `'s` dropped).
- Change All splits words with `craft::proof::words` (the checker's own), so it changes exactly the words the
  dialog lists. **Behaviour change (recorded):** craft-proof keeps hyphenated compounds and possessives as one word
  (`brwon-brwon`, `brwon's`), so Change All of `brwon` no longer touches `brwon-brwon` (PhotoCraft's `spell::words`
  split at hyphens). The dialog lists `brwon-brwon` as its own item, so its Change All works on that.
- `photocraft_text::spell` stays (REBASE: `command_hints.rs` uses `edit_distance`); Check Spelling no longer uses
  its `Dictionary`.
- `pub fn has_dictionary(tag) -> bool` (re-exported from `type_spell_cmds`): English always; otherwise a dictionary
  **file** for the tag is found (`craft::proof::hunspell::find` over `nl_NL`, `nl-NL`, `nl`).
  **Followed the code, not REBASE:** REBASE names `craft::proof::has_dictionary(Some(tag))`, but that is
  `ProofLang::is_proofed`, which is true for Polish, Portuguese, Italian and the other built-in languages even with
  no dictionary installed, and for pack languages it loads the whole dictionary (dozens of them on a LibreOffice
  machine, on the UI thread). The file lookup reads nothing. Limitation: a bare primary tag (`nl`) finds only an
  `nl.aff`/`nl.dic`, not `nl_NL` (every row of B2's table has a region or script, so the list is unaffected).
- `pub fn dictionaries_generation()` (craft-proof's `dictionary_generation`) and `pub fn
  sync_dictionaries_folder(&Preferences)`.

### Preference `type.dictionariesFolder` (`TypePrefs.dictionaries_folder: String`, "" = none)
- Read by `type_spell_cmds` before each `list`/`suggest` (and by the Character panel's language list): handed to
  `craft::proof::set_dictionaries_folder` only when it changed since the last call (a process-wide `Mutex<String>`;
  a session that never names a folder never touches craft-proof). **Not** hooked into `Session::apply_prefs`
  (REBASE: "read by type_spell_cmds before each check"): every `Session::new()` would otherwise reset the
  process-wide folder, which breaks parallel tests and needs no upstream line.
- Preferences › Type shows it as a text row "Dictionaries Folder" (label override in `prefs_ui/fields.rs`; rows are
  built from the model). Not in `HIDDEN_UNTIL_IMPLEMENTED` (it is read).
- **Security (Pigment's choice):** agents may not set it: `preference_uses_ambient_filesystem` in
  `crates/automation/src/workspace.rs` refuses `type.dictionariesFolder` and the whole `type` section, as the
  LUT folder and `fileHandling` (the upstream test's list has the path).

### Interface (`crates/ui-egui/src/tools/type_tool/languages.rs`; hook in `panel.rs`)
- `has_spelling(tag)` = `type_spell_cmds::has_dictionary(tag)` (REBASE B2 step 2's stand-in replaced).
- `rows(prefs)` (was `rows()`): syncs the folder, then recomputes the marks when `dictionaries_generation()` moved
  (was a `OnceLock`, so a folder change never showed). `panel.rs`: `rows(app.session.prefs())`.
- Danish, Arabic, Japanese and the others without hyphenation stay "(no dictionary)" until a dictionary file is
  found; English and the six hyphenation languages lose the mark as before.

### Licences
NOTICE and ATTRIBUTION.md list craft-proof's embedded language data (SCOWL 2026 dictionaries and affix files,
Moby, craft-i18n's supplements and en-US patterns, hyph-utf8 de/pl/pt/it); the four SCOWL README notices are copied
unmodified to `licenses/craft-i18n-language-data/LICENCE-SCOWL-en_{US,GB,CA,AU}.txt`. craft-proof embeds
`de, pl, pt, it, ru` data by default (its `DEFAULT_EMBED`); no GPL dictionary is embedded.

## Hooks into upstream files (all in docs/FORK.md, "Check Spelling in each run's language, Preferences › Type › Dictionaries Folder (typography, part 8)")
- `crates/engine/Cargo.toml`: `"proof"`.
- `crates/engine/src/cmd/type_spell_cmds.rs`: `mod lang;` + `pub use`; `list` (layer content, `lang::misspellings`,
  `"language"`, `lang::suggest`, the sync); `suggest` arm; Change All's `lang::words`; module comment; params text.
- `crates/engine/src/prefs.rs`: the field and its default.
- `crates/automation/src/workspace.rs` (one line), `workspace/tests.rs` (one path).
- `crates/ui-egui/src/prefs/prefs_ui/fields.rs`: the label; a test in Pigment's `pigment_tests`.
- `crates/ui-egui/src/tools/type_tool/panel.rs`: `rows(app.session.prefs())`.
- NOTICE, ATTRIBUTION.md, `licenses/craft-i18n-language-data/`; `docs/scorecard.md` regenerated.

## Tests
TESTS_PLACEHOLDER

## Spec rows
- Row 7 (spelling): done — per-run language through craft-proof, the dictionaries folder, the engine helper for
  B2's list. The spec's test "colour is flagged in en-US and not in en-GB" passes (guarded on the embedded British
  dictionary, which CI has). Not done (needs Photoshop samples, B1's open item): the PSD `Language` table, so a
  language set in Pigment is still not written to a PSD's EngineData.
- Row 7's other parts were B2 (UI), B3 (hyphenation), B1 (PSD, sample-blocked).

## For the next package (group BR1 onward)
- `type.dictionariesFolder` is the group's only new Type preference (REBASE order note).
- craft-proof's folder is process-wide: an engine test that changes it, or that spells a language the folder serves,
  holds `lang::tests::FOLDER` (cargo test runs tests in parallel; nextest does not).
- `has_dictionary` only looks for files; craft-proof's `missing_dictionary`/`unreadable_dictionary` say whether a
  found file actually loads, if a status hint is ever wanted.
- Container-only engine failure, as before: `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`.

# PKG-port-B7: Manage Missing Fonts, Font Preview Size › None; the sample text choice waits (group BT, package 7)

Spec: PORTS-B.md rows 8, 9, 10; REBASE-BT.md "B7" (wins where they differ).
Tree: `claude/pigment-photocraft` on top of 09f0c351 (B6). CI before starting: the newest finished run (B5's
8615456c) was `cancelled` (superseded by the B6 pushes), the one before it (990d597a, B5) green; B6's two runs were
still running. Nothing was red, so nothing to fix first. REBASE-BT's B7 places were checked against the tree:
`type_extra_cmds.rs` `style_font_missing` 824, `missing_fonts` 861, `replace_fonts` 905, `resolve_missing` 951,
specs 1091/1097 (all unchanged); `menu_catalog.rs` Font Preview Size rows 521 to 525 (REBASE said 519: groups A, P
and FU moved them two lines), Replace All / Resolve rows 533/534; `view_cmds/dispatch.rs` 51/127/294; `fonts.rs`
`font_state` ~113; `dialogs.rs` `TAKERS` with B5's taker last; `open_prompt.rs:360 open`; `invoke_type_command` 651
with B5's and B6's arms.

## What was built

### Engine (`crates/engine/src/cmd/type_missing_fonts.rs`, new; row 10)
`type.resolveMissingFonts` keeps PhotoCraft's two forms and widens them:
- **List** (no `map`, or `map: null`): `"missing"` = the missing families, exactly as before (scripts and the upstream
  test read it), plus `"fonts"` = one entry per missing font, keyed by PostScript name (else family), in document
  order: `{"family","postscriptName","style","weight","italic","layers":[ids],"suggested":{"family","style",
  "postscriptName"}}`. `weight`/`italic` come from `photocraft_text::fonts::guess_from_postscript` (fonts.rs:833, not
  import.rs as the spec said) when the run has a PostScript name, else from the run. `suggested` is the default family
  (Inter)'s face nearest that weight and slant (slant first): the JS `defaultReplacement`.
  **Choice (recorded):** the spec says "the list form returns `[{...}]`"; replacing `"missing"` would have broken the
  upstream test and any script reading the family list, so the entries are a new key.
- **Replace** (`map` object): keys are a missing font's PostScript name or its family; a run is matched by its
  PostScript name first, then by family (JS `missingKey`/`patchFor`). Values: a family string or
  `{"family":str,"style":str?,"postscriptName":str?}`, all checked before anything changes (empty or non-string
  family, non-string style/PostScript name, a non-object map → error, document untouched). The new font goes through
  `type_cmds::apply_char_props` (`font`, `fontStyle`, `postscriptName` keys), so a named style takes that face's
  weight, slant and PostScript name like the Character panel does. **A family alone keeps the missing face's weight
  and slant** (from its PostScript name when it has one: `MissingSans-Bold` → 700), so the new family's nearest face
  draws it: REBASE's "the engine chooses the style". Runs no key matches, and runs whose font is not missing, are left
  alone; a map that matches nothing makes no history step.
- **History label**: "Resolve Missing Fonts" (JS's). PhotoCraft's `replace_fonts` labelled both commands "Replace
  Missing Fonts"; Replace All keeps that (spec: "Replace All stays 'Replace Missing Fonts' (existing)").
- Hooks: `type_extra_cmds.rs` `resolve_missing` now calls the module; `style_font_missing` `pub(crate)`; the params
  text. `replace_fonts` (Replace All) is unchanged.

### Interface (`crates/ui-egui/src/dialogs/missing_fonts_ui.rs`, new; row 10)
- **Manage Missing Fonts…** wraps craft-libs' `craft::font_manager::missing::MissingFontsDialog` (REBASE step 4):
  `DocumentFont`s from the engine list (`missing_font_list`, called directly so opening the dialog journals
  nothing), rows through `document_fonts(catalog, …)`, `.default_family(DEFAULT_FAMILY)`, opened on
  `app.framework.dialogs`; reopening replaces the open one (its Cancel is dropped, as spelling does). Its `take` (last
  in `TAKERS`) turns `MissingFontsResult.replacements` into the map (key: PostScript name when the row has one, else
  family; value: the picked family) and runs `type.resolveMissingFonts` once through `app.run` (journaled, one history
  step), with a status line. Don't Replace runs nothing. The words are the framework's (`MissingFontsWords`).
  **Recorded:** the spec's per-row Style column is not drawn (the framework dialog picks a family only); the engine
  chooses the face. The JS dialog's per-row layer count is not shown either (the framework has no column for it).
- **Guard (Pigment's choice):** `UiState::missing_fonts` remembers the document the dialog opened for; an answer that
  arrives after another document became active replaces nothing and says so (status error).
- **Menu**: `(&["Type"], "Manage Missing Fonts…", None, "type.manageMissingFonts")` before Replace All Missing
  Fonts, a `SHELL_COMMANDS` row, an enable rule (as `type.resolveMissingFonts`: the document has type), and one
  `invoke_type_command` arm: `missing_fonts_ui::opens(id, params)` is true for `type.manageMissingFonts` and for
  `type.resolveMissingFonts` without a map (the Resolve Missing Fonts… menu row), so both open the dialog; with a map
  the arm lets the engine command run. A document whose fonts are all installed opens nothing and says "No fonts are
  missing in this document." (JS's toast).
- **On open — followed the code, not REBASE:** REBASE says to hook after `open_prompt.rs:360 open`, but only files
  held for a profile/damage prompt pass there; every user open (foreground `open_bytes`, background open jobs, held
  files) ends in `jobs_ui::after_open`, which already adds the missing-font warnings. The hook is the last line of
  `after_open`: when the active document has missing fonts the dialog opens. The warning notice stays. The automation
  open (`open_automation_bytes`, app/files.rs:180) and Batch (an engine job, `file_cmds/batch_run.rs`, which opens
  and closes its files inside the job) never reach `after_open`, so they keep the warning only. Batch is checked by
  reading the code; the test covers the automation open (a real Batch needs an action set and a folder run, which no
  ui test here sets up). `file_open/tests.rs:1533 opening_type_in_a_missing_font_warns` was left unchanged (it still
  passes); the new test `opening_a_file_with_missing_fonts_opens_the_dialog_but_an_automation_open_does_not` does
  what REBASE asked of it, so no upstream test was edited.

### Row 9: Font Preview Size › None
`(&["Type", "Font Preview Size"], "None", None, "type.fontPreviewSize.off")` first in the submenu (REBASE step 1: the
preference's own value; dispatch already runs and checks it, no mapping). The picker then gets
`FontPreviewSize::None` (`type_tool/fonts.rs font_state`). `cargo xtask parity`: 667 of 667 (Type 76).

### Row 8: not built (waits on craft-libs)
As REBASE step 2: the font menu is the framework's `FontPicker`; each row draws the fixed word `fontPicker.sample`
("Sample"), and neither `FontPickerSource` nor `FontPickerSettings` takes a sample. No `type.fontSample` preference
was added (nothing could read it; `prefs_usage` would fail). Recorded in FORK.md; the "selected text" sample is
already covered by the picker's preview banner (`fonts.rs preview_text`). See "For the project's owner".

## Spec rows
- Row 8 (sample text choice): **not done**, blocked on a craft-libs API (above). Its Font Preview Size half is row 9.
- Row 9 (Font Preview Size): done; upstream had already wired the menu to Preferences › Type, the None row is added.
- Row 10 (Manage Missing Fonts): done — engine list/map, dialog, menu rows, open hook. Not done: the per-row Style
  column and layer count (framework dialog), a "Manage…" button on the warning (replaced by opening the dialog, as
  REBASE step 6 says), Batch's log line (Batch keeps PhotoCraft's warning line).

## Files
New: `crates/engine/src/cmd/type_missing_fonts.rs` (+ `_tests.rs`), `crates/ui-egui/src/dialogs/missing_fonts_ui.rs`
(+ `_tests.rs`).

## Hooks into upstream files (all in docs/FORK.md, "Manage Missing Fonts and Font Preview Size › None; the font sample choice waits (typography, part 7)")
- `crates/engine/src/cmd.rs`, `lib.rs`: `pub mod type_missing_fonts;`, `pub use cmd::type_missing_fonts;`.
- `crates/engine/src/cmd/type_extra_cmds.rs`: `resolve_missing` delegates; `style_font_missing` `pub(crate)`; params text.
- `crates/engine/src/shell_commands.rs`: the `type.manageMissingFonts` row.
- `crates/ui-egui/src/menu_catalog.rs`: the None row, the Manage Missing Fonts… row.
- `crates/ui-egui/src/menus/state.rs`: the enable rule. `menus/invoke.rs`: the `missing_fonts_ui::opens` arm.
- `crates/ui-egui/src/state.rs`: `UiState::missing_fonts` (`#[serde(skip)]`) + default.
- `crates/ui-egui/src/jobs_ui.rs`: `missing_fonts_ui::after_open` at the end of `after_open`.
- `crates/ui-egui/src/dialogs.rs`: `pub mod missing_fonts_ui;`, the `take` in `TAKERS`.
- `docs/parity-checklist.md`, `docs/scorecard.md`: regenerated.

## Tests
Runs use the brief's variables and craft-fonts cc9269c.
- engine `type_missing_fonts::tests` (5): the list has one entry per PostScript name (MissingSans-Bold 700,
  MissingSans-Regular 400), both on the layer, `missing` still the family list, the suggestion is Inter's nearest face
  (heavier for the bold one), an all-installed document lists nothing; a map by PostScript name to
  `{"family":"Inter","style":"Bold"}` changes only that run (Inter, "Bold", 700), one "Resolve Missing Fonts" step,
  one undo restores both runs; a family key replaces every face keeping weight 700/400, a PostScript key wins over the
  family key for its runs; bad maps (8 shapes) are refused with the layer and history untouched, a map naming nothing
  missing makes no step, `map: null` lists; Replace All keeps "Replace Missing Fonts". With `type_extra_cmds::tests`:
  48 passed. Engine `shell`/`keymap`/`shortcut`/`type_` tests: 264 passed. Panic hunt (`--test panic_hunt --
  --ignored`): ok.
- ui-egui `dialogs::missing_fonts_ui::tests` (6): the Type menu has Manage Missing Fonts…, live and enabled; it opens
  `MissingFontsDialog` with 2 rows and journals nothing; Resolve Missing Fonts… from the menu opens it too; Don't
  Replace runs nothing; with a map the command runs instead; Replace Fonts (clicked in a harness) journals exactly one
  `type.resolveMissingFonts` with `{"MissingSans-Bold":"Inter","MissingSans-Regular":"Inter"}`, one "Resolve Missing
  Fonts" step, both runs Inter; no type → disabled, no missing font → no dialog and the status line; an answer after
  another document became active runs nothing; opening a file with a missing font keeps the warning and opens the
  dialog, an automation open does not; Type › Font Preview Size › None sets `font_preview == Off`, is checked, the
  picker gets `FontPreviewSize::None`, and a Preferences change moves the check.
  Targeted run (`missing_fonts view_cmds file_open jobs_ui profile_open menus`): 202 passed.
  Whole suite `nextest --profile ci -j 3 -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests`:
  3879 run, 3878 passed, 6 skipped, 1 failed: `ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text`,
  the known container-only "not enough working memory" failure (B1's notes); after `echo 1 > /proc/sys/vm/drop_caches`
  all 31 `ai_assistant` tests pass.
- Checks: `cargo fmt --all -- --check`, `cargo clippy -p photocraft-engine -p photocraft-ui-egui --all-targets -- -D
  warnings`, `python3 scripts/pigment-rebrand.py --check`, `cargo xtask parity` (667 of 667), `cargo xtask scorecard`
  (regenerated; `--check` clean), `cargo xtask layers`, `cargo xtask panel-commands`: all OK. No preference was added.

## Commits
Pushed to `claude/pigment-photocraft`; CI on the last push was not waited for (the next engineer checks it first).
- `9cb12319` Pigment missing fonts by PostScript name (B7), engine
- `9f78f223` Pigment Manage Missing Fonts and Font Preview Size None (B7), interface and docs

## For the project's owner

craft-libs is pinned (`18ffc07`), and changing it is your call. The request, for `craft-font-manager`
(`crates/font-manager/src/picker.rs`), so Pigment can bring back the JavaScript Pigment 0.5's font menu sample choice
(PORTS-B row 8):
- add a sample text to the picker: either `FontPickerSettings.sample: Option<String>` (persisted with the other
  settings) or a builder `FontPickerSource::sample(&str)` like `preview_text`; when set, each family row draws that
  text in its face instead of the word `fontPicker.sample` ("Sample"), in the row's slot, clipped with a fade when it
  is longer than the slot; the row cache key includes the text;
- nothing else is needed: the font picker already has the preview banner for the selected text.
Pigment's side then: a `TypePrefs.font_sample` choice (`default`/`sample`/`aa`/`abc`/`quickBrownFox`; "Selected text"
is the banner) with its `prefs/validate.rs` row, read by `type_tool/fonts.rs font_state` into the new field, and
shown in Preferences › Type (the framework picker has no footer to put dropdowns in); then delete the "Not built"
note in FORK.md.

## For the next package (B8)
- `invoke_type_command` now has, in order: the size arm, B5's `opens_dialog`, B7's `missing_fonts_ui::opens`, the
  generic arm (B2's `takes_panel_target`), `type.editText`, B6's Paste Without Formatting, `select.all`.
- `TAKERS` ends with B5's `type_paragraph_dialogs::take`, then B7's `missing_fonts_ui::take`.
- `jobs_ui::after_open` now ends with the missing-fonts dialog: a test that opens a file whose type uses a font not
  installed here will see `MissingFontsDialog` open on the host (cancel it, or expect it).
- `type_missing_fonts::missing_font_list(&Session)` lists missing fonts with layers, without journaling.
- No preference was added, so B8's `type.dictionariesFolder` is the group's only new Type pref (REBASE order note).

# PKG-port-B5: the Paragraph interface and lists (group BT, package 5)

Spec: PORTS-B.md rows 14, 15 (UI), 16 (UI), 17 (UI), 18 (UI), 19 (Paragraph menu), 20 (UI); REBASE-BT.md "B5" (wins
where they differ). Tree: `claude/pigment-photocraft` on top of 49b694ff (B4). CI before starting: the newest finished
run (1f878ad6, B3) was green; B4's run (49b694ff) was in progress, so nothing to fix first. REBASE-BT's B5 places were
checked against the tree and still hold (`panel.rs` `paragraph_controls` with `.hyphenate(false)`, registry entry
`paragraph`, `style_options.rs` `ROWS_PARA` with 16 rows and the #6710 comment, `dialogs.rs` `PARAM_FAMILIES` /
`TAKERS`, `invoke_type_command`).

## What was built

### List markers in the layout (`crates/text/src/layout/lists.rs`, new; row 14)
- `marker_text(paras, i)`: the JavaScript Pigment's `listFormatter` / `listNumber` / `toRoman` / `toAlpha`
  (`pigment/src/renderer/lib/type/paragraph.js` 679 to 747 on the JS branch), ported verbatim: numbers count the
  numbered paragraphs before it at its level, a paragraph that is no numbered item or one at a shallower level ends the
  count, the first item's `start` is the first number; "1." "a." "A." "i." "I."; bullets: the paragraph's marker, else
  • ◦ ▪ by level. **Choice (REBASE B5 step 4, recorded):** craft-text's `lists::markers` is not used (it numbers
  27 as "AA" where JS gives "aa", and a deeper bulleted item does not end its count).
- `Para::place_marker`, called once after a paragraph's first line is placed (`layout.rs` `layout_paragraph`): the
  marker shaped by parley in the paragraph's first character's style, on the first line's baseline, its end
  **0.25 em before the line's start** (after the line's end for right-to-left paragraphs), whole pixels with
  Fractional Widths off, nothing in vertical type. **Followed the code, not the spec:** the spec says "right-aligned at
  start_indent − 0.5 em (as JS)", but JS `type/layout.js:279` places it at `x − width − 0.25 em` from the line's drawn
  start (indent, first-line indent, alignment and hang included); Pigment does what JS users had.
- The glyphs are appended to `TextLayout.glyphs` with an empty range at the paragraph's start and no cluster, so
  carets, selection, hit testing, `LineInfo` and bounds are unchanged (test). B4's `justify_composed` and B2's
  `snap_line` run before, inside `place_line`, so they never move the marker.

### Engine (`crates/engine/src/cmd/type_layer_opts_cmds.rs`, Pigment's own)
- `type.hyphenation` (label "Hyphenation…", history "Hyphenation"): `hyphenate`, `hyphenation` (partial merges).
- `type.justification` (label "Justification…", history "Justification"): `justification` (partial merges),
  `autoLeading` (0..=500 %, Photoshop's range).
- Both on the panel's targets (`layer`/`layers`, `range`), validated by B1's `check_extra`; no setting is an error.
  **Choice (REBASE B5 step 3's fallback):** `type.setStyle` has no label param and coalescing keeps the first step's
  label, so the two dialogs got labelled commands (the spec's history names), rather than `type.setStyle`; the journal
  shows `type.hyphenation` / `type.justification`. They also serve as the menu rows' ids: without settings they open
  the dialog (`panel_menu::opens_dialog`, used by the registry `run` and by `menus::invoke`), so no `SHELL_COMMANDS`
  row is needed.

### Interface (`crates/ui-egui`)
- **Paragraph panel** (`type_tool/panel.rs`): `.hyphenate(false)` and its #6710 comment are gone, so the framework's
  Hyphenate check box shows (it already maps to `{"hyphenate": on}`). After the framework controls,
  `type_tool/list_row.rs` (new) draws Bulleted List / Numbered List toggles (`craft::ui::buttons::ToggleButton`) and,
  while every targeted paragraph is a list of one kind, the marker (`Select`: the six JS bullets, or the five numbering
  styles shown as "1, 2, 3", "a, b, c" …), Start At (numbered lists) and List Level (1 to 9, stored 0 to 8)
  (`NumberField`s); each change runs `type.list` with `formatting_params`. Turning a list on gives an unindented
  paragraph 1.5 em per level (B1's command). The Properties type section shares `paragraph_controls`, so it has the row
  too. **Choices recorded:** text toggles, not icons (the icon contract has no numbered-list icon); egui's
  `ui.horizontal` holds the row (as the Preferences rows do); the row shows only with a type target (no list defaults
  for the next layer).
- **Paragraph panel menu** (`type_tool/panel_menu.rs`, rows on registry entry `paragraph`): Roman Hanging
  Punctuation (checked) │ Justification…, Hyphenation… │ Single-line Composer, Every-line Composer (radio checks, no
  "on" param) │ Reset Paragraph. Labels from the command catalogue (B1 dropped "Adobe": the neutral-names test).
  Without a type target, hanging punctuation and the composers set the next layer's defaults (like B2's toggles); the
  dialogs and Reset Paragraph are disabled. `takes_panel_target` now covers both menus, so keys the user assigns work.
- **Dialogs** (`dialogs/type_paragraph_dialogs.rs`, new; family in `PARAM_FAMILIES`, `take` in `TAKERS`):
  - Hyphenation: Hyphenation (the on/off), Words Longer Than / After First / Before Last (letters), Hyphen Limit
    (hyphens), Hyphenation Zone (pt), Hyphenate Capitalized Words / Last Word / Across Column.
  - Justification: sections Word Spacing, Letter Spacing, Glyph Scaling with Minimum / Desired / Maximum in %, Leading
    with Auto Leading %, and Single Word Justification (Full Justify, Align Left, Align Center, Align Right).
  - They open on the first targeted paragraph's values; OK runs the command with **only the changed settings** (the
    JS `mergeChanged`: other paragraphs keep their own values), nothing at all when nothing changed. The held OK's
    `check` refuses a Minimum above Desired or a Desired above Maximum ("Word Spacing: the Minimum must not be …") and
    keeps the dialog open.
  - Preview: the framework's Preview check box (`previews(true)`, on at open). While on, each change applies through
    the command with a dialog coalescing key (one history step); Preview off, Cancel and OK take that step back
    (`session.undo()`) and truncate the journal to its length at open, then OK runs the command once without the key.
    So OK = one history step and one journal entry, Cancel = none.
    **Choices recorded:** the Zone is shown in points (not the type unit); while type is being edited the dialog's step
    is its own (the typing session's coalesce key is dropped), so Cancel can take it back without touching the typing.
- **Paragraph Style Options** (`panels/type_panels_ui/style_options.rs`): `ROWS_PARA` gains Hyphenate (17 rows), the
  #6710 comment is gone, and `change_attrs` maps `ParagraphChange::Hyphenate` (it was missing: the row would have done
  nothing).

## Spec rows
- Row 14 (lists): layout markers, the panel row, `type.list` (B1). PSD via XMP and the export warning were B1's.
- Row 15 (UI): Hyphenate check box in the panel, Hyphenation… dialog with Preview, Style Options row. Done.
- Row 16 (UI): Reset Paragraph menu row (command B1). Done.
- Row 17 (UI): Roman Hanging Punctuation menu row, checked. Done.
- Row 18 (UI): Justification… dialog with the 3×3 grid, Auto Leading, Single Word, the order rule. Done.
- Row 19 (Paragraph menu): done; the Character menu was B2's. The menu is on the Paragraph panel only; the Properties
  type sections share the controls and the list row but have no section menu of their own (spec: "else only the
  panels").
- Row 20 (UI): the composer radio rows. Done.
- Not done: nothing in B5's rows. Still open from earlier packages: Photoshop samples for list storage (lists stay in
  XMP), the hyphenation defaults, `Language` codes.

## Files
New: `crates/text/src/layout/lists.rs`, `crates/text/src/layout/lists_tests.rs`,
`crates/ui-egui/src/tools/type_tool/list_row.rs`, `crates/ui-egui/src/tools/type_tool/pigment_paragraph_tests.rs`,
`crates/ui-egui/src/dialogs/type_paragraph_dialogs.rs`, `crates/ui-egui/src/dialogs/type_paragraph_dialogs_tests.rs`.
Pigment's own, changed: `crates/engine/src/cmd/type_layer_opts_cmds.rs` (+ `_tests.rs`),
`crates/ui-egui/src/tools/type_tool/panel_menu.rs`.

## Hooks into upstream files (all in docs/FORK.md, "Bulleted and numbered lists, the Paragraph panel menu and its dialogs (typography, part 5)")
- `crates/text/src/layout.rs`: `mod lists;`, `Env.list_markers` + its init, the `place_marker` call in
  `layout_paragraph`.
- `crates/ui-egui/src/tools/type_tool.rs`: `mod list_row;`, `mod pigment_paragraph_tests;`.
- `crates/ui-egui/src/tools/type_tool/panel.rs`: `.hyphenate(false)` + comment removed, `list_row` call.
- `crates/ui-egui/src/panels/registry.rs`: `rows`/`states`/`run` on `paragraph`.
- `crates/ui-egui/src/menus/invoke.rs`: the `opens_dialog` arm in `invoke_type_command`.
- `crates/ui-egui/src/dialogs.rs`: `pub mod type_paragraph_dialogs;`, the `FAMILY` and `take` lines.
- `crates/ui-egui/src/panels/type_panels_ui/style_options.rs`: `ROWS_PARA` + Hyphenate, `change_attrs` arm.

## Tests
All new tests pass. Runs use the brief's variables and craft-fonts cc9269c.
- text: `layout::lists::tests` (5: numbering per level with a shallower item restarting the deeper count, a non-item
  ending the list; the first item's start; roman/alpha labels incl. 27 → "aa"; bullets by level, a chosen bullet stays;
  a bulleted item between numbered ones ends the count) and `layout::lists::layout_tests` (5: a bullet left of the first
  line inside the indent, 0.25 em before it, on the first baseline, once per paragraph; numbered markers change no
  cluster, line or hit test; a right-to-left paragraph's marker on the right; Fractional Widths off puts it on whole
  pixels; no list, no marker). Whole `nextest -p photocraft-text --lib --tests`: 418 passed, 6 skipped.
- engine: `type_layer_opts_cmds::tests::the_hyphenation_and_justification_dialog_commands_are_one_named_step`,
  `the_dialog_commands_refuse_bad_or_missing_settings`. Whole `nextest -p photocraft-engine --features
  photocraft-io/heif --lib --bins --tests`: 5057 passed, 1 failed, 26 skipped. The failure is the known container-only
  `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters` (it times out here; see the notes from
  B4, A2 and P1a; CI passes it). Panic hunt (`--test panic_hunt -- --ignored`): ok.
- ui-egui: `tools::type_tool::pigment_paragraph_tests` (9: Hyphenate check box shown and sets `hyphenate`; Bulleted
  List journals exactly one `type.list`, history "Bullets", 27 pt indent (1.5 em of 18 pt), marker/level shown, no
  Start At for bullets; Numbered List replaces it and shows Start At; a second click turns it off and keeps the indent;
  the marker select sets `lowerRoman`; menu rows in order, all engine commands, no "Adobe", the "…" labels; hanging
  check and composer radio follow the target, history names; Reset Paragraph; the dialog rows (and `menus::invoke`
  without settings) open the dialogs and run nothing; without a type layer hanging and the composers set the defaults
  and the next layer takes them, the dialogs and Reset are disabled; Paragraph Style Options show Hyphenate) and
  `dialogs::type_paragraph_dialogs::tests` (6: Hyphenation OK = one `type.hyphenation` journal entry with only the
  changed keys, one "Hyphenation" step, other paragraphs keep their own settings; Preview applies while open and Cancel
  leaves no step and no journal entry; OK after a preview = one step, one journal entry; Justification refuses
  Minimum > Desired and stays open, then OK with nothing changed runs nothing; OK with nothing changed runs nothing;
  clicking Preview off takes the preview back). Whole suite `nextest --profile ci -j 3 -p photocraft-ui-egui
  --features photocraft-io/heif --lib --bins --tests`: 3864 passed, 6 skipped.
- Checks: `cargo fmt --all -- --check`, `cargo clippy -p photocraft-text -p photocraft-engine -p photocraft-ui-egui
  --all-targets -- -D warnings` (text and engine and ui-egui each), `python3 scripts/pigment-rebrand.py --check`,
  `cargo xtask layers`, `cargo xtask panel-commands`, `cargo xtask scorecard --check`: all OK. No catalogue row and
  no preference were added (no `xtask parity`, no prefs checks).

## Commits
Pushed to `claude/pigment-photocraft`; CI on the last push was not waited for (the next engineer checks it first).
- `990d597a` Pigment bulleted and numbered list markers in the type layout (B5), text and docs
- `4a3997ed` Pigment Hyphenation and Justification commands (B5), engine
- `8615456c` Pigment Paragraph panel (B5), interface and docs

## For the next package (B6 onward)
- `menus/invoke.rs` `invoke_type_command` now has B2's `takes_panel_target` (both menus) and B5's `opens_dialog` arm
  before the generic type arm; B6/B7 arms go beside them.
- `dialogs.rs`: `type_paragraph_dialogs::FAMILY` sits after `info_readout::FAMILY` in `PARAM_FAMILIES`, its `take` last
  in `TAKERS`.
- The preview pattern in `type_paragraph_dialogs.rs` (coalesced step, then `session.undo()` + journal truncation on
  Cancel / Preview off / OK) is reusable for any type dialog that previews on the document (B6's numeric paragraph box
  has no preview in Photoshop).
- List markers are glyphs with an empty range at the paragraph start: anything that walks `TextLayout.glyphs` with
  `glyph_ranges` (B6's formatted copy, B8's spelling) should skip empty-range glyphs (drawn hyphens are the same).
- `type_tool/panel.rs`'s Paragraph section is done (B5 line: the `list_row` call after `ParagraphControls`).
- New `tl!` strings (dialog rows, list row, check messages) are English only; `cargo xtask i18n-report` lists them for
  translation.

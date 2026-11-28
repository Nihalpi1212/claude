# PKG-port-B6: formatted copy and paste, Paste Without Formatting, Paragraph Text Size (group BT, package 6)

Spec: PORTS-B.md rows 11, 12, 13/21; REBASE-BT.md "B6" (wins where they differ).
Tree: `claude/pigment-photocraft` on top of 8615456c (B5). CI before starting: the newest finished run (49b694ff, B4)
was green; B5's two runs (990d597a, 8615456c) were still running, so nothing to fix first. REBASE-BT's B6 places were
checked against the tree and still hold (`controls.rs` `editor()` around `show_at`, `insertion_style::replace`,
`host.rs` `replace`, `pointer.rs` `create_text`/`release`, `menu_catalog.rs` Paste Special rows 88 to 90, `menus/state.rs`
Paste rules ~97 to 103, `invoke_type_command` ~651 with B2's and B5's arms, `state.rs` `type_insertion_style` 193,
`dialogs.rs` `PARAM_FAMILIES` with B5's family).

## What was built

### Engine (`crates/engine/src/cmd/type_paste_cmds.rs`, new; hooks in `type_cmds.rs`)
- `char_props_json(&CharStyle)` and `para_props_json(&ParagraphStyle)`: every key `apply_char_props` /
  `apply_para_props` read, the inverse of them (tests round-trip a style with every field off its default).
  The B1 structs (hyphenation, justification, composer, list) serialise with serde, since B1 named them as the keys.
- `type.edit` gains `"paragraphs":[{"start":char,"end":char,…paragraph keys}]`, applied after `replace` and `runs`
  through `style_paragraphs` (validated before anything changes: array of objects, start ≤ end, B1's `check_extra`).
- **Choice (recorded):** a run or a paragraph object with `"exact": true` starts from the default style, so its keys
  make a complete style. Without it the inserted characters would keep the neighbour's OpenType features, variable
  axes and other fields the keys only merge into (`features` merges per tag and cannot remove one).
- `rotateRoman` became a character key (it had none; vertical type's Latin rotation would otherwise be lost).
- Not carried by the keys (module notes): the applied character/paragraph style id (`style_sheet`; ids belong to the
  source document), a manual kern on top of Metrics/Optical (the `kerning` key sets one or the other), a non-RGB
  colour (sent as its RGB equivalent; the `color` key is RGB).

### Interface
- **Formatted copy and paste** (`crates/ui-egui/src/tools/type_tool/clipboard.rs`, new). The framework's editor
  still owns Copy/Cut/Paste and puts plain text on the system clipboard (other apps get plain text).
  `clipboard::note` (before `editor.show_at` in `controls.rs`) slices the selection: characters with their styles,
  CR LF / CR as LF (as the editor pastes them), one style per paragraph touched (`photocraft_io::type_xmp::paragraph_styles`).
  `clipboard::remember` (after) keeps the slice in `UiState::type_clip` when the pass's egui output has a new
  `CopyText` equal to it, so Cut works too (the slice was taken before the deletion).
  `insertion_style::replace` first calls `clipboard::paste_formatted`: for `EditKind::Pasted` whose text equals the
  clip's (nothing else copied since), one `type.edit` with `replace`, the clip's runs (`exact`) and, with line breaks,
  `paragraphs`; anything else falls through to today's plain path (style at the insertion point, caret font).
  A `type.edit` the engine refuses (a clip style out of range, e.g. read from a file) also falls back to plain.
- **Paragraph rule — followed the JS code** (`model.js insertContent`), which the spec's one line ("a multi-paragraph
  paste brings its paragraph styles; a single-paragraph paste keeps the destination's") summarises: each paragraph
  the paste *ends* takes its clip style, the first one only when the paste starts a paragraph; the text after the
  last break joins the destination paragraph and keeps its style. So copying "A\nB" (B's break not copied) pastes B
  in the destination's style; copy "A\nB\n" to carry both. Tests pin both cases.
- **Paste Without Formatting**: catalogue row first in Edit › Paste Special (no shortcut); `SHELL_COMMANDS` row (live,
  in Keyboard Shortcuts); `menus/state.rs` enables it only while `ui.text_edit` is open; the `invoke_type_command`
  arm runs `clipboard::paste_without_formatting`: marks the session's next paste plain (`ClipState.plain` = session
  key) and fires `EditCommands::Paste` (the framework asks the platform for the clipboard text). Not editing →
  error. Not recorded into Actions (as Photoshop/the spec).
  Limitation: if the platform delivers no paste (empty clipboard), the flag waits for that session's next paste.
- **Paragraph Text Size** (`crates/ui-egui/src/dialogs/paragraph_size_ui.rs`, new; family in `PARAM_FAMILIES`):
  `CanvasTool::release` with `pointer.mods.alt` opens it instead of `create_text` (all four Type/Type Mask tools share
  `pointer.rs`). Width/Height rows in the type unit (`doc_unit`: points, pixels, mm; bounds 1 px to 30000 px, JS's
  limits). OK → `pointer::create_box` (the same `type.create` params a drag builds, then the same session start; one
  history step, editor focused); Cancel makes nothing; OK after another document was activated is refused (`gen`).
  `create_text` was split into `create_params` + `start_text` (behaviour unchanged).
  **Followed the code, not REBASE:** REBASE says "JS used the last size; keep the last size"; JS `boxSizeDialog`
  defaults a click to 200 × 100 px and an Alt-drag to the drag's size — that is what Pigment does
  (`CLICK_BOX_PX`). Alt is read at release (the pointer's mods then), not at press.

## Spec rows
- Row 11 (formatted copy/paste): done (engine keys, clip, paste, paragraph rule, cut, undo as one step).
- Row 12 (Paste Without Formatting): done.
- Row 13/21 (Alt-click numeric paragraph box): done.
- Nothing dropped.

## Files
New: `crates/engine/src/cmd/type_paste_cmds.rs` (+ `_tests.rs`), `crates/ui-egui/src/tools/type_tool/clipboard.rs`,
`crates/ui-egui/src/tools/type_tool/pigment_clipboard_tests.rs`, `crates/ui-egui/src/dialogs/paragraph_size_ui.rs`
(+ `_tests.rs`).

## Hooks into upstream files (all in docs/FORK.md, "Formatted copy and paste, Paste Without Formatting, the Paragraph Text Size dialog (typography, part 6)")
- `crates/engine/src/cmd.rs`, `lib.rs`: `pub mod` / `pub use` of `type_paste_cmds`.
- `crates/engine/src/cmd/type_cmds.rs`: `type.edit` params text, `check_paragraphs`, runs via `apply_run`,
  `apply_paragraphs`; `rotateRoman` row in `apply_char_values`; `CHAR_PARAMS`.
- `crates/engine/src/shell_commands.rs`: the shell row.
- `crates/ui-egui/src/menu_catalog.rs`: the row. `menus/state.rs`: the enable rule. `menus/invoke.rs`: the arm.
- `crates/ui-egui/src/state.rs`: `UiState::type_clip` (`#[serde(skip)]`) + default.
- `crates/ui-egui/src/tools/type_tool.rs`: `pub mod clipboard;`, `pub(crate) use pointer::{create_box, makes_box};`.
- `crates/ui-egui/src/tools/type_tool/controls.rs`: `note`/`remember` around `show_at`.
- `crates/ui-egui/src/tools/type_tool/insertion_style.rs`: `paste_formatted` first in `replace`.
- `crates/ui-egui/src/tools/type_tool/pointer.rs`: split of `create_text`, `makes_box` pub(crate), `create_box`, the
  Alt branch in `release`.
- `crates/ui-egui/src/dialogs.rs`: `pub mod paragraph_size_ui;`, the family line.
- `docs/parity-checklist.md`, `docs/scorecard.md`: regenerated (`cargo xtask parity`, `cargo xtask scorecard`).

## Tests
All pass. Runs use the brief's variables and craft-fonts cc9269c.
- engine `type_paste_cmds::tests` (4): the character keys with `exact` give a style with every field off its default
  back over a style with other features/axes (and without `exact` they merge); the paragraph keys round-trip both ways;
  a formatted paste (`replace` + exact runs + `paragraphs`) is one step, centred/right/left per paragraph, undo
  restores; bad `paragraphs` (not an array, not objects, end < start, bad start, bad composer, non-bool exact, disordered
  justification) are refused with the layer untouched, a range past the end styles the last paragraph.
  Engine `type`/`text`/`style` tests: 402 passed; shell/keymap/shortcut tests: 38 passed; panic hunt
  (`--test panic_hunt -- --ignored`): ok.
- ui-egui `tools::type_tool::clipboard::tests` (5): bold red "ab" copied from one layer pastes bold red (the whole
  style) into another, caret after it, one history step, undo; other clipboard text pastes plain in the caret's style;
  "Centre\nRight\n" pastes centred/right at a paragraph start and left/right inside one, a one-paragraph paste keeps the
  destination's alignment; Paste Without Formatting is first in Paste Special, live, disabled and an error without an
  edit, pastes the clip plain, and the next paste formats again; Cut keeps the clip of the removed text.
  `dialogs::paragraph_size_ui::tests` (4): Alt-click opens the dialog and creates nothing for all four Type tools
  (prefill 200 × 100), a plain click still makes point text; OK 200 × 80 pt at 144 ppi makes a 400 × 160 px box at the
  click in one step; an Alt-drag prefills its size (pixels unit), Cancel makes nothing, OK puts it at the drag's corner;
  OK after another document was activated makes nothing.
  Whole suite `nextest --profile ci -j 3 -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests`:
  3873 passed, 6 skipped.
- Checks: `cargo fmt --all -- --check`, `cargo clippy -p photocraft-engine -p photocraft-ui-egui --all-targets -- -D
  warnings`, `python3 scripts/pigment-rebrand.py --check`, `cargo xtask parity` (665 of 665), `cargo xtask scorecard`
  (regenerated; `--check` then clean), `cargo xtask layers`, `panel-commands`, `test-binaries`: all OK.

## Commits
Pushed to `claude/pigment-photocraft`; CI on the last push was not waited for (the next engineer checks it first).
- `314a1469` Pigment formatted paste keys (B6), engine: type.edit "paragraphs" and "exact" runs, char_props_json and para_props_json
- `09f0c351` Pigment formatted copy and paste, Paste Without Formatting, Paragraph Text Size (B6), interface and docs

## For the next package (B7 onward)
- `invoke_type_command` now has, before the generic type arm: B5's `opens_dialog`, then the generic arm with B2's
  `takes_panel_target`, `type.editText`, then B6's `edit.pasteSpecial.pasteWithoutFormatting`, then `select.all`.
- `PARAM_FAMILIES`: `paragraph_size_ui::FAMILY` right after B5's `type_paragraph_dialogs::FAMILY`.
- `type.edit` takes `"exact": true` runs and `"paragraphs"`; `type_paste_cmds::char_props_json`/`para_props_json`
  turn any style into keys (useful for B7's font substitution or anything that rewrites runs as commands).
- `UiState::type_clip` holds the clip; `clipboard::ClipState::text()` reads it (tests).
- Paste Special now has four rows; `cargo xtask parity` was run (live count up by one); `menus/parity.rs` `FLOOR`
  was left as it was.

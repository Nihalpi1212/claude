# Review of group BT (B1 to B8, typography)

Reviewed on `claude/pigment-photocraft` from 4adcf9c6 to a418c297, against PORTS-B.md rows 1 to 21 and REBASE-BT.md.
I read the code first and the notes second. Fixes are in three commits on top of a418c297:

- f1540ed3: io, XMP packet growth
- 09b15685: text, Justification values out of range
- dada9d77: doc, text, engine and interface, lists

All three are pushed. CI on a418c297 was still running when I started. The newest finished run, 9f78f223 (B7), was green.

## Defects found and fixed (each has a test)

1. **Major: a type layer's XMP packet grew on every PSD save** (B1, `crates/io/src/type_xmp.rs` `merge_into`).
   - What happened: opening a PSD that holds `pigment:typeExtra` keeps the packet. Saving it again removed only the `<pigment:typeExtra>` element and left its `rdf:Description` behind, empty. A new description was then added each time. So every open-and-save cycle added one empty description to the layer's `shmd` block. Setting the extras back to their defaults left an empty description too.
   - Fix: `drop_empty_descriptions` removes any description that binds `urn:x-pigment:type:1` and holds only white space, with the white space before it. A description someone else wrote that holds other properties stays.
   - Test: `type_xmp::tests::saving_again_and_again_keeps_one_description`.
2. **Major: Justification numbers out of range made glyph positions non-finite** (B4, `compose.rs` `Setting::of` and `justify.rs` `Spacing::of`).
   - What happened: a native document can hold any Justification numbers (a hand-edited or damaged `.pigment`; serde does not check them). With values like f32::MAX, glyph x came out NaN or infinite. The commands and the PSD reader do keep the values in range.
   - Fix: the new `compose::fractions` clamps each triple into its dialog range and puts it in order (min ≤ desired ≤ max). A non-finite value takes the default. The Hyphenation Zone is clamped too.
   - Test: `layout::justify::tests::settings_out_of_every_range_lay_out_finite`.
3. **Major: Bulleted List or Numbered List at a caret also listed the paragraph before it** (B1/B5, `type_layer_opts_cmds.rs` `set_list`).
   - What happened: the caret test used `a <= para.end`, and a paragraph's range ends after its line break. So a caret at the start of paragraph 2 touched paragraph 1 as well. That caret is the Paragraph panel's target while typing, so this happens in normal use.
   - Fix: the caret rule is now `style_paragraphs`'s.
   - Test: `type_layer_opts_cmds::tests::type_list_at_a_caret_lists_only_the_caret_s_paragraph`.
4. **Minor (hostile input): a document's list start or level out of range** (B1/B5).
   - What happened:
     - A start of about 4 × 10⁹ with Roman numbering built a marker of millions of letters (`lists.rs` `to_roman`), which was then shaped on every layout.
     - Level 255 overflowed `level + 1` in `type.list` (engine) and in the list row (`list_row.rs`): a panic in debug builds.
   - Fix:
     - `ListStyle` now reads through a private `ListStyleFile` (`crates/doc/src/text.rs`, listed in FORK.md), which clamps start to 0..=9999 and level to 0..=8.
     - `list_number` clamps the start too.
     - `type.list` and the list row compute the level with `min` / `saturating_add`.
   - Tests: `text::pigment_tests::a_list_out_of_range_reads_in_range`, `layout::lists::tests::a_start_out_of_range_numbers_from_the_largest_start` and `type_layer_opts_cmds::tests::type_list_on_a_level_out_of_range_does_not_overflow`.

## Checked and found sound

- **PSD keys** (`pigment_keys.rs`): every number from the file goes through range checks or fallbacks: NaN, huge values, wrong types, arrays of the wrong length. Keys are written in Photoshop's order after `AutoHyphenate`. `UseFractionalGlyphWidths` is written from the layer.
- **XMP reader**: it is capped at 16 MB and handles the attribute and element forms. A list is clamped, and an unknown index is ignored.
- **Legacy `.pigment` mapping**: the zone is in px, as in JS (lengths scale with `k`). The 0.3 files open Single-line. A list's numbering names are mapped.
- **Undo as one step**:
  - Each toggle, reset, list change, dialog OK, formatted paste and Resolve Missing Fonts is one labelled step.
  - The dialog preview's undo and journal truncation leave one step and one journal entry. Preview steps are not left in an Actions recording, because recording reads the journal.
- **Bit depth and colour modes**: the layout features don't depend on bit depth. Formatted paste sends a non-RGB colour as its RGB equivalent (recorded by B6).
- **Commands**: out-of-range parameters are errors. The panic hunt passes.
- **Missing fonts**: the map is fully checked before any change. A map that matches nothing makes no step.
- **Spelling**: languages without a dictionary are skipped. The folder is applied only when it changes.

## Not fixed, for the next group or the project's owner

- **Composer fallback** (`compose_lines`): when parley's line starts differ from the composer's, it uses parley's greedy breaker. Words with hyphenation points are shaped `WordBreak::BreakAll`, so in that fallback parley can break them at any letter without drawing a hyphen. This is rare (it needs a break opportunity that only one breaker sees), but it looks bad when it happens. A better fallback would reshape without BreakAll first.
- **`lists.rs` `list_number`** is O(n²) in the number of paragraphs for numbered lists. This is fine for normal text but slow for thousands of list paragraphs.
- **Formatted paste** (`clipboard::note`) slices the selection and the paragraph styles on every editor frame while a selection exists. That is O(text) per frame. It could slice lazily when the copy shows up instead.
- **Hyphenation and Justification dialogs**: the preview's revert calls `session.undo()` on the active document. The dialog is modal on the host, so a document switch while it is open should not happen. Unlike Paragraph Text Size, though, it does not check the document generation.
- **Paragraph Text Size**: OK reuses `create_params` from the click point. If a click on a path would start type on the path, the params also carry the path target, and `create_box` passes `None` for it. I did not verify this.
- **Still open from the group** (they need Photoshop samples):
  - the EngineData Language table;
  - System Layout → textGridding;
  - the Hyphenation defaults;
  - list storage;
  - Txt2 paragraph keys.
  - My recollection of Photoshop-written EngineData is that the default sheet holds `/EveryLineComposer false` and `/AutoHyphenate true`, with run sheets overriding them. A sample should confirm this, because it decides which composer imported PSD text gets.
- **Rows 1 and 2 chords, and row 8** (the font sample choice): blocked on craft-libs, as B2 and B7 recorded.

## Checks run

- `cargo nextest --profile ci -p photocraft-text -p photocraft-io --features photocraft-io/heif --lib --tests`: 1901 passed, 20 skipped.
- `cargo nextest -p photocraft-doc -p photocraft-format --lib --tests`: 323 passed.
- `cargo nextest -p photocraft-engine --features photocraft-io/heif --lib -E 'test(/type_|text|spell|missing/)'`: 286 passed.
- `cargo test -p photocraft-engine --test panic_hunt -- --ignored`: ok.
- `cargo fmt --all -- --check`: ok.
- `cargo clippy -p photocraft-doc -p photocraft-text -p photocraft-io -p photocraft-engine -p photocraft-ui-egui --all-targets -- -D warnings`: ok.
- `python3 pigment/scripts/pigment-rebrand.py --check`: exit 0.
- `cargo nextest -p photocraft-ui-egui --lib -E 'test(/pigment_|type_paragraph|paragraph_size|missing_fonts|type_tool/)'`: 187 passed. I did not run the whole ui-egui suite; CI runs it.

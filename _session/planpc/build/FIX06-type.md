# FIX06-type: fixes for group BT (typography)

Findings: `planpc/build/hunt06-type.json` (BT-1 to BT-3). Earlier notes: FIX06-select.md (BR2 only; nothing of BT).

CI before starting: the newest finished run on `claude/pigment-photocraft` (46298157331, on b0706340) was green;
46299243617 (30396b23) was cancelled by the next push, and the BR2 fixers' runs were still in progress. Nothing to fix first.

## BT-1 (major): the composer's greedy fallback cut hyphenatable words mid-letter with no hyphen

- **Reproduced**: yes. `pigment_compose_tests::single_line_forced_breaks_in_a_row_compose_and_break_words_only_at_hyphens`
  (Single-line, Hyphenate, 140 px, LONG with "\u{3}\u{3}") failed on the old code: "and technique of arrangi" / "ng type ...",
  "selectin" / "g", and so on, with no hyphen. `layout::compose::tests::a_composer_fallback_breaks_greedily_at_whole_words`
  (fallback forced through a test-only thread-local, `compose::FORCE_FALLBACK`) fails with the reshape gate removed
  ("internation" / "alization").
- **Fixed**: commit `284d3ce0` (with BT-2). `Para.composer_fell_back: Cell<bool>` (shaping.rs) is set when the composer's
  line starts and parley's differ. Once set, `push_hyphen_words` adds no `BreakAll`, `compose_lines` returns false (so
  `break_lines` uses parley's plain greedy breaker with the first-line indent), and `place_hyphen` draws a hyphen only
  at a soft hyphen. `Para::shape_and_break` (new in shaping.rs) shapes and breaks, and shapes and breaks again when the
  flag turned on during that break; `break_paragraph` (its final shape) and `settle_tabs` call it. The Roman-hanging
  pre-pass still breaks once on the first shape only to measure advances. FORK.md's B3 section and hook table updated.
- **Release notes**: the known issue "rarely, when the composer falls back ..., a word that can be hyphenated is broken
  without a hyphen" was removed in that commit (the line keeps "Numbered lists of thousands of paragraphs lay out slowly").

## BT-2 (major): the Single-line composer dropped the line of a forced break at a line start, and the trailing empty line

- **Reproduced**: yes. `layout::compose::tests::single_line_keeps_the_empty_lines_of_forced_breaks_as_every_line_does`
  failed on the old code: "ab\n\ncd" gave next = [3, 6] for Single-line, [3, 4, 6] for Every-line. The layout test above
  also failed on its second assertion (the composer's hyphens kept) until BT-2 was fixed.
- **Fixed**: commit `284d3ce0`. `single_line` starts a line's scan at `start` when `forced(start)` (the line ends there,
  empty), and after a forced break whose next line starts at `len` pushes `(len, len)`, so the trailing empty line is
  composed as Every-line and parley make it. Cases checked: "ab\n\ncd", "ab\n", "ab\n\n", "\nab", both composers.

## BT-3 (major): nested `pigment:typeExtra` in a layer XMP packet panicked or cut the packet on Save As PSD

- **Reproduced**: yes. `type_xmp::tests::a_property_nested_in_another_is_removed_once_and_the_rest_kept` (io) panicked at
  `merge_into`'s `replace_range` (type_xmp.rs:359) with the finding's packet.
- **Fixed**: commit `02593651`. `find` sorts by (start, longest first) and keeps only ranges that start at or after the end
  of the last one kept (outermost wins); `merge_into` returns the packet unchanged if a range is out of bounds or off a
  char boundary. The test also checks the ASCII variant keeps the bytes after the element, and that a value written over
  the hostile packet is the only `typeExtra` and reads back. (`read` of the hostile packet itself now finds only the
  element form, whose body is not JSON, so it reads nothing: acceptable for a hand-made packet.)

## Checks

- photocraft-text: whole suite (nextest `--profile ci --lib --bins --tests`): 423 passed, 6 skipped.
- photocraft-engine: type/text/paragraph/hyphen tests (305) passed.
- photocraft-io: whole suite (`--features photocraft-io/heif`): 1489 passed, 14 skipped.
- `cargo fmt --all -- --check`, clippy `-D warnings` on photocraft-text and photocraft-io (all targets), rebrand check: clean.
- No engine command was added or changed, so no panic hunt.

## Left for 0.7

Nothing from this group.

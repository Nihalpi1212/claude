# PKG-port-B4: justification tiers and Roman Hanging Punctuation in the layout (group BT, package 4)

Spec: PORTS-B.md rows 18 (layout) and 17 (layout); REBASE-BT.md "B4" (no interface work; unchanged plan).
Tree: `claude/pigment-photocraft` on top of 1f878ad6 (B3). CI before starting: the newest finished run (d6fe4428,
B2) was green; B3's run (1f878ad6) was in progress, so nothing to fix first. REBASE-BT's B4 line numbers were checked
against the tree and still hold (`justify_line` lines.rs:223, `line_start` 339, `scale_of` 117, `emit_run` 459 now;
`craft::text::linebreak` `Item.hang`, `stretch/shrink` tiers, `Params.tier_cost`, `Line.ratio/tiers` as assumed).

## What was built

### The breaker (`crates/text/src/layout/compose.rs`, B3's file)
- `Setting` gains `letter`, `glyph` (fractions), `space` (px), `hanging`; `shrink` is now on for justified paragraphs
  (`Setting::of(ps, k, space)`).
- Items are measured at the **Desired** spacing, as JS `lineInfo`: glue = space × word desired × glyph desired;
  every unit after the first carries the desired letter gap (a box adds it to its width and gives it back as `hang`
  when it starts a line; a space's glue carries the gap before it); boxes × glyph desired.
- Justified paragraphs get tiers: tier 0 word spaces (stretch to Maximum, shrink to Minimum), tier 1 letter spacing
  (per gap), tier 2 glyph scaling (per box), with craft's default `tier_cost`. Ragged paragraphs: no tiers, no shrink.
- Roman Hanging Punctuation: `Unit.hang` (fraction from `hang_fraction`, JS `HANG_FULL`/`HANG_HALF`: `. , ' "` quotes,
  guillemets, `- ‐ ‑` and soft hyphen whole; `: ; – — … * ~` half); a break after a mark gets `Item.hang` = fraction
  × width, a box starting a line too; hyphen penalties (automatic, discretionary) hang the hyphen wholly.
- Single-line (`single_line`): `Sums` add every tier; `natural` subtracts both hangs.
- `Para::composes` now also takes paragraphs with Justification other than Photoshop's defaults or with hanging on
  (Single-line included). The fast path is unchanged otherwise (whole upstream text suite unchanged).
- The paragraph's space width (JS `makeContext`: the first space, else 0.9 × a hyphen) and "left to right" go into
  the new `Para.line_set` (`justify::LineSet`).

### Setting a line (`crates/text/src/layout/justify.rs`, new)
- `set_line` ports JS `setLine` exactly: a justified line fills its measure (+ hangs − hyphen) by word spacing to
  Maximum, then letter spacing, then glyph scaling, then word spacing past Maximum (letter spacing with no space); or
  closes up word → letter → glyph to the Minimums (beyond: overflows). A ragged line takes the Desired values. A one-
  word justified line with Single Word Left/Center/Right is not stretched, only moved.
- `Para::justify_composed` (hook in `place_line`, after `place_hyphen`, before B2's `snap_line`) measures the placed
  line from its clusters (content = clusters before the trailing whitespace/control characters; word spaces are
  U+0020 and U+00A0 clusters; gaps = content clusters − 1), finds the hanging marks, decides justified (justified
  alignment and not the paragraph's last line, or Justify All), and calls `apply_justification`.
- `apply_justification(out, LineStart{c0,g0,d0}, spaces, x_s, &LineAdjust{word_px, letter_px, glyph_scale}, shift,
  hyph)`: clusters, glyphs (by text range, else position), decorations and the hyphen move; glyph scaling sets
  `GlyphFace.x_scale` on the line's faces (the renderer multiplies it into the horizontal scale); the drawn hyphen
  gets its own unscaled face (JS: the hyphen is unscaled). Returns the start and end shifts, so `LineInfo.x0/x1` are
  the set extent (B3's "x1 is parley's unjustified extent" no longer holds for these paragraphs).
- Placement shift: justified lines start at the edge minus the start hang (+ single-word shift); ragged lines keep
  parley's alignment and move by their spacing change and hangs (left −start hang; centre −Δ/2 + (end−start)/2;
  right −Δ + end hang; Justify Center/Right last lines like centre/right).
- Paragraphs set here are aligned **Left** by parley (`Para::alignment` hook), so parley never justifies them and the
  Justify All `justify_line` is skipped for them. Right-to-left paragraphs (any RTL script) are not set here: they
  keep parley's alignment and justification, as before.

### Choices recorded
- Spec puts `apply_justification` in `lines.rs`; it lives in the new `justify.rs`, with a 3-line hook in `lines.rs`
  (keeps upstream hooks small).
- Breaker estimates vs. the set line: the breaker only chooses breaks; the line is set from its exact placed widths
  (as JS measured `lineRecord` exactly). The letter gaps at line starts are approximated in the breaker (`hang`
  gives back the gap width, not its tier-1 elasticity).
- A line before a forced line break (U+0003/U+2028) inside a justified paragraph is justified, as the JavaScript
  Pigment (and Photoshop) did; the breaker still rates it as a ragged line (fill), as B3 does.
- Glyph scaling of word spaces: they scale with the line (JS scaled the whole line by g).
- Whole-pixel layers (Fractional Widths off / System Layout): B2's `snap_line` runs after the justification, so a
  justified line may end up to about 0.5 px per glyph off the edge (as before on the parley path).

## Not done (and why)
- Single-line justified paragraphs with default settings and no hyphenation stay on the fast path (parley justify,
  stretch only), to keep old documents' breaks (B3's rule). Turning on any Justification change, Hyphenate or
  hanging composes them.
- Area type: not composed (B3), so no tiers or hanging there.
- RTL paragraphs: no B4 setting (parley's justification, no hanging).
- craft's emergency rating: a justified paragraph of words wider than its box (e.g. one long word in 60 px) prefers
  emergency breaks over very loose hyphenated lines (all KP passes fail with Letter Spacing 0/0/0). Not changed:
  craft-libs is pinned; letter-spacing stretch (Justification dialog) lets such lines hyphenate.
- UI (Justification… dialog, Roman Hanging Punctuation menu row) is B5.

## Files
New: `crates/text/src/layout/justify.rs`, `crates/text/src/layout/justify_tests.rs`.
Changed (Pigment's own): `crates/text/src/layout/compose.rs`, `compose_tests.rs`.
Hooks into upstream files (all in docs/FORK.md, "Justification and Roman Hanging Punctuation (typography, part 4)"):
- `crates/text/src/layout.rs`: `mod justify;`; field `GlyphFace.x_scale`.
- `crates/text/src/layout/shaping.rs`: field `Para.line_set` + init; `alignment`: `_ if self.sets_lines() =>
  Alignment::Left`.
- `crates/text/src/layout/lines.rs`: `place_line`: `let hyphen = self.place_hyphen(..)`, the `justify_composed`
  call and its `set.is_none()` guard on the Justify All `justify_line`, `x0 += set.0`; `emit_run`: `x_scale: 1.0`.
- `crates/text/src/render.rs`: `glyph_xform`: `hs *= face.x_scale`.

## Tests
Resumed after a container restart (19:38 UTC): the work above was in the tree, uncommitted; the checks were run
again from scratch, and nothing had to change.

New, `crates/text/src/layout/justify_tests.rs` (20, all pass):
- `set_line` (the JS `setLine` port, numbers): `a_justified_line_stretches_its_word_spaces_first`,
  `past_the_word_maximum_letter_spacing_then_glyph_scaling_stretch`, `a_justified_line_closes_up_to_the_minimums_and_no_further`,
  `ragged_lines_take_the_desired_spacing_and_the_identity_changes_nothing`, `single_word_justification_aligns_or_spreads_a_lone_word`,
  `hang_fractions_are_photoshops`.
- The breaker: `a_hanging_period_lets_a_line_hold_its_word`, `justified_word_spaces_close_up_so_a_line_holds_one_more_word`,
  `desired_letter_spacing_widens_the_measured_line`.
- Layouts (spec row 17 and 18 tests): `an_opening_quote_hangs_into_the_left_margin` (first glyph left of the box by
  about its advance), `justified_lines_end_flush_with_a_period_or_comma_hanging_past_the_edge`, `an_em_dash_hangs_by_half`,
  `a_hyphen_at_a_hyphenated_break_hangs_wholly`, `justified_word_spaces_stay_between_the_minimum_and_maximum` (3-line box,
  80/100/133), `default_letter_and_glyph_settings_leave_letters_unchanged` (Letter 0/0/0, Glyph 100/100/100),
  `glyph_scaling_scales_outlines_and_keeps_lines_flush`, `a_lone_word_centres_with_single_word_justification_center`,
  `ragged_text_takes_the_desired_word_spacing`, `carets_lines_and_underlines_follow_the_justified_line`,
  `a_justified_first_line_keeps_its_indent_and_ends_flush`.
- Changed: `compose_tests.rs` (B3's): the new `Setting` and `Unit.hang` fields.
- The spec's "dialog validation rejects min > desired" is B5's (the dialog).

Runs (all `cargo nextest run --profile ci`, the brief's variables, craft-fonts cc9269c):
- `-p photocraft-text`: 408 passed, 6 skipped.
- `-p photocraft-io --features photocraft-io/heif`: 1480 passed, 14 skipped.
- `-p photocraft-engine --features photocraft-io/heif --lib --bins --tests`: 5055 passed, 1 failed, 26 skipped. The
  failure is the known container-only `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`
  (timing: "300ms: stopped 56 s after the cancel", 42 s alone; PKG-merge-engine, A2, P1a, P2, F1 notes; green in CI
  on B3's run 46179313424).
- `-j 3 -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests`: 3848 passed, 1 failed, 6 skipped; the failure was
  `example/flat_open_bench tests::rows_identify_the_process_peak_reading` "No such file or directory" (its example
  executable was deleted mid-run while the disk was at 6 GB free); run again alone, it passes.
- `cargo fmt --all -- --check`, `cargo clippy -p photocraft-text --all-targets -- -D warnings`,
  `python3 pigment/scripts/pigment-rebrand.py --check`: clean. No engine command, crate, preference or panel command
  was added (no panic hunt or xtask runs needed).

## Commits
- `49b694ff` Pigment justification and Roman Hanging Punctuation in the type layout (B4), text and docs: word, letter
  and glyph tiers between the Justification Minimum and Maximum, Desired spacing for ragged lines, Single Word
  Justification, marks hanging into the margins (pushed; CI on it not waited for).

## For the next package (B5)
- Dialog keys: `type.setStyle {"justification":{"wordSpacing":[..],"letterSpacing":[..],"glyphScaling":[..],
  "singleWord":"justify|left|center|right"},"autoLeading":..}` (B1's names); the layout now honours them all.
  `type.hangingPunctuation` toggles hanging (B1); it now hangs.
- Lists (B5, row 14): marker glyphs appended in `layout.rs` after the first line: if you put them in a composed
  paragraph's line, add them after `justify_composed` ran (or they move with the line's clusters by position).
- `lines.rs` hook order now: `place_hyphen` (B3) → vertical squeeze → `justify_composed` (B4) / Justify All
  `justify_line` → `snap_line` (B2) → vertical rotation.
- `GlyphFace.x_scale` is a new public field: anything building a `GlyphFace` must set it (1.0).

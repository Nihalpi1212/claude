# PKG-port-review-BR1: review of group BR1 (B9 smart-guide spacing, B10 Blur Gallery effects, B11 Path Blur, B12 Lens Correction workspace, B13 Shake Reduction)

Reviewed on `claude/pigment-photocraft` at `13f499f` (B13's last commit), against PORTS.md, PORTS-B rows 22-28 and 35,
and REBASE-BR1 (which wins). I judged from the code, then ran the group's tests and added tests where a claim was
not covered.

## CI at the start

`gh run list` at about 07:45 UTC Nov 29: every finished run of the group was green or cancelled by a later push (B9
84f47c0, B10 3d64979, B11 65d93e9 and 9081bba, B13 5867a1a green; B10 013f175 and B12 39d7f97 and 3eac0c1
cancelled). B13's engine (3464ce8) was in progress and B13's interface (13f499f) pending. Nothing was red.
**Check first:** this review's runs, 72ec6df (cancelled by the next push) and 5540724.

## Commits

- `72ec6df` Pigment review BR1, Blur Gallery pins (B10), interface and engine (the pins fix, its two harness tests,
  the engine's mode and `.pigment` tests, FORK.md).
- `5540724` Pigment review BR1, Shake Reduction in Pigment 0.4 documents (B13), io (the legacy mapping, its test,
  FORK.md).

## Found and fixed

1. **Major, pre-existing upstream bug that B10 depends on: Blur Gallery pins could not be added or dragged on the
   canvas.** `dialogs/blur_pins.rs::overlay` showed the framework's `BlurPinsOverlay` with `.show(ui)` inside a
   `scope_builder(max_rect)`. The overlay measures `Vec2::ZERO`, so it got a zero rect, its parts were never hit and
   no press on the image reached it. In the app, Field, Iris, Spin and Tilt-Shift kept their one starting pin: no
   new pin, no pin drag on the image (only the panel's sliders worked). B11 had seen this in a throwaway test and
   left it to "confirm in the running app". Confirmed with two new harness tests through the real canvas and dialog
   (`dialogs/blur_pins/canvas_tests.rs`): both failed before the fix and pass after it.
   **Fix:** `BlurPinsOverlay::...show_at(ui, at)`, as Path Blur's overlay does. One line in an upstream file,
   listed in FORK.md under B10's table. Commit `72ec6df`.
2. **Minor gap (B13 against the JavaScript Pigment): a Pigment 0.4 Shake Reduction smart filter was dropped on
   open.** The legacy importer (`crates/io/src/legacy_pigment/filters.rs`) had no `shake-reduction` arm, so it
   reported "smart filters Pigment does not have were left out" although B13 now has the same filter with the same
   four keys. **Fix:** the arm, clamped to the command's ranges, unknown Source Noise read as auto; io test
   `shake_reduction_maps_to_its_command`. FORK.md (Shake Reduction section). Commit `55407245`.

## Checked and found sound (with the tests that show it)

- **Modes and depths.** None of the packages tested anything but RGB (algo tests at RGB8/F32). New engine test
  `gallery_fx_params/modes_tests.rs::every_new_filter_runs_in_each_mode_and_depth_as_one_step_and_keeps_alpha`: Iris
  (bokeh, grain), Tilt-Shift (bokeh, uniform noise, highlights), Spin (strobe, mono noise), Path Blur (knots, end
  speeds and shapes, Centered off, Rear Sync, strobe, noise), Lens Correction (greenMagenta) and Shake Reduction, in
  RGB 8/16/32, Grayscale 8/16, CMYK 8 and Lab 8: each runs, is one history step, finite, in range below 32-bit,
  alpha kept, changes the layer (Shake Reduction may find no trace on the small sample), undo and redo exact. Passes.
- **`.pigment` round trip.** `modes_tests.rs::the_new_smart_filters_survive_a_pigment_save_and_open`: all six as
  smart filters on one smart object, 8 and 16 bit, saved with `photocraft_format::save_to_bytes` and read back:
  the filters and params are equal and the opened document re-renders the same pixels after an edit. Passes.
- **PSD.** No Blur Gallery, Lens Correction or Shake Reduction smart-filter mapping exists in `crates/io/src/smart_map*`
  (upstream's); PSD export omits unmapped live filters with a warning, as before the group. Recorded by B10-B13; not
  changed.
- **Hostile input.** The new readers are engine param parsers (no file readers): `gallery_fx_params::effects` and
  `path::extras` clamp every number and count (flashes 1-100, knots 64, paths 16, speeds 0-500, anchors ±10
  bounds), `shake_cmds::validate` refuses bad new calls and `options` clamps stored ones. The packages' tests cover
  NaN/∞/1e300/wrong types; the panic hunt passed for B10, B11, B12 and B13 (run by them; this review changed no
  command).
- **Back-compat.** With no new keys the five Blur Gallery commands build the plain upstream variant (tested bit for
  bit in algo and engine); `BlurPath`, `PathBlur` and the five variants' struct literals are untouched.
- **B9's snap.** `snap_spacing::snap_rect` falls back to `cx.snap_rect` unless a spacing position is in reach, and
  only replaces an axis's offset when closer; the lines drawn are those the final box aligns on exactly.
  `boxes()` excludes exactly `snap_ui::moving_set` and the Background, cached by document, revision and set.
- **Hooks.** Every upstream line the group changed is listed in FORK.md (checked against `git diff dada9d7 HEAD`).

## Not fixed (recorded for the next group)

- **Minor, B13:** the Blur Trace row estimates in the dialog's pass (luma plane of the whole search area, tile
  ranking, three 512² cepstra). The cache is keyed by bounds, so dragging Blur Trace Bounds re-estimates on every
  value; on a 20+ MP layer that stalls the dialog. Cheap fix later: cache the luma plane and the averaged cepstrum
  (both independent of the bounds when there is no selection) and only redo the annulus search, or run it as a job.
- **Minor, B12:** re-editing a Lens Correction smart filter (double-click in Layers) opens upstream's generic
  parameter dialog, not the workspace (`panels/smart_ui.rs::open_editor` routes only Camera Raw, Filter Gallery and
  Liquify to their workspaces). It works (greenMagenta is a row there too); the workspace would need its own
  `open_smart_filter`. The workspace also opens with the command's defaults every time (the generic dialog
  remembered the last values); Photoshop opens with defaults and offers "Previous Correction". Recorded by B12.
- **Minor, B13:** `shake_cmds::validate` refuses any key it does not know (`layer`, `target`, `coalesce` allowed). The
  dialog, the journal, Actions playback (which strips its private keys) and the smart-filter path all pass; a
  script or the AI assistant adding an unrelated key gets `BadParams`, unlike most filters.
- **Not in the spec (B10, B12): the legacy importer still maps no Blur Gallery or Lens Correction smart filter** from
  Pigment 0.4 (JS `field-blur`, `iris-blur`, `tilt-shift`, `spin-blur`, `path-blur`, `lens-correction`). The
  shapes differ (JS pins `rx/ry/rotation`, Tilt-Shift `focus/fade`, `bokeh`/`noise` objects, `paths[].points` as
  `{x,y}` with `endSpeeds`, Lens `chromaRC/BY/GM`, `vignette`, `edge: transparent|repeat|wrap|background`), and
  upstream's R/C and B/Y signs are the opposite of JS's (`chromaGM` is the same sign, B12's notes). A mapping
  needs JS fixtures (the L group's generator) to check against.
- **Upstream, not ours:** `ui-parity.md:172` and `gaps.md:90` still describe the pre-BR1 state; they are upstream's
  documents. Pigment's `docs/parity/README.md` rows 169-175 and 201 say "Done in 0.6".

## Checks

All with `-j 4` (nextest `-j 3` for the whole interface suite), `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
CARGO_PROFILE_TEST_STRIP=symbols`, `TMPDIR=/dev/shm/pt` and CI's `CRAFT_I18N_DIR`/`CRAFT_FONTS_DIR`, one cargo process
at a time.
- algo, the group's tests (`gallery|lens|shake`): 80 passed.
- engine, the group's tests (`gallery_fx|lens|shake`): 41 passed; the new `modes_tests`: 2 passed.
- io, `legacy_pigment`: 79 passed (with the new Shake Reduction mapping test).
- interface, the group's tests (`snap_spacing|gallery_fx_ui|path_blur_ui|lens_correction_ui|shake_ui|blur_pins`):
  35 passed and the 2 new pins tests failed before the fix; after it `blur_pins|gallery_fx_ui|path_blur_ui` 16 of 16.
- interface, whole suite (`nextest --profile ci -j 3 --lib --bins --tests`): 3916 passed, 6 skipped, 1 failed:
  `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text` ("not enough working memory" for a
  radius-99999 Gaussian Blur). It fails here alone too now, with 14 GB available but 8 GB of page cache after the
  builds: the working-memory budget (`raster/src/memory/system.rs`, cgroup `memory.current`) reads this container's
  state. B11-B13's full runs passed it and nothing in this review touches it; CI decides.
- `cargo fmt --all -- --check`: clean. `cargo clippy -D warnings`: engine `--lib --tests`, io `--lib --tests`,
  interface `--lib --bins --tests --features photocraft-io/heif`: clean.
- `python3 pigment/scripts/pigment-rebrand.py --check`: clean.
- Not run: the panic hunt (no command changed in this review; B10-B13 ran it), xtask layers/panel-commands/scorecard
  (no crate, preference or panel command), CI's `clippy --workspace --all-targets`.

## For group BR2

- **Canvas controls:** show a Pigment or framework canvas control with `show_at(ui, rect)`, never `.show(ui)` in a
  scope: a control that measures zero gets a zero rect. `dialogs/blur_pins/canvas_tests.rs` and
  `path_blur_ui/tests.rs::harness` are working harnesses for real canvas presses under a modal dialog (keep the
  pressed points ~300 px left of the window centre so they miss the dialog).
- B14's Focus Area and B16/B17 canvas tools can copy `path_blur_ui.rs` (interactive Component) and
  `lens_correction_ui/` (a Pigment FullWindowWorkspace).
- B13's follow-up (trace region rectangles on the canvas) is open; `path_blur_ui.rs` is the model.
- The engine's container-only timing failure `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`
  is still recorded by every package of BR1; CI passes it.

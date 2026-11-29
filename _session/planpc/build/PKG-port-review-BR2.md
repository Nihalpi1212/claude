# PKG-port-review-BR2: review of group BR2 (B14 Focus Area and Object Aware, B16 Object Selection modes, B15 shape patterns and polygon smoothing, B17 Adjustment Brush and leash, B18 Scripted Patterns)

I reviewed `claude/pigment-photocraft` at `46c6448b` (B18's last commit) against PORTS.md, PORTS-B rows 29-34 and
36-38, and REBASE-BR2 (REBASE-BR2 wins where the two differ). I read the code first, then ran the group's tests and added a test for
each defect. Each new test failed before its fix.

## CI at the start, and a red run

`gh run list`: B14 (7a9d7d31), B16 (a6d38978), B15 (aa2c716e, d7a7d6b0) and B17 (2dd0848c) are green. 1b94cf5a was
cancelled by the next push.
**B18's engine commit 5fa3c09a is red:** `photocraft-automation workspace::tests::registry_filesystem_path_params_are_classified`
failed, with "filesystem path parameters in the command registry need an automation policy: ["edit.fill"]". B18 put
`"path"` (Place Along Path's document path) into `edit.fill`'s params doc. Upstream's guard test reads any `path` key
as a host file. B18 never ran the automation crate's tests. B18's interface commit 46c6448b was still running when I
looked, and it fails the same way. Fixed (finding 1).

## Commits

- `abfe8e32` Pigment review BR2, shape patterns in PSD and Paste Fill (B15) and Object Aware in .atn (B14), io and
  engine.
- `01516e22` Pigment review BR2, automation guard for `edit.fill` (B18) and the Fill dialog's remembered script,
  tests and docs (FORK.md for every hook of this review).
- I did not wait for CI on either push. **Check the runs on abfe8e32 and 01516e22 first.** 5fa3c09a and 46c6448b are
  red for finding 1 only.

## Found and fixed

1. **Blocker (CI red), B18: the automation guard test fails on `edit.fill`.** `crates/automation/src/workspace/tests.rs`
   `documents_filesystem_path_params` now lists `edit.fill` among the commands whose `path` is a document path, next to
   `path.stroke` and `shape.create`. `authorize_engine_command` needed no change: `script.path` is a path name, not a
   file.
2. **Major, B15 (row 32's PSD round trip): a pattern-filled shape with no stroke reopened from PSD as a Pattern Fill
   layer with a vector mask, not as a shape.**
   - Cause: Pigment's export wrote `PtFl` and `vmsk` with no `vstk`. Upstream's `psd_import::soft_shape_fill` then
     turned it into a fill layer. Upstream did this because its shape renderer could not draw patterns.
   - Effect: after a save and reopen, the Shape tools' bar, its Pattern tab, Shape Properties and `shape.edit` no
     longer worked on the layer.
   - B15's PSD test missed it for two reasons: it only had a shape with a stroke (so `vstk` was present), and its
     fixture cache was drawn by `photocraft_vector::render_shape`, so the pattern was transparent and the "looks the
     same" check compared transparent with transparent.
   - **Fix:**
     - `vector_map::shape_blocks` writes a `vstk` (stroke off, fill on) for a pattern-filled shape, as Photoshop's
       shapes carry one.
     - A shape with no stored pixels (32-bit files) and a pattern paint is no longer drawn transparent.
       `psd_import::render_pattern_shapes` (in `finish_import`, after the document's patterns are read) draws it with
       `compose::shape_pattern::render_shape`.
   - **Tests:**
     - New io test `a_pattern_filled_shape_without_a_stroke_reopens_from_psd_as_a_shape_showing_its_pattern`, at 8
       and 32 bit.
     - The old fixture now draws its cache from its patterns, so the comparison means something.
3. **Minor, B15: Paste Fill and Paste Complete Stroke onto a shape in another document did not bring the pattern.**
   The pasted shape was transparent and saved without its pattern. B15 recorded this as open.
   - **Fix:** `vector_cmds/shape_pattern::pasted` finds the pattern in the document it was copied from, else in the
     library. `paste_shape_fill` and `paste_shape_stroke` copy it in through `with_shape_patterns`, in the same step.
   - Test `pasting_a_pattern_paint_into_another_document_copies_the_pattern`: one step with the right label, the
     pattern present, the paint drawn, and undo removes it.
4. **Minor, B14: an Object Aware Select and Mask step was exported to `.atn` as Color Aware.** `fields_to` ignores
   `refineMode`, so the step replayed differently in Photoshop. Neither descriptor carries the mode.
   - **Fix:** `steps_image::has_refine_strokes`, which both `refineSelectionEdge` and `smartBrushWorkspace` consult, is
     also true for a `refineMode` other than `color`, so the step is skipped, as a scripted Fill is.
   - Test `an_object_aware_select_and_mask_step_is_not_exported_as_color_aware`.
5. **Not a defect, B18's recorded open item:** a remembered Place Along Path in a document without a path does not
   give an engine error on OK. When the form loads, the framework drops a remembered choice that its row greys
   (`ParamDialog` `retain_fitting` / `Param::accepts`), so the dialog shows Script None and OK fills the plain
   pattern. I first added a guard in `fill_ui::check`, then took it out once the test showed the framework already
   does this. The test remains as a regression check:
   `fill_script_rows::tests::a_remembered_place_along_path_without_a_path_falls_back_to_none`.

Every hook is listed in FORK.md, in the package sections (B14, B15 and B18 tables).

## Checked and found sound

- **B14.**
  - Focus Area calls without the new keys run upstream's body. The new keys are strict and the old ones still clamp.
  - `output.rs` is a verbatim move of `refine_edge`'s block.
  - Auto range and Auto noise give upstream's bytes when given numbers.
  - Object Aware's halo keeps tiles exact.
  - The dialog's preview runs the same command on a copy of the document.
  - OK is one journaled step, and Cancel leaves the document alone.
  - The Refine Mode radio is blocked by craft-libs, recorded with the request.
- **B16.**
  - `object_select` is still byte-identical (the rectangle wrapper).
  - Lasso points are bounded (3 to `MAX_EDIT_POINTS`, finite, ±1e7).
  - A plain-region subtract uses the Lasso's own coverage.
  - The tool's lasso shares the retouch family's `LassoTool`, and Patch and Content-Aware Move are unchanged.
  - Hard Edge was correctly dropped as upstream's.
- **B15.**
  - The pattern object form is strict (scale, angle and phase ranges; id or name required).
  - `fill_json`'s object form has no readers that expect a string.
  - Undo of `shape.create` or `shape.edit` also removes the embedded pattern (tested at 8, 16 and 32 bit).
  - The smooth flags use serde defaults and are not written when off.
  - `fillet` caps an infinite radius.
  - `.pigment` keeps polygons live, and PSD writes them as their outline (as the spec says).
- **B17.**
  - The first stroke and the layer's creation are one History state (coalesce key), and undo and redo are exact.
  - Every `layer.newAdjustmentLayer.*` kind matches `adjustment_kind`.
  - Subtract and ⌥ are refused with no layer.
  - A selection limits the paint.
  - The leash preference is validated and read, and the scorecard is regenerated.
- **B18.**
  - Every script key is strict.
  - The seed is drawn in `Session::dispatch` before the journal, so recordings replay.
  - The copy limit is an error.
  - Memory is checked before allocation, and rendering is a cancellable job.
  - `.atn` export leaves scripted Fills out.

## Checks run (all with CARGO_INCREMENTAL=0, CARGO_PROFILE_DEV_DEBUG=0, CARGO_PROFILE_TEST_STRIP=symbols, TMPDIR=/dev/shm/pt, CI's CRAFT_I18N_DIR and CRAFT_FONTS_DIR)

- `photocraft-io` nextest `--lib --bins --tests`: 1489 of 1489 passed after the fix.
- algo, engine, vector and compose nextest `--profile ci -j 4 --lib --bins --tests --features photocraft-io/heif`:
  6870 run, 6867 passed. Three failed:
  - `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`, the container-only timing failure;
  - my two new engine tests, which were compiled in before their fixes and so show the defects.
  - Rerun with the fixes (engine atn, shape_pattern, vector_cmds, refine and focus tests): 439 of 439 passed.
- Interface whole suite (`nextest --profile ci -j 3 --lib --bins --tests --features photocraft-io/heif`): 3967 run,
  3966 passed, 6 skipped. The one failure was my first version of the Fill test (finding 5), which assumed the
  remembered choice survives.
  - Rerun of the Fill dialog's tests (`fill_script_rows`, `fill_ui`): 38 of 38 passed.
  - `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text` passed in this container this time.
- `photocraft-automation` nextest `--lib --bins --tests`: 279 run, 278 passed.
  - `registry_filesystem_path_params_are_classified` passes with the fix.
  - The one failure, `it mcp_wait::a_waited_command_reports_progress_serves_other_calls_and_cancels_cleanly` (a
    radius-1000 Gaussian Blur over a big document, timing), fails in this container only. CI passed it on 5fa3c09a,
    whose only failure was the registry test. This review does not touch it.
- Panic hunt (`cargo test -p photocraft-engine --test panic_hunt -- --ignored`): passed.
- `python3 scripts/pigment-rebrand.py --check`: clean.
- clippy `-D warnings` on the interface and automation (`--lib --tests --features photocraft-io/heif`): clean.
- `cargo fmt --all -- --check`: clean. clippy `-D warnings` on io and engine (`--lib --tests`): clean.

## Left open, for the next group or the project's owner

- The three craft-libs requests stand:
  - B14: Refine Mode in Select and Mask;
  - B15: smoothing boxes in `CreateShapeDialog` and `ShapePanel`;
  - B17, optional: a colour on `StraightLinePreview`.
- **Pigment 0.4 documents (legacy importer):**
  - a pattern-filled JavaScript shape without a vector mask still opens as a Pattern Fill layer with a vector mask,
    with its stroke dropped and a note;
  - a pattern stroke on a shape still draws transparent (`legacy_pigment/layers.rs` draws its cache with
    `CompiledShape`).
  - Now that shapes render patterns, both could stay shapes: draw the cache through
    `compose::shape_pattern::render_shape` once the document's patterns are known.
- Other importers still draw a shape's pattern as transparent: PDF, Affinity, SVG, `shape_split` for stroked shapes
  with clipped layers, and channel refs (B15's list). PSD is now fixed.
- B16: Escape, Enter or Backspace on a lasso outline left open between ⌥-clicks does nothing (upstream's Patch gap).
- B18:
  - there is no `.atn` form for scripted Fills;
  - JavaScript seeds (mulberry32) do not reproduce;
  - a Place Along Path with copies at up to 100× scale can render slowly (cancellable as a job; synchronous CLI runs
    can't be cancelled).
- B17: Photoshop's default leash colour and the Adjustment Brush's toolbar position still need checking against a
  Photoshop sample.
- **For whoever adds an engine param named `path`, `file`, `profile`, `input` or `output`:** run
  `cargo nextest run -p photocraft-automation --lib` (finding 1).

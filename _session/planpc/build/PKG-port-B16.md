# PKG-port-B16: Object Selection modes (row 34)

Built on `claude/pigment-photocraft` after `7a9d7d31` (B14's interface commit), against PORTS-B row 34 and
REBASE-BR2 "B16" (which wins). Group BR2's second package (the spec's order: B14, B16, B15, B17, B18).

## Commits (pushed to `claude/pigment-photocraft`)

- `1b94cf5a`: Pigment Object Selection Lasso mode and Object Subtract (B16), algo and engine.
- `a6d38978`: Pigment Object Selection Mode and Object Subtract (B16), interface and docs.

I did not wait for CI on the last push.

## CI at the start

At 10:05 UTC Nov 29 the newest finished run, on `f49808da` (B14's engine commit), was **green**. The run on
`7a9d7d31` was still in progress. Nothing was red, so there was no fix first.

## What I built

### Algorithm and engine (commit `1b94cf5a`)

- **`grabcut::object_select_in(sampler, canvas, bounds, inside: &dyn Fn(i32, i32) -> bool, work_px)`**
  (`crates/algo/src/segment/grabcut.rs`, an upstream file): Object Selection over any drawn region. GrabCut's
  probable foreground is where `inside` holds and the rest of the padded window is background, as the rectangle mode
  does with its rectangle. `object_select` is now the rectangle wrapper. Its body is upstream's, with
  `&& inside(cx, cy)` added to the trimap test, so the rectangle gives the same bytes (tested through the engine).
- **`select.object` new keys** (`crates/engine/src/cmd/smartselect_cmds/object_lasso.rs`, a new Pigment child module):
  - `"lasso":[[x,y],…≥3]`, in place of `rect`: the object inside the outline.
    - Even-odd at pixel centres, with one pass over the edges per row (`Inside`, a cached row of crossings).
    - At most `select_mask_edits::MAX_EDIT_POINTS` points, of finite numbers within ±1e7.
    - It goes through `check_sampled_pixels` over the outline's bounds, like `rect`.
    - Hard Edge (upstream's `object_edge`) shapes the result.
  - `"objectSubtract":bool=true`. When it is false and the mode is `subtract`, the drawn rectangle or outline itself is
    removed, with no GrabCut. The outline is the Lasso's anti-aliased polygon (`polygon_window` with the canvas
    origin), so it gives the Lasso tool's bytes (tested). This is one "Object Selection" step. An outline off the
    canvas changes nothing (`changed: false`, no step). The key is ignored in the other modes and for a `point`.
  - Both keys are strict (`BadParams`, `null` included). `lasso` together with `rect` or `point` is an error.
  - The hook is one line at the top of `object_selection` (after the mode refusal): `object_lasso::try_run` takes
    `lasso`, and `rect` with `objectSubtract: false` in subtract mode. Every other call runs upstream's body unchanged.
  - The spec string lists the keys.

### Interface and docs

- **`ToolOptions.object_mode: ObjectMode { Rectangle (default), Lasso }`** and **`object_subtract: bool`** (default on,
  `#[serde(default = "yes")]`). Both are appended at the end of the struct and of its `Default` (B15 and B17 append after
  them). `ObjectMode` sits after the struct and is re-exported from `state`.
- **The options bar** (`tools/retouch_ui/bar/object_mode.rs`, new, and `bar/select.rs`):
  - a Mode menu (Rectangle, Lasso) after the operation buttons;
  - an Object Subtract check box after Hard Edge;
  - the hint follows the Mode ("Draw a lasso around the object" in Lasso mode).
- **The tool** (`tools/retouch_ui/object_lasso.rs`, new, plus hooks in `canvas/tools/retouch.rs`):
  - In Lasso mode the drag draws with `RetouchTools.lasso`, the framework `LassoTool` that Patch and Content-Aware Move
    use. No new collector was written.
    - Its operation is the bar's (it was always New before, and Patch and CAM still get New).
    - ⇧ adds and ⌥ subtracts, as the lasso latches them at the press. Straight segments with ⌥ work as in the Lasso.
  - The closed outline (`SelectEvent::Commit` with a polygon) calls `finish_object_lasso`. It runs one
    `select.object` with `lasso`, `mode`, `sampleAllLayers`, `hardEdge` and `objectSubtract`, after the Indexed and
    Bitmap refusal, as the rectangle does.
  - **A click keeps the Rectangle mode's click** (the Object Finder's object, or a Quick Selection dab with Object
    Finder off). The lasso reports a click only as a Deselect, and only in New. So `LassoClick` keeps the press point
    and keys. When a release closed nothing and left no outline open, `finish_object_selection(app, at, at, mods)`
    runs.
  - `LassoProbe` is what the lasso sees. For Object Selection's lasso it reports no "inside the selection" and no
    floating piece, so the lasso never starts its own selection drag (see choice 1).
  - Switching the Mode back to Rectangle drops an outline left open between clicks.
  - The cursor shows an open outline's operation badge.
- `finish_object_selection` (the rectangle) sends `objectSubtract` too.
- **Reset Tool** (and tool presets, which share `option_keys`) cover `object_mode` and `object_subtract`
  (`tools/tool_reset.rs`; upstream's `every_option_belongs_to_a_tool` requires it).
- `docs/FORK.md`: a new section, "Object Selection › Mode (Rectangle or Lasso) and Object Subtract", with the hooks
  table.
- `docs/parity/README.md`: the row "Object Selection: Lasso mode, Object Subtract, Hard Edge" now reads done in 0.6.

## Spec rows

Row 34 is **done**:
- **Mode (Rectangle / Lasso): done**, in the engine (`lasso`) and in the tool (the bar's Mode and the lasso drag).
- **Object Subtract: done**, in the engine (`objectSubtract`) and in the bar. It applies to rectangles and outlines.
- **Hard Edge: not rebuilt** (dropped by REBASE-BR2). It is upstream's (#12855), measured against the reference
  application, and upstream's semantics win. The spec's "threshold at 0.5" and "only 0/255 alpha" test are not carried.
  The lasso path uses upstream's `object_edge`, so Hard Edge works there too (tested: off differs from on and reaches
  further, and on is the default).
- Sample All Layers and Object Finder were already upstream's.

## Choices recorded (where the spec, REBASE and the code differ)

1. **A press inside the selection in Lasso mode never becomes the lasso's selection drag.** `LassoTool` drags the
   selection on a plain New press inside it. Object Selection already decides that itself (`drags_outline`:
   Object Finder on, New, no floating piece, #12853, measured upstream). So in Lasso mode:
   - with Object Finder on, a plain press inside drags the outline exactly as in Rectangle mode;
   - otherwise the press draws an outline, as Rectangle mode draws a rectangle there.
   - ⌘ is still the Move stand-in's.
2. **REBASE-BR2's `finish_object_lasso(app, points, operation)` lives in `retouch_ui::object_lasso`** (a Pigment
   file), not in `retouch_ui.rs`. `drain` hands Object Selection's lasso events to `object_lasso::drain` before its own
   loop, a one-line hook instead of a branch inside the loop.
3. **A plain-region subtract skips the "no pixels to sample" check.** It samples nothing, so subtracting a drawn
   region from the selection works on an empty layer too. The object search keeps the check (and its error off the
   canvas, like `rect`).
4. **The bar's operation reaches the lasso** (`state.lasso.operation(bar)` for Object Selection). Before this package
   the retouch lasso was always New. Patch and Content-Aware Move keep New.
5. **REBASE line numbers checked against the tree** (after groups A, P, FU, BT, BR1 and B14):
   - `object_selection` is at :411, `object_edge` at :363 and the spec string at :617;
   - `grabcut::object_select` at :90;
   - `finish_object_selection` at `tools/retouch_ui.rs:590`;
   - `retouch.rs`: `lasso` at :35, `drain` at :112 and `lassos()` at :154;
   - `bar/select.rs:34-45`, as REBASE says.

## Hooks into upstream files (all in FORK.md)

- `algo/src/segment/grabcut.rs`: `object_select` wraps the new `object_select_in`; `&& inside(cx, cy)` in the trimap test.
- `engine/src/cmd/smartselect_cmds.rs`: the `object_lasso::try_run` line in `object_selection`, `mod object_lasso;` and
  its tests module, and the spec string.
- `ui-egui/src/state/tool_options.rs`: the two fields at the end of the struct and of `Default`, and the `ObjectMode` enum.
- `ui-egui/src/state.rs`: `ObjectMode` in the re-export.
- `ui-egui/src/canvas/tools/retouch.rs`:
  - the `RetouchTools.object_lasso` field and the `RetouchTool.lasso_probe` field;
  - the lasso's operation set in `tool`;
  - `lassos()`;
  - the rectangle press skipped in Lasso mode, and the press recorded;
  - `lasso_probe` in the lasso passes;
  - the release and cancel lines;
  - the `drain` line;
  - the cursor arm.
- `ui-egui/src/tools/retouch_ui.rs`: `mod object_lasso;`; `objectSubtract` in the rectangle call.
- `ui-egui/src/tools/retouch_ui/bar.rs`: `mod object_mode;`. `bar/select.rs`: Mode, Object Subtract, the hint.
- `ui-egui/src/tools.rs`: the tests module.
- `ui-egui/src/tools/tool_reset.rs`: `object_mode` and `object_subtract` in Object Selection's `reset!` list.

## Tests

- engine, `smartselect_cmds::object_lasso_tests` (10):
  - a lasso around a textured disc selects the disc at 8, 16 and 32 bit (IoU > 0.9). A second object inside the
    outline's bounding box but outside the outline stays out. The result is one "Object Selection" step;
  - a lasso shaped like the rectangle gives the rectangle mode's bytes;
  - `objectSubtract: false` removes exactly the outline (byte-equal to `select.lasso` subtract) and exactly the
    rectangle;
  - `objectSubtract: true` (the default) removes the found object only, for both shapes;
  - `objectSubtract` is ignored in replace, add and intersect and for a point;
  - Hard Edge on the lasso: on is the default, and off differs and reaches further;
  - a plain subtract off the canvas changes nothing, and the object search there is an error with no step;
  - 14 bad parameter sets are `BadParams` with no step: under 3 points, empty, null, a string, short or long pairs, a
    string coordinate, 1e8, with rect, with point, too many points, and non-bool `objectSubtract`;
  - `Inside` matches the Lasso's unsmoothed coverage on a self-crossing star (even-odd).
  - Upstream's `object_hard_edge_tests`, `object_transparent_layer_tests`, `object_mode_refusal_tests` and
    `smartselect_cmds::tests` are green.
- interface, `tools::object_selection_lasso_tests` (10), through the canvas tool host:
  - a lasso drag journals `select.object` with `lasso` (≥ 3 points, no rect, mode, objectSubtract, hardEdge,
    sampleAllLayers) as one step, and selects the red block but not the background inside the outline;
  - ⇧ adds and ⌥ subtracts (the journaled mode);
  - the bar's Add mode combines lassos;
  - Object Subtract off with ⌥ removes the whole outline, and on removes only the object;
  - Object Subtract reaches the rectangle mode's call;
  - a click in Lasso mode is the Object Finder's (point), ⇧-click adds, and a click inside the selection deselects;
  - with Object Finder off a click is a Quick Selection dab, and a press inside the selection draws an outline;
  - the options' defaults, old stored options without the fields, and the round trip;
  - the options bar shows Mode and Object Subtract, the hint follows the Mode, and the check box sets the option;
  - Reset Tool sets both back, and another tool's reset keeps them.
- Runs, all with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_STRIP=symbols`,
  `TMPDIR=/dev/shm/pt` and CI's `CRAFT_I18N_DIR` and `CRAFT_FONTS_DIR`:
  - engine `smartselect_cmds::` nextest: 67 of 67;
  - algo and engine nextest `--lib --bins --tests` filtered to segment, grabcut, smartselect, select_mask and object:
    291 of 291;
  - panic hunt (`--test panic_hunt -- --ignored`): passed;
  - interface, Object Selection, retouch, Patch, CAM and lasso tests: 124 of 124;
  - interface, whole suite (`nextest --profile ci -j 3 --lib --bins --tests --features photocraft-io/heif`), before
    the Reset Tool fix: 3935 run, 3934 passed, 1 failed, 6 skipped. The failure was
    `tools::tool_reset::tests::every_option_belongs_to_a_tool` (the new options were no tool's), which I fixed. This
    time `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text` passed here too;
  - after the fix, the interface's tool_reset, tool_preset, object_selection, retouch and options_bar tests: 144 of 144.

## Checks

- `cargo fmt --all -- --check`: clean.
- clippy `-D warnings`: algo and engine `--lib --tests` clean; interface `--lib --bins --tests --features
  photocraft-io/heif` clean.
- `python3 scripts/pigment-rebrand.py --check`: clean.
- Not run: xtask layers, panel-commands and scorecard. No crate, preference or panel command was added (tool options
  are not preferences).

## For the next package

- **`state/tool_options.rs`:** B16's two fields are now the last in `ToolOptions` and its `Default`
  (`object_mode`, `object_subtract`), followed by the `ObjectMode` enum. B15 and B17 append after `object_subtract`.
- **`canvas/tools/retouch.rs`:** `RetouchTool` now has `lasso_probe`, and `lassos()` is also true for Object
  Selection's Lasso mode. Patch and Content-Aware Move are unchanged: their probe delegates fully and their lasso
  operation stays New.
- **`smartselect_cmds.rs`:** it now has three Pigment child modules (`focus_more`, `output`, `object_lasso`).
- **Not built, left open:**
  - `RetouchTool` does not forward `key` (Enter, Escape, Backspace) or the secondary button to the lasso. Straight
    segments drawn with ⌥ close by a click on the first point, a double-click or releasing ⌥, but not by Enter. The
    same holds upstream for Patch's lasso.
  - Photoshop's Object Selection lasso may also offer Polygonal segments by ⌥-click. They work through the Lasso's
    Mixed draft and are not tested separately.
- Check CI on my last push first (I did not wait for it).

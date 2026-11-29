# PKG-port-B9: Smart Guides equal spacing and measurement labels (PORTS-B rows 22, 35)

Built by the first package of group BR1, on `claude/pigment-photocraft` after `dada9d7` (group BT's review).

## CI at the start

`gh run list --branch claude/pigment-photocraft -L 4` at start (about 02:20 UTC Nov 29): B7 (9f78f22) green; B8's
engine (3e2966e) still in progress; B8's interface (a418c29) **cancelled** (superseded by the next push, not red);
group BT's review (dada9d7) pending. No finished run was red, so there was nothing to fix first. The next engineer
should check 3e2966e, dada9d7 and this package's runs first.

## What was built

All in the interface crate. Pigment owns the geometry in a new file; upstream files get small hooks.

- **`crates/ui-egui/src/canvas/snap_spacing.rs`** (new):
  - `SpacingMark { along: Axis, gap: (f64, f64), at: f64 }`: one mark per equal gap (the spec had one struct
    with `gaps: Vec<(f64,f64)>` and one `at`; the reference gap and the moved box's gap are drawn at different
    heights, as the JavaScript `spacingMarks` did, so each gap carries its own `at`).
  - `spacing(r, boxes, tol) -> (Option<f64>, Option<f64>, Vec<SpacingMark>)`: the port of `spacingTargets` +
    `spacingMarks` + the `bestSnap` choice: per axis, positions after a pair (start edge), before a pair (end
    edge) and centred between a pair, only boxes overlapping `r` across counting. **Deviation, recorded**: the JS
    paired neighbours in sorted order; here each box pairs with the first box starting past its end, so a box
    spanning the row (artboard, full-canvas layer) does not hide the pairs beside it (unit test
    `a_box_spanning_the_row_does_not_hide_the_pair`). Non-finite and zero-width boxes are ignored.
  - `boxes(app, idx)`: visible layers' `target_rect_of`, without `snap_ui::moving_set` and without the Background,
    cached on `PhotocraftApp::snap_spacing` by (document, revision, exclude).
  - `snap_rect(app, cx, rect, mods, view) -> Vec2`: the Move tool's snap. Returns `cx.snap_rect(rect)` (upstream's
    exact path) unless spacing is on (View › Snap, Snap To › Layers, Smart Guides with Extras; Ctrl not held:
    `snap_tolerance` with `Platform::current()`) and a spacing position is within reach. Then it computes the
    alignment itself through `snap_ui::targets(...).snap_rect(rect, tol)` (ToolContext has no getter for its
    `Snap`), takes per axis the spacing offset when it is closer or nothing aligned on that axis, and pushes
    `cx.add_snapped` the lines the final box aligns on exactly (`snap_rect(final, 1e-6)`), so no stale alignment
    line shows on an axis the spacing won.
  - `overlay(app, mods)` and `show(app, ui, canvas)`: during a Move tool **layer** drag
    (`mover.dragged_box()`, the box at the press plus the whole-pixel delta) with Smart Guides on: labelled
    `Measure`s for the equal gaps the box sits at (within 0.5 px; recomputed from the dragged box, so the REBASE's
    "store the marks in app.snap_spacing" was not needed: only the boxes are cached there), and on an axis without
    them the distance to the nearest neighbour box beside it, else to the canvas edges (`box_distances` filtered to
    that axis). Labels use move_distance's closure, copied (ruler unit). Painted by `SmartGuides` in
    `smart_guide_color`. Not shown during an ⌥-drag duplicate (upstream's move_distance measures the copy), with an
    open Free Transform, or with Smart Guides/Extras off. Marks need snapping on (Snap, Layers, not Ctrl), as in JS;
    the neighbour distances need only Smart Guides.
- Row 35c (⌘-hover, ⌥-duplicate distances) and 35d (W/H while drawing) are upstream's; untouched.
- No command, preference, catalogue string or file format: overlay and snap only, so no PSD, `.pigment`, history or
  i18n work. A drag is still one Move step (tested). No panic hunt needed (no engine command).

## Hooks into upstream files (all in FORK.md, "Smart Guides: equal spacing and distance labels while moving")

| File | Hook |
|---|---|
| `crates/ui-egui/src/canvas.rs` | `pub(crate) mod snap_spacing;` after `pub mod snap_ui;` |
| `crates/ui-egui/src/canvas/tools/move_tool.rs` (`follow`, ~line 279) | `let moved = …;` and `delta += crate::canvas::snap_spacing::snap_rect(app, cx, moved, pointer.mods, &space.view);` in place of `delta += cx.snap_rect(…)` |
| `crates/ui-egui/src/canvas/snap_ui.rs` | `moving_set` (line 58) and `options` (line 81) `pub(crate)` |
| `crates/ui-egui/src/canvas/document_display.rs` (line 535) | `crate::canvas::snap_spacing::show(app, ui, rect);` after `move_distance::show` |
| `crates/ui-egui/src/lib.rs`, `app.rs` | `PhotocraftApp::snap_spacing: Option<canvas::snap_spacing::Cache>` and `snap_spacing: None` |

REBASE-BR1's line numbers checked against the tree at dada9d7: move_tool.rs:279, snap_ui.rs:58/81,
document_display.rs:535, move_distance.rs:101-108 were all still right.

## Tests (`crates/ui-egui/src/canvas/snap_spacing/tests.rs`)

Geometry: the spec's case (0–10, 30–40, a box near 55 → 60–70 with 2 marks; before the pair; out of reach),
no spacing without overlap across (and touching), centred between two, a spanning box, columns and bad boxes.
App (real Move tool through `tool_event`, 100 % zoom): equal-spacing snap wins over a farther alignment (left edge
177 → 180, not the canvas centre's 170) with two "40 px" gap labels and one history step; Smart Guides off and
Extras off: no overlay, alignment snap only (170); Snap To Layers off: no spacing, distances still shown
("30 px"); a drag leaving the mover 12 px right of a layer shows "12 px" plus the canvas top/bottom distances;
alignment without a spacing position unchanged. 10 tests, all pass.

## Commit

- `84f47c0` Pigment Smart Guides equal spacing and distance labels (B9), interface and docs (pushed; CI not
  waited for: check it first).

## Checks (the brief's variables, craft-fonts cc9269c, TMPDIR=/dev/shm/pt)

- `cargo nextest run --profile ci -j 3 -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests`:
  3891 passed, 6 skipped, 0 failed (whole interface suite, before the last one-word lint fix); after it, the
  snap_spacing, snap_ui, move_distance and move_tool tests: 42 passed.
- `cargo clippy -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests -- -D warnings`: clean
  (one `neg_cmp_op_on_partial_ord` fixed). CI's `--workspace --all-targets` was not run here; nothing outside the
  interface crate's lib and tests changed.
- `cargo fmt --all -- --check`: clean. `python3 scripts/pigment-rebrand.py --check`: clean.
- Not needed: panic hunt (no engine command), xtask layers / panel-commands / scorecard (no crate, preference or
  panel command).

## For the next package (B10)

- Nothing of B9 touches B10's files (algo, filters_ext, blur_pins, filter_dialog). B12 also adds a
  `PhotocraftApp` field: put it next to `snap_spacing` in lib.rs/app.rs.
- `docs/parity/README.md`: rows 169 and 201 now say "Done in 0.6". BT's packages did not update their rows there
  (e.g. Paste Without Formatting still says Missing); worth a sweep before the release.
- Possible follow-ups (not in the spec): equal-spacing labels for a selected-pixels drag (the Move tool exposes
  `dragged_box` for layer drags only, an upstream query); spacing for Free Transform's box.

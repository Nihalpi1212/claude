# PKG-port-B17: the Adjustment Brush and the brush leash (rows 36, 38)

Built on `claude/pigment-photocraft` after `d7a7d6b0` (B15's interface commit), against PORTS-B rows 36 and 38 and
REBASE-BR2 "B17" (which wins). Group BR2's fourth package (the spec's order: B14, B16, B15, B17, B18).

## Commits (pushed to `claude/pigment-photocraft`)

- `2dd0848c`: Pigment Adjustment Brush and brush leash (B17), engine, io, interface and docs (FORK.md,
  `docs/parity/README.md`, `docs/scorecard.md`, README's tool list). One commit: the engine's default toolbar and
  shell tool table must change with the interface's `Tool::ALL`, or the toolbar tests fail in between.

I did not wait for CI on the last push.

## CI at the start

At about 13:00 UTC Nov 29 the newest finished run, on `a6d38978` (B16's interface), was **green**; the run on
`aa2c716e` (B15's engine) then finished green too, and the run on `d7a7d6b0` was in progress. Nothing was red, so
there was no fix first.

## What I built

### Row 36, the Adjustment Brush (`crates/ui-egui/src/tools/adjustment_brush.rs`, new)

- `Tool::AdjustmentBrush`: "Adjustment Brush Tool", key B, last in the Brush slot (Brush, Pencil, Color Replacement,
  Mixer Brush, Adjustment Brush), brush-like (brush cursor, brush picker, resize chord). `Tool::ALL` is 70.
  - Its `ToolCommand` (`toolSelect.adjustmentBrush`, alias `tools.select.adjustmentBrush`, group and default B), the
    engine's `shell_commands::TOOLS` row (so the shortcut list, `ToolbarCustomization::tool_name` and the stored
    toolbar layouts know it) and `prefs::DEFAULT_TOOLBAR`'s Brush group.
  - An original icon, `assets/icons/adjustment-brush.svg` (a paintbrush beside a half-filled circle), listed in
    `icon_data.rs` and `ATTRIBUTION.md`. The framework's catalogue has brushes but no adjustment brush.
- **Press** (`before_stroke`, called from `canvas/paint_tool.rs` `begin` after `sync_tool_brush`): when the active
  layer is not an adjustment layer of the bar's kind with a mask, it runs `layer.newAdjustmentLayer.<kind>`, then (with
  a selection) `select.loadSelection {"channel":"mask"}`, then `layer.layerMask.hideAll`, all with one
  `"coalesce": "adjustmentBrush:<doc>:<n>"` key.
- **Stroke** (`stroke_params`, one line in `canvas/strokes.rs` `stroke_params`): `"target":"mask"`, `"color"` white
  (Add) or black (Subtract or ⌥ at the press), `"erase": false`, no `"mode"`, and the creation's coalesce key on the
  stroke that made the layer. The live preview and the commit share these params, so the live commit offer still
  matches and the creation and the first stroke are one History state, labelled "New <kind> Layer" (the first
  command's label). The tool is in `strokes_live` and in `finish`'s `commit_brush_stroke` arm: it is the Brush's own
  `paint.stroke`, preview and commit.
- **After the stroke that made the layer** (`after_stroke`, after `commit_brush_stroke` in `finish`):
  `panel_docking::show_panel(app, "properties", Some(true))`.
- **Refusals** (`preflight`, first in `canvas/tools/mod.rs` `Preflight::refused`): a press that makes a layer skips the
  painting tools' refusals (hidden, locked, rasterize prompt, group), since it paints none of the active layer; a
  Subtract/⌥ press with no adjustment layer of that kind is refused in the status bar ("Select an adjustment layer
  made with this brush to subtract from it", the JavaScript app's message). A press on the adjustment layer itself has
  the usual refusals. The secondary button and the resize chord are left alone.
- **Options bar** (`bar`, an arm in `tools/retouch_ui/bar.rs`; the brush picker and settings toggle come first as for
  every brush-like tool): Adjustment (a `Select` over every `layer.newAdjustmentLayer.*` command of the registry, by
  its label without the ellipsis), Mode (Add / Subtract, `Segmented`), Opacity and Flow (whole percents, the brush's,
  through `brush_panel::commit_keyed`).
- `ToolOptions.adjustment_brush_kind` (default `brightnessContrast`; a kind no command makes reads as it) and
  `adjustment_brush_mode` (`BrushMode { Add, Subtract }`, serialized `add`/`subtract`), appended after B15's fields;
  Reset Tool and tool presets cover both (`tool_reset.rs`).
- **`.tpl` and Pigment 0.4 presets** (`crates/io/src/tpl_map.rs`): `("adjustmentBrush", "adjustmentBrushTool")` in
  `TOOL_CLASSES`, `("adjustment-brush", "adjustmentBrush")` in `JS_TOOLS`, the tool in `PAINTING`, and the JavaScript
  options `kind` (kebab-case, mapped to Pigment's camelCase by `js_kind`) and `mode`. The JavaScript fixture's "Adjust
  Brush" preset now loads (from `pigmentData` and, without it, from the class the JS app wrote, also
  `adjustmentBrushTool`), and Migrate Presets takes it.

### Row 38, the leash (`crates/ui-egui/src/tools/brush_leash.rs`, new)

- `prefs::Cursors.show_brush_leash` (default true) and `brush_leash_color` (default `#4080ff`), on top of B7's prefs
  change. `validate.rs`: `brushLeashColor` among the colour leaves. Preferences › Cursors shows them (the page is
  built from the struct) as "Show Leash While Smoothing" and "Leash Color" (`fields.rs` `label_override`).
- `brush_feedback::show_smoothing_string` hands the line to `brush_leash::show`: off, nothing; in the theme's overlay
  ink (`tokens.color.overlay.stroke`), the framework's `StraightLinePreview` exactly as upstream; in any other colour,
  the same look (thick halo in `overlay.halo`, thin line, dot of `stroke.thick` at the brush end, nothing under 2 pt)
  with egui's painter in canvas space (`canvas_space(&Env::of(ui).view())`).
- Both preferences are read (`prefs_usage`), so nothing goes in `HIDDEN_UNTIL_IMPLEMENTED`.

## Spec rows

- **Row 36: done.** Everything in the spec and REBASE's adjusted plan, plus the selection (below), the `.tpl` and
  Pigment 0.4 presets, and the refusals. Not built: PSD has nothing to store (an adjustment layer with a mask, which
  upstream already writes).
- **Row 38: done, within the framework.** The switch and the colour work; the colour is Pigment's own painter, since
  `StraightLinePreview` takes no colour (request below). Photoshop's default colour could not be read (no Photoshop
  2026 Preferences sample), so the default is the JavaScript Pigment's `#4080ff`.

## Choices recorded (where the spec, REBASE and the code differ)

1. **Toolbar group and order**: the Brush group (B), last, after the Mixer Brush. Photoshop's placement and order are
   best knowledge (PORTS-B section 5, item 6, is still open).
2. **The `.tpl` class `adjustmentBrushTool` is best knowledge**, not read from a file Photoshop wrote. The JavaScript
   app wrote the same class, so its files read either way.
3. **The selection.** REBASE's plan (new layer, then Hide All) loses the selection: upstream's `new_adjustment` makes
   the selection the new layer's mask and drops it (`mask_new_layer`, Photoshop's rule for new adjustment layers), and
   Hide All then replaces that mask. The JavaScript brush kept the selection and painted inside it. So with a
   selection the brush loads it back from the new mask before Hide All, in the same History state (tested).
4. **The first stroke's History label** is the creation's ("New Brightness/Contrast Layer", the coalesce rule keeps
   the first command's label); later strokes are "Brush Tool" (`paint.stroke`'s label). The JavaScript app used "New
   <name> layer" and "Adjustment Brush".
5. **Swatches.** The stroke sends its colour, so the swatches never change. Upstream keeps a separate swatch pair while
   a mask is targeted (`ToolState::mask_targeted`, `other_colors`), so after the layer is made the swatches *shown*
   are the mask pair: that is upstream's mask rule, not the brush. The test checks the pixel pair is kept and that a
   stroke changes neither pair.
6. **Properties opens only after the stroke that made the layer**, as the JavaScript app did (spec: "after the first
   stroke").
7. **A stroke cancelled after the press** (Escape) keeps the layer the press made, as one state (the JavaScript app
   kept it too).
8. **Leash default**: `#4080ff` (JavaScript), drawn by Pigment; only a colour equal to the theme's overlay ink is drawn
   by the framework line. So by default the leash is blue, as Pigment 0.4 users had it, and upstream's white line
   shows when the user picks the theme's colour.
9. **The options bar** uses the retouch bar's family function (REBASE pointed at `retouch_ui/bar/history.rs`), not
   the framework `PaintBar`: the Brush's Mode list (blend modes, Behind, Clear) means nothing on a mask.
10. REBASE's line numbers checked against the tree (after groups A, P, FU, BT, BR1, B14, B16, B15): `Tool::ALL` :84
    (now :86), the Brush group list :102-105, `is_brushlike` :242, `key` :271; `toolbar.rs:42` (Brush slot);
    `tool_commands.rs` mapping arms at :193/:268 (REBASE said :224/:299); `strokes.rs` `stroke_params` :396,
    `paint_target` :838 (REBASE :836); `brush_feedback.rs:68`; `prefs.rs:907` `Cursors`; `validate.rs:147-158` and
    `HIDDEN_UNTIL_IMPLEMENTED` :38; `fields.rs:199` `label_override`.

## Hooks into upstream files (all in FORK.md, "The Adjustment Brush tool; Preferences › Cursors › Brush Leash")

- `ui-egui/src/state/tool.rs`: the variant, `ALL` (70), `label`, `is_brushlike`, `key`.
- `ui-egui/src/panels/tool_commands.rs`: the `ToolCommand` variant and two mapping arms. `panels/toolbar.rs`: the Brush slot.
- `ui-egui/src/icon_data.rs`: the icon row. `ATTRIBUTION.md`: its row.
- `ui-egui/src/state/tool_options.rs`: two fields at the end of `ToolOptions` and `Default`. `tools/tool_reset.rs`: the `reset!` arm.
- `ui-egui/src/tools.rs`, `lib.rs`: the two modules and re-exports; the `PhotocraftApp::adjustment_brush` field (`app.rs` default).
- `ui-egui/src/canvas/strokes.rs`: one line in `stroke_params`; the tool in `strokes_live`; in `finish`'s commit arm, and the `after_stroke` line.
- `ui-egui/src/canvas/paint_tool.rs`: `before_stroke` in `begin`; `cancel` in `drop_stroke`.
- `ui-egui/src/canvas/tools/mod.rs`: the `preflight` line first in `Preflight::refused`.
- `ui-egui/src/tools/retouch_ui/bar.rs`: the bar arm.
- `ui-egui/src/tools/brush_feedback.rs`: `show_smoothing_string` calls `brush_leash::show` (the framework import moved).
- `ui-egui/src/prefs/prefs_ui/fields.rs`: two `label_override` rows.
- `engine/src/prefs.rs`: two `Cursors` fields and their defaults; `AdjustmentBrush` in `DEFAULT_TOOLBAR`.
- `engine/src/prefs/validate.rs`: `brushLeashColor` in `is_color`. `engine/src/shell_commands.rs`: the `TOOLS` row.
- `io/src/tpl_map.rs`: the class, the JS tool, `PAINTING`, the `kind`/`mode` arm and `js_kind`.
- Tests and docs changed for the new tool: `io/src/tpl_map/tests.rs`, `engine/src/presets/tools/tpl/tests.rs`,
  `engine/tests/it/migrate_pigment_04.rs` (tools 3 -> 4, 22 -> 23, checked against `tool-presets.json`: four presets),
  `engine/src/prefs/tests.rs`, `ui-egui/src/panels/preset_panels/tool_presets_menu/tests.rs`,
  `ui-egui/src/dialogs/migrate_presets_ui/tests.rs` (22 -> 23), `ui-egui/src/state.rs` (`Tool::ALL.len()` 70),
  `ui-egui/src/prefs/prefs_ui/shortcut_capture_tests.rs` (B's holders), `README.md` (70 tools, the list).

## Tests

- interface, `tools::adjustment_brush::tests` (10), through the canvas tool host:
  - the first stroke makes one Brightness/Contrast layer whose mask is white along the stroke and black elsewhere, in
    one new History state labelled "New Brightness/Contrast Layer"; the pixel swatches stay; Properties shows; one
    undo removes the layer and one redo brings back layer and stroke;
  - a second stroke paints the same mask in its own state, changes no swatch, does not reopen Properties, and undoes alone;
  - ⌥ with no layer is refused (status, nothing made); ⌥ across a painted band paints black; the bar's Subtract too;
  - another kind makes another layer (and back again a third); an unknown kind reads as the default;
  - a selection limits the paint and stays, and undo removes the layer;
  - a hidden layer below does not refuse the first stroke;
  - options defaults, old stored options, the round trip, the registry's kinds and labels;
  - the tool's key, group and names; the options bar's Adjustment, Opacity, Flow and Subtract; Reset Tool.
- interface, `tools::brush_leash::tests` (2): the look from the preferences; on the canvas, during a smoothed Brush
  drag the leash is drawn in `#4080ff` by default, in a set colour, and not at all when off.
- interface, `tool_presets_menu::tests::replace_asks_first_then_takes_the_files_presets`: the JS file's Adjust Brush
  preset loads and selecting it picks the tool.
- io, `tpl_map::tests`: the JS file reads 8 presets with and without `pigmentData`; the new
  `the_javascript_adjustment_brush_options_map` (kind, mode, size, unknown mode skipped, the class).
- engine: `prefs::tests::brush_leash_preferences_validate_and_round_trip` (defaults, `is_color`, accepts `#rrggbb`,
  rejects five others and a non-bool, round trip through the saved JSON, old saved prefs, reset);
  `presets::tools::tpl::tests` (8 presets), `it migrate_pigment_04` (tools 4, 23, no Adjust Brush skipped);
  `it prefs_usage` (the new preferences are read).
- Runs (all with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_STRIP=symbols`,
  `TMPDIR=/dev/shm/pt`, CI's `CRAFT_I18N_DIR` and `CRAFT_FONTS_DIR`):
  - engine and io nextest `--lib --bins --tests --features photocraft-io/heif`: 6611 run, 6610 passed, 1 failed:
    `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`, the container-only timing failure
    every BR1 and BR2 package recorded (CI passes it).
  - interface, whole suite (`nextest --profile ci -j 3 --lib --bins --tests --features photocraft-io/heif`): 3961
    run, 3956 passed, 5 failed: `state::tests::tool_names_parse` and `readme_tool_list_matches_tool_all` (69 -> 70)
    and three `migrate_presets_ui` tests (22 -> 23), all counts this package changes. Fixed; those tests plus the
    package's and the tool preset menu's: 23 of 23. Earlier filtered runs (toolbar, shortcuts, tool presets, paint
    tool, strokes, live frame, brush panel, options bar, alt-click, prefs UI): 296, all passing after the fixes.
  - Panic hunt (`--test panic_hunt -- --ignored`): passed. No engine command changed (preferences and the shell tool
    table only); run anyway.

## Checks

- `cargo fmt --all -- --check`: clean.
- clippy `-D warnings` on engine, io and the interface, `--lib --bins --tests --features photocraft-io/heif`: clean.
- `python3 scripts/pigment-rebrand.py --check`: clean.
- `cargo xtask scorecard --check`: stale at first (two new preferences, 204 -> 206 settings, 10 unread as before);
  regenerated with `cargo xtask scorecard`, then up to date. `cargo test -p xtask`: 13 + 95 passed.
- Not run: xtask layers and panel-commands (no crate or panel command added).

## For the project's owner (craft-libs request, optional)

A per-instance colour on `StraightLinePreview` (`CL/ui-canvas/src/canvas_controls/line_preview.rs`, pinned
`18ffc07`): for example `.color(Color32)`, taking the place of the overlay `stroke` token for the line and the dot and
keeping the halo. With it, `brush_leash::show` hands every leash to the framework and drops its own painter (the
`Look::Own` arm).

## For the next package (B18)

- `state/tool_options.rs`: B17's two fields (`adjustment_brush_kind`, `adjustment_brush_mode`) are now the last in
  `ToolOptions` and its `Default`.
- A new tool also needs: `shell_commands::TOOLS` (engine) and `prefs::DEFAULT_TOOLBAR`, or
  `toolbar_custom_group_layout_tests` fails; the B-key holders list in `prefs_ui/shortcut_capture_tests.rs` names
  every B tool.
- The JavaScript `.tpl` fixture now reads 8 presets, and the P4 folder migrates tools 4 and 23 in all (I checked the
  fixture: `tool-presets.json` has four presets, the fourth the Adjustment Brush).
- B18 touches none of B17's files.
- Left open: Photoshop's leash default and the tool's toolbar position (no Photoshop sample); migrating the
  JavaScript `painting.cursors.leashColor` setting (P4's settings migration reads only `adjust.*` today); the
  framework request above.
- Check CI on my last push first (I did not wait for it).

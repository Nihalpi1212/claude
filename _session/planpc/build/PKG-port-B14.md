# PKG-port-B14: Focus Area and Object Aware (rows 29, 30, 31)

Built on `claude/pigment-photocraft` after `55407245` (group BR1's review), against PORTS-B rows 29-31 and
REBASE-BR2 "B14" (which wins). Group BR2's first package.

## Commits (both pushed to `claude/pigment-photocraft`)

- `f49808da`: Pigment Focus Area and Object Aware (B14), algo and engine.
- `7a9d7d31`: Pigment Focus Area dialog (B14), interface and docs (FORK.md, `docs/parity/README.md` rows 176-178
  and the dropped-items paragraph).

I did not wait for CI on `7a9d7d31`. CI on `f49808da` was in progress when I finished.

## CI at the start

At 09:20 UTC Nov 29 the run on 5540724 (BR1's review, covering 13f499f and 72ec6df) finished **green**, so CI
passes `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text`: a local failure of that test is
the container's (its v1 memory cgroup counts the builds' page cache), not the code's. Nothing was red; no fix first.

## What I built

### Engine and algorithm (commit `f49808da`)

- **Auto In-Focus Range and Auto Image Noise Level** - `crates/algo/src/segment/focus/auto.rs` (new):
  - `focus::focus_area_with(sampler, canvas, Threshold::Range(r) | Auto, Noise::Level(n) | Auto)` returns
    `(Option<Region>, Picked { range, noise })`.
  - Auto range: Otsu (`subject::otsu`) on the sharpness map, turned back into the range whose threshold it is
    (`range_of`, the inverse of upstream's `0.05 + 0.9 (1 - r)^2`). It gives 0.5 when the map has no split (the
    JavaScript rule: max - min <= 0.25). Replaying the picked range gives the same bytes (tested).
  - Auto noise: 1.5 x the 20th percentile of the noise-free map, as a noise level (2 x floor), capped at 0.8.
  - `focus_area` is now a one-line wrapper; with numbers it gives upstream's bytes (tested).
- **`select.focusArea` new keys** - `crates/engine/src/cmd/smartselect_cmds/focus_more.rs` (new, a child module):
  - the keys are `autoRange`, `autoNoise`, `softenEdge` and `output` (the six Select and Mask outputs);
  - any new key routes the call to `focus_more::run`, and a call without one runs upstream's body unchanged;
  - `range` and `noise` keep their clamp, and the new keys are strict (`BadParams`, including `null`);
  - the reply adds `output`, `range` and `noise` (the values Auto picked);
  - an output other than the selection first combines with the current selection by `mode`;
  - finding nothing changes nothing (`changed: false`, no history step).
- **The output helper** - `smartselect_cmds/output.rs` (new): `refine_edge`'s `match output` block moved **unchanged**
  into `output::output(s, label, output, region, pixels)`. `refine_edge` passes decontamination as `pixels`, and
  Focus Area passes the source. The label is per caller ("Select and Mask" / "Focus Area").
- **Refine Mode** - `crates/algo/src/matting/object_aware.rs` (new):
  - `RefineMode { Color (default), Object }` and `RefineParams.mode` (serde default, so stored params read as Color).
  - Object Aware is the JavaScript `detectEdge`:
    - a guided filter whose window means are weighted (trust 1 outside the band, 0.02 inside, eps 4e-4; the plain
      window mean of p where no weight);
    - a projection on the line between the trusted foreground and background window colours, with confidence
      `len/(len+0.01)`;
    - blend weight 0.25 (`MODE_COLOR_WEIGHT.object`);
    - window `round(1.5 r)` clamped to 2..96, the tile halo raised to `2 window + 2` so tiles equal a whole run (tested).
  - Non-finite guides keep the mask.
  - `select.refineEdge` takes `"refineMode":"color|object"="color"` (strict).
  - Color Aware is byte-identical to before: I took FNV digests of upstream's output on the test scene **before** the
    change, and the test asserts them.

### Interface and docs (commit `7a9d7d31`)

- **`crates/ui-egui/src/dialogs/focus_area_ui.rs`** (new): the Focus Area dialog is a framework `ParamDialog` family.
  - Rows: View (Marching Ants, Overlay, On Black, On White, Black & White, On Layers, Reveal Layer). Parameters:
    In-Focus Range 0-100 and Auto. Advanced: Image Noise Level 0-100 and Auto. Output: Soften Edge and Output To.
    The footer has a **Select and Mask...** button.
  - Output To options the active layer cannot take are disabled: without a layer only Selection is offered, and a
    layer without pixels has no new-layer or new-document outputs.
  - A slider is greyed while its Auto is on, and shows the value Auto picked (`set_field`).
  - The footer note says what the preview found.
  - **Preview on the canvas:** the same engine command runs on a copy of the document, reduced above 5 MP
    (`proxy::factor`). The copy's selection is cleared first, and the result is scaled back bilinearly to full size.
    The view is the framework recipe (`MaskViewState` + `MaskViewChange::Mode`) built by the new
    `select_mask_view::show_coverage`. Reveal Layer is the recipe with `hide_view` (`hidden`), and the canvas then shows
    the document itself. Marching Ants shows the document with the focus area's ants, drawn by
    `focus_area_ui::selection_overlay` with `SelectionOverlay::show_at(ui, rect)` (BR1's rule) in place of the selection's.
  - The preview is cached by the params, the revision and the layer; the shown document by the preview and the recipe.
  - OK is one `select.focusArea` step, journaled with the dialog's values (Auto kept as Auto, sliders as 0-1
    fractions only when Auto is off), and the values are remembered.
  - Cancel changes nothing, and the preview goes with the dialog.
  - Select and Mask... runs the command with `output: selection`, closes the dialog and calls `select_mask_ui::open`.
  - `check` holds OK if the document or active layer changed, and `document` closes the dialog with its document.
- The menu (`menus/invoke.rs`) opens the dialog when `select.focusArea` comes with no params, and with params the
  engine runs it as before.

## Spec rows

- **Row 29, Focus Area views: done.** Photoshop's seven views, with Reveal Layer as `hidden`, since Pigment cannot add a
  `MaskViewMode` variant. Onion Skin is left out (not in Photoshop's Focus Area list).
- **Row 30, parameters and output: done.**
  - Auto range, Auto noise, Soften Edge, the six outputs and the Select and Mask hand-off are built.
  - The add and subtract brushes are out of scope (PORTS-B: a separate Missing row).
- **Row 31, Refine Mode: partly done.**
  - The engine and the algorithm are done (`refineMode`), reachable from MCP, the CLI, Actions and scripts.
  - **The workspace switch is blocked by the framework:** craft-imaging's `SelectMaskWorkspace` draws Object Aware
    disabled, and `RefineSettings`/`SelectMaskCommand` have no mode. This is recorded in FORK.md and
    `docs/parity/README.md`. The request is below.

## Choices recorded (where the spec or REBASE and the code disagree)

1. **Soften Edge is a 1 px Gaussian feather, not upstream's `soften_edge`.**
   - REBASE said to reuse `soften_edge` (Object Selection's Hard Edge off). Its 4-tap filter and 0.10-0.55 ramp are
     made for a hard mask.
   - On Focus Area's edge, which is already soft, it *steepened* the edge: 150 soft pixels with it against 179 without,
     on the test image. That is the opposite of Soften Edge.
   - I followed the spec's first wording ("feather about 1 px plus anti-aliasing"). Upstream's default edge is what
     `softenEdge: false` gives (back-compat).
2. **The tile halo hook.** Object Aware's window is 1.5 x radius (JavaScript), larger than upstream's halo for
   radius above 1. One `.max(object_aware::halo(self))` in `RefineParams::halo` keeps tiles exact. Color Aware's halo
   is unchanged (tested).
3. **Remembered values.** The View, the Auto boxes and the rest are remembered, as the JavaScript Pigment remembered
   them. The first open has Auto on, Soften Edge off and the Overlay view (JavaScript defaults; JavaScript's soften-on
   equals upstream's already soft edge).
4. **The dialog is a parameter dialog with the preview on the main canvas** (REBASE's plan), not a full-window
   workspace. Photoshop's Focus Area is a dialog over the canvas.
5. **The output mode.** Non-selection outputs apply `mode` to the current selection first, so `mode` means the same
   for every output.
6. REBASE's line numbers were checked against the tree:
   - `focus_area` is at :481 and `refine_edge` at :557; its output block was :589-652;
   - `PARAM_FAMILIES` is at `dialogs.rs:68-115`, and the arm sits before the Select and Mask arm in `invoke.rs`;
   - `display_doc_live` is at `display.rs:110`, and `select_mask_view::show` at :261.

## Hooks into upstream files (all in FORK.md, "Select › Focus Area and Select and Mask's Object Aware")

- `algo/src/segment/focus.rs`: `mod auto` + `pub use`; `focus_area` is a wrapper; two lines in the body (`sharpness_for`, `threshold_for`) and `Picked` in the returns.
- `algo/src/matting.rs`: the `mode` field and its `Default`; `.max(object_aware::halo(self))` in `halo`; `pub mod object_aware` + `pub use RefineMode`; the Object/Color choice in `refine_buffer_with`; one test literal gets `..Default::default()`.
- `engine/src/cmd/smartselect_cmds.rs` (moved, not changed): the output block is now `output::output(...)`; the `focus_area` first line; the `refine_edge` mode line; `mode: RefineMode::Color` in `refine_params` and `ENHANCE`; the imports; the mods; the two spec strings.
- `engine/src/cmd/cutout_cmds.rs`: `mode` in `REFINE`.
- `ui-egui/src/lib.rs`: the `focus_area` field. `app.rs`: `focus_area: None`.
- `ui-egui/src/dialogs.rs`: `pub(crate) mod focus_area_ui;` and the `PARAM_FAMILIES` line.
- `ui-egui/src/menus/invoke.rs`: the `select.focusArea` arm.
- `ui-egui/src/canvas/display.rs`: the `display_doc` line. `canvas/document_display.rs`: `selection_controls` first calls `focus_area_ui::selection_overlay`.
- `ui-egui/src/canvas/select_mask_view.rs`: `show_coverage`, a wrapper of the private `show`.

## Tests

- algo:
  - `matting::object_aware::tests` (7):
    - modes and serde default;
    - **Color Aware golden** (digests taken before the change);
    - object error <= colour error on a soft disc over a striped textured background, at radii 4/6/10, and the two
      differ;
    - no radius means no change, and the result is deterministic;
    - tiles equal one buffer;
    - the weighted fit beats the plain fit when the untrusted pixels are wrong;
    - hostile NaN/inf guides.
  - `segment::focus::auto::tests` (5):
    - range/threshold inverse;
    - Auto range selects the sharp half (IoU > 0.8) and replays;
    - numbers give upstream's bytes;
    - Auto noise finds grain and replays;
    - a flat image gives 0.5.
  - `segment::tests::focus_area_selects_sharp_half` (upstream) is still green.
- engine, `smartselect_cmds::focus_more_tests` (8):
  - Auto range at 8/16/32 bit gives IoU > 0.8, one step labelled "Focus Area", and the reported range replays through
    upstream's path;
  - params without the new keys give the same selection as with the new keys at their defaults, and old keys clamp;
  - Soften Edge gives intermediate alpha on the edge;
  - `newLayerWithMask` makes a masked layer, hides the source, and undo and redo work;
  - every output works;
  - nothing in focus changes nothing;
  - every bad new key is `BadParams` with no history step;
  - `refineMode` reaches the refinement (color = default bytes, object differs) and is strict.
  - Upstream's `smartselect_cmds::tests` (incl. `focus_area_command`, every refine-edge output test) is green.
- interface, `dialogs::focus_area_ui::tests` (9):
  - the menu opens the dialog, and params run the engine;
  - **the View changes the preview document**: On Black is different from Overlay, the blurred half is dark On Black,
    Reveal Layer and Marching Ants show the document, and On Layers makes the unfocused area transparent;
  - Auto writes the picked range, and **OK journals `select.focusArea` with the fields** (exact params) as one step;
  - manual values reach the engine as fractions;
  - **the footer button leaves the focus selection made and Select and Mask open**;
  - **Cancel leaves the document untouched** (revision, history and selection);
  - outputs follow the active layer;
  - the reduced preview of a 5.3 MP document is scaled back;
  - **a canvas harness** draws the document area and the dialogs for every view (the preview is built by the canvas
    pass), then OK.
- Runs, all with `-j 4` (nextest `-j 3` for the interface), `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
  CARGO_PROFILE_TEST_STRIP=symbols`, `TMPDIR=/dev/shm/pt`, and CI's `CRAFT_I18N_DIR` and `CRAFT_FONTS_DIR`:
  - algo + engine nextest `--lib --bins --tests`: 6167 run, 6166 passed, 1 failed. The failure is
    `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`, the container-only timing failure
    every BR1 package recorded; CI passes it.
  - Panic hunt (`--test panic_hunt -- --ignored`): passed.
  - Interface, the package's and its neighbours' tests (`focus_area_ui|select_mask_view|select_mask_ui|color_range`):
    25 of 25.
  - Interface, whole suite (`nextest --profile ci -j 3 --lib --bins --tests --features photocraft-io/heif`): 3926
    run, 3925 passed, 1 failed, 6 skipped. The failure is
    `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text` ("not enough working memory" for a
    radius-99999 Gaussian Blur). It is the container's, because CI passed it on 5540724; this package does not touch
    it.

## Checks

- `cargo fmt --all -- --check`: clean.
- clippy `-D warnings`: algo and engine `--lib --tests` clean; interface `--lib --bins --tests --features
  photocraft-io/heif` clean.
- `python3 scripts/pigment-rebrand.py --check`: clean.
- Not run: xtask layers, panel-commands and scorecard (no crate, preference or panel command added).

## For the project's owner (craft-libs request)

Select and Mask's Refine Mode cannot be switched in the workspace. `craft-imaging`'s `SelectMaskWorkspace` (pinned
`18ffc07`) blocks it in three places:
- `CL/imaging/src/ui/select_mask/panel.rs:155-165` draws Object Aware disabled, with "Object Aware needs a
  segmentation model..." (`words.rs:35-38`);
- `RefineSettings` (`session.rs:96`) has no refine mode;
- `SelectMaskCommand` (`session.rs:165`) carries no refine mode.

Requested:
1. `RefineSettings.refine_mode: RefineMode { Color, Object }` (default Color), carried in `SelectMaskCommand`, and
   remembered with the other settings.
2. An opt-in on the open, e.g. `SelectMaskOpen::object_aware(true)`, that enables the radio for hosts with an
   approximation or a model.
3. A word for the radio's tooltip when the host's Object Aware is classical, e.g. "Object Aware (approximation, no
   learned model)".

When it lands, Pigment adds one line in `crates/ui-egui/src/dialogs/select_mask_ui.rs` `command_params` (`:285`):
`refineMode: "object"` when the command's mode is Object. The engine already takes it.

## For the next package (B16 follows in `smartselect_cmds.rs`)

- `smartselect_cmds.rs` now has two Pigment child modules, `focus_more` and `output`. B16's `select.object` hook is in
  a different function (`object_selection`, about :410), so it does not conflict.
- `output::output` is reusable if B16 wants Object Selection outputs.
- `matting::RefineParams` has a `mode` field: every full struct literal needs `mode` (const contexts can't use
  `..Default::default()`).
- The Focus Area dialog's state is `PhotocraftApp::focus_area`. A canvas tool that draws over the selection should
  know that `selection_controls` returns early while Focus Area is open over that document.
- Not built and left open:
  - Focus Area's add and subtract brushes (a separate row);
  - the workspace's Refine Mode switch (the craft-libs request above);
  - the preview runs on the UI thread. At 5 MP and above it uses a copy of about 2.5 MP (the engine on the copy, a
    full-size upscale and the view's surfaces), so at 20-30 MP a change to a field may take a few hundred ms. A
    background job, like Color Range's or Lens Correction's, would be the next step if it shows.
- Check CI on my last push first (I did not wait for it).

# PKG-port-B12: the Lens Correction workspace, Fix Green/Magenta Fringe and the grid (PORTS-B rows 25, 26, 27)

Built by the fourth package of group BR1, on `claude/pigment-photocraft` after `9081bba` (B11). It follows
REBASE-BR1 "B12" (Pigment's own `FullWindowWorkspace`, the grid in `Preferences.dialogs`), which wins over PORTS-B
where they differ.

## CI at the start

`gh run list --branch claude/pigment-photocraft` at about 05:35 UTC Nov 29: the newest finished run was B10's
interface (3d64979), **success**; B10's engine (013f175) cancelled by the next push (not red); B11's algo/engine
(65d93e9) in progress and B11's interface (9081bba) pending. No finished run was red, so nothing to fix first.
**Check first: 65d93e9, 9081bba and this package's two runs.**

## REBASE-BR1's line numbers, checked against the tree at 9081bba

- `algo/src/lens.rs`: `red_cyan`/`blue_yellow` 99-101 and their use 187-188, `straighten_angle` 269: right.
- `engine/src/cmd/lens_cmds.rs`: `lens_params` 44, `LENS` 24, `LENS_DOC` 453: right.
- `ui-egui/src/dialogs.rs`: `wide_angle_ui::take` is at **475** in `TAKERS` (REBASE: 453); `pub mod wide_angle_ui;` at 828.
- `menus/invoke.rs:234` (wide_angle_ui::menu) and `control/dialogs.rs:473` (`DESCRIBE`): right.
- `lib.rs` `wide_angle` field at **569** (REBASE: 560); the new field went beside B9's `snap_spacing` (lib.rs 377,
  app.rs 76), as B9's notes asked.
- `engine/src/prefs.rs` `dialogs` at **1605** (REBASE: 1600); `histogram_panel.rs` `OPTIONS_PREF` 34: right.
- `filter_dialog/tests.rs:150` and `:1072`: both use the param path (no menu open), so no upstream test changed.

## What was built

### Algo (row 26): `crates/algo/src/lens.rs` (hook), tests in `lens_green_magenta_tests.rs` (new)

- `LensCorrection.green_magenta: f64` (default 0, serde camelCase `greenMagenta`, defaults when absent).
- `LensMap::new`: `ca_r` and `ca_b` each get `- lc.green_magenta * 4e-5`, as the spec says (green stays the
  reference). It is a manual slider, so Correct CA off (the profile's part) does not switch it off, like R/C and B/Y.
- **Found in the spec, recorded:** PORTS-B's test text says "G/M +50 … the same amount as R/C −50 with B/Y −50".
  That contradicts its own formula: with `ca -= gm × 4e-5`, G/M +50 equals **R/C +50 with B/Y +50** (red and blue
  read nearer the centre, so their edges land outward of green's; R/C −50 moves red inward). The code follows the
  formula (and REBASE: "keep the spec's"), and the test asserts the formula's equivalence. The sign also matches the
  JavaScript Pigment, where `chromaGM` > 0 read green at a larger radius (green inward, red and blue outward
  relative to it). Note that upstream's own R/C sign is the opposite of JS's `chromaRC`; a legacy importer mapping a
  JS Lens Correction (none exists today) would negate `chromaRC`/`chromaBY` but not `chromaGM`.

### Engine (row 26): `crates/engine/src/cmd/lens_cmds.rs` (hooks), tests in `lens_green_magenta_tests.rs` (new)

- `green_magenta: num(p, "greenMagenta", 0.0).clamp(-100.0, 100.0)` in `lens_params`; `"greenMagenta":-100..100=0`
  in `LENS_DOC` (after `blueYellow`). `resolved_lens_params` keeps it as is (smart filters store it).
- PSD: there is **no Lens Correction smart-filter mapping** in the tree at all (`grep LnCr`: nothing), so the key is
  Pigment-native, stored in `.pigment` smart filters. PORTS-B section 5 item 5 (Photoshop's descriptor key for G/M)
  is still open; it needs a Photoshop sample, and then a mapping for the whole filter, not only this key.

### UI (rows 25, 27): `crates/ui-egui/src/dialogs/lens_correction_ui.rs` and `lens_correction_ui/` (new)

- `lens_correction_ui.rs`, the adapter (after `wide_angle_ui.rs`):
  - `open`: the active filter target (`distort_ui::active_filter_target`), a proxy ≤ 800 px at the origin, EXIF
    camera info (for `profile: auto`), the colour-set target, the remembered grid; opens
    `HostedWorkspace<LensCorrectionWorkspace>` with `PcLensSource`.
  - `PcLensSource`: the original and the corrected `SharedPicture`; `preview_job(params)` runs
    `lens::correct(proxy, pf, &lens_params(LENS, params, pf, exif))` (plus the colour-channel restriction when the
    formats match) and writes the corrected picture. The workspace starts it through `cx.pending` keyed by the
    fields' JSON and the source revision, with `FullWindowStatus` showing it.
  - `take`: answers `LensEvent::PickColor` with `color_picker_ui::open_for_request` and the answer with
    `set_grid_color`; on the workspace's close saves the grid into `Preferences.dialogs["lensCorrection"]`
    (`{grid, gridSize, gridColor}`); on OK runs `filter.lensCorrection` with the fields, `layer` and the colour target.
  - `menu`: `filter.lensCorrection` with **no params** opens the workspace (menu, ⇧⌘R); `{ui: …}` addresses the open
    one (an error while closed); any other params return `None`, so the command runs as before (scripts, MCP,
    Actions).
  - `describe`: the fields plus `document` and `layer`.
- `workspace.rs`: `LensCorrectionWorkspace: FullWindowWorkspace` (`Source = PcLensSource`, `Event = LensEvent`,
  `Result = Value`, `KEY = "filter.lensCorrection"`).
  - Left: `ToolRail` (Remove Distortion D, Straighten A, Move Grid M, Hand H, Zoom Z), a `CommandSet`
    `LensCommands` (prefix and scope `pigmentLensCorrection`, `modal = "in_dialogs"`). Icons: `target`, `ruler`,
    `grid`, `hand`, `zoom_in` (no dedicated glyphs; see "For the project's owner").
  - Middle: `FullWindowZoomBar` and `FullWindowCanvas` over the corrected proxy (the original with Preview off or
    while a Remove Distortion drag runs, as Wide Angle shows its source during a drag), the active tool, and the
    `CanvasGrid` control (spacing `gridSize` image px, origin the image centre plus the Move Grid offset; JS's "one
    line through the centre, then every size").
  - Under it: Preview, Show Grid, Size (8–512), Color (a `Swatch` with `picker`).
  - Right: `FullWindowSide` with a `TabStrip`: Auto Correction (Geometric Distortion, Chromatic Aberration,
    Vignette, Auto Scale Image, Edge, Lens Profile, Focal Length) and Custom (Remove Distortion, Fix Red/Cyan, Fix
    Green/Magenta, Fix Blue/Yellow Fringe, Vignette Amount and Midpoint, Vertical and Horizontal Perspective, Angle,
    Scale). OK and Cancel in the side footer. Opens on Custom.
  - `LensFields` holds the command's keys with `LENS_DOC`'s defaults; `valid()` checks every range. An edit that
    leaves a field out of range is dropped; `set_json_field` refuses it (`FieldRefusal::Rejects`).
  - Automation (`json_fields`/`set_json_field`): every field, `grid`, `gridSize`, `gridColor`, `gridOffset`,
    `preview`, `tab` (`auto`/`custom`), `tool` (read), and a `straighten` line `[[x,y],[x,y]]` in document pixels
    (what the tool does). `confirm` answers the fields; `closed` hands the grid to the adapter (a shared
    `Arc<Mutex<GridPrefs>>`, since `take` receives only the result).
- `tools.rs`: `DistortionTool`, `StraightenTool`, `MoveGridTool` (`CanvasTool`s, after Wide Angle's
  `ConstraintTool`; they collect `LensEdit`s the workspace applies after the pass).
  - Remove Distortion: `d = d0 − (r − r0) / half_diagonal × 100`, rounded, ±100. Toward the centre pinches
    (positive), away bulges (negative), JS's sign; JS's factor was 150, the spec's 100 is used. Cancel restores d0.
  - Straighten: a line longer than 6 screen points; `angle += straighten_angle(a, b)` in document pixels, folded
    into ±180 and rounded to 0.01 (the line is drawn on the corrected preview, so it turns from the current angle,
    as JS did). The draft line paints with the theme's `overlay.line`.
  - Move Grid: offsets the grid in whole document pixels; not in the command's params, not remembered (Photoshop
    does not keep it either).
  - Hand and Zoom: the framework's `HandTool`/`ZoomTool`; Space and ⌥/⌘ momentary through `FullWindowCanvas`.
- **Choices, recorded:** the workspace's fields start from the command's defaults every time (Photoshop remembers
  the last settings; PORTS-B and REBASE do not ask for it, and the JS app did not either). The grid size is in image
  pixels (JS), not screen pixels. No undo history inside the workspace (REBASE asks for none; Wide Angle has one).
  The JS "Straighten horizon" auto button (`detectHorizon`) is not in the spec's rows and was not built.

## Hooks into upstream files (all in FORK.md, "Lens Correction: the workspace, its tools, Fix Green/Magenta Fringe and the grid")

| File | Hook |
|---|---|
| `crates/algo/src/lens.rs` | the `green_magenta` field and default; `- lc.green_magenta * 4e-5` on `ca_r` and `ca_b`; `mod lens_green_magenta_tests` |
| `crates/engine/src/cmd/lens_cmds.rs` | `green_magenta` in `lens_params`; `"greenMagenta":-100..100=0` in `LENS_DOC`; `mod lens_green_magenta_tests` |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod lens_correction_ui;` after `wide_angle_ui`; `lens_correction_ui::take` in `TAKERS` after `wide_angle_ui::take` |
| `crates/ui-egui/src/menus/invoke.rs` | `crate::dialogs::lens_correction_ui::menu(app, ctx, id, params)` after `wide_angle_ui::menu` |
| `crates/ui-egui/src/control/dialogs.rs` | `(lens_cmds::LENS, lens_correction_ui::describe)` in `DESCRIBE` |
| `crates/ui-egui/src/lib.rs`, `app.rs` | `PhotocraftApp::lens_correction: Option<dialogs::lens_correction_ui::LensApp>` and `lens_correction: None` |

Docs: `docs/FORK.md` (new section, with the craft-libs requests), `docs/parity/README.md` rows 172-174 ("Done in
0.6"). `docs/user` has no Lens Correction page, so the user guide was not changed.

## Tests

- **algo** (`lens::lens_green_magenta_tests`, 4, all pass): 0 is identity (map and pixels); G/M +50 moves red and
  blue outward relative to green by the same amount, equal to R/C +50 with B/Y +50, and −50 by the same distance
  inward; G/M stacks on R/C (R/C −50 with G/M +50 leaves red on green) and works with Correct CA off; on pixels the
  outer edge of a white square shows magenta; serde `greenMagenta`, default when absent.
- **engine** (`cmd::lens_cmds::lens_green_magenta_tests`, 3, all pass): the parser reads and clamps (1e9 → 100,
  −500 → −100, a string → 0) and `LENS_DOC` has the key; one history step whose pixels differ from G/M 0, the
  journal keeps `greenMagenta`, replaying it gives the same pixels, undo and redo; a smart filter stores it and
  re-renders the same pixels after hide and show. All lens tests of algo and engine: 46 passed.
- The panic hunt (`--test panic_hunt -- --ignored`): pass (46 s).
- **ui** (`dialogs::lens_correction_ui::tests`, 8, all pass):
  - the Straighten tool given a 10° line (on a half-size proxy) reports a −10° tilt and the workspace's angle
    becomes −10; turning folds at ±180; a near-vertical line straightens to upright; a click does nothing;
  - a Remove Distortion drag outward and inward give opposite signs of the same size (±100 over the half
    diagonal), a drag starts from the current value and stops at ±100, a press off the picture is ignored;
  - Move Grid offsets in document pixels and the grid geometry follows (64 image px on a half-size canvas, origin
    at the centre plus the offset);
  - OK journals `filter.lensCorrection` with the fields (greenMagenta, distortion, vertical, edge) as one history
    step, nothing touches the document while open, Cancel runs nothing;
  - `ui.dialog`/`workspace_ui` sets `greenMagenta` and it reaches the params; out-of-range values are refused and
    leave the field; a `straighten` line sets the angle; tab, preview, gridOffset;
  - the grid toggles on, Size and the picked Color persist across a close (Cancel) and reopen through
    `Preferences.dialogs["lensCorrection"]`, the fields do not; a hand-edited bad preference opens in range;
  - `filter.lensCorrection` with params runs through `menus::invoke` without opening anything; a `ui` request with
    no workspace open is refused and runs nothing;
  - frames of the real app (`canvas::testing::frame`) draw the workspace on the dialog host with the grid on: the
    pass starts the preview job, `waitPreview` lands it (the corrected picture is ready) and the host knows the
    workspace's canvas; the job's correction differs from the original.
- Whole interface suite: see "Checks".
- **Not done, recorded:** the spec's "UI harness" drags go through the tools' `CanvasTool` calls with a real
  `ToolContext` and `CanvasSpace`, not through synthetic pointer events in a frame (the tools' math is what the
  rows test; the frame test shows the workspace hosts them).

## Checks (the brief's variables, TMPDIR=/dev/shm/pt, CRAFT_I18N_DIR and CRAFT_FONTS_DIR as CI)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p photocraft-algo -p photocraft-engine --lib --tests -- -D warnings`: clean.
- `cargo clippy -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests -- -D warnings`: clean.
- `python3 pigment/scripts/pigment-rebrand.py --check`: clean.
- Whole interface suite (nextest `--profile ci -j 3 --lib --bins --tests`): **3911 passed, 6 skipped, 0 failed**
  (1074 s). It ran before one last change (the Straighten draft line's colour moved from a literal to the theme's
  `overlay.line`); after it, clippy again, and the lens_correction_ui, wide_angle and filter_dialog tests: 77 passed.
- `cargo xtask panel-commands`: OK (no click handler mutates the document).
- Not needed: xtask layers (no crate), scorecard (no preference, no scorecard row; the grid lives in the existing
  `Preferences.dialogs` map, as REBASE planned). CI's `clippy --workspace --all-targets` was not run here: the two
  example struct literals of `LensCorrection` (`algo/examples/bench_*.rs`) use `..Default::default()`, so they build.

## Spec rows

- Row 25 (tools): **done**: Remove Distortion, Straighten, Move Grid, Hand, Zoom in Pigment's own workspace, routed
  from the menu, OK as one `filter.lensCorrection` step.
- Row 26 (Fix Green/Magenta Fringe): **done** in algo, engine and the Custom tab. PSD: Pigment-native (no Lens
  Correction smart-filter mapping exists; Photoshop's key unverified, PORTS-B section 5 item 5).
- Row 27 (Preview, Show Grid, Size, Color): **done**, remembered in `Preferences.dialogs`.

## Commits

- `39d7f97` Pigment Fix Green/Magenta Fringe (B12), algo and engine
- `3eac0c1` Pigment Lens Correction workspace (B12), interface and docs

Both pushed. CI was not waited for on the last push.

## For the project's owner

Nothing in rows 25-27 needed a craft-libs change; these would make it better:
1. **Icons.** craft-libs' tool icon set has no Remove Distortion or Straighten glyph (nor Move Grid's), so the strip
   shows `target`, `ruler` and `grid`. A request for three original glyphs in the framework's icon set
   (`ui-contract/src/primitives/tool.rs` names): `lens_remove_distortion`, `straighten`, `move_grid`.
2. **A framework Lens Correction workspace.** Pigment's `LensCorrectionWorkspace` is built only from public
   framework parts; it would sit naturally in `craft-imaging/src/ui/` beside `wide_angle`, with a
   `LensCorrectionSource` trait like `WideAngleSource`, so PhotoCraft upstream gets it too and Pigment's copy becomes
   an adapter. Worth proposing upstream once the behaviour has been used.

## For the next package (B13)

- Nothing of B12 touches B13's files (`algo/src/sharpen*`, `algo/src/lib.rs`, `engine/src/filters.rs`,
  `filters_ext.rs`, `filter_dialog`). B13's `.or_else` goes on the `None =>` arm of `filters_ext::params_for` under
  B10's line, as B10's notes say.
- A Pigment `FullWindowWorkspace` now exists as a model (`dialogs/lens_correction_ui/`): its own `CommandSet` tool
  strip, `CanvasTool`s tested with `ToolContext::new(rect, Some(CanvasSpace::new(CanvasView::new(..), 1.0)))`,
  `cx.pending` preview, a colour request answered by the adapter, and settings saved in `Preferences.dialogs`
  through a shared handle (the host's `take_by_id` gives only the result).
- The engine suite's container-only timing failure (`legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`)
  that B10 and B11 recorded was not re-run here (only the lens tests and the panic hunt of the engine).

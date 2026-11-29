# PKG-port-B11: Path Blur on the image (PORTS-B row 24)

Built by the third package of group BR1, on `claude/pigment-photocraft` after `3d64979` (B10). It follows
REBASE-BR1 "B11" (the extras ride on B10's `GalleryFx`, a Pigment canvas control), which wins over PORTS-B row 24
where they differ.

## CI at the start

`gh run list --branch claude/pigment-photocraft` at 04:00 UTC: the newest finished run was group BT's review
(dada9d7), **success**; B10's engine (013f175) was cancelled by the next push (not red); B9 (84f47c0) and B10's
interface (3d64979) were running. Both later finished **success**. Nothing to fix first. **Check first: this
package's runs** (65d93e9 and the interface commit).

## REBASE-BR1's line numbers, checked against the tree at 3d64979

- `algo/src/gallery.rs` `path`: 340-399 (REBASE: 340-399). Right.
- `engine/src/filters_ext.rs`: pathBlur notation 853-857, parser `path_blur` 444-461, hook line 239 (B10's `wrap`). Right.
- `ui-egui/src/dialogs/blur_pins.rs` overlay 182-198: right. `dialogs.rs` `pub mod blur_pins;` is at **737** (REBASE: 699).
- `canvas/document_display.rs` `blur_pins::overlay`: 517. Right.
- `dialogs/filter_preview_ui.rs` `locator`: 138. Right.
- `filter_dialog.rs` proxy scaling: **1191-1192** (REBASE: 1184; B10 already noted 1191).
- `filter_dialog/rows.rs` `custom_rows`: 56, the Blur Gallery arm 64-68. Right.

## What was built

### Algo: `crates/algo/src/gallery/effects/path_fx.rs` (new; tests in `path_fx/tests.rs`)

- **Where, a deviation recorded:** REBASE says `gallery/path_fx.rs` (a child of `gallery`, one more `mod` line in
  upstream's `gallery.rs`). I made it a child of B10's `effects` (`pub(crate) mod path_fx;` in `effects.rs`), so no
  upstream line was added. It needs none of the parent's private helpers.
- `PathExtras { centered (true), mode: Basic | RearSyncFlash, paths: Vec<PathShape> }` and
  `PathShape { knots: Vec<Knot { anchor, in, out }>, end_speeds: Option<[f32; 2]>, end_shapes: Option<[[f32; 2]; 2]> }`.
  Re-exported from the crate root with `MAX_KNOTS` (64), `MAX_EXTRA_PATHS` (16), `REAR_FLASH` (0.5).
  The spec's plain `[f32; 2]` end fields are `Option`s here: `None` is today's blur (the path's Speed, the tangent).
- `GalleryFx` gained `path: Option<PathExtras>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`, so
  B10's serialised form is unchanged). B10's two struct literals got `path: None`.
- `PathFlow` moved from `effects.rs` into `path_fx.rs` and grew the extras; B10's strobe and noise now use
  `PathFlow::with_extras`, so they follow the curves and end speeds too. `path_flashes` takes `centered`.
- The kernel (`path_fx::run`, called from B10's `effects::blur` when `fx.path` is set):
  - knots: cubic spans flattened to ~6 px pieces, at most 16 per span and 2048 in all; a span between corner knots
    (or handles on their anchors) is one straight segment, so corner knots are exactly the `points` polyline;
    non-finite knots and handles are left out;
  - End Point Speed **replaces** the path's Speed (px at each end, linear along the path); Taper still applies on
    top. **Choice, recorded:** Photoshop's Speed is a global % over the end speeds; PhotoCraft's per-path `speed` is
    px already, so the end speeds are px and the dialog keeps `speed` = the larger end speed;
  - blur shapes: the direction blends from the tangent toward the shape over the first and last half of the path
    (smoothstep weights); only the shape's direction counts, its length does not (**choice**);
  - Centered Blur off: samples 0 … −length along the path (as the JavaScript `pathBlur`, `s = -u`);
  - Rear Sync Flash: the sample at the leading end of the kernel (the pixel itself when not centred, +length/2 when
    centred) takes half the result (`REAR_FLASH`). **Choice, recorded:** JS had no Rear Sync, Photoshop does not
    document the weight.
  - With default extras (`PathExtras::is_plain`) the output is `gallery::path`'s bit for bit (same expressions).
- Halo: `lib.rs`'s `GalleryFx` arm now calls `gallery::effects::halo(fx)`: for Path Blur with extras
  `max(speed, end speeds) / 2 + 1` (centred) or `+ 1` on the full length (not centred), else the blur's own.

### Engine: `crates/engine/src/gallery_fx_params/path.rs` (new; tests in `path/tests.rs`)

- `wrap` (B10) now reads `path::extras(p, &mut base)` for `filter.blurGallery.pathBlur` and builds the wrapper when
  an effect **or** an extra changes the blur. No new hook: `filters_ext.rs:239` is B10's line.
- Keys: `centered` (also JS's `centeredBlur`), `mode` (`basic|rearSyncFlash`), and per `paths` object `knots`,
  `endSpeeds`, `endShapes`. The extras follow the same `paths` objects upstream's `list::<BlurPath>` kept (a
  non-object entry is dropped by both, so indices stay aligned).
- The knots' anchors replace the path's `points` in the base variant, so a path of corner knots is the plain Path
  Blur (the wrapper is not built).
- Clamps: 64 knots per path, 16 paths with extras, speeds 0–500 (#708's limit), anchors and handles ±10 bounds,
  shapes ±1000. The notation gained `"centered":bool=true,"mode":"basic|rearSyncFlash"="basic"` (one upstream
  string, `filters_ext.rs:856`). `knots`, `endSpeeds`, `endShapes` are documented in the module header (the
  notation's `paths` is `json`, which makes no row).

### UI: `crates/ui-egui/src/dialogs/path_blur_ui.rs` (new; tests in `path_blur_ui/tests.rs`)

- `PathBlurOverlay`, a Pigment `Component` (`#[component(canvas_control)]`), modelled on `BlurPinsOverlay`: parts
  for the selected path's handles and end arrows (and shape arrows), every point, every line, and the image.
  - click on the image: a point on the path being drawn, or a new path (16 paths, 64 points at most);
  - drag from that click: the point's handles (out = pointer, in mirrored);
  - double-click on a point: ends the path; ⌥-click a point: corner ↔ smooth (handles along the neighbours, ⅓ of
    their distance);
  - drag a point, a handle (mirrored unless ⌥ at the press), a line (the whole path), an end arrow (that end's
    speed = the drag's reach along the path, whole px) or a red shape arrow (with Edit Blur Shapes);
  - every drag is one Begin…Commit gesture of the dialog's fields; nothing touches the document's history until OK.
- **Found in the code, recorded:** shown with `.show(ui)` inside a `scope_builder` (as upstream's
  `blur_pins::overlay` does), a zero-measure canvas control gets no rect: its `parts`/`update` never ran and no press
  arrived. `show_at(ui, at)` works. A throwaway harness test showed the same for upstream's pins: an Iris dialog
  with a click on the canvas kept one pin with `.show(ui)` and got a second with `.show_at(ui, at)`. I did not change
  `blur_pins.rs` (upstream, out of scope); **worth a follow-up** (confirm in the app, then one line, `show_at`).
- `rows(app, params)` (the `custom_rows` arm): the path row (`Param::custom("paths", …)`) takes the place of the flat
  Speed, Taper and Start/End X/Y rows; then Centered Blur and Flash (Basic Blur / Rear Sync Flash) from the notation,
  relabelled. B10's `ANCHORS` gained `centered` and `mode`, so Motion Effects and Noise follow them.
  **Deviation, recorded:** REBASE put Centered Blur and the mode inside `path_row`; as notation rows they are
  remembered and reachable by `ui.dialog.set`, as B10 argued for its keys.
- `path_row(bounds)`: the selected path's Speed (scales its end speeds with it) and Taper sliders, Edit Blur Shapes
  (checkbox), Delete Path, End Path (while drawing), two hint lines, and `cx.pass_canvas_gesture(canvas,
  CanvasGesture::PRIMARY)` inside a `Stack`, as `BlurPinsPanel` does. A dialog that opens without `paths` seeds one
  path from the flat keys (start/end, speed, taper), as Photoshop opens with one path.
- Fields: `paths` (the command's shape: `points` always, `knots` only when a point curves, `endSpeeds`, `endShapes`
  when set), and the row's own `selected`, `pathDrawing`, `editShapes` (declared as companions). Those three reach
  the command's params and the journal, as the pins' `selected` does; the engine ignores them.
- `scale_for_proxy`: divides each path's `speed` and `endSpeeds` by k (upstream scaled only the flat `speed`, so a
  Path Blur preview with listed paths was k times too long before).
- `locator` (preview pane): not for Path Blur, the image is the overlay's.

## Hooks into upstream files (all in FORK.md, "Blur Gallery: Path Blur on the image")

| File | Hook |
|---|---|
| `crates/algo/src/lib.rs` | the `GalleryFx` arm of `halo_ext` → `gallery::effects::halo(fx)` (B10's line changed); `pub use gallery::effects::path_fx::{…}` |
| `crates/engine/src/filters_ext.rs` | `centered` and `mode` appended to the `pathBlur` notation |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod path_blur_ui;` after `gallery_fx_ui` |
| `crates/ui-egui/src/dialogs/filter_dialog/rows.rs` | `custom_rows`: `path_blur_ui::PATH => path_blur_ui::rows(app, params)` |
| `crates/ui-egui/src/canvas/document_display.rs` | `path_blur_ui::overlay(app, ui, rect)` after `blur_pins::overlay` |
| `crates/ui-egui/src/dialogs/filter_preview_ui.rs` | `locator`: `&& !path_blur_ui::handles(key)` |
| `crates/ui-egui/src/dialogs/filter_dialog.rs` | `scale_preview_params`: `path_blur_ui::scale_for_proxy` under B10's line |

Pigment files changed: `algo/src/gallery/effects.rs` (B10: `path` field, `blur`/`halo`/strobe/noise use the flow),
`engine/src/gallery_fx_params.rs` (B10: `wrap`), `ui-egui/src/dialogs/gallery_fx_ui.rs` (B10: `ANCHORS`).
Docs: `docs/FORK.md` (new section), `docs/parity/README.md` row 171 ("Done in 0.6").

## Tests

- **algo** (`gallery::effects::path_fx::tests`, 11, all pass; the whole algo suite 1028 passed, 28 skipped):
  default extras and corner knots (with handles on their anchors, end speeds equal to the speed) are the plain Path
  Blur bit for bit, with and without alpha, and the same halo; a 2-knot curve with zero handles is the polyline
  (the knots win over other points); Centered Blur off moves the smear's centroid by len/2 (±1.5) and leaves nothing
  ahead, halo the full length; end speed 0 at one end: length 30 → 15 → 0 along the path, the end pixel is the
  source, halo the larger end speed; handles curve the flow (level at the arch's apex, upright near its start); blur
  shapes bend only the ends; Rear Sync Flash's sharp copy sits on the dot (not centred) or len/2 before it
  (centred), the trail kept at half strength; a 3-flash strobe without centring flashes at 0, −len/2, −len behind
  the pixel; **tiled equals untiled** (tiles 13 and 32) with curves, end speeds, shapes, both centrings, Rear Sync,
  strobe and grain on; hostile knots (5000, NaN, 1e30 handles), infinite speeds stay finite and within the segment
  budget; serde round trip (`rearSyncFlash`, `in` omitted when absent, no `path` key without extras).
- **engine** (`gallery_fx_params::path::tests`, 6, all pass; with B10's 6): no extras / equal end speeds /
  unknown mode → plain variant; corner knots become the points; each extra builds the wrapper, with an effect in one
  wrapper, other gallery blurs ignore the keys; the extras follow the paths the base kept (non-object entry
  dropped); hostile values clamped (1000 knots → 64, 40 paths → 16, end speeds 1e9/−5 → 500/0, a bad shape drops the
  pair, NaN anchors left out); for four extras calls: one history step, pixels differ from plain, the journal keeps
  the params exactly and replays to the same pixels, undo and redo; a smart filter keeps `centered`, the knots and
  the end speeds and re-renders the same pixels after hide/show.
  - The panic hunt (`--test panic_hunt -- --ignored`): pass.
  - The whole engine suite (nextest `--lib --bins --tests`): 5086 passed, **1 failed**:
    `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters` (timing, "stopped 39 s after the
    cancel"), the same container-only failure B10 recorded on 84f47c0 without its work. Not chased.
- **ui** (`dialogs::path_blur_ui::tests`, 8, all pass):
  - the Path Blur dialog's rows: paths (custom), Centered Blur (bool, true), Flash (Basic Blur / Rear Sync Flash,
    basic), then Motion Effects; no flat Speed/Taper/start/end rows;
  - the fields round trip (curves, end speeds, shapes, selection, Edit Blur Shapes), the flat keys seed the first
    path, hostile JSON is dropped or clamped;
  - the row writes what the engine takes: through `command_params` and `filters::params_for` the curve's knots, end
    speeds and shapes reach `PathExtras`, and straight paths stay the plain variant;
  - the proxy halves `paths[].speed` and `endSpeeds` at k = 2, not taper, not other commands;
  - model edits: add points, mirrored and ⌥ handles, corner toggle, end arrow, shape arrow, moving and deleting a
    path, the 16-path and 64-point limits;
  - `ui.dialog.set` of `paths`, `centered`, `mode`, then OK: one history step, the journal holds them;
  - **harness through the real canvas and the modal dialog** (`document_area` + `dialogs::run`): click, click,
    double-click makes a 2-point corner path in the dialog's `paths` (selected, drawing ended), the document
    untouched; dragging the seeded path's end arrow 20 px sets `endSpeeds` [50, 70], and a press-drag on the image
    starts a new path whose first point has mirrored handles; no history step.
  - Targeted dialog tests (path_blur_ui, gallery_fx_ui, blur_pins, filter_dialog, filter_preview): 108 passed.
  - Whole interface suite: 3903 passed, 6 skipped, 0 failed.

## Checks (the brief's variables, TMPDIR=/dev/shm/pt, CRAFT_I18N_DIR and CRAFT_FONTS_DIR as CI)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p photocraft-algo -p photocraft-engine --lib --tests -- -D warnings`: clean.
- `cargo clippy -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests -- -D warnings`: clean.
- `python3 pigment/scripts/pigment-rebrand.py --check`: clean.
- Not needed: xtask layers, panel-commands, scorecard (no crate, preference or panel command).
- Whole interface suite (nextest `-j 3 --lib --bins --tests`): 3903 passed, 6 skipped, 0 failed (1059 s).

## Spec rows

- Row 24: **done**: on-canvas paths with curve handles (cubic knots), several paths, Speed and Taper per path,
  Centered Blur (on/off), End Point Speed per end (arrows), Edit Blur Shapes (red arrows), Basic Blur / Rear Sync
  Flash. The JS port oracle (`pathPolyline` Catmull-Rom) was not ported: Photoshop and REBASE ask for handles, and
  corner knots keep the polyline.
- PSD: nothing to map (no Blur Gallery entry in the smart-filter map, as B10). Pigment-native in `.pigment` smart
  filters.
- Not done, not in the spec: the legacy `.pigment` importer maps no Blur Gallery filter (B10 noted it); JS
  `path-blur` with `paths[].points` as `{x, y}` objects, `endSpeeds` and `centeredBlur` would map to `points`
  arrays, `endSpeeds` (× speed/100, JS's `speed` was a %) and `centered`.
- Keyboard: the overlay's parts are pointer-only (with reasons); the row's sliders, checkbox and buttons are the
  keyboard path (no keyboard way to add points, as for the pins' canvas).

## Commits

- `65d93e9` Pigment Path Blur extras (B11), algo and engine
- `9081bba` Pigment Path Blur on the image (B11), interface and docs

Both pushed. CI was not waited for on the last push.

## For the next packages

- **B12 (Lens Correction workspace)** and later canvas controls: show a Pigment canvas control with
  `show_at(ui, rect)`, not `.show(ui)` inside a `scope_builder` (see above). `path_blur_ui.rs` is a working example
  of an interactive Pigment `Component` with parts, a `Bind`, Begin/Propose/Commit and the modal pass-through; the
  harness in its tests draws `document_area` and `dialogs::run` together. Keep the canvas points pressed left of the
  dialog window (the tests centre the view so the points sit 300+ px left of the window's middle).
- **B13**: `algo/src/lib.rs`'s `halo_ext` `GalleryFx` arm is now `gallery::effects::halo(fx)`; B10's notes on the
  `None =>` arm of `filters_ext::params_for` still hold.
- `GalleryFx` now has three fields; build it with `path: None` outside Path Blur.

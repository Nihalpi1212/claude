# PKG-port-B13: Filter › Sharpen › Shake Reduction (PORTS-B row 28)

Built by the fifth and last package of group BR1, on `claude/pigment-photocraft` after `3eac0c1` (B12). It follows
REBASE-BR1 "B13", which wins over PORTS-B where they differ; where both were wrong about the code, the code was
followed and the point is listed under "Spec and REBASE against the code".

## CI at the start

`gh run list --branch claude/pigment-photocraft` at about 06:20 UTC Nov 29: the newest finished run was B11's
algo/engine (65d93e9), **success**; B12's algo/engine (39d7f97) cancelled by the next push (not red); B11's interface
(9081bba) in progress and B12's interface (3eac0c1) pending. No finished run was red, so nothing to fix first.
**Check first: 9081bba, 3eac0c1 and this package's three runs.**

## REBASE-BR1's line numbers, checked against the tree at 3eac0c1

- `algo/src/lib.rs`: `halo`'s `ChannelNoise`/`Convolution` arms at **657-658** (REBASE 650-652); `label` at **737**
  (727); `kernel` at **880** (872); `checked_native_filter` at **1200** (1191-1212); `working_bytes` at **1242** (1233).
- `engine/src/filters.rs`: `filter_cmd!` sharpen rows 480-482 and the parse at 106: right; `has_filterable_layer` 245:
  right; `run_filter` at **280** (269).
- `engine/src/filters_ext.rs`: the `params_for` `match` at 237-241, B10's `wrap` on 239, the `None =>` arm on 240: right.
- `engine/src/cmd.rs`: `pub mod lens_cmds;` at **132** (126); the AI specs line at **1527** (1475).
- `ui-egui/src/dialogs/filter_dialog.rs`: `FULL_RESOLUTION_PREVIEW` at **87** (84).
- `ui-egui/src/dialogs/filter_dialog/rows.rs::custom_rows` at 56: right.
- `ui-egui/src/menus/items.rs`: `PLACE_AFTER` at 40: right; the engine-spec rows at **184** (181-188).
- `ui-egui/src/menu_catalog.rs`: Sharpen rows at **631-635** (627-631).
- There is no shared `crate::pigment_menus::place_after`: U4 put its line into upstream's `PLACE_AFTER`, and so does B13.

## What was built

### Algo: `crates/algo/src/sharpen/shake.rs` (new; tests in `sharpen/shake/tests.rs`)

- `pub mod shake` (re-exported as `photocraft_algo::shake`): `ShakeOptions { trace_bounds, source_noise:
  SourceNoise::{Auto, Low, Medium, High}, smoothing, artifact_suppression, regions: Vec<ShakeRegion { rect: [x, y, w,
  h], bounds }> }` (serde camelCase, defaults 41 / auto / 30 / 30 / none, `regions` not written when empty),
  `ShakeKernel { length, angle, size, half, data }`, `line_kernel`, `estimate_kernel(surface, rect, trace_bounds) ->
  Option<ShakeKernel>`, `apply_with(surface, options, area, domain, selection, ctl) -> Result<Surface, Error>`,
  `MAX_REGIONS` (8), `TRACE_BOUNDS` (10..=199), `trace_bounds()` (clamp).
- **Estimate** (JS `estimateShakeKernel`): the luma plane (Rec. 601, transparent = 0, read in 64-row strips, at most
  64 MP) of the area grown by the Blur Trace Bounds and clipped to the domain; tiles of the largest power of two ≤ 512
  that fits, on a half-tile grid, ranked by gradient energy; the averaged cepstrum of the best three (Hann window,
  `ln(|F|² + ε)`, rustfft in f64); the strongest negative spike in `3 ≤ |q| ≤ min(bounds, N/2 − 2)`; detected only
  when it is 6 MADs below the median, leads the runner-up (3 px from it and from its mirror) by 1.35, and the
  sharpest tile's gradients are 1.6× anisotropic across the trace; parabolic sub-pixel length. JS's thresholds kept.
- **Deconvolution** (JS `wienerDeconvolve`): per colour channel (two per complex FFT), `W = conj(H) / (|H|² + K (1 +
  4 P²))`, P the Laplacian response; K from Source Noise (Low 5e-3, Medium 1.5e-2, High 5e-2, Auto from the median
  3×3 residual of the luma, clamped to 1.2e-2..5e-2, as JS). Output clamped to the window's own range (at least 0–1),
  so 8/16-bit stay in range and HDR keeps its highlights.
- **Tiles**: non-overlapping cores, each read with a pad of real neighbours (edge pixels of the domain repeated
  beyond it). Measured: the regularised inverse rings for about `1.4 × kernel size / √K` px (tail beyond it sums
  below 2e-3), so the pad is that plus 11 px, the FFT the next power of two ≥ 3 × pad (256..2048). A tile then
  matches a whole-area run within 1/255 (test). Tiles run in parallel groups bounded by a 768 MB budget; the cancel is
  checked before each group and each tile; progress after each group.
- **Smoothing** (JS's bilateral, radius `round(1 + s/50)` ≤ 3, threshold `(2 + s/4)/255`, weighted by alpha) and
  **Artifact Suppression** (3×3-smoothed original luma, 5×5 deviation, `smoothstep(0, (1 + 0.12 a)/255)` blend back
  to the original) work tile-locally on the deconvolved core ± 3 px.
- **Regions**: each region (at most 8, clipped to the domain) gets its own estimate with its own bounds; the results
  blend per pixel by `1 / (d² + 1)` to the region centres. With regions, the plain whole-area estimate is not used;
  regions that find nothing drop out; none found leaves the image unchanged.
- No trace found: the surface comes back unchanged (`apply_with` returns a clone).
- Alpha never changes; pixels with alpha 0 keep their colours; the selection mixes through `crate::mix_selection`.
- `lib.rs`: `FilterParams::ShakeReduction(shake::ShakeOptions)` after `Convolution`; `Halo::Bounds`; label "Shake
  Reduction"; `kernel` arm `src.crop(out)` (never reached: the checked path runs first); `checked_native_filter` arm;
  `working_bytes` adds `shake::extra_bytes` (luma plane, cepstrum, filters, tiles in flight, sized by the trace
  bounds and the worst noise constant of the Source Noise setting).

### Engine: `crates/engine/src/cmd/shake_cmds.rs` (new; tests in `shake_cmds/tests.rs`)

- `filter.sharpen.shakeReduction`, label "Shake Reduction…", menu `["Filter", "Sharpen"]`, `journal: true`,
  `enabled: filters::has_filterable_layer`, notation
  `{"traceBounds":10..199=41,"sourceNoise":"auto|low|medium|high"="auto","smoothing":0..100=30,"artifactSuppression":0..100=30,"regions":json}`
  plus a remark.
- `run` validates (`validate`: every key known and in range, `regions` a list of at most 8 `{rect: [x, y, w, h], bounds?}`
  with finite coordinates within ±2²⁴, positive sizes, bounds 10..199; `layer`, `target`, `coalesce` allowed; anything
  else `BadParams`), then `filters::run_filter(s, ID, p)`: one history step on the pixel layer (or a smart filter on a
  smart object), journaled, Actions-recordable.
- `params_for(id, p)` (hooked at the end of `filters_ext::params_for`) decodes tolerantly for stored smart filters:
  values clamped, bad types defaulted, malformed regions dropped, 8 kept, coordinates clamped to ±2²⁴.
- PSD: no smart-filter mapping exists for it (Photoshop 2026 has no Shake Reduction), so a smart filter keeps
  Pigment's own JSON params in `.pigment`, as Blur Gallery's effects do; PSD export treats it as every unmapped
  smart filter (B10's notes: it warns and omits the filter). Not tested here.

### UI: `crates/ui-egui/src/dialogs/shake_ui.rs` (new; tests in `shake_ui/tests.rs`)

- The generic filter dialog from the notation. `shake_ui::rows` (from `custom_rows`) renames Trace Bounds to
  "Blur Trace Bounds" in px and labels Source Noise's Auto/Low/Medium/High, then adds the **Blur Trace** row: a 96 pt
  black square with the kernel image (peak white, nearest filtering) and "15.2 px at 0°" or "No blur trace found: the
  filter leaves the image as it is". It estimates on the dialog's target layer (`distort_ui::active_filter_target`) in
  the same rectangle the filter searches (selection bounds or canvas, grown by the bounds, inside canvas ∪ layer),
  cached in the egui context's memory by (document, revision, layer, bounds). The row writes no parameter.
- Previewed at full resolution (`FULL_RESOLUTION_PREVIEW`): a proxy would shrink the trace below the bounds.
- Menu: after Sharpen More through `PLACE_AFTER`. **Choice, recorded:** Photoshop listed Shake Reduction first in
  Sharpen, but the menu builder can only place after an item; REBASE asks for after Sharpen More.

## Hooks into upstream files (all in FORK.md, "Filter › Sharpen › Shake Reduction")

| File | Hook |
|---|---|
| `crates/algo/src/sharpen.rs` | `pub mod shake;` |
| `crates/algo/src/lib.rs` | `pub use sharpen::shake;`; the `ShakeReduction` variant; arms in `halo`, `label`, `kernel`, `checked_native_filter`; `shake::extra_bytes` in `working_bytes` (2 lines) |
| `crates/engine/src/cmd.rs` | `pub mod shake_cmds;` and `v.extend(shake_cmds::specs());` |
| `crates/engine/src/filters_ext.rs` | `.or_else(\|\| crate::cmd::shake_cmds::params_for(id, p))` on the `None =>` arm |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod shake_ui;` |
| `crates/ui-egui/src/dialogs/filter_dialog/rows.rs` | the `shake_ui::COMMAND => shake_ui::rows(app, params)` arm in `custom_rows` |
| `crates/ui-egui/src/dialogs/filter_dialog.rs` | `"filter.sharpen.shakeReduction"` in `FULL_RESOLUTION_PREVIEW` |
| `crates/ui-egui/src/menus/items.rs` | `("filter.sharpen.shakeReduction", "filter.sharpen.sharpenMore")` in `PLACE_AFTER` |

Docs: `docs/FORK.md` (new section), `docs/parity/README.md` row 175 ("Done in 0.6"). `docs/user` has no filter pages.

## Tests

- **algo** (`sharpen::shake::tests`, 16, all pass; the whole algo suite 1048 passed, 28 skipped):
  - `line_kernel` normalised, centred, finite for NaN/∞/huge inputs; a horizontal trace weighs the centre row only;
  - JS's scene (384×320, ramps and 20 discs) shaken 15 px horizontally: the estimate finds 15 ± 2 px at 0 ± 5°; shaken
    11 px vertically: 11 ± 2 at 90 ± 5°; bounds 12 cannot find a 31 px shake;
  - a sharp image: no trace, and the filter returns it bit for bit;
  - the deconvolved MSE against the original is below 0.9 × the blurred MSE; also with Smoothing and Suppression off
    and for each Source Noise preset; alpha untouched;
  - deterministic (two runs equal);
  - **tiled equals one whole-area tile** within 1/255 for cores of 64, 100 and 257 px (F32, so no 8-bit rounding hides
    a difference), and the automatic tiling too;
  - a cancel after the first progress report returns `Cancelled` between tiles; a cancel before the start too;
  - one region over the image equals the plain run; two regions (left horizontal 15 px, right vertical 9 px, 768×320)
    each find their own trace at their own centre and each half comes closer to the original; an off-canvas region
    leaves the image unchanged;
  - the selection: unselected pixels and a transparent stripe keep colour and alpha bit for bit;
  - hostile options (NaN, ∞, 1e30, 1000 regions of i32 extremes, negative sizes) give finite output; empty, inverted,
    8 px and i32-extreme areas and domains are `Ok`/`Err`, never a panic (`WorkspaceLimit` for the extreme area);
  - serde camelCase round trip through `FilterParams` (`{"filter":"shakeReduction",…}`), defaults when absent, no
    `regions` written when empty; label; `is_global`;
  - `working_bytes` admits more than Channel Noise plus the luma plane, more again for 199 px bounds with regions;
  - `try_apply_in_with` and `apply_tiled` (tile 64) dispatch to it and give the same pixels.
- **engine** (`cmd::shake_cmds::tests`, 7, all pass):
  - `options` clamps (1e9 → 199, 3 → 10, −5 → 0, strings → defaults), keeps 8 of 20 regions, drops malformed ones,
    clamps a region's rect and bounds; `params_for` and the runner's `filters::params_for` chain agree;
  - `validate` accepts the documented forms and refuses 15 wrong ones (types, ranges, 9 regions, bad rects, unknown keys);
  - the command is one history step, closer to the unshaken scene, journaled with its params, replayed from the
    journal to the same pixels, undone and redone;
  - a sharp layer stays bit for bit; one region over the canvas equals the plain run; an off-canvas region changes nothing;
  - on a smart object it is a smart filter keeping `sourceNoise`/`artifactSuppression`, re-rendering the same pixels
    after hide and show;
  - the spec's label, menu, journal flag and notation; hostile params are errors and leave the pixels; no document is
    an error.
  - The panic hunt (`--test panic_hunt -- --ignored`): pass (47 s).
  - The whole engine suite (nextest `--lib --bins --tests`): 5096 passed, 26 skipped, **1 failed**:
    `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters` (52 s), the container-only timing
    failure B10 and B11 recorded (fails without this package too; CI passes it).
- **ui** (`dialogs::shake_ui::tests`, 4, all pass):
  - the dialog's rows are Blur Trace Bounds (10–199, 41), Source Noise (Auto, Low, Medium, High; auto), Smoothing,
    Artifact Suppression and Blur Trace, in that order; no document, no trace row;
  - the trace row's estimate on a 15 px shake (15 ± 2 at 0 ± 5°), its caption and kernel image; the context's memory
    keeps it by source and bounds; 12 px bounds find nothing; a sharp layer has no trace;
  - the menu row sits right after Sharpen More in Filter › Sharpen, enabled, labelled "Shake Reduction…"; the preview
    factor is 1;
  - two real frames (`canvas::testing::frame`) draw the dialog and its trace row (the cache holds the 15 px trace);
    `ui.dialog.set` of traceBounds, sourceNoise and smoothing reaches `command_params` (no trace key, and it
    validates); OK journals `filter.sharpen.shakeReduction` with them as one history step.
  - Whole interface suite: see "Checks".

## Checks (the brief's variables, TMPDIR=/dev/shm/pt, CRAFT_I18N_DIR and CRAFT_FONTS_DIR as CI)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p photocraft-algo -p photocraft-engine --lib --tests -- -D warnings`: clean.
- `cargo clippy -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests -- -D warnings`: clean.
- `python3 scripts/pigment-rebrand.py --check`: clean.
- Panic hunt: pass.
- Whole interface suite (nextest `--profile ci -j 3 --lib --bins --tests`): **3915 passed, 6 skipped, 0 failed** (1041 s), after the last code change.
- Not needed: xtask layers (no crate), panel-commands and scorecard (no preference, no panel command; the menu row
  comes from the engine spec, and `parity-checklist.md` is generated from `menu_catalog.rs`, which is untouched).
  CI's `clippy --workspace --all-targets` was not run here: no example or bench matches `FilterParams` exhaustively
  (B10 checked by grep), and no existing variant changed.

## Spec rows

- Row 28: **done**: the kernel estimate, Wiener deconvolution, Blur Trace Bounds, Source Noise (Auto/Low/Medium/High),
  Smoothing, Artifact Suppression, multiple trace regions blended by distance, the kernel trace preview in the dialog,
  the menu row, journal, Actions, smart filters, the panic hunt.
- **Not done:** the region rectangles on the image (click-drag adds a region), the spec's "follow-up inside the
  package if time allows": regions are set through `regions` by scripts, MCP and Actions, not on the canvas. It needs
  its own canvas control as B11's Path Blur has (`path_blur_ui.rs` is the model: a `Component` whose parts edit a
  `regions` JSON field, with the modal pass-through).
- **Dropped by the spec:** the Detail loupe (the dialog's preview and zoom cover it).

## Spec and REBASE against the code (recorded)

1. **`"regions":json?`** (REBASE): the notation parser treats exactly `json` as a non-editable value; `json?` would
   fall through to an integer row. The notation uses `json`.
2. **"Estimated once per apply over the domain"** (REBASE) vs JS (the area grown by the bounds): the code estimates in
   the area (selection bounds, else the layer's output area) grown by the bounds and clipped to the domain, as JS did.
   Without a selection that is the domain; with one, the selection picks the trace, and the preview estimates the
   same rectangle, so the dialog shows what OK applies.
3. **"params_for clamps … rects inside the canvas"** (REBASE): `params_for(id, p)` has no document, so it clamps
   coordinates to ±2²⁴ and sizes to 1..2²⁴; the algorithm clips each region to the domain (an off-canvas region finds
   nothing). `validate` lives in the command's own `run`, not in `filters::validate_params` (an upstream file), which
   leaves unknown ids to `gallery_cmds::validate_params` (Ok).
4. **Tiles "about 512 px plus the kernel margin, windowed"** (REBASE) and JS's `pad = half + 8` with an 8 px overlap
   ramp: measured, the regularised inverse of a 15 px trace still has 1.9e-2 of its weight beyond 128 px at the Auto
   minimum K (5e-5 beyond 256), so a kernel-sized pad gave tile seams of 0.05 (13 levels). The pad follows the
   filter's reach instead (see "Tiles"); no window or overlap is needed. For the longest traces at Low noise the pad
   is capped (2048 px FFT, core ≥ 512) and the far tail is cut; the 1/255 test covers the default range.
5. **Kernel preview "on the sharpest 512 px tile"** (REBASE): the row runs the same estimate as the filter (the
   three sharpest tiles of the search rectangle), so what it shows is what OK applies.
6. A sharp image still makes one (empty) history step, as every filter run through `run_filter` does.

## Commits

- `5867a1a` Pigment Shake Reduction (B13), algo
- `3464ce8` Pigment Shake Reduction (B13), engine
- `13f499f` Pigment Shake Reduction (B13), interface and docs

All pushed. CI was not waited for on the last push.

## For the next group (BR2: B14 to B18)

- B14 (Focus Area) and B16 (Object Selection) are next in `smartselect_cmds.rs`; nothing of B13 touches them.
- A checked whole-domain filter in algo now has a small Pigment model: `sharpen/shake.rs` (`apply_with` with
  `Interrupt`, `checked_pixels`, strip-read luma, parallel tile groups under a byte budget, `extra_bytes` for
  `working_bytes`). B18's scripted patterns can follow it if they need the whole area.
- The dialog-pass cache pattern (`egui::Id::unique` + `Context::data` keyed by document, revision and layer) is in
  `shake_ui.rs`; on a 24 MP layer the first estimate costs a strip-read of the luma (a fraction of a second) in the
  pass. Moving it to a background job (`cx.pending` as B12's workspace does) is a possible follow-up.
- `PLACE_AFTER` in `menus/items.rs` now has two Pigment lines (U4, B13); a later package placing a menu row can add
  its own line there.
- The engine suite's container-only timing failure (`legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`)
  is still there in this container.

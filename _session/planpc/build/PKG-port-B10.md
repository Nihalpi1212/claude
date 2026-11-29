# PKG-port-B10: Blur Gallery Effects (Bokeh), Motion Effects (strobe) and Noise (PORTS-B row 23)

Built by the second package of group BR1, on `claude/pigment-photocraft` after `84f47c0` (B9). It follows
REBASE-BR1 "B10" (a wrapper variant, flat keys), which wins over PORTS-B row 23 where they differ.

## CI at the start

`gh run list --branch claude/pigment-photocraft` at start (~03:00 UTC Nov 29): the newest finished run was B8's
engine (3e2966e), **success**; B8's interface (a418c29) was cancelled because the next push superseded it (not red).
Group BT's review (dada9d7) finished **success** during this package. B9 (84f47c0) was still running when I left. No
finished run was red, so there was nothing to fix first. **Check first: B9 (84f47c0) and this package's runs.**

## REBASE-BR1's line numbers, checked against the tree at 84f47c0

- `algo/src/lib.rs`: variants 526-545, `label` 781-785, `halo_ext` 836-839, `kernel` 1040-1046. All still right.
- `engine/src/filters_ext.rs`: the hook was at line 239 and the notations at 829-858. Both right.
- `ui-egui/src/dialogs/filter_dialog.rs`: the `blur_pins::scale_for_proxy` call is at **1191** now (REBASE said 1184).
- `filter_dialog/rows.rs::custom_rows` (56) and its Blur Gallery arm (64-68): right.

## What was built

### Algo: `crates/algo/src/gallery/effects.rs` (new; tests in `gallery/effects/tests.rs`)

- `FilterParams::GalleryFx(Box<GalleryFx { blur: FilterParams, effects: GalleryEffects }>)`. The effects are:
  - `Bokeh { light, color, range: [u8; 2] }` (range defaults to 191..255);
  - `Strobe { strength, flashes (2), duration_deg (10) }`;
  - `GalleryNoise { kind: Uniform | Gaussian (default) | Grain, amount, size (25), roughness (50), color, highlights,
    mono, seed }`.
  - serde default: every effect off.
  - Re-exported from the crate root together with `MAX_FLASHES` (100).
- `effects::run`:
  1. the bokeh boost of the source window (lens blurs only);
  2. `crate::kernel(&fx.blur, …)` through `fn blur`, the place where B11 plugs in its path extras;
  3. the strobe (Spin and Path);
  4. the noise.
- **Bokeh** ports `bokehLuts` and `loadRow`. It applies a gain of `1 + 5 × light × w` and a saturation of
  `1 + 2 × color × w` on straight colour, where `w` is the light-range weight with ±8-level soft edges. Values above
  1 spread before the output clamps them. It works in RGB, Indexed and Gray, Bitmap or Duotone. In CMYK, Lab and
  Multichannel the boost does nothing (my choice; JS was RGB only).
- **Strobe, Spin**: per pixel, the first pin that holds it (the same pin `gallery::spin` picks). There are `flashes`
  arcs centred evenly over the blur angle, each `duration` degrees long (capped at the blur angle). They are sampled
  from the unboosted source, feathered at the rim like the spin, then mixed as
  `res += (flash - res) × strength`.
- **Strobe, Path**: a copy of `gallery::path`'s flow field (`PathFlow`). The flashes sit along ±len/2, and each one
  is `duration/360` of the length. Every offset is clamped into ±len/2, so the halo stays the blur's.
  - **Choice, recorded:** Photoshop's unit for the Path flash duration is not documented. JS had no duration at all
    (point flashes).
- **Noise** ports `addGrain`:
  - `hash3` of (seed, x, y) in document coordinates, so the result is tile-independent;
  - 64/255 at 100 % amount;
  - Uniform and Gaussian are per-pixel noise;
  - Grain is JS's value noise (gaussian lattice) in cells of `max(1, size / 10)` px, with roughness patches 4× coarser;
  - Color mixes per-channel streams (seed + 17 + 14c), and Monochromatic forces one stream;
  - Highlights is JS's "keep" (above L 128);
  - Lab gets noise on L only, and alpha never gets noise.
  - The weight follows the local blur in px, computed from the parent's private geometry (`PreparedIris`,
    `pin_distance`, `sigma_of`, `short_side`; no upstream function changed): `smoothstep(0, 1.5, blur)`, with nothing
    below 0.02 px. Path uses its flow length, Spin its arc length.
  - **Choices, recorded:** JS had no Grain type and used size 1..100 as a px cell for its one noise. Here Size and
    Roughness apply to Grain only (Photoshop greys them for the other types), and Size ÷ 10 is the cell in px.
- `lib.rs` arms:
  - `label`: the inner blur's;
  - `halo_ext`: `fx.blur.halo()` (Spin stays `Bounds`);
  - `kernel`: `effects::run`.
  - No other match needed an arm. The `_ =>` fallbacks are right for it: no transparency, not global unless Spin.
  - `working_bytes` does not count the bokeh copy of the source window, one per worker. It is small next to the
    windows it counts. A later package can add it if admission ever matters.

### Engine: `crates/engine/src/gallery_fx_params.rs` (new; tests in `gallery_fx_params/tests.rs`)

- `pub const IDS` holds the five Blur Gallery commands. `pub(crate) fn wrap(id, base, p)` returns `base` unless `id`
  is one of them and `effects(p).active_for(&base)` says an effect changes it:
  - bokeh on Field, Iris and Tilt-Shift only;
  - the strobe on Spin and Path only;
  - noise on all five.
  So `{}`, `null`, `noiseAmount: 0`, or a Spin call with `bokehLight` all give the plain variant.
- `pub fn effects(p)` reads the flat keys first, then the spec's nested `bokeh`/`strobe`/`noise` objects (bokeh range
  as `[low, high]`). Every value is clamped: percentages 0–100, levels 0–255, flashes 1–100, duration 1–360, seed
  0..u32::MAX. A bad type falls back to the default. Gallery filters have no validation (`gallery_cmds::validate_params`
  passes them), so a bad value never errors.
- The keys are appended to the five notation strings in `filters_ext.rs`:
  - Field, Iris, Tilt-Shift: `bokehLight`, `bokehColor`, `lightRangeLow=191`, `lightRangeHigh=255`;
  - Spin, Path: `strobeStrength`, `strobeFlashes=2`, `strobeDuration=10`;
  - all five: `noiseType="gaussian"`, `noiseAmount`, `noiseSize=25`, `noiseRoughness=50`, `noiseColor`,
    `noiseHighlights`, `monochromatic`, `seed`.
  - Roughness 50 and size 25 match Pigment's Grain adjustment (A6). Highlights 0 and Gaussian are JS's defaults.
- **The hook for B11 and B13**: `filters_ext::params_for` now reads

  ```rust
  Some((_, build)) => Some(crate::gallery_fx_params::wrap(id, build(p), p)), // Pigment: Blur Gallery effects (B10)
  None => crate::gallery_cmds::params_for(id, p),
  ```

  - B11 reads its path extras (`centered`, `mode`, `knots`, `endSpeeds`, `endShapes`) inside `wrap`/`effects`. It adds
    `path: Option<PathExtras>` to `GalleryFx` (`#[serde(default)]`), and builds the wrapper when the extras differ from
    the defaults too. That means widening the `active_for` test in `wrap`.
  - B13 adds its `.or_else(…)` to the `None` arm.

### UI: `crates/ui-egui/src/dialogs/gallery_fx_ui.rs` (new; tests in `gallery_fx_ui/tests.rs`)

- `arrange(command, params)` is called once in `custom_rows`, after the `match` (not inside the blur_pins arm), so it
  covers Path Blur too. For the five gallery commands it:
  - takes the effect rows out of the notation rows;
  - relabels them with `tl!` and Photoshop's words (Light Bokeh, Bokeh Color, Light Range Low/High; Strobe Strength,
    Strobe Flashes, Strobe Flash Duration; Type with Uniform/Gaussian/Grain, Amount, Size, Roughness, Color,
    Highlights, Monochromatic, Seed);
  - adds % and ° units;
  - makes Size and Roughness `enabled_when("noiseType", "grain")`. I chose this over REBASE's `visible_when` because
    Photoshop greys them rather than hiding them.
  - Then it splices them, with `Param::section` headings Effects / Motion Effects / Noise, **after the last row keyed
    `pins` or `paths`** (`ANCHORS`). B11's path row, keyed `paths`, gets the sections after it with no change.
- Light Range is two number rows. I did not build a two-thumb slider; REBASE allows that.
- `scale_for_proxy(command, params, k)` divides `noiseSize` by k. It is called beside `blur_pins::scale_for_proxy`.
  B11 adds its own scaling for path speeds there.

## Hooks into upstream files (all in FORK.md, "Blur Gallery: Effects (Light Bokeh), Motion Effects (strobe) and Noise")

| File | Hook |
|---|---|
| `crates/algo/src/lib.rs` | the `GalleryFx` variant after `PathBlur`; arms in `label`, `halo_ext` and `kernel`; `pub use gallery::effects::{…}` after `MAX_WAVE_GENERATORS` |
| `crates/algo/src/gallery.rs` | `pub(crate) mod effects;` after `mod spin_plan;` |
| `crates/engine/src/lib.rs` | `pub mod gallery_fx_params;` after `pub mod filters_ext;` |
| `crates/engine/src/filters_ext.rs` | `params_for` line 239 (`wrap`); the five Blur Gallery notation strings extended |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod gallery_fx_ui;` after `pub mod blur_pins;` |
| `crates/ui-egui/src/dialogs/filter_dialog/rows.rs` | `custom_rows`: `gallery_fx_ui::arrange(command, params);` after the `match` |
| `crates/ui-egui/src/dialogs/filter_dialog.rs` | `scale_preview_params` (~1192): `gallery_fx_ui::scale_for_proxy(command, params, k);` |

Docs: `docs/FORK.md` (new section) and `docs/parity/README.md` (row 170 now "Done in 0.6").

## Tests

- **algo** (`gallery::effects::tests`, 10 tests, all pass):
  - Light Bokeh 100 makes the blurred dot's peak more than 2× the plain peak; the background is unchanged; a light
    range that excludes the dot boosts nothing; `active_for` per blur kind;
  - Bokeh Color raises the red-blue spread;
  - effects off is the plain blur bit for bit for all five blurs, with and without alpha;
  - noise amount 0 with other noise settings on is the plain blur bit for bit; the wrapper's label and halo are the
    blur's;
  - noise: a fixed seed is deterministic, another seed differs, the sharp Iris centre gets no noise, the blurred
    corner does, alpha untouched (all three types);
  - monochromatic noise is equal in every channel, and colour noise is not;
  - **tiled equals untiled** (tiles 13 and 32 against one tile) with bokeh, strobe and grain all on, for all five
    blurs, through `apply_tiled` on RGBA8;
  - a 3-flash Spin strobe on a dot shows peaks at −45°, 0° and 45° and none at ±22.5° (the continuous blur smears
    there); a 3-flash Path strobe shows peaks at x 30/50/70 and none at 40/60;
  - hostile values (NaN, ∞, u32::MAX flashes, 1e30 amount) give finite output of the right length;
  - the wrapper serialises as `{"filter":"galleryFx","blur":{"filter":"spinBlur",…},"effects":…}` and back.
  - The whole algo suite: 1017 passed, 28 skipped (nextest, `--lib --bins --tests`).
- **engine** (`gallery_fx_params::tests`, 6 tests, all pass):
  - no effect keys (or zero or off-panel ones) → the plain variant, and lensBlur is never wrapped;
  - each blur takes its panel's effects, with an inner blur equal to the plain call;
  - flat and nested forms parse alike, and flat wins;
  - hostile values are clamped;
  - for each of the five blurs, the command is one history step, its pixels differ from the plain blur, the journal
    keeps the params exactly, replaying the journal entry gives the same pixels, and undo restores;
  - a smart filter keeps `noiseAmount`/`bokehLight` in its params and re-renders the same pixels after hide and show.
  - The panic hunt (`--test panic_hunt -- --ignored`): pass.
  - The whole engine suite: 5080 passed, **1 failed**: `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`
    ("300ms: stopped 39 s after the cancel"). It **fails the same on 84f47c0 without this package** (checked with the
    work stashed), and CI passed it on dada9d7, so it is container-only timing (eight Median r500 filters). Not
    chased.
- **ui** (`dialogs::gallery_fx_ui::tests`, 4 tests, all pass):
  - Iris's rows: the pins row, then Effects (Light Bokeh first), then Noise (Type first, seed last), with the Type
    labels and default, and Size/Roughness enabled with Grain only;
  - Spin and Path show Motion Effects and no Effects, after Spin's pins; other filters are untouched;
  - the proxy scales `noiseSize` only;
  - `ui.dialog.set` of noiseAmount, noiseType and bokehLight reaches `command_params`, and OK journals
    `filter.blurGallery.irisBlur` with them.
  - Targeted gallery_fx, blur_pins and filter_dialog tests: 70 passed. Whole interface suite (nextest `-j 3 --lib --bins --tests`): 3894 passed, 6 skipped, **1 failed**: `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text` ("not enough working memory" for a radius-99999 Gaussian Blur while other tests ran beside it). Run alone it passes; it has nothing to do with this package.

## Checks (the brief's variables, TMPDIR=/dev/shm/pt, CRAFT_I18N_DIR and CRAFT_FONTS_DIR as CI)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p photocraft-algo -p photocraft-engine --lib --tests -- -D warnings`: clean.
- `cargo clippy -p photocraft-ui-egui --features photocraft-io/heif --lib --bins --tests -- -D warnings`: clean.
  CI's `--workspace --all-targets` was not run here. No example or bench matches `FilterParams` exhaustively
  (checked by grep), and the five variants' struct literals are untouched.
- `python3 scripts/pigment-rebrand.py --check`: clean.
- Not needed: xtask layers, panel-commands and scorecard (no crate, preference or panel command; the commands are
  upstream's with more keys).

## Spec rows

- Row 23, all three panels: **done**: Effects (Light Bokeh, Bokeh Color, Light Range), Motion Effects (Strobe Strength,
  Strobe Flashes, Strobe Flash Duration), Noise (Uniform, Gaussian, Grain; Amount, Size, Roughness, Color,
  Highlights, Monochromatic).
- PSD: nothing to map (REBASE: the smart-filter map has no Blur Gallery entry, and PSD export warns and omits). The
  params are Pigment-native, stored in the smart filter's JSON in `.pigment`.
- Not done, not in the spec: the legacy `.pigment` importer maps no Blur Gallery filter at all
  (`crates/io/src/legacy_pigment/filters.rs`), so a Pigment 0.4 smart filter `iris-blur` with `bokeh`/`noise` does not
  come across. A follow-up could map JS `field-blur`/`iris-blur`/`tilt-shift`/`spin-blur`/`path-blur` to these
  commands. JS `noise.size` is a px cell, so it would map to `noiseType: grain`, `noiseSize: size × 10`; JS
  `distribution` maps to the type when size is 1; JS `lightRange` maps to the low/high keys.

## Commits

All pushed. CI was not waited for on the last push.
- `67eb1b4` Pigment Blur Gallery Effects, Motion Effects and Noise (B10), algo
- `013f175` Pigment Blur Gallery effect keys (B10), engine
- `3d64979` Pigment Blur Gallery Effects, Motion Effects and Noise (B10), interface and docs

## For the next packages

- **B11 (Path Blur)**:
  - Extend `GalleryFx` with `path: Option<PathExtras>` (serde default).
  - Read the extras in `gallery_fx_params::effects`/`wrap`, and make `wrap` build the wrapper when the extras are
    non-default.
  - Run your path blur in `effects::blur` (the one-line `fn blur`).
  - Give the strobe your flow: `path_flashes(src, out, ctx, flow, …)` takes any `Fn(f32, f32) -> Option<(ux, uy,
    len)>`, and `PathFlow::at` is the plain flow.
  - The noise amount for Path is `BlurAmount::Path(PathFlow)`. Switch it to your flow too.
  - Halo: change the `GalleryFx` arm in `halo_ext` to cover your end speeds (today it is `fx.blur.halo()`).
  - Your `paths` canvas row is keyed `paths`, so `arrange` already puts the Motion Effects and Noise sections after it.
- **B13 (Shake Reduction)**: your `.or_else` goes on the `None =>` arm right under B10's line in
  `filters_ext::params_for`. `algo/src/lib.rs` now has `GalleryFx` right after `PathBlur` in the variant list and in
  `label`/`halo_ext`/`kernel`. Add yours as separate arms.
- The proxy preview line for B11 is right under B10's in `filter_dialog.rs` (~1192).

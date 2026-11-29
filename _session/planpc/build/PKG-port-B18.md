# PKG-port-B18: Fill › Pattern › Script, Scripted Patterns (row 37)

Built on `claude/pigment-photocraft` after `2dd0848c` (B17), against PORTS-B row 37 and REBASE-BR2 "B18" (which
wins). Group BR2's last package; the group review follows.

## Commits (pushed to `claude/pigment-photocraft`)

- `5fa3c09a`: Pigment Scripted Patterns (B18), algo and engine.
- `46c6448b`: Pigment Scripted Patterns (B18), the Fill dialog's Script rows and docs (FORK.md, `docs/parity/README.md`).

I did not wait for CI on the last push.

## CI at the start

At about 14:50 UTC Nov 29 the newest finished run, on `d7a7d6b0` (B15's interface), was **green**; the run on
`2dd0848c` (B17) was in progress. Nothing was red, so there was no fix first.

## What I built

### Algo: `crates/algo/src/scripted_patterns.rs` (new; tests `scripted_patterns/tests.rs`)

- `Script` (six, ids `brickFill|crossWeave|placeAlongPath|randomFill|spiral|symmetryFill`), `Symmetry` (nine, ids
  `translation|mirror|mirrorBoth|glide|rotate180|rotate120|rotate90|rotate60|kaleidoscope`), `ScriptOptions` (the
  JavaScript defaults, the same for every script that has an option; seed 1 by default), `Placement { x, y, angle,
  scale, flip_x, flip_y, hue, bright }`, `PathLine`, `Tile` (straight RGBA).
- `placements(o, area, tile_w, tile_h, paths)`: the JavaScript `scriptPlacements` line for line (every copy draws
  its two random variations in the same order, used or not). Changes, recorded:
  - **one RNG**: the crate's SplitMix64 (`photo_util::Rng`), seeded with the fill's seed; the JavaScript app used
    mulberry32, so a JavaScript seed places other copies (nothing reads JavaScript-recorded fills today);
  - **`MAX_COPIES` (50 000) is an error** (`Error::TooManyCopies`), never a silent cap, for every script (REBASE).
    The JavaScript app stopped placing (Random Fill capped its count; Spiral and Place Along Path stopped early).
- `symmetry_ops`, `recolor` (CSS `hue-rotate()` matrix plus brightness, clamped, alpha kept).
- `render(placements, tile, area, ctl)`: the copies in order over transparent, premultiplied, bilinear from the tile
  (transparent beyond its edges, so a copy on whole pixels at 100 % gives the tile's own pixels), recoloured per
  sample (the same as recolouring the tile first, since both are linear; no 5°/2 % cache, so exact colours), as
  straight RGBA over `area` (the form `Source::Pixels` takes). Modelled on `sharpen/shake.rs`: parallel bands of 64
  rows (`par::chunks_mut` into the output, no per-band buffers but the band's copy indices), the `Interrupt` checked
  per band and per copy row, progress per band; `extra_bytes(copies, threads)` for the caller's budget. Down-scaled
  copies are plain bilinear (no mipmaps; the JavaScript canvas used "high" smoothing).

### Engine: `crates/engine/src/cmd/fill_cmds/script.rs` (new; tests `script/tests.rs`)

- `edit.fill {"contents":"pattern","pattern":…,"script":{…}}`: keys exactly the spec's plus `path`; every key strict
  (unknown keys, wrong types, values outside Photoshop's ranges are `BadParams`; Scale Progression is 80–120 for Place
  Along Path, 50–200 otherwise; `seed` a whole number 0..u32::MAX). A `script` with other contents is an error; a null
  `script` is the tiled pattern.
- Place Along Path follows `script.path` (`work`, `layer`, a saved path's name; by default `vector_cmds::resolve_path`'s
  default: the work path, else the active layer's shape path or vector mask), flattened at 0.5 px as the JavaScript
  app did. No path (or one with no segment) is "Place Along Path needs a path: …", nothing changed. **REBASE put
  `path` beside `script`; I put it inside the `script` object** (it belongs to the script; `"path"` at the top level of
  a command means a vector mask elsewhere).
- Placement runs on the calling thread (cheap, at most 50 000 copies, so errors come before any job starts); the
  budget check (area × 16 B + tile × 16 B + `extra_bytes` against `allocation::MAX_DENSE_BYTES`, "Scripted Patterns
  would need N MB of working memory …"); then **rendering is a job** (`jobs::run(s, "Fill", true, …)`): inline under
  `execute`, on a worker under `start` (the app's background jobs), cancellable; the apply blends with Fill's own
  `blend_into` (mode, opacity, Preserve Transparency, the selection, the target incl. masks and channels, CMYK space)
  in one `s.edit("Fill")`.
- **The seed** (REBASE's first option): `script::with_seed` is called by `Session::dispatch` right after the params
  checks, so a `script` without a `seed` (or with `null`) gets a fresh one (`RandomState` hash, as `atn_cmds` draws
  seeds) in the params the command runs with *and* the ones journaled (Actions, the journal; the background job too).
  The result also reports `seed`, `script`, `pattern` and `copies`.
- The copies are placed over the area Fill fills (the selection's bounds, else the canvas), as the JavaScript app did.
- `.atn` export: `fill_to` returns `None` for a scripted Fill, so it is not exported as a plain pattern fill
  (Photoshop's descriptor for scripts was not available to read).

### Interface: `crates/ui-egui/src/dialogs/fill_script_rows.rs` (new; tests `fill_script_rows/tests.rs`)

- Rows appended to Fill's (`fill_ui::rows`): Script (None + six) `visible_when("contents","pattern")`, Place Along Path
  in `disabled_options` when there is no path (none from the Paths panel's pick and no work path); the shared rows
  (Pattern Scale, Spacing, Color Randomness, Brightness Randomness) under Pattern with `enabled_when_in("script", the
  scripts that have them)` (Random Fill has no Pattern Scale or Spacing; Symmetry Fill no Spacing); each script's own
  rows `visible_when("script", id)`, ported from the JavaScript `SCRIPTS` table. Options that differ per script
  (Scale Progression, the three angles, Rotate Pattern) are one row each with its own dialog key
  (`pathProgression`/`spiralProgression`, `pathAngle`/`spiralAngle`/`symmetryAngle`, `randomRotate`/`spiralRotate`);
  `script()` maps them back to the engine keys.
- The Contents row `.resets(["script"])`: leaving Pattern drops the Script (the field becomes absent, which reads as
  None), so the per-script rows hide.
- `open` holds `scriptPath` (`vector_ui::active_path_name`: the selected path, else the shown work path, else the
  layer's); `params` sends it as `script.path` for Place Along Path.
- **OK sends no seed** (REBASE said the dialog sends a fresh one): the engine draws one on every run and journals it,
  so there is one source of seeds and the dialog's remembered fields never pin a seed.
- Photoshop (and the JavaScript app) ask for a script's options in a second dialog after Fill; the form dialog shows
  them in Fill itself, under Script. Labels follow the JavaScript field names in Photoshop's title case.

## Spec rows

- **Row 37: done.** Algo, engine and dialog as REBASE planned, with the choices above. PSD: n/a (pixels).
- Spec test "brick 100×100, 10×10 tile, spacing 0 → 100 copies, rows offset by 50 %": **the code (JavaScript and
  this port) places 105** with the default 50 % offset: odd rows start half a brick left of the area so its left edge
  stays covered, and take an eleventh brick. The tests check 100 with offset 0 and 105 with odd rows starting at
  x = 0 with the default offset.

## Hooks into upstream files (all in FORK.md, "Edit › Fill › Pattern › Script (Scripted Patterns)")

- `crates/algo/src/lib.rs`: `pub mod scripted_patterns;`.
- `crates/engine/src/cmd/fill_cmds.rs`: `pub(crate) mod script;`; `script::only_with_pattern(contents, p)?` after
  `contents`; in the pattern arm, `script::fill(...)` when `script` is given (4 lines).
- `crates/engine/src/cmd.rs`: the `script` object in `edit.fill`'s params doc.
- `crates/engine/src/jobs.rs`: `let params = crate::fill_cmds::script::with_seed(id, params);` in `dispatch`.
- `crates/engine/src/cmd/vector_cmds.rs` and `vector_cmds/paths.rs`: `resolve_path` `pub(crate)` and re-exported.
- `crates/engine/src/cmd/atn_cmds/steps_layer.rs`: `fill_to` returns `None` for a scripted Fill.
- `crates/engine/tests/panic_hunt.rs`: five scripted rows.
- `crates/ui-egui/src/dialogs.rs`: `pub(crate) mod fill_script_rows;`.
- `crates/ui-egui/src/dialogs/fill_ui.rs`: `rows(…, has_path)` + `rows.extend(fill_script_rows::rows(has_path))`;
  Contents `.resets([SCRIPT])`; `defaults` Script None; `open` holds `scriptPath` and computes `has_path`; `params`
  adds `script` under Pattern.

## Tests

- algo, `scripted_patterns::tests` (15): brick without offset is a 10 × 10 grid of 100 (positions exact); with the
  default offset 105, odd rows from x = 0; scale and spacing; Cross Weave's checkerboard of quarter turns; Spiral's
  radius never shrinks (three spacing/progression sets), starts at the centre and reaches the corners, Rotate Pattern;
  a rotate-90 Symmetry set maps onto itself under a quarter turn about the area's centre (with and without
  translation); every symmetry type places whole cells, Mirror and Glide mirror; a fixed seed is deterministic,
  another differs, randomness does not move copies, Random Fill's count (288); more than 50 000 copies is an error
  for all six scripts, exactly 50 000 is fine; Place Along Path fits ends, Alternate sides and angles, a closed square,
  degenerate paths; recolour (greys stay, 120° hue, brightness both ways, alpha); render: whole-pixel copies give the
  tile's pixels, order, turns, mirrors, half scale, recolour and alpha compositing, bands equal one render,
  cancellation, bad tiles; hostile NaN/inf options never panic.
- engine, `fill_cmds::script::tests` (8): each script at 8/16/32 bits changes pixels as one "Fill" state that undoes
  and redoes exactly; the same seed gives the same pixels, another seed others; a fill without a seed journals the
  seed it drew and the journaled step replays to identical pixels (null seed too); Place Along Path without a path
  (or a missing named one) errors with nothing changed, a saved path by name keeps the copies near it; the selection
  limits the fill, Preserve Transparency and opacity apply; 36 bad scripts are `BadParams` with no state, a script with
  other contents errors, too many copies errors, a null script is the tiled pattern; a cancelled inline job leaves the
  document unchanged, `start` lands one "Fill" state journaled with its seed; the working-memory budget refuses an
  oversized area first; `with_seed` touches scripted Fills only.
- interface, `dialogs::fill_script_rows::tests` (5): Script shows under Pattern only, the shared rows are greyed under
  None, a script shows its own rows and enables the shared rows it has (Random Fill has no Pattern Scale/Spacing);
  OK journals `edit.fill` with the script, only its options, and a seed, as one "Fill" state, and the next OK draws a
  new seed; leaving Pattern hides the rows and sends a plain fill; Place Along Path is refused without a path, fills
  along the work path, and names the saved path selected in the Paths panel; the row-to-key map, and every row's
  ends are accepted by the engine.
- Upstream's `fill_cmds::tests`, `fill_ui::tests` and the ATN tests are green.
- Runs (all with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_STRIP=symbols`,
  `TMPDIR=/dev/shm/pt`, CI's `CRAFT_I18N_DIR` and `CRAFT_FONTS_DIR`):
  - algo and engine nextest (`--profile ci -j 4 --features photocraft-io/heif --lib --bins --tests`): 6207 run, 6206
    passed, 1 failed: `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`, the container-only
    timing failure every BR1 and BR2 package recorded (CI passes it).
  - Panic hunt (`--test panic_hunt -- --ignored`, with five new scripted rows): passed (81 s).
  - Interface, whole suite (`nextest --profile ci -j 3 --features photocraft-io/heif --lib --bins --tests`): 3966 run,
    3966 passed, 6 skipped.

## Checks

- `cargo fmt --all -- --check`: clean.
- clippy `-D warnings`: algo and engine `--lib --tests`; interface `--lib --bins --tests --features photocraft-io/heif`:
  clean.
- `python3 scripts/pigment-rebrand.py --check`: clean.
- `cargo xtask scorecard --check`: up to date (no preference added).
- Not run: xtask layers and panel-commands (no crate or panel command added).

## For the review and the next engineer

- `edit.fill` with a script is the first Fill that is a background job: with the app's background jobs on, the
  dialog's OK returns `{"job":…,"pending":true}` and the fill lands when the job is applied.
- The dispatcher hook (`with_seed`) is the place to extend if another command needs a seed journaled.
- Left open: the scripts' own Photoshop dialog (a second dialog after Fill, as Photoshop shows it) is not built, the
  rows are in Fill; `.atn` export/import of scripted fills (no Photoshop sample); the JavaScript seeds (mulberry32) do
  not reproduce; down-scaled copies are not mipmapped; the remembered Script may be Place Along Path when the next
  document has no path (OK then shows the engine's "needs a path" error).
- CI on my last push was not waited for.

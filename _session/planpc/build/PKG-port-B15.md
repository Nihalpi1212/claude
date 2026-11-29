# PKG-port-B15: shape pattern fills and polygon smoothing (rows 32, 33)

Built on `claude/pigment-photocraft` after `a6d38978` (B16's interface commit), against PORTS-B rows 32 and 33 and
REBASE-BR2 "B15" (which wins). Group BR2's third package (the spec's order: B14, B16, B15, B17, B18).

## Commits (pushed to `claude/pigment-photocraft`)

- `aa2c716e`: Pigment shape pattern paints and polygon smoothing (B15), engine, geometry and files.
- `d7a7d6b0`: Pigment shape Pattern tab and polygon gear (B15), interface and docs.

I did not wait for CI on the last push.

## CI at the start

At 12:10 UTC Nov 29 the newest finished run, on `a6d38978` (B16's interface), was **green** (the run on `1b94cf5a`
was cancelled by the next push, not red). Nothing to fix first.

## What I found that the spec and REBASE missed

**Upstream never rendered a shape's pattern paint.** `photocraft_vector::Paint::from_fill` maps `Fill::Pattern` to
`Paint::None` ("they need the document's pattern table, which lives above this crate"), and `refresh_shape` renders
through it. So a shape with `{"pattern":…}` was transparent after any edit, and `shape.create` never copied a library
pattern into the document either (the compositor looks a pattern up in `doc.patterns` only). REBASE's "confirm that
`compose` renders a pattern stroke (`content.rs:135`)" is true for fill layers only. Row 32 needed rendering first:
- `crates/vector/src/sampled_paint.rs` (new): `Paint::Sampled(SampledPaint)`, a colour sampled per pixel by the caller,
  `CompiledShape::with_paints` and `render_shape_with`.
- `crates/compose/src/shape_pattern.rs` (new): `render_shape(doc, sh)` samples each pattern paint with
  `pattern::Tile::sample_area`, laid out as a Pattern Fill layer seen through the same path (linked patterns start at
  the path's whole-pixel bounds, `content::fill_frame`'s rule; the document's colour mode). Without a pattern it is
  upstream's `render_shape`.
- `refresh_shape` (engine) renders through it: one line.

Other `render_shape` callers still render a pattern transparent (PSD import when a layer stores no pixels, the PDF,
Affinity and SVG importers, `shape_split` for a stroked shape with clipped layers, `channel_cmds/refs.rs`). They are
rare paths for a pattern shape; PSD import keeps Photoshop's stored pixels, and any edit re-renders through the engine.

## What I built

### Engine, geometry and files (commit `aa2c716e`)

- **Pattern paints in the commands** (`crates/engine/src/cmd/vector_cmds/shape_pattern.rs`, new):
  - `shape.create`/`shape.edit` take `{"pattern":{"id","name","scale":1..1000,"angle":-180..180,"link","phase":[x,y]}}`
    for the fill and the stroke's `color`/`fill` (strict: `BadParams`, no step), beside upstream's
    `{"pattern":name,"scale"}` (its defaults kept; a name the session doesn't know is kept as before).
  - `resolve` finds each pattern (`pattern_cmds::resolve_or_named`: the document's, then the library's, an id before a
    name) and writes its id and name into the params; the patterns are copied into the document in the same history
    step (`with_shape_patterns`, of which `with_shape` is now a wrapper; `shape_create`'s edit). A params object with
    no pattern is borrowed, not cloned.
  - `fill_json` (`shape.info`, the stroke's `fill`) writes the object form, so a read-modify-write keeps angle, link
    and phase. I checked the readers: nothing in the tree parsed the old `"pattern":name` reply.
- **Smooth flags** (`crates/doc/src/vector.rs`): `LiveShape::Polygon { …, smooth_corners, smooth_indents }`,
  `serde(default, skip_serializing_if = "Not::not")`: old files load unsmoothed, and a file without smoothing is
  byte-identical to before.
- **Geometry** (`crates/vector/src/shapes.rs`): `round_corners_by(path, radius_of)` (per-vertex; `round_corners_where`
  is its wrapper and gives the same bytes); `polygon_vertex_radius` (the JavaScript rule: outer points `INFINITY` with
  Smooth Corners else `corner_radius`; a star's inner points `INFINITY` with Smooth Star Indents else sharp, as
  upstream keeps them); `fillet` already caps `INFINITY` at half of each edge. `join_meeting_arcs` merges two arcs that
  meet at one point into one smooth knot, so a smoothed star has the JavaScript app's knots (the legacy test compares
  every anchor and handle with the stored path, within 0.05 px). Without a flag the polygon's path is upstream's
  (tested).
- **Params** (`params.rs`): `"smoothCorners"`, `"smoothIndents"` (strict booleans) in the polygon/star arm of
  `live_from_params`, kept from `prev` like `cornerRadius`; both in `shape_edit`'s geometry keys; the transform keeps
  them; the spec strings list them.
- **Canvas corner widgets** (`shape_controls.rs`): none with Smooth Corners (no radius to drag); the radius preview
  keeps the flags.
- **Legacy importer** (`io/src/legacy_pigment/paint.rs`): JS `smoothCorners`/`smoothIndents` map to the fields; the
  "smoothed" note is gone. `v3-shape-star-smooth` (both flags on) now opens live with no note.

### Interface and docs (second commit)

- **The Pattern tab** (`crates/ui-egui/src/tools/shape_pattern_ui.rs`, new): `PatternChoices` (the library's patterns,
  then the document's own, with tiles from a framework `TextureStore` under `"pigment-shape-patterns"`, using
  `preset_browser::pattern_image`), `pattern_tab` (the framework's `PaintChip::pattern_editor` with craft-draw's
  `PatternFillEditor`: grid, Snap to Origin, Angle, Scale, Link with Layer), and `pattern_param` (the object form).
  - `PaintChange::Pattern(Fill)`; `ChipLibrary::with_patterns`, `pattern(which)` (edited this pass, else the chip's
    own, else the default: the Patterns panel's pattern, else the first) and `decorate` (puts the tile into the
    appearance, since `paint_of` has no context).
  - The options bar: `paint_change`, `paint_edit`, `set_tool_paint` take patterns; the tool default lives in the
    gradient's slot (`shape_fill_gradient`/`shape_stroke_gradient`), which `tool_paint_param` already sends through
    `paint_param`.
  - Properties: `edit_of` lays a Pattern paint over the chip's pattern (`picks_pattern`).
- **The gear** (`polygon_gear`, same file), after the bar where Align Edges is: Smooth Corners, Smooth Star Indents
  (greyed for the Polygon tool). Tool::Polygon/Star: the tool options `polygon_smooth_corners`/`polygon_smooth_indents`
  (new, `#[serde(default)]`, appended after B16's fields), sent by `geometry_params` only when on, so the drag, its
  preview and Create Polygon take them. Path/Direct Selection with a polygon shape layer: one `shape.edit`.
- Reset Tool covers both options (`tool_reset.rs`).
- `docs/FORK.md`: a section "Shapes: pattern fills and strokes; the polygon's Smooth Corners and Smooth Star Indents"
  with both hook tables. `docs/parity/README.md` rows 196-197.

## Spec rows

- **Row 32, shape fill pattern: done.** Pattern tab in the Fill and Stroke chips (bar and Properties), pattern fill
  and stroke on shapes (engine object form, rendering, document copy), PSD export of `PtFl`/`vstk patternLayer` with
  scale and angle (tested), `.pigment` round trip (tested).
- **Row 33, Smooth Corners and Smooth Star Indents: partly done.**
  - Done: the model, the geometry, the engine params, the gear in Pigment's options bar (tool defaults and a selected
    polygon), Create Polygon taking the gear's values, the legacy importer.
  - **Blocked by the framework:** checkboxes in the Create Polygon dialog (craft-draw's `CreateShapeDialog`) and in
    Shape Properties (`ShapePanel`, whose `ShapeChange` is `#[non_exhaustive]` with no smooth variants). Request below.
  - PSD: polygons still export as paths (upstream maps no live polygon): a smoothed star reopens from PSD as its
    outline, unchanged and noted (tested).

## Choices recorded

1. **The smoothed outline joins meeting arcs into one knot**, as the JavaScript app drew it (REBASE's plan would give
   two coincident anchors per edge). Only with a smooth flag on; upstream's rounded polygons are untouched.
2. **An upstream string pattern naming no pattern is kept as given** (no error), for back-compat; the object form is
   strict.
3. **The Polygon tool's gear greys Smooth Star Indents**: PhotoCraft's Polygon tool draws plain polygons (the Star tool
   draws stars, and the bar has no star ratio). The two tools share the options, as they share Sides.
4. **The gear is a Pigment control after `ShapeBar`**, not inside the framework's bar. Its label is "Polygon options".
5. **CMYK**: a pattern shape and a pattern fill layer through the same path differ by up to 0.04 in a CMYK document,
   because the shape's CMYK pixels composite natively and a pattern fill layer through display RGB
   (`cmyk::cmyk_pixels`). The compose test allows 0.06 there, 0.02 elsewhere.
6. REBASE's line numbers checked against the tree: `vector.rs:308`, `shapes.rs:131/153/197/318`, `params.rs:143-152,
   216-225, 351-364`, `shape_paint_ui.rs:53/68/102/177`, `shape_options.rs:106/128/226/355`, `options.rs:345/450`,
   `legacy_pigment/paint.rs:422-425/497-501`, `layer_kinds_tests.rs:144/420` all matched (within a few lines).

## Hooks into upstream files (all in FORK.md)

Engine part: `doc/src/vector.rs` (the two fields, a test); `vector/src/lib.rs` (`pub mod sampled_paint;`,
`Paint::Sampled` and its `at` arm); `vector/src/shapes.rs` (`round_corners_by`, `polygon_vertex_radius`,
`join_meeting_arcs`, the polygon arm of `live_path`, the tests module); `compose/src/lib.rs` (`pub mod shape_pattern;`);
`engine/src/cmd/vector_cmds.rs` (`mod shape_pattern;`, spec strings); `vector_cmds/params.rs` (`fill_json`'s pattern
arm, `parse_fill`'s object form, the polygon arm's flags); `vector_cmds/shape.rs` (`refresh_shape`, the resolve lines
in `shape_create`/`shape_edit`, `with_shape_patterns`, the geometry keys, the transform); `ui-egui/src/tools/
shape_controls.rs` (no widget with Smooth Corners, the preview keeps the flags); `io/tests/it/main.rs`; test literals
in `io/src/vector_map.rs`, `format/tests/it/triangle_live.rs`, two vector test files and `dialogs/shape_dialog/tests.rs`.

Interface part: `tools/shape_paint_ui.rs`, `tools/shape_options.rs`, `tools/vector_ui/options.rs`,
`tools/vector_ui/shapes.rs`, `state/tool_options.rs`, `tools/tool_reset.rs`, `panels/preset_browser.rs`
(`pattern_image` pub(crate)), `tools.rs` and `lib.rs` (module lines), `tools/vector_ui.rs` (tests module).

## Tests

- vector: `shapes::polygon_smooth_tests` (6: indents round inner points to half the shorter edge and leave outer
  points sharp, on a square box at the edges' midpoints; smooth corners on a regular hexagon give six smooth knots on
  the edges' midpoints with handles along the edges, and in a wide box every anchor is an arc end; stars with corners,
  both, and radius plus indents; no flag = upstream's bytes; `round_corners_by` = `round_corners_where`, hostile radii;
  the radius rule) and `sampled_paint::tests` (2). Upstream's `star_outer_corner_radius_tests` green.
- doc: serde back-compat and round trip of the flags.
- compose: `shape_pattern::tests` (3): a pattern shape renders as a Pattern Fill layer through its path in RGB,
  Grayscale and CMYK at 8/16/32 bit, at three placements; a pattern stroke shows both checker colours over a red
  fill; a missing pattern is transparent; hostile placements and a 2e12-px path never panic.
- engine: `vector_cmds::shape_pattern::tests` (6): the object form and `fill_json` round trip; a library pattern fills
  a new shape at 8/16/32 bit, is copied into the document, renders, and undo/redo restore the document exactly; a
  pattern stroke edit keeps the width and renders; shape.info's object form edits back; the string form; 12 bad
  paints × 3 commands with no step; id over name and no double copy; the smooth flags parse, regenerate, are kept by
  other edits and by scaling, `shape.info` reports them, strict booleans with no step.
- io: `legacy_pigment::layer_kinds_tests::a_smoothed_star_opens_live_with_its_smooth_flags` (new; `shape_layers` lost
  the smoothed case); `it shape_pattern_polygon` (3): pattern fill and stroke through PSD and `.pigment` (all six
  fields, both patterns saved, the composite within 0.02); the PSD bytes carry `PtFl` and `vstk patternLayer` with
  `Angl` and `Scl `; a smoothed star keeps its outline through PSD and stays live through `.pigment`, three flag sets.
- interface: `shape_pattern_ui::tests` (8) and `vector_ui::pattern_paint_tests` (5, through kittest harnesses): the
  choices, previews and tiles; the object form; a pattern set on a shape as one step; the pattern as the tool default
  creating a shape; the smooth options reaching the next polygon and star; old tool options and Reset Tool; the gear's
  targets; the Properties Pattern tab fills and strokes the shape (one step each, undo); the bar's tab sets the tool
  default; the Star gear sets both flags; the Polygon gear greys Smooth Star Indents and the Rectangle has no gear;
  the gear edits a star selected with Path Selection in one step.
- Runs (all with `-j 4` or nextest `-j 3` for the interface, `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
  CARGO_PROFILE_TEST_STRIP=symbols`, `TMPDIR=/dev/shm/pt`, CI's `CRAFT_I18N_DIR` and `CRAFT_FONTS_DIR`):
  - vector, doc, compose, engine, io, format nextest `--lib --bins --tests --features photocraft-io/heif`: 7594 run,
    7593 passed, 1 failed: `legacy_pigment_render::tests::cancelling_the_open_stops_the_smart_filters`, the
    container-only timing failure every BR1 and BR2 package recorded (CI passes it).
  - Panic hunt (`--test panic_hunt -- --ignored`): passed (after the engine commit).
  - Interface, whole suite (`nextest --profile ci -j 3 --lib --bins --tests --features photocraft-io/heif`): 3949 run,
    3948 passed, 1 failed, 6 skipped. The failure is `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text`
    ("not enough working memory"), the container's (B14's notes; CI passed it on B16's push).
  - The new UI tests alone: 13 of 13; shape, star, polygon, vector_ui, corner and paint interface tests before the
    interface work: 513 of 513.

## Checks

- `cargo fmt --all -- --check`, clippy `-D warnings` on vector, doc, compose, engine, io, format (`--lib --tests`) and
  the interface (`--lib --bins --tests --features photocraft-io/heif`), the rebrand check, the panic hunt.
- Not run: xtask layers, panel-commands and scorecard (no crate, preference or panel command added; tool options are
  not preferences).

## For the project's owner

craft-libs request (pinned `18ffc07`), so Photoshop's Create Polygon dialog and Shape Properties offer the polygon's
smoothing:

1. **`CreateShapeDialog`** (`CL/draw/src/ui/shape_drag/dialog.rs`): for `ShapeKind::Polygon` and `ShapeKind::Star`,
   "Smooth Corners" and "Smooth Star Indents" check boxes (the latter for a star ratio below 100 %), in
   `CreateShapeOptions` (e.g. `.smoothing(corners, indents)`) and in the committed `ShapeGeometry::Polygon` (or beside
   it in the result). Also a Star Ratio field there and in `ShapeBar` would let the Polygon tool draw stars, as
   Photoshop's does (Pigment opens Create Polygon at ratio 1 today, `dialogs/shape_dialog.rs:31`).
2. **`ShapePanel` / `ShapeChange`** (`CL/draw/src/ui/shape/panel.rs`, `mod.rs:217-265`): `ShapeChange::SmoothCorners(bool)`
   and `ShapeChange::SmoothIndents(bool)`, with `LiveShape::polygon(...)` carrying the two flags, drawn as two check
   boxes under Star Ratio.

When they land, Pigment adds: in `tools/vector_ui/options.rs` `edit_of`, two arms (`{"smoothCorners": b}`,
`{"smoothIndents": b}`) and the flags in `live_of`; in `dialogs/shape_dialog.rs`, the gear's values into the
dialog's options. The engine already takes both keys.

## For the next package (B17)

- `state/tool_options.rs`: B15's two fields (`polygon_smooth_corners`, `polygon_smooth_indents`) are now the last in
  `ToolOptions` and its `Default`, after B16's. B17 appends after them, and adds its options to
  `tools/tool_reset.rs` (`every_option_belongs_to_a_tool` requires it).
- `ChipLibrary` has a `patterns` field; anything else that builds one (none today but the bar and Properties) gets no
  Pattern tab unless it calls `with_patterns`.
- `vector_cmds/shape.rs`: `with_shape` is a wrapper of `with_shape_patterns`.
- Left open: the framework request above; the other `render_shape` callers that still draw a pattern transparent (see
  "What I found"); a pattern pasted onto a shape in another document (Paste Fill) is not copied into that document
  (upstream's clipboard holds the `Fill` only).
- Check CI on my last push first (I did not wait for it).

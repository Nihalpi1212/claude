# FIX06-select: fixes for group BR2 (selection, shapes, brushes and fills)

Findings: `planpc/build/hunt06-select.json` (BR2-H1 to BR2-H4). No earlier FIX06 notes existed.

CI before starting: the newest finished run on `claude/pigment-photocraft` (46289724662, on 01516e22) was green;
the docs commit's run (b0706340) was still in progress. Nothing to fix first.

## BR2-H1 (major): stroked pattern shapes split for effects or clipped layers (also the cross area's X-1)

- **Reproduced**: yes. `compose` test `shape_pattern::tests::a_split_pattern_shape_keeps_its_pattern_under_clipped_layers_and_effects`
  failed on the old code: the pixel inside the shape showed the pattern (0.10, 0.30, 0.80) where the red clipped layer
  belonged. The GPU planner test `gpu plan::pigment_lower::shape_split_tests::a_split_pattern_shape_uploads_its_pattern_as_the_fill_part`
  failed on the old planner too (the fill part it uploads was transparent).
- **Fixed**: commit `30396b23`. `shape_split::split_in(sh, canvas, depth, patterns, mode)` draws the fill part and the
  stroke part through `compose::shape_pattern::render_shape_in` (sampled pattern paints, frame from the shape's path
  on the canvas, as `refresh_shape` draws them), and hashes the referenced patterns (id, name, size, paintable) and
  the colour mode into the split cache key (`shape_pattern::hash_patterns`). `split` is a wrapper with no patterns
  (used for Frame strokes). The CPU compositor (`composite.rs` `split_parts_with`, with `cx.patterns` and the new
  `PreparedPatterns::mode`) and the GPU planner (both splits, with the plan's patterns and mode) call `split_in`.
  Both the split fill and the split stroke keep their patterns: the test's third case is an inside pattern stroke
  over a solid fill with a drop shadow.
- **For the cross fixer (X-1)**: this is the same defect, fixed here once.
- **Release notes**: `docs/RELEASE-NOTES-0.6.0.md`'s known issue "Shapes with a pattern draw as transparent when they
  come from PDF, Affinity or SVG files, and a stroked pattern shape from Pigment 0.4 too" is about the importers'
  caches (`CompiledShape` in `legacy_pigment/layers.rs`, the PDF, Affinity and SVG importers), not about
  `shape_split`; this fix does not close it, so the line stays as written. No line named the split case.
- Checks: compose and gpu suites (nextest `--lib --bins --tests`): all pass except
  `gpu::it bounded_readback::bounded_readback_preserves_effect_halos_across_seams`, a container-only failure of the
  software adapter (`R32Float` render attachment refused by downlevel limits; a raster drop shadow, unrelated).
  fmt, clippy `-D warnings` on compose and gpu, rebrand check.

## BR2-H2 (major): pattern shapes copied or pasted into a document without their pattern

- **Reproduced**: yes, all three cases of engine test
  `vector_cmds::shape_pattern::tests::a_pattern_shape_copied_or_pasted_into_a_document_without_its_pattern_is_drawn`
  failed on the old code (the landed cache differed from the shape's render with the landed document's patterns):
  copyToDocument to another size, to the same size centred with the shape at the canvas edge (shift_shape's refresh
  branch), and Edit > Copy / Paste into another size.
- **Fixed**: commit `0d5df78f`. `copy_to_document` gives the scratch `copies` the source's patterns;
  `adapt_copies` and `translate_copies` render against `landing_view(copies, dest)`, an empty document with the
  destination's size, mode, depth and profile and the patterns the copies will find once landed (the destination's,
  then the copies' it lacks by id). Paste already carried the patterns in its clipboard document.
  `vector_clipboard.rs` (SVG paste) was left: SVG shapes carry no pattern paints.

## BR2-H3 (major): moving a shape with an unlinked pattern

- **Reproduced**: yes. Engine test `vector_cmds::shape_pattern::tests::moving_a_shape_with_an_unlinked_pattern_leaves_the_pattern_in_place`
  failed on the old code for `link: false` (the translated cache differed from the render of the moved shape).
- **Fixed**: commit `0d5df78f` (with H2: both are pattern caches going stale outside `refresh_shape`). `shift_shape`
  takes the re-render branch when the fill or the stroke paints an unlinked pattern; linked patterns keep the fast
  translation, which is exact for them (the test checks both, and that a following no-op `shape.edit` changes no
  pixel).
- Checks: the engine's whole suite (nextest `--profile ci --lib --bins --tests`, 5136 passed), the panic hunt, fmt,
  clippy `-D warnings`, rebrand check.

## BR2-H4 (minor): a tool-default pattern that is no longer available

- **Reproduced**: yes. Interface test `tools::shape_pattern_ui::tests::a_tool_default_pattern_no_longer_available_falls_back_to_the_colours`
  failed on the old code with `invalid parameters for shape.create: no pattern "From a PSD" (id "br2-h4-gone"; see
  pattern.list)`, the finding's error.
- **Fixed** (small and safe, so in 0.6.0): commit `667866b0`. Fix (2) of the finding: `shape_pattern_ui::usable_tool_paint`
  keeps a tool-default pattern only when `pattern_cmds::resolve_id` finds its id or name in the active document or
  the library; otherwise the paint falls back to the foreground (fill) or background (stroke) colour. It is used by
  `vector_ui/shapes.rs` `tool_paint_source` (every new shape and its stroke) and by `shape_options.rs` for Fill on and
  a new stroke's paint. The remembered option itself is left as it is, so the pattern comes back when a document that
  holds it is active.
- **Left for 0.7**: no status note is shown when the fallback happens (the interface has no status-line message for
  tools to reuse; adding one is more than this fix), and the bar's chip still names the missing pattern without a tile.
- Checks: the interface's whole suite (nextest `--profile ci -j 3 --lib --bins --tests`): 3967 of 3968 passed; the one
  failure, `it ai_assistant::adjustments_and_filters_are_clamped_and_take_json_text` ("not enough working memory" for
  the clamped Gaussian Blur), is the container-only cgroup memory budget recorded in `PKG-merge-ci.md`; it fails the
  same way alone and touches no shape code. fmt, clippy `-D warnings` on ui-egui, rebrand check.

## Commits (all pushed to `claude/pigment-photocraft`)

- `30396b23` BR2-H1 (and X-1)
- `0d5df78f` BR2-H2 and BR2-H3
- `667866b0` BR2-H4

CI was not awaited on the last push; the next engineer checks it first.

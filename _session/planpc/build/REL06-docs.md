# REL06-docs: the documentation for Pigment 0.6.0

Commit `b0706340` on `claude/pigment-photocraft`, pushed. Documentation only; no Rust touched, no cargo run. Base `01516e22` (BR2 review). Before committing:
`python3 scripts/pigment-rebrand.py --check` exit 0, `bash packaging/linux/package-docs-test.sh` passed,
and `reldocs/links.py` (relative links and anchors of every changed page) found nothing.
The commit hash is in the workflow's result (`commits`).

## What changed

- **`docs/parity/README.md`, rewritten for 0.6.0.** 975 done, 271 partial/approx, 118 missing, 68 not
  feasible (0.5.0: 907/304/153/68). Per area: File/Edit 128/53/15/6, Image/Layer 181/15/4/3, Type
  117/24/8/4, Select/Filter/View 136/49/20/17, Tools 140/25/8/2, Panels 137/43/21/8, Formats 101/59/37/27,
  More 35/3/5/1. Only the 83 Pigment-ahead rows moved (computed by `scratchpad/rel06/counts.py`, which
  holds each row's area, JS, 0.5.0 and 0.6.0 status). Of the 83: 71 Done, 12 partial/approx; 5 rate
  below the audit's Pigment 0.4 status (Polygon smoothing, Character language, font sample text,
  Curve Display Options, HDR Toning). New sections: "What is still missing" (craft-libs table with
  the 12 requests from the packages' "For the project's owner"; the Photoshop-sample list; not built),
  the 0.6 method and the sample. 0.5.0's anchors kept (`#the-93-entries-where-pigment-04-was-ahead`,
  `#the-06-packages`).
- **Rows corrected** (packages' marks that claimed too much): Shake Reduction Done → Approximate (no
  region rectangles, JS method), Scripted Patterns Done → Approximate (JS placements, audit rated JS
  Approximate), Object Selection Done → Approximate (classical segmentation; options all there),
  Actions "default and bundled sets" (formats) Done → Partial (Default Actions only), Color Lookup
  Tables note (ICC capped at 177 points). Rows left at 0.5.0 by the packages and set now: Preset
  Manager ×2, `.tpl` ×2, noise gradients (P review's rows 21–26: all Done; Export/Import+Migrate was
  already marked and holds), all 20 Image/Layer rows (Curve Display Options → Partial, HDR Toning →
  Partial for its missing Toning Curve row, Newer adjustments → Approximate, the rest Done), all 19
  Type rows (Character language and font sample → Partial, composers → Approximate, the rest Done),
  Paste Without Formatting → Done.
- **`docs/RELEASE-NOTES-0.6.0.md` (new).** In short; What's new by group in the menus' words; Documents
  from Pigment 0.4; What changed from 0.5.0 (057297b, config.toml, Themes, Default Actions on upgrade,
  toolbar layout and the Adjustment Brush, new file types, no network); Known issues (craft-libs and
  Photoshop-sample items, every group review's open list, pen hardware, live AI, unsigned builds, the
  upstream base, English-only strings). No `## Downloads`. Links to the parity page at the tag. The
  0.5.0 notes file is unchanged.
- **README:** NOTE names 057297b; 19 adjustment layers; "What Pigment adds" lists the 0.6 ports;
  "Pigment 0.4 and earlier" says the 83 are back (71/12) and Migrate Presets; importer lists updated;
  `0.6.0` in Downloads and the version comment; Status rewritten with the new numbers and the upstream
  note (cf0753a).
- **User guide:** new pages `guides/manage-presets.md`, `guides/blur-sharpen-and-correct-lenses.md`,
  `guides/paint-fill-and-draw-shapes.md` (Adjustment Brush, Scripted Patterns, noise gradients, shape
  patterns, polygon smoothing, Smart Guides spacing, leash, pen tablets), `guides/use-actions.md`
  (Default Actions, Reset, Insert Conditional). Sections added to the adjustments page (presets, the
  panel's presets, Auto options, on-image tools, Curves display, the new adjustments, HDR, Match/Replace
  Color, solid fill), the type page (Character and Paragraph settings, formatted paste, missing fonts,
  dictionaries, Alt-click size), the selection page (Object Selection modes, Focus Area, Similar Layers,
  Object Aware greyed). `open-pigment-0-4-documents.md` (what now converts, migrate presets),
  install (0.6.0, updating from 0.5), index pages, FAQ numbers, troubleshooting links to the 0.6.0
  notes. Pages touched say `verified: 0.6.0`; untouched pages keep `0.5.0`.
- **FORK.md:** "After `057297b`" paragraph in "Upstream after the import" (cf0753a, 17,282 commits,
  2,113 files, +149,877 −34,200, not merged for 0.6.0, planned after the release); the parity
  paragraph; "The user guide" section and the `docs/user/guides/index.md` hook row name the new pages.

## The sample (50 entries; 39 agreed with the page as it stood)

Seed 20261129 for the 28 non-ahead rows (four per mapped area: one Done, two Partial/Approximate,
one Missing), from `reldocs/map/*.jsonl`; checked by grep/reading of the tree at `01516e22` and
craft-libs `18ffc07`.

| Area | Entry | Audit | Result |
|---|---|---|---|
| file-edit | Guides, Grid & Slices: guide colours and styles | Done | agrees (prefs.rs guide_color, smart_guide_color) |
| file-edit | Automate › Lens Correction (batch with lens profiles) | Approximate | agrees (generic profiles, lens.rs) |
| file-edit | Paste dialog for vector artwork | Partial | agrees (as pixels/path/shape, no Smart Object) |
| file-edit | Open: JPEG 2000 and JPEG XL | Missing | agrees (jxl in SAVE_FILTERS only) |
| formats | PSD: notes (annotations) | Done | agrees (annotations_map.rs, notes_cmds.rs) |
| formats | JPEG XL | Partial | agrees (write only) |
| formats | Thumbnails and previews | Partial | agrees (no EXIF thumbnail writer) |
| formats | PDF Presentation | Missing | agrees (no command) |
| more | Brush Settings: attribute locks, Clear Brush Controls | Done | agrees (brush_panel.rs) |
| more | Camera Raw: filmstrip, sync, ratings, Save Image | Partial | agrees (filmstrip; no sync/ratings) |
| more | Delete and Fill Selection | Approximate | agrees (edit.deleteAndFillSelection, own inpainting) |
| more | Camera Raw: Crop and Rotate tool | Missing | agrees (none in raw_develop) |
| panels | Modifier Keys panel | Done | agrees (window.panel.modifierKeys) |
| panels | Info panel: status lines, Show Tool Hints | Partial | agrees (Doc line only) |
| panels | Tools panel: columns, float/dock, show/hide | Partial | **DISAGREES**: the toolbar floats at 057297b (panel_docking.rs, native_tests a_floated_toolbar_…): Done; not applied to the counts |
| panels | Frame animation | Missing | agrees |
| sfv | Liquify: Forward Warp … Bloat | Done | agrees (liquify.rs) |
| sfv | Camera Raw: Light | Approximate | agrees |
| sfv | Camera Raw: Texture, Clarity, Dehaze, Vibrance, Saturation | Approximate | agrees |
| sfv | Blur Gallery: several blur types in one session | Missing | agrees (one kind per session) |
| tools | Crop: Content-Aware fill of new canvas area | Done | agrees (crop_fill.rs, tests/it/crop_content_aware.rs) |
| tools | Contextual Task Bar | Partial | agrees (crop, frame, AI bars only) |
| tools | Symmetry painting | Partial | agrees (4 modes) |
| tools | Airbrush tips | Missing | agrees (TipShape Round/Sampled/Stored) |
| type | Font search by name | Done | agrees (font-manager picker search) |
| type | Standard Vertical Roman Alignment | Partial | agrees (rotate_roman, no UI toggle) |
| type | Paragraph direction and World-Ready composers | Partial | agrees (text_engine pref read by nothing) |
| type | Load styles from another document | Missing | agrees |

22 of the 83 ahead rows (13 marked by packages: 9 agreed; 9 unmarked: 3 held their status, 6 out of date):

| Area | Entry | Page said | Result |
|---|---|---|---|
| file-edit | Cursors: brush leash colour | Done in 0.6 | agrees (prefs.rs brush_leash_color #4080ff, fields.rs) |
| file-edit | Color Lookup Tables | Done in 0.6, "Quality up to 256" | **note too strong**: ICC capped at MAX_ICC_SIZE 177 (lut_writers.rs:35) |
| file-edit | Fill: Scripted Patterns | Done in 0.6 | **too strong**: six scripts present (scripted_patterns.rs ALL), JS placements → Approximate |
| file-edit | Presets › Preset Manager | Partial (0.5.0) | **out of date**: PRESET_KINDS has 9 → Done |
| formats | Actions: default and bundled sets | Done in 0.6 | **too strong**: 12 Default Actions (actions_default.rs), no other bundled sets → Partial |
| formats | EXIF (Camera Data) | Done in 0.6 | agrees (info_more.rs CAMERA_MORE, serial) |
| more | Select Similar Layers | Done in 0.6 | agrees (items.rs after deselectLayers) |
| panels | Info: second readout modes | Done in 0.6 | agrees (info_readout.rs Mode: 10) |
| panels | Actions: Insert Conditional | Done in 0.6 | agrees (panels/actions/conditional.rs) |
| sfv | Sharpen: Shake Reduction | Done in 0.6 | **too strong**: no regions UI in shake_ui.rs → Approximate |
| sfv | Select and Mask: Object Aware | Partial in 0.6 | agrees (no refineMode in select_mask_ui.rs) |
| sfv | Focus Area: View modes | Done in 0.6 | agrees (focus_area_ui.rs On Black … Reveal Layer) |
| tools | Polygon smoothing | Partial in 0.6 | agrees (no smooth in dialogs/shape_dialog.rs) |
| tools | Noise gradients | Missing (0.5.0) | **out of date**: gradient_ui/noise.rs → Done |
| tools | Adjustment Brush | Done in 0.6 | agrees (Tool::AdjustmentBrush, Brush group test) |
| tools | Tool Presets `.tpl` | Partial (0.5.0) | **out of date**: tpl.rs importTpl/exportTpl → Done |
| type | Font menu sample text | Partial (0.5.0) | holds (not built; craft-libs) |
| type | Character language | Partial (0.5.0) | status holds, text out of date (Language menu built; psd/language.rs LANGUAGES empty) |
| type | Hyphenate and Hyphenation dialog | Missing (0.5.0) | **out of date** → Done |
| image-layer | Curves display options | Missing (0.5.0) | **out of date**: Show Clipping/Histogram built, five rows not_drawn → Partial |
| image-layer | Match Color | Partial (0.5.0) | **out of date**: Load/Save Statistics → Done |
| image-layer | HDR Toning | Partial (0.5.0) | status holds as Partial (methods and presets built, no Toning Curve row), text out of date |

(Totals: 27 + 9 + 3 = 39 of 50 agreed with the page as it was; every disagreement is corrected on the page, except the toolbar row, which is stated and not counted.)

## For the review step (and the fix step)

- **Version.** `Cargo.toml` is still 0.5.0; the notes say `pigment --version` prints `Pigment 0.6.0
  (based on PhotoCraft 0.23.1+057297b)` and FORK.md's version lines (top of the page, the Renamed table,
  About) still say 0.5.0: bump them with the version.
- **Known issues that the fix step may close** (remove them from the notes if fixed): Linux recent
  files ignoring GNOME's switch (hunt FU-2), the composer fallback breaking a word without a hyphen
  (BT-1), pattern shapes drawn transparent by `shape_split`/copies (hunt X-1, BR2-H1..H3 are not listed
  separately; the notes say PDF/Affinity/SVG and Pigment 0.4 strokes). Add any unfixed hunt finding a
  user would notice (hunt06-*.json), as for 0.5.0.
- **Dictionary licences** (hunt REL6-1) are a packaging matter, not in the notes.
- FORK.md's cf0753a line gives "17,282 commits" as the brief gave it (no split between upstream's
  history and the commits since 057297b was given).
- The parity page's PhotoCraft column is still the audit of `abb30df`; the sample found the toolbar
  float improved at 057297b and it is not applied to the counts (stated on the page).
- `docs/user/` pages not touched keep `verified: 0.5.0` (getting-started/index, use-generative-ai,
  troubleshooting pages, faq/open-photoshop-files, faq/is-photocraft-free).

## Pigment 0.6.0: Pigment 0.4's features, back

Pigment 0.6.0 brings back the features the JavaScript Pigment 0.4 had and Pigment 0.5.0 lacked:
adjustment presets and Auto options, paragraph typography (hyphenation, justification, composers,
lists), the Preset Manager for every kind of preset, noise gradients, File Info's IPTC and GPS
sections, opening AVIF, the Lens Correction workspace, Path Blur on the image, the Adjustment Brush
and more. It is also built on a newer PhotoCraft (revision `057297b`), whose interface is rebuilt on
its own framework.

`pigment --version` prints `Pigment 0.6.0 (based on PhotoCraft 0.23.1+057297b)`.

In short, 0.6.0 has:

- **83 features of Pigment 0.4 that 0.5.0 lacked**: 71 as complete as a Photoshop user expects, 12
  partly ([below](#whats-new)). Five still fall short of what Pigment 0.4 had
  ([Known issues](#known-issues)).
- **About 975 of 1,432 Photoshop features done** (907 in 0.5.0), 271 partial or approximate and 118
  missing. "Done" means the feature is there, not that it is as fast or dependable as Photoshop's.
  [The parity page](https://github.com/Nihalpi1212/claude/blob/pigment-v0.6.0/pigment/docs/parity/README.md)
  has the numbers by area, each of the 83 features with what is left out, and how it was measured.
- **More of your Pigment 0.4 documents comes over live**: the newer adjustments, the paragraph
  settings, noise gradients, smoothed polygons and Shake Reduction smart filters
  ([below](#documents-from-pigment-04)).
- **PhotoCraft `057297b`** instead of `abb30df` ([below](#what-changed-from-050)).

### What's new

**Adjustments**

- **Presets for every adjustment.** A **Preset** row above each adjustment's settings, in the
  Image › Adjustments dialogs and in Properties: the built-in presets, **New…**, **Rename…**,
  **Delete**, **Reset Presets**, and **Load…** and **Save…** of Photoshop's preset files (`.acv`
  Curves, `.alv` Levels, `.ahu` Hue/Saturation, `.cha` Channel Mixer, `.asv` Selective Color, `.blw`
  Black & White). HDR Toning has the row too.
- **Adjustment Presets in the Adjustments panel**, in six groups (Portraits, Landscape, Photo
  Repair, Creative, Black & White, Cinematic). Hover over one to preview it on the image, click to
  add its layers. **Save Adjustment Preset…** in the Properties panel menu keeps the selected
  adjustment layers as one of **Your Presets**.
- **Auto Color Correction Options**: **Options…** under Levels and Curves (or Alt-click **Auto**)
  with the four algorithms, **Snap Neutral Midtones**, clipping, target colours and **Save as
  defaults**, which Image › Auto Tone, Auto Contrast and Auto Color then use. **Auto** in Curves and
  Brightness/Contrast. Double-click a Levels or Curves eyedropper to set its target colour.
- **Curves: Show Clipping** (or Alt while dragging an end point) and **Curve Display Options…**
  with Show Histogram. The other display options are saved but greyed for now
  ([Known issues](#known-issues)).
- **On-image tools**: the hand in Curves, Hue/Saturation and Black & White (drag on the image to
  change what is under the pointer; in Hue/Saturation, Ctrl/Cmd-drag changes the hue), Hue/Saturation's
  **Eyedropper**, **Add to Sample** and **Subtract from Sample**, and Exposure's black, grey and white
  eyedroppers. They sit in a row under the settings.
- **Color and Vibrance**, **Clarity and Dehaze** and **Grain**, as adjustments (Image ›
  Adjustments), adjustment layers (Layer › New Adjustment Layer) and buttons in the Adjustments
  panel.
- **HDR Toning: Method** (Local Adaptation, Equalize Histogram, Exposure and Gamma, Highlight
  Compression) and presets. **Match Color: Load Statistics…** and **Save Statistics…**. **Replace
  Color**: the Selection / Image preview. A **Solid Color** fill layer's colour in Properties.

**Presets**

- **Edit › Presets › Preset Manager…** for nine kinds: brushes, swatches, gradients, styles,
  patterns, contours, custom shapes, tool presets and adjustment presets, with **Load…**, **Save
  Set…**, **Rename…**, **Delete**, reset and replace, and drag to reorder.
- **Edit › Presets › Export/Import Presets…** for the same nine kinds, in one `.pcpresets` file.
- **Edit › Presets › Migrate Presets** brings in the presets of Pigment 0.1 to 0.4 from the old
  app's settings folder (Pigment finds it, or asks where it is). A `.pigment-bundle` the old app
  exported imports through Export/Import Presets….
- **Photoshop tool presets (`.tpl`)**: Load…, Replace…, Save… and Reset Tool Presets… in the Tool
  Presets panel menu, also through the Preset Manager and by dropping a file on the window.
- **Noise gradients**: **Gradient Type: Noise** in the Gradient Editor and in a gradient fill's
  Properties (Roughness, Color Model, Restrict Colors, Add Transparency, the colour ranges,
  **Randomize**), for fills, gradients and layer styles, read and written in PSD and `.grd` files.

**Files and panels**

- **AVIF opens** (8, 10 and 12-bit, with transparency), read only.
- **GIF in File › Export › Export As…**, with Transparency.
- **Targa**: 16-bit files keep their transparency bit, and colour-mapped files with 16-bit indices
  open.
- **File › Export › Color Lookup Tables…** writes `.3dl`, `.csp` and ICC profiles besides `.cube`,
  with **Description**, **Copyright**, **Quality** up to 256 points and **Use lowercase file
  extensions**.
- **File › File Info…**: a **Rating** and the Description Writer in Basic; the **Origin**, **IPTC**,
  **IPTC Extension**, **GPS Data** and **Raw Data** tabs; fuller **Camera Data**. Older programs'
  IPTC copy in PSD and JPEG files is kept in step.
- **Window › Info**: two colour readouts in ten modes each (Actual Color, Proof Color, Grayscale,
  RGB, Web, HSB, CMYK, Lab, Total Ink, Opacity), a mode per Color Sampler, and 16-bit and 32-bit
  values (**Panel Options…**).
- **Actions**: the **Default Actions** set (12 of Photoshop's 13 actions; Save As Photoshop PDF is
  left out); **Insert Conditional…** in the panel menu, and **Record Again** edits a conditional.
- **Select › Similar Layers**.
- **Your system's recent files**: files you open or save appear in Windows' Recent, macOS's Recent
  Items and the Dock, and the recent files of your Linux desktop.
- **Pen tablets**: tilt and rotation with Windows Ink (not only WinTab); the brush tip turns the
  way the pen turns, on every platform; the airbrush wheel on macOS and with WinTab.

**Type**

- **Character panel**: **Superscript** and **Subscript** buttons and a **Language** menu (used for
  hyphenation and spelling). Its panel menu has the character toggles, **Fractional Widths**,
  **System Layout**, **No Break** and **Reset Character**.
- **Paragraph panel**: **Hyphenate**, and **Bulleted List** and **Numbered List** with the marker,
  start number and level. Its panel menu has **Roman Hanging Punctuation**, **Justification…**,
  **Hyphenation…**, the **Single-line Composer** and **Every-line Composer**, and **Reset
  Paragraph**.
- **Copy and paste keeps the formatting** between type layers; **Edit › Paste Special › Paste
  Without Formatting** pastes plain text.
- **Alt-click with the Type tool** to type a paragraph box's width and height
  (**Paragraph Text Size**).
- **Type › Manage Missing Fonts…**, also shown when you open a file whose fonts are missing; **Type ›
  Font Preview Size › None**.
- **Edit › Check Spelling** in each run's language: four kinds of English built in, other languages
  from Hunspell dictionaries in **Preferences › Type › Dictionaries Folder** or on your system.

**Filters and guides**

- **Smart Guides** while moving a layer: it snaps to equal gaps between layers, and the gaps and
  the distances to the nearest layer show labelled.
- **Blur Gallery**: **Effects** (Light Bokeh, Bokeh Color, Light Range), **Motion Effects** (Strobe
  Strength, Strobe Flashes, Strobe Flash Duration) and **Noise** (Uniform, Gaussian or Grain).
- **Path Blur on the image**: draw and edit paths with curve handles, several paths, **End Point
  Speed** arrows, **Edit Blur Shapes**, **Centered Blur**, and **Basic Blur** or **Rear Sync
  Flash**.
- **Filter › Lens Correction…** opens a workspace: **Remove Distortion**, **Straighten**, **Move
  Grid**, **Hand** and **Zoom** on the preview; **Auto Correction** and **Custom** tabs with **Fix
  Green/Magenta Fringe**; **Show Grid** with its size and colour.
- **Filter › Sharpen › Shake Reduction…**: Blur Trace Bounds, Source Noise, Smoothing and Artifact
  Suppression, with a preview of the blur trace it found.

**Selection, shapes, brushes and fills**

- **Select › Focus Area…**: the seven views (Marching Ants, Overlay, On Black, On White, Black &
  White, On Layers, Reveal Layer) on the image behind the dialog, **Auto** for In-Focus Range and
  Image Noise Level, **Soften Edge**, **Output To** and **Select and Mask…**.
- **Object Selection Tool**: **Mode** (Rectangle or Lasso) and **Object Subtract** in the options
  bar.
- **Shapes filled or stroked with a pattern**: a **Pattern** tab in the Fill and Stroke menus of
  the options bar and of Properties (Angle, Scale, Link with Layer, Snap to Origin), kept in PSD
  and `.pigment` files.
- **Polygon tool: Smooth Corners** and **Smooth Star Indents** in its gear menu, which also edits a
  polygon selected with the Path Selection tool.
- **Adjustment Brush Tool** (in the Brush group, `B`): your first stroke adds an adjustment layer
  of the kind in the options bar with a hidden mask and paints the mask, in one History step;
  Subtract or Alt paints it away.
- **Preferences › Cursors › Show Leash While Smoothing** and **Leash Color**.
- **Edit › Fill…** with **Contents: Pattern** has a **Script** menu: Brick Fill, Cross Weave, Place Along Path, Random Fill,
  Spiral and Symmetry Fill, with their options.

### Documents from Pigment 0.4

Pigment 0.4 documents that use these features now open them live where 0.5.0 kept only their
settings: Color and Vibrance, Clarity and Dehaze and Grain layers; hyphenation, justification,
composers, lists, hanging punctuation, No Break and Fractional Widths in type; noise gradients;
smoothed polygons; Shake Reduction smart filters; the Adjustment Brush in tool presets. Still left
out with a note: tab stops, the Blur Gallery and Lens Correction smart filters, and the stroke of a
pattern-filled shape (the shape opens as a pattern fill layer).

Your Pigment 0.4 presets come over with **Edit › Presets › Migrate Presets** (they are not read on
their own). Stroke styles, Shadows/Highlights presets and the Actions panel's sets have no place in
Pigment and are listed as skipped.

### What changed from 0.5.0

- **PhotoCraft `057297b`.** 0.5.0 was PhotoCraft `abb30df` (15 November); 0.6.0 is PhotoCraft as of
  19 November, whose dialogs, menus, preferences, task bars and canvas controls now come from its
  craft framework. Many windows look a little different, and upstream's fixes and features of
  those four days are in.
- **Your settings carry over.** Preferences are now kept in `config.toml` in Pigment's settings
  folder; the `preferences.json` of 0.5.0 is read once, then left alone. Themes are kept in a
  `Themes` folder there. If you rearranged the toolbar in 0.5.0, the new Adjustment Brush Tool
  waits among the extra tools of the toolbar's editor; with the standard toolbar it is in the
  Brush group.
- **The Default Actions set.** A new install starts with Photoshop's Default Actions in the Actions
  panel. After an upgrade your 0.5.0 actions stay as they were; **Reset Actions…** in the panel menu
  adds the set beside them (Append) or puts it in their place (which can be undone).
- **New files Pigment reads and writes**: `.pcpresets` (Export/Import Presets), `.tpl` (tool
  presets), AVIF (open only).
- **No new network requests.** Nothing in 0.6.0 goes online on its own; the generative AI works
  as in 0.5.0.

The full list is in [`pigment/docs/FORK.md`](https://github.com/Nihalpi1212/claude/blob/pigment-v0.6.0/pigment/docs/FORK.md).

### Known issues

**Still short of Pigment 0.4 or Photoshop**

These wait on a change to craft-libs, the framework Pigment is built on, or on a file written by
Photoshop:

- **Curve Display Options**: Light/Pigment, the detailed grid, Channel Overlays, Baseline and
  Intersection Line are saved but greyed; the framework's curve graph cannot draw them yet.
- **Superscript, Subscript and Small Caps have no keyboard shortcuts** while you type.
- **The font menu's sample text** cannot be chosen.
- **Select and Mask's Object Aware** is greyed in the workspace; scripts, Actions and AI agents can
  use it (`select.refineEdge` with `refineMode: "object"`), as a classical approximation without a
  learned model.
- **Create Polygon and Shape Properties have no Smooth Corners or Smooth Star Indents boxes**: use
  the Polygon tool's gear menu. A PSD keeps a smoothed polygon's outline, not the setting.
- **HDR Toning has no Toning Curve row** (a preset's curve is applied); Photoshop's `.hdt` and
  `.sta` files are not read.
- **Type settings in PSD files were built without a file written by Photoshop to check against.**
  Hyphenation, justification and the composer are written where the documentation puts them; lists,
  System Layout and a few paragraph options are kept in Pigment's own metadata, which Photoshop does
  not show; a language set in Pigment is not written to the PSD yet. Text from a Photoshop PSD may
  open with a different composer than Photoshop used.
- **The Tool Presets panel menu says Load…, Replace… and Save…** where Photoshop says "Load Tool
  Presets…".

**Found in review and not fixed yet**

- Grain and Clarity and Dehaze in **32-bit documents** work on linear values: grain is stronger in
  the shadows, and Clarity reverses in very bright highlights.
- **Auto with saved options** reads an 8-bit histogram: 16-bit documents lose a little precision
  and 32-bit values above white are clipped.
- **In a PSD**, the three new adjustments, the Blur Gallery's new effects, Path Blur, Lens
  Correction and Shake Reduction are not written as smart filters (the save warns; `.pigment` keeps
  them). The three new adjustment layers are kept for Pigment but Photoshop does not show them.
- **Importing a `.pcpresets` file** whose pattern you have renamed since you exported it undoes the
  rename.
- **Noise gradients** from Photoshop keep their settings but show different noise (Pigment draws
  Pigment 0.4's). Noise gradient fills in CMYK and Lab documents are untested.
- **Info panel**: Actual Color in a CMYK document is read from Pigment's RGB picture of it, so a
  pure black ink shows as a rich black.
- **File Info**: alternative-language versions of a field keep only the default one when Pigment
  writes it.
- **Recent files on Linux** are added even when the desktop's "remember recent files" privacy
  switch is off; **File › Open Recent › Clear Recent File List** does not clear the Windows or macOS
  lists, and the Windows Jump List was not checked.
- **Actions**: a conditional step that is replaced loses its own dialog and include settings.
- **Type**: rarely, when the composer falls back to simple line breaking, a word that can be
  hyphenated is broken without a hyphen. Numbered lists of thousands of paragraphs lay out slowly.
- **Shake Reduction**: dragging **Blur Trace Bounds** on a very large layer (20 megapixels or more)
  stalls the dialog; trace regions can be set only by scripts and Actions, not drawn on the image;
  a script or the Assistant that adds an unknown setting is refused.
- **Lens Correction** as a smart filter re-opens in the plain dialog, not the workspace, and the
  workspace starts from the defaults each time.
- **Shapes with a pattern** draw as transparent when they come from PDF, Affinity or SVG files, and a
  stroked pattern shape from Pigment 0.4 too.
- **Object Selection's Lasso**: Escape, Enter and Backspace do nothing on an outline left open
  between Alt-clicks.
- **Scripted Patterns** are not written to `.atn` files; a seed from Pigment 0.4 places different
  copies; Place Along Path with very large copies is slow (it can be cancelled in the app).
- The brush leash's default colour and the Adjustment Brush's place in the toolbar follow Pigment
  0.4, not a checked Photoshop.

**Not tried on real hardware or accounts**

- **The pen-tablet work was not tried on a real pen** (no tablet was available): Windows Ink tilt
  and rotation, the tip turning with the pen, and the airbrush wheel. If the tip turns the wrong way
  on a Mac, please [report it](https://github.com/Nihalpi1212/claude/issues). Wayland has no native
  pen input.
- **The generative AI was still not tried against live OpenAI or Google Gemini accounts**, only
  local stand-ins. Everything the 0.5.0 notes say about it still applies
  ([0.5.0's known issues](https://github.com/Nihalpi1212/claude/blob/pigment-v0.5.0/pigment/docs/RELEASE-NOTES-0.5.0.md#known-issues)).

**The app**

- **The builds are not code-signed** (see the first-launch steps below). Only Windows x64, macOS
  (universal) and Linux x86_64 builds are published.
- **It is PhotoCraft as of `057297b`** (0.23.1). Upstream has moved on a long way since (its
  `main` was at `cf0753a` on 29 November); none of that is in 0.6.0, and merging it is planned as
  the next step. Everything PhotoCraft lists as missing or unreliable at that revision applies:
  Photoshop does not yet reliably accept the PSD files it writes, most performance targets are not
  met, and there are many open bugs (its
  [`gaps.md`](https://github.com/Nihalpi1212/claude/blob/pigment-v0.6.0/pigment/docs/gaps.md) and
  [`ROADMAP.md`](https://github.com/Nihalpi1212/claude/blob/pigment-v0.6.0/pigment/ROADMAP.md)).
- **The words Pigment added are in English in every language**: the 0.6 features' labels, as the
  generative AI's in 0.5.0.

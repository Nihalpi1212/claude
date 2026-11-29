# Pigment 0.6.0 and Photoshop

Where Pigment 0.6.0 stands against Adobe Photoshop, entry by entry of the same list of 1,432
Photoshop features that Pigment 0.1 to 0.4 measured themselves against (November 2026).

**In short.** Pigment 0.6.0 is PhotoCraft's editor (PhotoCraft 0.23.1, revision `057297b`) plus
Pigment's generative AI, an importer for the documents Pigment 0.1 to 0.4 wrote, and, new in 0.6,
the features the JavaScript Pigment had and PhotoCraft lacked. Of the 1,432 entries, about **975 are
done (68%)**, 271 are partial or approximate, 118 are missing and 68 cannot be built faithfully
without Adobe's servers, licensed data or Adobe's own models. Pigment 0.5.0 had 907 done; the
JavaScript Pigment had about 545, counting its unfinished 0.5 work. "Done" means the feature and
its options are in the code; it does not mean bug-free or as fast as Photoshop. PhotoCraft calls
itself an early alpha, and so is Pigment 0.6.0 ([`target-app-parity.md`](../target-app-parity.md)
has PhotoCraft's own measure of how far it is from professional use).

Pigment 0.4 was ahead of PhotoCraft on **93 entries**. The 10 generative-AI entries came in 0.5.0.
The other 83 came in 0.6.0: **71 are done** and 12 are partial or approximate
([below](#the-93-entries-where-pigment-04-was-ahead)). Five of them still rate lower than Pigment
0.4 did: the polygon's smoothing boxes in two framework dialogs, the character language in PSD, the
font menu's sample text, five of the six Curve Display Options, and HDR Toning, which has no Toning
Curve row. Most of
what is left waits on a change to craft-libs, the framework Pigment and PhotoCraft are built on
([below](#what-is-still-missing)).

The [method](#how-this-was-measured) says where these numbers come from and how far to trust them.
For the detail behind each area, read PhotoCraft's own measured documents, which describe Pigment's
editor too ([below](#upstreams-documents)).

## By area

Statuses as in Pigment 0.4's parity pages: **Done** (present, with the options a Photoshop user
expects), **Partial or approximate** (present, with options missing or a different method),
**Missing**, **Not feasible** (needs Adobe's servers, licensed data or Adobe's models).

| Area | Entries | Done | Partial or approximate | Missing | Not feasible | Done in 0.5.0 |
|---|---:|---:|---:|---:|---:|---:|
| File and Edit menus, Preferences | 202 | 128 | 53 | 15 | 6 | 119 |
| Image and Layer menus; layer, channel and adjustment panels | 203 | 181 | 15 | 4 | 3 | 166 |
| Type | 153 | 117 | 24 | 8 | 4 | 101 |
| Select, Filter and View menus | 222 | 136 | 49 | 20 | 17 | 128 |
| Tools and the brush engine | 175 | 140 | 25 | 8 | 2 | 133 |
| Panels, workspaces and the app frame | 209 | 137 | 43 | 21 | 8 | 130 |
| Formats, colour, printing, automation, video, AI | 224 | 101 | 59 | 37 | 27 | 97 |
| Further features (completeness pass) | 44 | 35 | 3 | 5 | 1 | 33 |
| **All** | **1,432** | **975** | **271** | **118** | **68** | **907** |

The same totals for the four columns:

| | Done | Partial or approximate | Missing | Not feasible |
|---|---:|---:|---:|---:|
| Pigment 0.4 (the JavaScript app, with its unfinished 0.5 work) | 545 | 330 | 482 | 75 |
| PhotoCraft 0.23.1 (`abb30df`, as audited) | 905 | 297 | 162 | 68 |
| Pigment 0.5.0 | 907 | 304 | 153 | 68 |
| **Pigment 0.6.0** | **975** | **271** | **118** | **68** |

What moved from Pigment 0.5.0's column to 0.6.0's: the 83 entries of the table below, and nothing
else. Pigment 0.5.0's column was PhotoCraft's with the generative AI, the contextual task bar's
generative entries and the removed update check ([0.5.0's page](https://github.com/Nihalpi1212/claude/blob/pigment-v0.5.0/pigment/docs/parity/README.md#by-area)
lists them); those stay as they were.

**The base moved too, and the counts do not show it.** Pigment 0.6.0 is built on PhotoCraft
`057297b` (19 November), not on `abb30df` (15 November), which the audit measured; upstream rebuilt
its interface on the craft framework in between ([`../FORK.md`](../FORK.md#upstream-after-the-import)).
The 1,349 entries that are not in the table below were not measured again. The check below found
one of 28 such entries better than the audit says (the toolbar now floats), so expect the counts to
be a little low rather than high.

If the 49 "Done" entries whose note names a missing option are counted as partial instead, done is
926 and partial 320.

## The 93 entries where Pigment 0.4 was ahead

These are the entries where the JavaScript app had more than PhotoCraft. The ten AI entries came
with the AI port in 0.5.0. The other 83 were ported in 0.6 as the packages listed
[at the end](#the-06-packages); a package name links each entry to its specification (`PORTS-A`
and `PORTS-B` in the release plan).

Eleven of the 83, marked †, were in the JavaScript app's unfinished 0.5 work and were never in a
released Pigment: people who used Pigment 0.4 did not have them either.

**Status columns:** Pigment 0.4 and PhotoCraft as the audit rated them; "PhotoCraft and 0.5.0" is
also where Pigment 0.5.0 stood; "Pigment 0.6.0" is where the entry is now, with what is left out.
An entry marked **behind 0.4** has a lower status than the audit gave Pigment 0.4.

### Generative AI (10, in 0.5.0)

Unchanged since 0.5.0; [`../generative-ai.md`](../generative-ai.md) compares them with Pigment 0.4
one by one.

| Area | Entry | Pigment 0.4 | PhotoCraft | Pigment 0.5.0 and 0.6.0 |
|---|---|---|---|---|
| File and Edit | Generative Fill | Approximate | Missing | Approximate |
| File and Edit | Sky Replacement | Approximate | Missing | Approximate |
| Formats and AI | Generative Fill | Approximate | Missing | Approximate |
| Formats and AI | Generative Expand | Approximate | Missing | Approximate |
| Formats and AI | Generate Image | Partial | Missing | Partial |
| Formats and AI | Generate Background | Approximate | Missing | Approximate |
| Formats and AI | Sky Replacement dialog | Approximate | Missing | Approximate |
| Formats and AI | Model choice and partner models | Approximate | Missing | Approximate (model names are typed or picked automatically, not chosen from a list) |
| Formats and AI | Describe Image (alt text into File Info) | Done | Missing | Done |
| Formats and AI | AI assistant (chat that edits the document) | Done | Approximate (an external MCP client) | Done |

### Image and Layer: adjustments (20)

| Entry | Pigment 0.4 | PhotoCraft and 0.5.0 | Pigment 0.6.0 | Package |
|---|---|---|---|---|
| Curves: display options and Show Clipping | Done | Missing | **Partial, behind 0.4:** Show Clipping (the box, or Alt while dragging an end point), Curve Display Options… with Show Histogram; Light/Pigment, the detailed grid, Channel Overlays, Baseline and Intersection Line are saved but greyed until the framework's curve graph can draw them (craft-libs) | A4 |
| Curves: eyedroppers and on-image adjustment tool | Done | Partial: no on-image drag tool | Done: the hand in a row under the curve (drag on the image to move the point under the pointer), the eyedroppers' target colours | A3, A5 |
| Curves: presets and Auto | Done | Missing | Done: Preset menu with built-ins, `.acv` Load… and Save…, Auto and Options… | A1, A2, A3 |
| Hue/Saturation: range sliders and range eyedroppers | Done | Partial: no add/subtract range eyedroppers | Done: Eyedropper, Add to Sample, Subtract from Sample | A5 |
| Hue/Saturation: on-image tool and presets | Done | Missing | Done: the hand (drag for saturation, Ctrl/Cmd-drag for hue), presets and `.ahu` | A1, A2, A5 |
| Newer adjustments: Color and Vibrance, Clarity and Dehaze, Grain | Approximate | Missing (Clarity, Dehaze and Grain only inside Camera Raw) | Approximate: all three as adjustments, adjustment layers and Adjustments panel buttons, with Pigment's own formulas; a PSD keeps the layers for Pigment but Photoshop does not show them, and drops them as smart filters | A6 |
| Levels: black, grey and white point eyedroppers | Done | Done, without target-colour editing | Done: double-click an eyedropper for its target colour | A3 |
| Levels: Auto and Auto Options | Done | Partial: no Auto Options | Done: Options… (or Alt-click Auto) | A3 |
| Auto Color Correction Options | Done | Missing | Done: the four algorithms, Snap Neutral Midtones, clipping, target colours and Save as defaults, used by Image › Auto Tone, Auto Contrast and Auto Color too | A3 |
| Black & White | Done | Partial: no on-image tool, no presets | Done: the hand, presets and `.blw` | A1, A5 |
| Brightness/Contrast | Done | Partial: no Auto, no presets | Done | A1, A3 |
| Channel Mixer | Done | Partial: no presets | Done: presets and `.cha` | A1 |
| Exposure | Done | Partial: no eyedroppers, no presets | Done: black, grey and white eyedroppers, presets | A1, A5 |
| Threshold | Done | Done, without presets | Done: presets | A1 |
| HDR Toning | Done | Partial: no Method menu, no presets | **Partial, behind 0.4:** Method (Local Adaptation, Equalize Histogram, Exposure and Gamma, Highlight Compression) and presets; no Toning Curve row (a preset's curve is applied); `.hdt` files are not read | A7 |
| Match Color | Done | Partial: no Save/Load Statistics | Done: Load Statistics… and Save Statistics… (Pigment's own file; Photoshop's `.sta` is not read) | A7 |
| Replace Color | Done | Partial: no Selection/Image preview | Done | A7 |
| Properties: fill layer | Done | Partial: a solid colour fill is edited only in its dialog | Done: the colour swatch in Properties | A7 |
| Adjustment presets: save, load, built-in lists | Done | Missing | Done: the Preset row of every adjustment (Image › Adjustments dialogs and Properties): built-ins, New…, Rename…, Delete, Reset Presets, Load… and Save… of `.acv`, `.alv`, `.ahu`, `.cha`, `.asv`, `.blw` | A1, A2 |
| Adjustments panel: adjustment presets | Partial | Missing | Done: Adjustment Presets in six groups under the panel's buttons, previewed while hovered, and Your Presets (Properties › Save Adjustment Preset…) | A2 |

### Type (19)

| Entry | Pigment 0.4 | PhotoCraft and 0.5.0 | Pigment 0.6.0 | Package |
|---|---|---|---|---|
| Subscript | Done | Partial: in the model and PSD, no panel button or menu item | Done: Character panel button and panel menu row; Photoshop's ⌥⇧⌘= shortcut waits on craft-libs | B1, B2 |
| Superscript | Done | Partial: the same | Done: the same; ⇧⌘= waits on craft-libs | B1, B2 |
| Fractional Widths | Done | Missing | Done | B1, B2 |
| No Break | Done | Missing | Done | B1, B2 |
| Reset Character | Partial | Missing | Done | B1, B2 |
| System Layout | Done | Missing | Done (in a PSD through Pigment's own metadata) | B1, B2 |
| Character language (dictionary for hyphenation and spelling) | Done | Partial: stored, no way to set it; English spelling only | **Partial, behind 0.4:** the Language menu in the Character panel, used by hyphenation and Check Spelling (four kinds of English built in, other languages from Hunspell dictionaries); a language set in Pigment is not yet written to a PSD's type data (Photoshop's language codes need a Photoshop-written sample) | B1, B2, B3, B8 |
| Font menu preview with a choice of sample text † | Done | Partial: fixed sample text | **Partial, behind 0.4:** unchanged; the framework's font picker has no sample text setting (craft-libs) | B7 |
| Font Preview Size † | Done | Partial: the Type menu's sizes change nothing (Preferences › Type works) | Done: Type › Font Preview Size, with None | B7 |
| Manage, Replace All and Resolve Missing Fonts † | Done | Partial: no Resolve Missing Fonts dialog | Done: Type › Manage Missing Fonts…, also shown when a file with missing fonts opens | B7 |
| Cut, copy and paste with formatting kept between type layers | Done | Partial: plain text only | Done (inside Pigment; other applications get plain text) | B6 |
| Bulleted and numbered lists | Done | Missing | Done: Bulleted List and Numbered List in the Paragraph panel, with marker, start and level; kept in a PSD through Pigment's own metadata, which Photoshop does not show | B1, B5 |
| Hyphenate, and the Hyphenation settings dialog | Done | Missing: the flag is stored, nothing hyphenates | Done: Hyphenate and Hyphenation…, in each run's language, for paragraph (box) text | B1, B3, B5 |
| Reset Paragraph | Done | Missing | Done | B1, B5 |
| Roman Hanging Punctuation | Done | Missing | Done | B1, B4, B5 |
| Justification settings (word, letter and glyph spacing, auto leading) | Done | Missing | Done: Justification… | B1, B4, B5 |
| Paragraph panel | Done | Partial: no hyphenation, justification, composer or hanging punctuation | Done | B5 |
| Single-line and Every-line Composer | Approximate | Missing | Approximate: both, in the Paragraph panel menu; Pigment's own line breaking, so lines can break where Photoshop's would not | B1, B3, B5 |
| Alt-click to enter a paragraph box's width and height | Done | Missing | Done: the Paragraph Text Size dialog | B6 |

### File and Edit (10 besides the AI)

| Entry | Pigment 0.4 | PhotoCraft and 0.5.0 | Pigment 0.6.0 | Package |
|---|---|---|---|---|
| Cursors: brush leash colour † | Done | Partial: no leash colour | Done: Preferences › Cursors › Show Leash While Smoothing and Leash Color (the JavaScript Pigment's blue by default) | B17 |
| Color Lookup Tables (export) | Partial | Partial: `.cube` only | Done: `.cube`, `.3dl`, `.csp` and ICC (RGB documents) at once, Description, Copyright, Quality up to 256 points (an ICC profile holds at most 177), lowercase extensions | F2 |
| Export As: GIF | Done | Partial: no GIF in Export As | Done: GIF, with Transparency | F2 |
| Open: AVIF | Done | Partial: AVIF does not open | Done: opens, read only | F3 |
| Fill: Scripted Patterns | Approximate | Missing | Approximate: Edit › Fill › Pattern › Script with the six scripts (Brick Fill, Cross Weave, Place Along Path, Random Fill, Spiral, Symmetry Fill) and their options, as the JavaScript Pigment placed them; a recorded Fill replays the same copies; not in `.atn` files | B18 |
| Presets › Export/Import Presets and Migrate Presets † | Done | Partial: brushes, custom shapes and tool presets only | Done: the nine kinds in a `.pcpresets` file; Migrate Presets from Pigment 0.4's settings folder or a `.pigment-bundle` | P1b, P4 |
| Presets › Preset Manager † | Done | Partial: three kinds, rename and delete | Done: the nine kinds (brushes, swatches, gradients, styles, patterns, contours, custom shapes, tool presets, adjustment presets), Load…, Save Set…, Rename…, Delete, Reset, Replace, drag to reorder | P1a |
| File Info: Origin, IPTC, IPTC Extension, GPS Data | Partial | Missing | Done: Origin, IPTC, IPTC Extension (a list's first entry), GPS Data and Raw Data tabs, Audio/Video, DICOM and history read-only; IPTC-IIM kept in step; no template import or export | F1 |
| File Info: Basic (rating) | Done | Partial: no rating | Done: Rating stars, Description Writer, created, modified, application and format | F1 |
| Paste Special › Paste Without Formatting | Done | Missing | Done | B6 |

### Select, Filter and View (10)

| Entry | Pigment 0.4 | PhotoCraft and 0.5.0 | Pigment 0.6.0 | Package |
|---|---|---|---|---|
| Show › Smart Guides: equal spacing | Done | Partial: no equal-spacing guides | Done: a moved layer snaps to equal gaps (after, before or between two layers) and the gaps show labelled | B9 |
| Blur Gallery: Effects (Bokeh), Motion Effects, Noise | Partial | Missing | Done: Light Bokeh, Bokeh Color and Light Range; Strobe Strength, Flashes and Flash Duration; Uniform, Gaussian or Grain noise with Amount, Size, Roughness, Color, Highlights and Monochromatic (not kept as smart filters in PSD) | B10 |
| Blur Gallery: Path Blur | Partial | Partial: a parameter dialog | Done: paths drawn and edited on the image (points, curve handles, corners, several paths), End Point Speed arrows, Edit Blur Shapes, Centered Blur and Basic Blur or Rear Sync Flash | B11 |
| Lens Correction: tools | Partial | Missing | Done: a Lens Correction workspace with Remove Distortion, Straighten, Move Grid, Hand and Zoom on the preview (a smart filter is re-edited in the plain dialog) | B12 |
| Lens Correction: Custom tab (Fix Green/Magenta Fringe) | Done | Partial: no Fix Green/Magenta | Done: Auto Correction and Custom tabs, with Fix Green/Magenta Fringe beside Red/Cyan and Blue/Yellow | B12 |
| Lens Correction: Preview, Show Grid, grid size and colour | Done | Partial: no grid | Done: Preview, Show Grid, Size (8–512 px) and Color under the preview, remembered between opens | B12 |
| Sharpen: Shake Reduction | Approximate | Missing | Approximate: Blur Trace Bounds, Source Noise (Auto, Low, Medium, High), Smoothing and Artifact Suppression, a Blur Trace preview, the JavaScript Pigment's deconvolution; up to 8 trace regions from scripts and Actions only (no region rectangles on the image), no Detail loupe | B13 |
| Focus Area: View modes | Partial | Missing | Done: Marching Ants, Overlay, On Black, On White, Black & White, On Layers and Reveal Layer on the canvas behind the dialog | B14 |
| Focus Area: parameters and output | Approximate | Partial: In-Focus Range and Image Noise Level only | Done: In-Focus Range and Image Noise Level with Auto, Soften Edge, Output To (the six outputs) and Select and Mask…; the add and subtract brushes are a separate missing entry | B14 |
| Select and Mask: Object Aware | Approximate | Partial: Color Aware only | Partial: `select.refineEdge` takes `refineMode: "object"` (a classical approximation, no learned model) from scripts, MCP and Actions; the workspace's Refine Mode radio is the framework's and still greys Object Aware (craft-libs) | B14 |

### Formats, colour and automation (6 besides the AI)

| Entry | Pigment 0.4 | PhotoCraft and 0.5.0 | Pigment 0.6.0 | Package |
|---|---|---|---|---|
| AVIF | Partial | Missing | Done: opens, read only, 8, 10 and 12-bit with transparency (more than Pigment 0.4, which opened 8-bit sRGB only); not written, not in the web build | F3 |
| Targa: 15 and 16-bit and colour-mapped | Done | Done, but 24 and 32-bit only | Done: 16-bit files keep their alpha bit, colour maps with 16-bit indices open; writing stays 24 and 32-bit | F2 |
| Export Color Lookup Tables: `.3dl` and the others | Partial | Partial: `.cube` only | Done: `.3dl`, `.csp` and ICC besides `.cube` | F2 |
| File Info: Origin, IPTC and IPTC Extension tabs | Partial | Missing | Done: in XMP, and in IPTC-IIM (resource 1028, JPEG APP13) for the fields IIM holds | F1 |
| EXIF reading (Camera Data) | Partial | Partial: fewer tags | Done: Pigment 0.4's 17 tags, serial number, pixel size, orientation and GPS | F1 |
| Actions: Default Actions and bundled sets | Partial | Missing | Partial: the Default Actions set (12 of Photoshop's 13: all but Save As Photoshop PDF) on first launch and from Reset Actions; Adobe's other bundled sets are not included (Photoshop `.atn` sets you own load and play) | U2 |

### Tools (9)

| Entry | Pigment 0.4 | PhotoCraft and 0.5.0 | Pigment 0.6.0 | Package |
|---|---|---|---|---|
| Pen tilt, barrel rotation and stylus wheel input † | Done | Partial: uneven by platform | Done, **not yet confirmed on a real pen**: tilt and rotation through Windows Ink, the tip turns the way the pen turns (#1301), the airbrush wheel on macOS and WinTab; no wheel under Windows Ink or X11, no native Wayland pen | U3 |
| Shape fill: none, solid, gradient, pattern | Done | Partial: no pattern on shapes | Done: a Pattern tab in the Fill and Stroke chips of the options bar and of Properties (pattern, Angle, Scale, Link with Layer, Snap to Origin); pattern fills and strokes round-trip through PSD and `.pigment` | B15 |
| Polygon tool: Smooth Corners, Smooth Star Indents | Done | Partial: no smoothing | **Partial, behind 0.4:** both in the Polygon tool's gear, which also edits a polygon selected with Path Selection; Pigment 0.4's smoothed polygons open live. Create Polygon and Shape Properties are the framework's and have no boxes yet (craft-libs); a PSD keeps the outline, not the flags | B15 |
| Preset management † | Done | Partial: three kinds | Done: the Preset Manager for nine kinds | P1a |
| Tool Presets: `.tpl` files † | Done | Partial: no `.tpl` | Done: Photoshop's and the JavaScript Pigment's `.tpl` load; Pigment's own `.tpl` keep everything; a `.tpl` written for Photoshop carries the tip, size, opacity and flow but not the brush's full dynamics | P2 |
| Object Selection: Lasso mode, Object Subtract, Hard Edge | Approximate | Approximate: rectangle only, classical segmentation | Approximate: Mode (Rectangle or Lasso) and Object Subtract in the options bar, Hard Edge upstream's; the object is still found by classical segmentation, not a learned model | B16 |
| Smart guides and measurement labels | Done | Partial: no distance or spacing labels | Done: distances to the nearest layer (or the canvas) during a Move drag, labelled equal gaps, ⌘-hover distances | B9 |
| Noise gradients | Done | Missing | Done: Gradient Type Noise in the Gradient Editor and the gradient fill's Properties (Roughness, Color Model, Restrict Colors, Add Transparency, the ranges, Randomize), in fills, layer styles, `.grd` and PSD; drawn with Pigment 0.4's noise, so a Photoshop noise gradient keeps its settings but not its exact colours | P3 |
| Adjustment Brush tool | Done | Missing | Done: in the Brush group (B); the first stroke makes an adjustment layer of the bar's kind with a hide-all mask and paints it, in one History state; Add or Subtract (⌥), Opacity and Flow; `.tpl` and Pigment 0.4 tool presets of it load | B17 |

### Panels and workspace (7) and further features (2)

| Entry | Pigment 0.4 | PhotoCraft and 0.5.0 | Pigment 0.6.0 | Package |
|---|---|---|---|---|
| Info panel: second colour readout modes | Partial | Partial: fixed CMYK | Done: two readouts in ten modes each, a mode per Color Sampler, Panel Options… | U1 |
| Info panel: 16-bit and 32-bit values | Done | Missing | Done: 0–32768 or 0–65535, 32-bit floats, deep sampler values | U1 |
| Actions: Default Actions set | Approximate | Missing | Done: Pigment 0.4's ten actions plus Make Clip Path and Mixer Brush Cloning Paint Setup | U2 |
| Actions: Clear All Actions, Reset Actions | Done | Missing at `abb30df` | Done: upstream built them by `057297b` (with Replace Actions and an undo) | U2 |
| Actions: Insert Conditional | Done | Partial: no dialog | Done: Insert Conditional… in the panel menu; Record Again edits a conditional | U2 |
| Pen tablet: tilt, rotation, barrel wheel, eraser end, side buttons † | Done | Partial | Done, not yet confirmed on a real pen (as above) | U3 |
| Tool presets: load, save, replace, reset, `.tpl` † | Done | Partial: no `.tpl` | Done: the Tool Presets panel menu's Load…, Replace… and Save… take `.tpl`, beside Reset Tool Presets… | P2 |
| Select Similar Layers | Done | Missing | Done: Select › Similar Layers, after Deselect Layers; adjustment and fill layers of any kind match | U4 |
| Operating-system recent documents | Done | Missing | Done: Windows Recent, macOS Recent Items, Linux `recently-used.xbel`; Clear Recent clears the Linux list only | U4 |

### The 0.6 packages

| Package | What | Entries |
|---|---|---:|
| A1 to A7 | Adjustment presets (A1, A2); Auto Color Correction Options and Auto (A3); Curves display options (A4); on-image tools and eyedroppers (A5); Color and Vibrance, Clarity and Dehaze, Grain (A6); HDR Toning methods, Match Color statistics, Replace Color preview, solid fill in Properties (A7) | 20 |
| P1a, P1b, P2, P3, P4 | Preset Manager for every kind; Export/Import Presets; `.tpl` tool presets; noise gradients; Migrate Presets from Pigment 0.4 | 6 |
| F1, F2, F3 | File Info sections and camera data; Targa, GIF in Export As, lookup-table formats; opening AVIF | 10 |
| U1 to U4 | Info panel; Actions; pen tablets; Select Similar Layers and recent documents | 10 |
| B1 to B8 | Typography: model and PSD, Character panel, composers and hyphenation, justification and hanging punctuation, Paragraph panel and lists, editing, fonts, spelling languages | 20 |
| B9 to B18 | Smart guide spacing, Blur Gallery effects, Path Blur, the Lens Correction workspace, Shake Reduction, Focus Area and Object Aware, shapes, Object Selection modes, Adjustment Brush and leash colour, scripted patterns | 17 |

The specifications dropped a few parts on purpose: native Wayland pen input, Adobe's own action sets
other than Default Actions, Photoshop's `.sta` and `.hdt` files, AVIF writing (Pigment 0.4 could
not write AVIF either), an Object Aware mode with a learned model (a classical approximation ships,
labelled as such), the options bar's tool preset picker, and Shake Reduction's Detail loupe.

## What is still missing

### Waiting on a craft-libs change

Pigment uses craft-libs, the framework PhotoCraft is built on, at a pinned revision (`18ffc07`) and
does not fork it. These parts need a change there; whether to ask for each is the project owner's
decision (the requests are written out in the packages' notes):

| What | Entry | Needs, in craft-libs |
|---|---|---|
| Curve Display Options: Light/Pigment, detailed grid, Channel Overlays, Baseline, Intersection Line | Curves: display options | props on the curve editor, curve graph and Curves panel |
| Subscript, Superscript and Small Caps keyboard shortcuts while typing | Subscript, Superscript | three more character toggles in the text editor's commands |
| The font menu's sample text | Font menu preview † | a sample text setting in the font picker |
| Object Aware in Select and Mask's Refine Mode radio | Select and Mask: Object Aware | a refine mode in the Select and Mask workspace's settings and command |
| Smooth Corners and Smooth Star Indents in Create Polygon and Shape Properties | Polygon tool | two check boxes in the shape dialog and the shape panel |
| Several presets selected at once in the Preset Manager's browser (the dialog keeps its own selection meanwhile) | Preset Manager | a multi-select mode in the preset browser |
| Photoshop's "Load Tool Presets…" wording in the Tool Presets panel menu | Tool presets | the panel's file rows' labels |
| Hiding the stop editor of a noise gradient fill in Properties | Noise gradients | an option on the gradient fill editor |
| The eyedropper menus beside the Info panel's readouts (the panel menu has the same rows) | Info panel | a clickable label in the panel's grid |
| Auto and Options… beside the Channel menu, Curves' hand in its tool column (they sit in a row under the editor) | Curves, Levels, Black & White | host rows inside the framework's adjustment editors |
| ICC lookup tables larger than 177 points | Color Lookup Tables | a larger table in craft-cms |
| Optional: the leash colour through the framework's line preview; glyphs for Remove Distortion, Straighten and Move Grid | Cursors, Lens Correction | a colour on the line preview; three icons |

### Waiting on a file written by Photoshop

Built from the documentation and the JavaScript Pigment, without a Photoshop-written sample to check
against: the type settings 0.6 adds to a PSD's type data (the hyphenation, justification and
composer keys; whether Photoshop reads paragraph settings from `Txt2` too), the language codes
(so a language set in Pigment is not yet written), System Layout (kept in Pigment's own metadata),
lists (kept in Pigment's own metadata, which Photoshop does not show), the Hyphenation defaults,
the brush leash's default colour and the Adjustment Brush's place in Photoshop's toolbar.

### Not built

- **Shake Reduction:** region rectangles drawn on the image (regions come from scripts and Actions).
- **Focus Area:** the add and subtract brushes (a separate Missing entry).
- **PSD:** the Blur Gallery's new effects, Path Blur, Lens Correction, Shake Reduction and the three
  new adjustments are not written as smart filters Photoshop reads (a PSD save warns and leaves them
  out; `.pigment` keeps them all).
- **Files:** `.abr` and `.csh` writers (brushes and custom shapes save as `.pcpresets`), a full
  Photoshop brush descriptor in a written `.tpl`, 16-bit Targa writing, File Info templates,
  scripted fills in `.atn` files, `.hdt` and `.sta`.
- **Pigment 0.4 documents:** their Blur Gallery and Lens Correction smart filters, and the stroke of
  a pattern-filled shape, are still left out with a note.
- **The JavaScript Pigment 0.5's bundled preset libraries** (never released).
- **Recent documents:** Clear Recent leaves the Windows and macOS lists alone.

## How this was measured

**The audit.** On 15 November 2026 seven reviewers took one area each of Pigment's list of 1,432
Photoshop entries (every menu, tool, panel, dialog, preference and file format; Pigment 0.4's
pages: [`PARITY.md`](https://github.com/Nihalpi1212/claude/blob/claude/fervent-newton-263lz3/pigment/docs/PARITY.md)
and [`parity/`](https://github.com/Nihalpi1212/claude/tree/claude/fervent-newton-263lz3/pigment/docs/parity)
on the JavaScript app's branch). For every entry they read PhotoCraft's code at `abb30df` and gave
it a status on the scale above. PhotoCraft's own documents were used only to find code; where code
and documents disagreed, the code won. Neither app was built or run for the audit, so a status
says what the code holds, not how well it works. Pigment 0.4's column includes the eight parts of
the JavaScript app's unfinished 0.5 that were built by then (mostly why it shows 545 done where
Pigment 0.4's own pages show 477). A checker then re-judged 84 entries in both codebases: 4
PhotoCraft statuses were too high (Done where Partial was right), 1 Pigment status was wrong, 1
"who is ahead" call under-counted PhotoCraft, and no entry where PhotoCraft looked ahead was wrong.

**The row-by-row map** was lost with a container on 16 November and rebuilt for 0.5.0 from the
reviewers' working files for seven of the eight areas (1,229 entries; the 203 Image and Layer entries
survive as counts and as the 20 entries above). The rebuilt statuses give exactly the counts the
audit reported.

**Pigment 0.6.0's column** is 0.5.0's with the 83 entries above moved to what the 0.6 packages
built. Each package marked its entries as it went; for this page every one was checked against the
package's notes (what was built and what was not) and the code, and the statuses were set on the
same scale as the audit's:

- **Five of the packages' marks claimed too much** and were lowered: Shake Reduction (no region
  rectangles on the image, and the JavaScript app's method: Approximate), Scripted Patterns (the
  JavaScript app's placements, which the audit rated Approximate there too), Object Selection (still
  classical segmentation: Approximate), Actions' bundled sets (Default Actions only: Partial), and
  the Color Lookup Tables note (an ICC profile stops at 177 points).
- **The rest had been left at their 0.5.0 status although built:** both Preset Manager entries,
  both `.tpl` entries, noise gradients, and every Image and Layer and Type entry. They were set from
  the notes and the code; HDR Toning stays Partial (no Toning Curve row) and the Curve Display
  Options become Partial, not Done.
- Group P's review asked for its six entries (Preset Manager, Export/Import and Migrate Presets,
  preset management, the two `.tpl` entries, noise gradients) to be checked: all six are Done.

**Checked on the Rust tree (29 November).** 50 entries, against the code Pigment 0.6.0 builds from
(`01516e2`, PhotoCraft `057297b`, craft-libs `18ffc07`):

- 28 entries where Pigment 0.4 was not ahead, four per area in the seven areas with a row map (one
  rated Done, two Partial or Approximate, one Missing, drawn at random, seed 20261129), to see
  whether the audit's PhotoCraft statuses still hold on `057297b`. **27 of 28 agreed.** The one that
  did not: the Tools panel, rated Partial because the toolbar could not float, floats at `057297b`
  (`panels/panel_docking.rs`), so it is Done now; the count above does not include it.
- 22 of the 83 entries above, spread over every area (the Image and Layer ones included). **Of the
  13 the packages had marked, 9 agreed** with the code; four claimed too much (Shake Reduction,
  Scripted Patterns and Actions' bundled sets as Done, the ICC lookup table's size). Of the 9 left
  unmarked, 6 were out of date (the Preset Manager, noise gradients, Hyphenation, the Curve Display
  Options, Match Color, `.tpl` tool presets) and 3 still held their status (the font sample text,
  the character language and HDR Toning, whose notes changed). Each is corrected above.

With 1 error in 28 on the entries 0.6 did not touch, the 0.5.0 counts hold to within a few percent;
the larger uncertainty is still what "Done" hides, which upstream's documents measure.

Not measured here: speed, how closely renders match Photoshop's, and how the generative features
behave with live OpenAI and Gemini accounts (they were tested against local stand-ins only). The
pen-tablet work has not been tried on a real pen.

## Upstream's documents

PhotoCraft measures itself in more depth than this list does. These came with the merge and
describe Pigment 0.6.0's editor as of `057297b`, without the 0.6 ports; read "PhotoCraft" there as
"Pigment":

- [`target-app-parity.md`](../target-app-parity.md): the headline numbers and the detail by
  feature area.
- [`gaps.md`](../gaps.md): every known shortfall against Photoshop 2026, ranked, with estimates.
  Some of its entries are closed in Pigment by the 0.6 ports above (Path Blur's parameter dialog,
  the Lens Correction workspace); it does not say so.
- [`scorecard.md`](../scorecard.md): measured checklists for performance, file compatibility,
  tools, workspace, type, automation, reliability and distribution.
- [`parity-checklist.md`](../parity-checklist.md): Photoshop's menu tree against the live command
  registry (every menu item runs a command; that shows the menus are wired, not that each command
  matches Photoshop).
- [`ROADMAP.md`](../../ROADMAP.md), and the parity documents by dimension:
  [UI](../ui-parity.md), [brushes](../brush-parity.md), [file formats](../file-format-parity.md),
  [hardware](../hardware-parity.md), [localization](../localization-parity.md).

---
title: Paint adjustments, fill with patterns and draw shapes
description: Paint an adjustment where you want it with the Adjustment Brush, fill with scripted patterns and noise gradients, give shapes a pattern, smooth a polygon, line layers up with Smart Guides and use a pen tablet in Pigment.
order: 38
verified: 0.6.0
---

The **Adjustment Brush Tool** paints an adjustment onto the parts of the image you brush, **Edit › Fill…** places patterns with scripts, the Gradient Editor makes noise gradients, and shapes take a pattern as their fill or stroke.

## Paint an adjustment with the Adjustment Brush

1. Pick the **Adjustment Brush Tool**: it is the last tool of the Brush group (shortcut `B`). If you rearranged the toolbar in Pigment 0.5, add it from the toolbar's extra tools.
2. In the options bar, choose the **Adjustment** to paint, for example Exposure or Hue/Saturation, and set **Opacity** and **Flow**.
3. Paint on the image. The first stroke adds an adjustment layer of that kind with a hidden mask and paints the mask, so the adjustment shows only where you painted. It is one step in the **History** panel, and **Properties** opens with the adjustment's settings.
4. Keep painting to add to the area. Choose **Subtract** in the options bar, or hold Alt (Option on a Mac), to paint it away.

With a selection, the brush paints only inside it.

## Fill with a scripted pattern

1. Choose **Edit › Fill…** and set **Contents** to **Pattern**.
2. Pick the pattern, then a **Script**: **Brick Fill**, **Cross Weave**, **Place Along Path**, **Random Fill**, **Spiral** or **Symmetry Fill**.
3. Set the script's options (scale, spacing, density, rotation, colour and brightness randomness, and the symmetry type for Symmetry Fill).
4. Choose **OK**. A fill with many copies takes a moment.

**Place Along Path** follows the path selected in the **Paths** panel, so draw or pick a path first. The random scripts give the same result when an action plays the fill again.

## Make a noise gradient

In the Gradient Editor, or in a gradient fill layer's **Properties**, set **Gradient Type** to **Noise**. Then set **Roughness**, the **Color Model** (RGB, HSB or LAB) and the range of each channel, and tick **Restrict Colors** or **Add Transparency** if you want them. **Randomize** makes a new gradient with the same settings. Noise gradients work in fills, gradient fills and layer styles, and are kept in PSD and `.grd` files.

## Fill or stroke a shape with a pattern

With a shape tool or a shape layer selected, open the **Fill** or **Stroke** menu in the options bar (or in **Properties**) and choose the **Pattern** tab. Pick a pattern and set **Angle** and **Scale**, and **Link with Layer** to move the pattern with the shape. The tab also has **Snap to Origin**, as Photoshop's pattern fill does.

## Smooth a polygon or a star

With the **Polygon Tool**, open the gear (**Polygon options**) in the options bar and tick **Smooth Corners** or **Smooth Star Indents**. The next polygon is drawn smoothed; a polygon selected with the **Path Selection Tool** changes at once. The **Create Polygon** dialog and the **Shape Properties** in this version have no such boxes, and a PSD keeps the smoothed outline, not the setting.

## Line up layers with Smart Guides

With **View › Snap**, **View › Snap To › Layers** and **View › Show › Smart Guides** on, a layer you drag with the **Move Tool** snaps where its gap to a neighbour equals the gap between two other layers, or where it sits centred between two. The equal gaps show with their size, and the distance to the nearest layer (or to the canvas edge) shows while you drag. Hold Ctrl to move without snapping.

## Brush leash

When a brush smooths your stroke, a line (the leash) joins the pointer to where the brush paints. **Preferences › Cursors** has **Show Leash While Smoothing** and **Leash Color**.

## Pen tablets

Pigment reads the pen's pressure, tilt and rotation on Windows (through Windows Ink as well as WinTab), on macOS and on Linux under X11. The brush tip turns the way the barrel turns, and an airbrush pen's wheel works on macOS and with WinTab. This was built without a real pen to test on; if something works the wrong way, please [report it](https://github.com/Nihalpi1212/claude/issues). On Wayland, Pigment has no pen input of its own yet.

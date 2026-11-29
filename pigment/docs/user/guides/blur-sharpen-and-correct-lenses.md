---
title: Blur Gallery effects, Path Blur, Lens Correction and Shake Reduction
description: Add bokeh, strobe and grain to the Blur Gallery, draw a Path Blur on the image, fix lens distortion and fringes in the Lens Correction workspace, and reduce camera shake in Pigment.
order: 35
verified: 0.6.0
---

The Blur Gallery's filters (**Filter › Blur Gallery**) have **Effects**, **Motion Effects** and **Noise** sections, **Path Blur** is drawn on the image, **Filter › Lens Correction…** opens a workspace with its own tools, and **Filter › Sharpen › Shake Reduction…** sharpens a photo blurred by a shaking camera. Each is one step in the **History** panel, and each works as a smart filter on a smart object.

## Blur Gallery: bokeh, strobe and grain

- **Effects** (Field Blur, Iris Blur, Tilt-Shift): **Light Bokeh** brightens the highlights the blur spreads, so they become bright discs; **Bokeh Color** makes them more colourful; **Light Range** sets which tones count as highlights.
- **Motion Effects** (Spin Blur, Path Blur): **Strobe Strength**, **Strobe Flashes** and **Strobe Flash Duration** mix sharp copies into the blur, as a flash during a long exposure would.
- **Noise** (every Blur Gallery filter): **Uniform**, **Gaussian** or **Grain**, with **Amount**, **Size** and **Roughness** (Grain only), **Color**, **Highlights** and **Monochromatic**. It puts back the grain the blur took away, so the blurred area matches the rest.

## Path Blur

1. Choose **Filter › Blur Gallery › Path Blur…**.
2. Click on the image to add points to a path; drag from a click to pull out curve handles. Double-click a point to end the path. Alt-click (Option-click on a Mac) a point to make it a corner.
3. Drag points, handles or a whole path to change it. You can draw several paths.
4. Drag the arrow at each end of the selected path to set its **End Point Speed**. Tick **Edit Blur Shapes** to show the red arrows that set the blur's direction at each end.
5. Set **Speed** and **Taper** for the selected path, **Centered Blur**, and **Basic Blur** or **Rear Sync Flash**. **Delete Path** removes the selected path.
6. Choose **OK**.

## Lens Correction

1. Choose **Filter › Lens Correction…** (Shift+Cmd+R).
2. Use the tools on the left of the preview: **Remove Distortion** (drag toward the centre or away from it), **Straighten** (draw a line along what should be level or upright), **Move Grid**, **Hand** and **Zoom**.
3. Under **Auto Correction** or **Custom**, set the corrections. **Custom** has **Fix Red/Cyan Fringe**, **Fix Green/Magenta Fringe** and **Fix Blue/Yellow Fringe** for coloured edges.
4. Under the preview, **Preview** compares with the original, and **Show Grid** with its **Size** and **Color** helps you line things up. Pigment remembers the grid.
5. Choose **OK**.

A Lens Correction smart filter opens in a simpler dialog when you double-click it in the **Layers** panel.

## Shake Reduction

1. Choose **Filter › Sharpen › Shake Reduction…**. Pigment looks for the path the camera moved along and shows it as the **Blur Trace**.
2. Set **Blur Trace Bounds** to at least the length of the shake in pixels, **Source Noise** (**Auto**, **Low**, **Medium** or **High**), **Smoothing** and **Artifact Suppression**.
3. Choose **OK**.

With a selection, Pigment looks for the shake inside the selection. On a very large image, changing **Blur Trace Bounds** can make the dialog slow to respond.

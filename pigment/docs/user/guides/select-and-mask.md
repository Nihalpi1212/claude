---
title: Select part of an image and mask it
description: Make a selection with the marquee tools or Select Subject, soften its edge, and turn it into a layer mask in Pigment.
order: 30
verified: 0.6.0
---

Pick a selection tool, drag around the area, then choose **Layer › Layer Mask › Reveal Selection** to show only that area. A mask hides part of a layer without erasing any pixels.

## Make a selection

Use one of these:

- **Elliptical Marquee Tool** or **Rectangular Marquee Tool** for simple shapes. Drag on the canvas.
- **Quick Selection Tool**, **Magic Wand Tool** or **Lasso Tool** to follow the edges of an object.
- **Select › Subject** to let Pigment pick the main subject. The **Quick Selection Tool** and **Object Selection Tool** also have a **Select Subject** button in the options bar. If nothing is found, Pigment says "No subject found" and suggests the Object Selection or Lasso tool.

Smart selection runs on your computer. It needs no account and no cloud.

### Select an object

With the **Object Selection Tool**, set **Mode** in the options bar to **Rectangle** and drag a box around the object, or to **Lasso** and draw a loose outline around it. Pigment finds the object inside. To take part away, hold Alt (Option on a Mac) or choose subtract in the options bar: with **Object Subtract** on, Pigment removes the object it finds in what you draw; with it off, it removes exactly the area you draw.

### Select what is in focus

**Select › Focus Area…** selects the sharp parts of a photo, for example a subject in front of a blurred background.

1. Leave **Auto** on for **In-Focus Range** and **Image Noise Level**, or turn it off and move the sliders.
2. Pick a **View** to judge the result on the image behind the dialog: **Marching Ants**, **Overlay**, **On Black**, **On White**, **Black & White**, **On Layers** or **Reveal Layer**.
3. Tick **Soften Edge** for a softer edge.
4. Choose **Output To**: a selection, a layer mask, a new layer, a new layer with a layer mask, or a new document with or without a mask. **Select and Mask…** takes the result there to refine it.

### Select layers alike

**Select › Similar Layers** selects every layer of the same kind as the selected ones: all type layers, all shape layers, all adjustment layers and so on.

## Adjust the selection

- **Select › Inverse** swaps the selected and unselected areas.
- **Select › Modify** has **Border…**, **Smooth…**, **Expand…**, **Contract…** and **Feather…**. Feather softens the edge.
- **Select › Select and Mask…** refines an edge, for example around hair. Its **Object Aware** refine mode is greyed in this version.
- **Select › Deselect** removes the selection. **Select › Reselect** brings back the last one.

## Turn the selection into a mask

1. Click the layer you want to mask in the **Layers** panel.
2. Choose **Layer › Layer Mask › Reveal Selection** to show only the selected area, or **Hide Selection** to hide it.

To start with the whole layer visible or hidden and paint the mask yourself, use **Layer › Layer Mask › Reveal All** or **Hide All**.

## Remove or apply a mask

- **Layer › Layer Mask › Delete** removes the mask.
- **Layer › Layer Mask › Apply** applies the mask to the layer's pixels.
- **Layer › Layer Mask › Disable Layer Mask** (or **Enable Layer Mask**) switches the mask off and on.

To limit a color adjustment to the selection, see [Adjust colors without changing your pixels](adjust-colors-with-adjustment-layers.md).

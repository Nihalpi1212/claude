---
title: Adjust colors without changing your pixels
description: Add a Curves, Levels or other adjustment layer in Pigment so you can change or switch it off later.
order: 20
verified: 0.6.0
---

Use **Layer › New Adjustment Layer** and pick an adjustment. The change sits on its own layer above your image, so your original pixels stay as they were and you can edit or hide the adjustment later.

## Add an adjustment layer

1. Open your image and click the layer the adjustment should sit above in the **Layers** panel.
2. Choose **Layer › New Adjustment Layer**, then an adjustment such as **Curves…**, **Levels…**, **Vibrance…** or **Hue/Saturation…**.
3. Change the settings in the **Properties** panel, which shows the settings of the new layer.

The same list is behind the button at the bottom of the **Layers** panel, labelled **Create new fill or adjustment layer** when you hover over it.

The adjustments in the menu are **Brightness/Contrast**, **Levels**, **Curves**, **Exposure**, **Vibrance**, **Hue/Saturation**, **Color Balance**, **Black & White**, **Photo Filter**, **Channel Mixer**, **Color Lookup**, **Invert**, **Posterize**, **Threshold**, **Gradient Map**, **Selective Color**, **Color and Vibrance**, **Clarity and Dehaze** and **Grain**. The last three are also buttons in the **Adjustments** panel.

## Limit it to one area

1. Select the area first, for example with the **Elliptical Marquee Tool**. See [Select part of an image and mask it](select-and-mask.md).
2. Add the adjustment layer as above.
3. With the adjustment layer active, choose **Layer › Layer Mask › Reveal Selection**. The adjustment now shows only inside the selection.

## Change it later

Click the adjustment layer in the **Layers** panel and edit its settings in **Properties**. Every step you take is also listed in the **History** panel.

## Start from a preset

Every adjustment has a **Preset** row above its settings, in the **Properties** panel and in the **Image › Adjustments** dialogs. Pick a built-in preset or one of yours.

- **New…** saves the current settings under a name. **Rename…** and **Delete** change your presets and the built-in ones; **Reset Presets** brings the built-in ones back and keeps yours.
- **Load…** and **Save…** read and write Photoshop's preset files for Curves (`.acv`), Levels (`.alv`), Hue/Saturation (`.ahu`), Channel Mixer (`.cha`), Selective Color (`.asv`) and Black & White (`.blw`).

The **Adjustments** panel also has **Adjustment Presets** under its buttons, in groups such as **Portraits**, **Landscape** and **Cinematic**. Hold the pointer over one to preview it on the image, and click it to add its adjustment layers. To keep your own, select the adjustment layers, open the **Properties** panel menu and choose **Save Adjustment Preset…**; it then shows under **Your Presets**.

## Let Pigment set it: Auto and its options

- **Levels**, **Curves** and **Brightness/Contrast** have **Auto**.
- **Options…** under Levels and Curves (or Alt-click **Auto**) opens **Auto Color Correction Options**: the algorithm, **Snap Neutral Midtones**, how much of the shadows and highlights to clip, and the target colours. Tick **Save as defaults** to use them from now on, also for **Image › Auto Tone**, **Auto Contrast** and **Auto Color**.
- Double-click the black, gray or white eyedropper of Levels or Curves to choose the colour it sets.

## Adjust by dragging on the image

- In **Curves**, **Hue/Saturation** and **Black & White**, click the hand in the row under the settings, then drag on the image: up and down in Curves moves the curve at that tone, left and right in the others changes the colour under the pointer. In Hue/Saturation, hold Ctrl (Cmd on a Mac) to change the hue instead of the saturation.
- **Hue/Saturation** has **Eyedropper**, **Add to Sample** and **Subtract from Sample** to pick the colour range to change.
- **Exposure** has black, gray and white eyedroppers: click a point of the image that should be black, middle gray or white.
- **Curves** has **Show Clipping** (or hold Alt while you drag an end point) to show which pixels turn pure black or white, and **Curve Display Options…** with **Show Histogram**. The other display options are greyed in this version.

## More adjustments

- **Color and Vibrance** has Temperature, Tint, Vibrance and Saturation; **Clarity and Dehaze** adds local contrast or cuts haze; **Grain** adds film grain with Amount, Size and Roughness.
- **Image › Adjustments › HDR Toning…** has a **Method** menu: Local Adaptation, Equalize Histogram, Exposure and Gamma, or Highlight Compression.
- **Image › Adjustments › Match Color…** can **Save Statistics…** of one image and **Load Statistics…** later, so you can match a picture that is not open.
- **Image › Adjustments › Replace Color…** shows the colours it changes as a **Selection** or the **Image**.
- A **Solid Color** fill layer shows its colour in the **Properties** panel; click the swatch to change it.

## Apply an adjustment straight to the pixels

If you do not need to change it later, use **Image › Adjustments**, for example **Image › Adjustments › Curves…**. These change the pixels of the layer directly and are not kept as a separate layer.

## Read the colours in the Info panel

**Window › Info** shows the colour under the pointer in two readouts. To change what each one shows, open the panel
menu and choose a mode under **First Color Readout** or **Second Color Readout**: Actual Color (the document's own
channels), Proof Color (the numbers of **View › Proof Setup**'s profile), Grayscale, RGB Color, Web Color, HSB Color,
CMYK Color, Lab Color, Total Ink or Opacity. **Panel Options…** in the same menu sets both readouts, whether 16-bit
documents read 0–32768 or 0–65535, and a mode of its own for each Color Sampler. 32-bit documents show their values as
decimals, above 1.0000 for colours brighter than white.

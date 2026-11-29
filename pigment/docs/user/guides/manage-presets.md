---
title: Manage, share and bring back presets
description: Organise brushes, swatches, gradients, styles, patterns, contours, shapes, tool presets and adjustment presets in Pigment, share them in one file, load Photoshop tool presets and migrate Pigment 0.4's presets.
order: 45
verified: 0.6.0
---

Choose **Edit › Presets › Preset Manager…** to see, rename, delete, reorder, load and save every kind of preset in one place. **Edit › Presets › Export/Import Presets…** puts presets in one file to share or to move to another computer.

## Organise presets

1. Choose **Edit › Presets › Preset Manager…**.
2. Pick a **Preset Type**: brushes, swatches, gradients, styles, patterns, contours, custom shapes, tool presets or adjustment presets.
3. Click a preset to select it; Shift-click selects a range and Cmd-click (Ctrl-click on Windows and Linux) adds or removes one.
4. Use **Rename…** or **Delete**, or drag presets to change their order or move them into a group.
5. **Load…** adds presets from a file: Photoshop's brushes (`.abr`), swatches (`.aco`, `.ase`, `.act`), gradients (`.grd`), styles (`.asl`), patterns (`.pat`), contours (`.shc`), custom shapes (`.csh`), tool presets (`.tpl`) and adjustment presets, or Pigment's `.pcpresets`. **Save Set…** saves the selected presets.
6. The gear menu has **Reset** (the presets Pigment comes with) and **Replace** (load a file in place of the list), and the views.

Brushes and custom shapes are saved as `.pcpresets`, not as `.abr` or `.csh`.

## Share presets in one file

1. Choose **Edit › Presets › Export/Import Presets…**.
2. Tick the kinds to include.
3. Export writes a `.pcpresets` file; import reads one (or a Pigment 0.4 `.pigment-bundle`). Importing the same file twice adds nothing the second time; a preset whose name is taken but whose settings differ gets a number.

## Photoshop tool presets

The **Tool Presets** panel menu (**Window › Tool Presets**) has **Load…**, **Replace…** and **Save…** for Photoshop's `.tpl` files, and **Reset Tool Presets…**. You can also drop a `.tpl` file on the window. A tool preset Pigment saves keeps all its settings when Pigment opens it again; Photoshop reads its tool, brush tip, size, opacity and flow.

## Bring back your Pigment 0.4 presets

1. Choose **Edit › Presets › Migrate Presets**.
2. When Pigment finds Pigment 0.4's settings folder, it asks "Migrate presets from Pigment 0.4 at …?": choose **OK**. Otherwise pick the folder: Pigment 0.4's `presets` folder, or the settings folder that holds it.
3. The status bar says how many presets came over, and which could not and why.

A `.pigment-bundle` file that Pigment 0.4 exported comes in through **Edit › Presets › Export/Import Presets…**: choose import and pick the file.

Swatches, gradients, styles, patterns, contours, shapes, adjustment presets, brushes and tool presets come over. Presets that were built into Pigment 0.4 and never changed are left out, since Pigment has its own. Stroke styles, Shadows/Highlights presets and the Actions panel's sets have no place in Pigment and are listed as skipped. Presets without a group go into a group called "Pigment 0.4".

For the presets of one adjustment, see [Adjust colors without changing your pixels](adjust-colors-with-adjustment-layers.md#start-from-a-preset).

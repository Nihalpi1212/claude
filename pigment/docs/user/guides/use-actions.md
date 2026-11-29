---
title: Play the Default Actions and add conditions to an action
description: Play Photoshop's Default Actions in Pigment, bring the set back with Reset Actions, and make an action choose what to play with Insert Conditional.
order: 55
verified: 0.6.0
---

Open **Window › Actions** (Alt+F9). The panel starts with the **Default Actions** set; select an action and press play to run it on the open document.

## The Default Actions set

The set holds Photoshop's default actions: **Vignette (selection)**, **Frame Channel – 50 pixel**, **Wood Frame – 50 pixel**, **Cast Shadow (type)**, **Water Reflection (type)**, **Custom RGB to Grayscale**, **Molten Lead**, **Make Clip Path (selection)**, **Sepia Toning (layer)**, **Quadrant Colors**, **Gradient Map** and **Mixer Brush Cloning Paint Setup**. Those marked "(selection)", "(type)" or "(layer)" need a selection, a type layer or a layer first. Photoshop's **Save As Photoshop PDF** action is not in the set. Mixer Brush Cloning Paint Setup prepares the layer and the brush settings; pick the **Mixer Brush Tool** yourself.

If you deleted the set, or you used Pigment 0.5 before, choose **Reset Actions…** in the panel menu. It asks "Replace the current actions?": **Append** adds the set beside your actions, and replacing puts it in their place (that can be undone).

Photoshop action files you own (`.atn`) load with **Load Actions…** in the panel menu.

## Make an action choose: Insert Conditional

1. In the Actions panel, select the step after which the condition should go.
2. Choose **Insert Conditional…** in the panel menu (after **Insert Stop…**).
3. Pick the condition under **If Current**, for example **Document Is Landscape** or **Document Mode Is RGB**.
4. Pick the action to play when it is true (**Then Play Action**) and when it is false (**Else Play Action**), or **None**.
5. Choose **OK**.

To change a conditional step later, select it and choose **Record Again** in the panel menu.

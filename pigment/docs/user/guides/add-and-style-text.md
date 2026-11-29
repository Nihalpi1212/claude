---
title: Add and style text
description: Add point or paragraph text with the Horizontal Type Tool in Pigment, then give it a drop shadow or glow.
order: 40
verified: 0.6.0
---

Pick the **Horizontal Type Tool** (shortcut `T`), click on the canvas for a line of text or drag for a text box, and type. Text stays editable, so you can change the words and the style later.

## Add text

1. Choose the **Horizontal Type Tool** in the toolbox, or press `T`.
2. Click the canvas to start a line of text (point text), or drag a rectangle to start a block of text (paragraph text).
3. Type. The text is edited right on the canvas.
4. Set the font, size, leading, tracking, alignment and color with the character and paragraph controls. Each typing session is one **Edit Type** step in the **History** panel.

To switch between the two kinds later, use **Type › Convert to Paragraph Text** or **Type › Convert to Point Text**.

To type the size of a text box instead of dragging it, Alt-click (Option-click on a Mac) the canvas with the type tool: the **Paragraph Text Size** dialog asks for its width and height.

## Character settings

The **Character** panel (and the type section of **Properties**) has **Superscript** and **Subscript** buttons next to the other styles, and a **Language** menu. The language decides how words are hyphenated and which dictionary **Edit › Check Spelling…** uses; a language without a dictionary says "(no dictionary)".

The Character panel's menu has the styles, **Fractional Widths**, **System Layout** (lays the text out on whole pixels, as the system draws interface text), **No Break** (keeps the selected words on one line) and **Reset Character**.

## Paragraph settings

The **Paragraph** panel has **Hyphenate**, and **Bulleted List** and **Numbered List** with the marker, the first number and the level. Its panel menu has:

- **Roman Hanging Punctuation**: quotes, commas and hyphens at the ends of lines hang into the margin.
- **Justification…**: the word spacing, letter spacing and glyph scaling a justified line may use, **Auto Leading** and **Single Word Justification**.
- **Hyphenation…**: how long words must be, how many letters stay on each side, how many hyphens in a row, and the hyphenation zone.
- **Single-line Composer** and **Every-line Composer**: how lines are broken. Every-line looks at the whole paragraph for even spacing.
- **Reset Paragraph**.

Hyphenation, justification and the composers apply to text in a box (paragraph text).

Other languages than English are hyphenated and checked when their Hunspell dictionary (an `.aff` and a `.dic` file) is on your system or in the folder you choose in **Preferences › Type › Dictionaries Folder**.

## Copy and paste text

Copying text from one type layer and pasting it into another keeps its fonts, sizes, colours and paragraph settings. **Edit › Paste Special › Paste Without Formatting** pastes the words only, in the style where you paste them. Other applications always get plain text.

## Missing fonts

When you open a file whose fonts are not installed, **Type › Manage Missing Fonts…** opens: pick a font to use in place of each missing one and choose **Replace Fonts**. You can open it from the **Type** menu at any time. **Type › Font Preview Size** sets the size of the font samples in the font menu, or **None**.

## Edit the text later

Pick the **Horizontal Type Tool** and click the text on the canvas. Text from a PSD that was made in Photoshop stays editable too. If PSD text jumps when you start editing it, see [Text moves when I start editing a PSD text layer](../troubleshooting/text-moves-when-editing.md).

To start new text on top of an existing text layer instead of editing it, hold `Shift` while you click.

## Add a layer style

1. Click the text layer in the **Layers** panel.
2. Choose **Layer › Layer Style**, then an effect such as **Drop Shadow…**, **Outer Glow…**, **Stroke…** or **Bevel & Emboss…**. The **Layer Style** dialog opens.
3. Adjust the effect and confirm.

The other effects in the menu are **Inner Shadow…**, **Inner Glow…**, **Satin…**, **Color Overlay…**, **Gradient Overlay…** and **Pattern Overlay…**. **Layer › Layer Style** also has **Copy Layer Style** and **Paste Layer Style** to reuse a style on another layer, and **Hide All Effects**.

## Turn text into shapes or pixels

- **Type › Convert to Shape** makes vector shapes from the letters.
- **Type › Rasterize Type Layer** turns the text into pixels. After that you can no longer edit the words.

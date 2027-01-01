---
id: format-painter
title: Copy a shape's look with Format Painter
summary: Pick up the fill, line, effects and text format of one shape and paint them on other shapes, once or as many times as you click.
keywords: format painter, copy format, copy formatting, paint format, brush, same look, match, style, fill, line, effects, font, ctrl+shift+p
description: Copy the fill, line, effects and text format of one shape to others in DiaCraft with Format Painter, once or for as many shapes as you click.
---
Format Painter copies the look of one shape to other shapes: its fill, its line, its effects and the format of its text. The text itself, the size and the place of the shapes you paint stay as they are.

## Paint one shape {#once}

1. Select the shape whose look you want.
2. Choose [Format Painter](ctl:FormatPainter) in Home, Clipboard.
3. Click the shape you want to paint.

The shape takes the look, and Format Painter puts itself down: the next click selects as usual.

## Paint several shapes {#several}

- **One after another:** double-click [Format Painter](ctl:FormatPainter). It stays on, and each shape you click takes the look. Press [Esc](key:Escape), or choose [Pointer Tool](ctl:PointerTool) or another tool, to put it down.
- **All at once:** select the shape whose look you want first, then hold Shift and click the shapes to paint, and choose [Format Painter](ctl:FormatPainter). The first shape you selected gives its look to the others at once, and nothing stays on.

To put Format Painter down before you click a shape, press [Esc](key:Escape): the tool and the selection stay as they were.

## Copy the look of words {#words}

You can copy the look of some words to other words while you type in a shape.

1. Select the words whose look you want. With only a caret, the text before it gives the look.
2. Choose [Format Painter](ctl:FormatPainter). The text stays open.
3. Drag over the words to paint, or double-click or click a word.

The words take the font, size, color and style of the words you selected. Their alignment, bullets and margins stay as they are.

- Double-click [Format Painter](ctl:FormatPainter) to paint several words one after another.
- Press [Esc](key:Escape) to put Format Painter down. The text stays open.
- Click another shape to close the text and give that shape the look of the shape you typed in.

## What it copies {#what}

- **The fill:** its color, pattern and the pattern's ground, gradient and transparency. A pattern of your own is copied within its drawing.
- **The line:** its color, weight, dashes, line ends, rounded corners, caps and transparency.
- **The effects:** shadow, reflection, glow, soft edges, bevel and 3-D rotation. When the shape you copy from has no shadow, or none of another effect, the shape you paint loses that effect too.
- An effect that comes from the theme, for example from a Quick Style, is painted as a link to the theme. The shape you paint follows the theme as the first shape does, and when you pick another theme both change.
- A setting that you made yourself on the shape you paint, over an effect the theme gives, is given up for the theme's.
- A setting that you made yourself is copied as it is, and stays when the theme changes. The bottom bevel, the depth and the 3-D rotation have no theme setting, so they are always copied as they are.
- **The hand-drawn look,** when the shape you copy from draws one. The shape you paint is then drawn by hand too, and stays so when the hand-drawn switch of the drawing or the theme changes. It gets a new wobble each time you paint it, so the lines of the two shapes are not wobbled in exactly the same way.
- How much the lines wobble follows the first shape: a setting that comes from the theme or from the drawing keeps following it.
- **The text format:** the font, size, bold, italic, underline and strikethrough (single or double), and color, and the alignment across and up and down.

## Undo and groups {#undo}

Each paint is one step of Undo, named Paste Format, however many parts of the look it copies.

A click on a shape inside a group paints the whole group, as the other format commands do. A shape inside a group cannot be the one you copy from: select the group instead. A click on the bare page paints nothing.

[Format Painter](ctl:FormatPainter) is grayed while nothing is selected and no text is open. While it is on you can always put it down.

To choose the look that the next shapes you draw take, see [Format the next shapes you draw](topic:next-shape-formatting).

---
id: hand-drawn
title: Draw a whole drawing as if by hand
summary: Switch the hand-drawn sketch look and the handwritten labels of a drawing on or off, each with one command and one undo step.
keywords: hand-drawn, hand drawn, sketch, sketched, rough, pencil, whiteboard, wobbly, look, style, design, handwriting, handwritten, labels
site: no
---
DiaCraft can draw lines and fills as if by hand. The switch acts on the whole drawing: every page, and the shapes you add later. The look is DiaCraft's own.

## With the button {#button}

On the Design tab, after Variants, the group Hand-Drawn has one button, [Hand-Drawn](ctl:HandDrawn). The group and the button are DiaCraft's own.

- Press the button to draw the whole drawing by hand. It shows as pressed while the drawing is drawn that way; press it again to draw the drawing plain. Each press is one undo step.
- The arrow under it opens a menu. [Sketch All Pages](ctl:SketchAllPages) and [No Sketch](ctl:SketchNone) set the look, and the one that holds is marked.
- [Add Paper](ctl:SketchAddPaper) puts [Sketch Paper](topic:page-backgrounds-and-borders#sketch-paper) behind the page you see. On a page that has it, the row reads Remove Paper and takes it off. The paper works with the sketch on or off.

The switch acts on the whole drawing and has no setting for one page. For the sketch of single shapes, see [Shape effects](topic:shape-effects#sketch).

## With a command

A program that drives DiaCraft, by the command line, the control channel or the MCP server, can do the same, and can give the sketch its values.

[Hand-Drawn](cmd:document.sketch) takes `on`, `true` or `false`. It is one undo step.

With `true` it can also take these values:

- `amount`, from 0 to 25: the curve of the sketch.
- `line` and `fill`, from 0 to 100: how far the line and the fill wander.
- `weight`, from 0 to 50 points: what a sketched line adds to its weight.

## What keeps its own setting

The command changes the styles of the drawing, not its shapes. A shape whose sketch is set on the shape itself, or on its master, keeps it, and the status bar says how many shapes do.

The shapes of a page background are drawn by hand too. The sheet that fills the page stays straight, so it still covers the page to its edges, and [Sketch Paper](topic:page-backgrounds-and-borders) keeps its own look. In a drawing of an earlier version, apply the design again to have its background drawn by hand too.

## Write the labels by hand {#handwritten-labels}

[Handwritten Labels](cmd:page.handwriting) draws the words of a page in a handwriting face that comes with DiaCraft. It takes `on`, `true` or `false`, and is one undo step.

- `scope` is `page`, for one page, or `all`, for the whole drawing and the pages you add later.
- `page` is the id of the page. Without it, the command takes the first page that is not a background.

The font and the size of your text stay as they are in the drawing, so the old look comes back when you turn the switch off. A label smaller than 10 points is drawn at 10 points, because this face is hard to read when it is smaller. A label can break its lines in other places.

Letters that the handwriting face does not have, such as Greek or Hebrew ones, keep their own font. So do symbol fonts, and words on the sheet that fills a page background or on Sketch Paper.

The browser version fetches the face the first time a drawing needs it, and each label keeps its own font until it has come. If it cannot be loaded, the status bar says so and the labels keep their own font.

A print, an export or a copied picture of handwritten words waits for the face. A card says what waits, and **Cancel** gives it up. If the face cannot be loaded, the card offers **Try Again** and **Use Stand-in Typeface**, which makes it without the handwriting face.

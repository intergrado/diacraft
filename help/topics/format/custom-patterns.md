---
id: custom-patterns
title: Fill and line patterns from stencils
summary: Fill a shape with a tile, draw a line with a line pattern or a line end of a stencil or of your own, and how patterns print and save.
keywords: pattern, fill pattern, hatch, tile, bricks, line pattern, line end, custom pattern, new pattern, own pattern, texture, material, dash, stencil
site: no
---
Some stencils hold patterns instead of shapes. A fill pattern is a tile that fills a shape. A line pattern is a short piece of line that repeats along a line. While such a stencil is open, its patterns are listed at the end of the pattern lists of the Format Shape pane.

The drawing's own patterns stand in the same lists, after those of the stencils. See [Make your own patterns](topic:own-patterns).

## Fill a shape with a pattern {#fill}

1. Open the stencil that holds the pattern, from More Shapes in the Shapes window. A pattern of the drawing needs no stencil.
2. Select the shapes to fill.
3. Open the Format Shape pane and choose **Pattern fill**.
4. Under the numbered patterns, choose a tile. Each tile shows the pattern.

The pattern's tile is drawn with its own colors, and the shape's fill transparency fades it. What lies between the parts of the tile is not painted, so the page or the shapes behind show through.

A tile is copied into the drawing the first time you use it, and every shape that uses it shares that copy. The pattern is one undo step.

## How a fill pattern covers the shape {#cover}

Each pattern says how it covers a shape:

- **Repeated**: copies of the tile are laid side by side from the shape's lower-left corner. They move and turn with the shape.
- **Centered**: one copy sits in the middle of the shape.
- **Stretched**: one copy is stretched to fill the shape.

A pattern that **scales with the drawing** is measured in the drawing's own units, so on a plan at 1:50 a brick is a brick's size at 1:50. Any other pattern keeps its size on paper whatever the drawing's scale. Either way the tile is cut to the shape's outline.

## Draw a line with a line pattern {#line}

1. Select the line or the shape whose outline you want to change.
2. In the Format Shape pane, open **Dash type**. On the Home tab, [Dashes](ctl:LinePatternGallery) has the same patterns.
3. Choose a line pattern from the end of the list.

Line ends stand at the end of **Begin Arrow type** and **End Arrow type** in the pane, and of [Begin Arrow](ctl:BeginArrowMenu) and [End Arrow](ctl:EndArrowMenu) on the Home tab.

A whole number of copies is spread evenly along the line, from one end to the other. Each pattern says how its copies lie:

- **Bent**: the copies follow the line round curves, as dashes and waves do. At a corner they leave a small gap.
- **Placed**: each copy is turned to the way the line runs there and keeps its shape.
- **Stretched**: one copy covers the whole line.
- **On top**: the line stays as it is, and the marks lie on it. The signal lines of the Instruments stencil draw most of their marks so.

A pattern that **scales with the drawing** keeps its size whatever the line's weight. Any other is sized to the line: a thicker line has larger marks, farther apart.

What the pattern draws in black takes the line's color and transparency, so a color you choose afterwards colors the marks. Its other colors stay, so a white circle stays white inside. To put a plain line back, choose **Solid** in **Dash type**.

## When a pattern is drawn plain {#plain}

DiaCraft draws a fill in its foreground color, or a line solid, and says so in the list of what a picture left out, when:

- the drawing names a pattern that is not in it; or
- the pattern is too complex, or its tile so small that it would need more than 10,000 copies in the part of the shape you see.

Zooming in on a very large shape can show the tiles that the whole page draws plain.

## Print, export and save {#save}

- Printing, PNG, SVG and PDF draw the same tiles as the window. SVG and PDF keep them as shapes, cut to the outline, and not as pictures.
- DiaCraft's own format and VSDX files keep the patterns, and the drawing shows them again when it is opened.
- In an OpenDocument drawing (`.odg`) a fill pattern is written as a picture of the tile that other programs show, and DiaCraft reads its own pattern back. A line pattern is written there as a solid line, and the save says so; DiaCraft keeps the pattern in its own data and shows it again.
- In a `.drawio` file a line pattern of dashes is written as dashes, and any other line pattern as a solid line.

To stop using a fill pattern, choose **Solid fill** or another pattern. A fill color alone leaves the pattern in place. To stop using a line pattern, choose another row of **Dash type**. The pattern's tile stays in the drawing until no shape uses it and you delete it.

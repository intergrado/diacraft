---
id: use-the-grid
title: Use the drawing grid and the rulers
summary: Show or hide the grid, read its lines, snap shapes to it at any zoom, and set the grid's spacing and the rulers in the Ruler & Grid dialog.
keywords: grid, gridlines, grid lines, snap to grid, spacing, subdivisions, zoom, fine, normal, coarse, fixed, origin, units, ruler and grid, ruler, rulers, tick marks, ruler zero, zero point, minimum spacing
site: no
---
The grid is a set of thin gray lines over the page that help you place shapes. It is drawn under the shapes, on the page only. It is not part of the drawing: exported pictures show no grid and no rulers.

## Show or hide the grid {#show}

On the View tab, turn [Grid](ctl:ShowGrid) on or off. The choice is kept with the drawing, so the drawing opens with the grid as you left it.

## From the drawing area {#grid-menu}

Right-click a blank part of the drawing area and open **Grid**.

- [Show Grid](ctl:CanvasShowGrid) turns the lines on or off without changing snapping.
- [Snap to Grid](ctl:CanvasSnapToGrid) turns grid snapping on or off. The main [Snap](ctl:SnapToggle) switch must also be on for shapes to snap.
- [Grid Settings...](ctl:CanvasGridSettings) opens [Ruler & Grid](#ruler-grid) for the page on view.

## Read the lines {#lines}

The darkest lines are the major lines. Lighter lines divide the space between two major lines, in up to three lighter grays:

- the line half way between two major lines is the darkest of them;
- then the lines that divide the space into fifths, or quarters on a page in fractions of an inch or in feet and inches;
- then the rest.

Every line is one pixel of the screen wide, whatever your display's scaling. The grays are the same in the light and the dark theme.

The lines are counted in the page's own units:

- **Decimal inches:** tenths, fifths or halves of an inch.
- **Millimeters or centimeters:** steps such as 1, 2, 2.5, 5 and 10.
- **Fractions of an inch,** as in a new US drawing: halves, quarters, eighths and finer halves.
- **Feet and inches:** 6, 3 and 1 inch, and halves of an inch.
- **A scaled drawing:** the units of the drawing. A page drawn at 1 inch to 1 foot in decimal feet shows tenths and halves of a foot.

The rulers count in the same units. On a page in fractions of an inch, or in feet and inches, their ticks are halves of an inch, quarters, eighths and finer. On a page in decimal inches or in metric units they count in tenths, fifths and halves.

A finer tick appears only where the ticks stand sharp on the screen's pixels. So the ticks do not change at every zoom step.

Numbers stand at whole units that are at least 30 pixels apart: every inch on an inch page, every 10 mm on a metric page at 100%. A part of a unit has numbers only where it is long on the screen, so an inch page numbers every half inch from 400% on.

On a page in feet and inches, numbers at whole feet read like `2'`, and numbers at inches like `1' 3"`.

A number never touches the next: zoomed out, fewer are written.

A tick at a number is the longest. Between numbers, a tick is longer the coarser the step it stands on.

While you move or resize shapes, or drag a master over the page, three dotted lines on each ruler mark what moves, so you can place it by the numbers. They stand at its left edge, middle and right edge, and at its bottom, middle and top.

## The grid changes as you zoom {#zoom}

Zoom in and finer lines appear; zoom out and they go, so the lines never crowd together. The change happens at once, from one zoom step to the next. On a display set to a larger scaling, such as 125%, the next finer lines appear at a slightly lower zoom.

The page's grid settings decide how close the lines may come. A fine grid shows the most lines, a normal one fewer and a coarse one the fewest. A fixed grid keeps the same spacing at every zoom. When you zoom far out, it draws only some of its lines, so that they stay apart.

## Snap shapes to the grid {#snap}

With [Snap](ctl:SnapToggle) and [Snap to Grid](ctl:SnapToGrid) on, a shape you drag or draw comes to the nearest line of the grid that you see. The lightest lines count as well as the major ones. Hold Alt while you drag to place a shape without snapping.

An arrow key moves the selected shape until a side or its middle meets a ruler tick or a grid line. **Ruler subdivisions** and **Grid** under **Snap to** say which count. A guide stops it too; other shapes and the margins do not. With neither, it moves one tick.

Each press is one move and one step to undo, however quickly you press. While Scroll Lock is on, the arrow keys [scroll the page](topic:zoom-and-pan#scroll) instead.

Because the grid follows the zoom, the lines a shape snaps to change with it. Zoom in to place shapes more finely, and zoom out to place them on larger steps.

## Move a ruler's zero {#zero}

To measure from somewhere other than the lower left corner of the page, move the rulers' zero. Hold Ctrl, or Command on a Mac, while you press on a ruler, and drag to where the zero should be:

- From the top ruler, you move the zero the top ruler counts from.
- From the left ruler, you move the zero of the left ruler.
- From the corner where the two rulers meet, you move both at once.

A dashed line shows where the zero will go, with its distance from the old zero. Let go over the drawing to set it. Press [Esc](key:Escape), or let go over a ruler or outside the drawing, to leave the zero where it was.

The zero goes where the pointer is when you let go; it does not snap. Without Ctrl, a drag from a ruler makes a [guide](topic:show-and-hide#guides) as usual.

Double-click the corner to put both zeros back at the lower left of the page. Each move is one step that Undo takes back.

The grid's origin moves with the zero, unless you set the origin apart from the zero in the Ruler & Grid dialog.

## The Ruler & Grid dialog {#ruler-grid}

The Ruler & Grid dialog sets how the rulers and the grid of a page look. The settings belong to the page and are saved with the drawing. They never move a shape.

1. On the View tab, choose the small arrow at the corner of the Show group, [Ruler & Grid](ctl:RulerAndGridDialog). You can also choose **Grid**, **Grid Settings...** on the right-click menu of the drawing area.
2. Change what you need. Each setting has a Horizontal and a Vertical column, so the two directions can differ.
3. Choose **OK**.

| Setting | What it does |
|---|---|
| Subdivisions | How close the tick marks of a ruler come: Fine the closest, then Normal, then Coarse. |
| Ruler zero | Where a ruler reads 0, from the page's left edge, or up from its bottom edge. |
| Grid spacing | Fine, Normal and Coarse change the lines as you zoom. Fixed keeps them the same distance apart at every zoom. |
| Minimum spacing | The smallest gap between two lines. For a fixed grid it is the gap itself, and it must be more than 0. |
| Grid origin | Where the grid starts, from the page's left edge, or up from its bottom edge. |

A blank drawing starts with Fine grids, Fine rulers and every length at 0. Some templates start with a fixed grid.

Lengths are shown in the page's units: type a number alone to use them, or add a unit such as in, mm or cm. When you change the ruler zero and leave the grid origin as it is, the origin goes with the zero, unless it was set apart from it.

**OK** changes only the settings you changed, in one step that Undo takes back. The grid and the rulers are drawn again at once. A value the dialog cannot use, such as a negative spacing or a fixed grid with no spacing, is explained in the dialog, which stays open. **Cancel**, or [Esc](key:Escape), changes nothing.

A program sets the same values with [page.ruler_grid](cmd:page.ruler_grid), and reads them with [page.ruler_grid_settings](cmd:page.ruler_grid_settings).

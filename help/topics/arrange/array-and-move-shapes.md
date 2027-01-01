---
id: array-and-move-shapes
title: Array shapes and move them by distance
summary: Repeat shapes in rows and columns with Array Shapes, or move them, or a copy of them, by a distance with Move Shapes.
keywords: array, array shapes, repeat, grid of shapes, rows and columns, spacing, move shapes, move by distance, distance, angle, offset, duplicate, copy, add-ons, extras
description: Repeat shapes in rows and columns, or move them or a copy of them by a distance and an angle, with Array Shapes and Move Shapes in DiaCraft.
---
Array Shapes repeats the shapes you selected in rows and columns. Move Shapes moves them, or a copy of them, by a distance you type. Each is one step of Undo.

Both commands stand at the end of [Position](ctl:PositionMenu) on the Home tab, and again under [Add-Ons](ctl:AddOnsMenu), [Extras](ctl:AddOnsExtras), on the View tab.

## Repeat shapes in rows and columns {#array}

1. Select the shapes to repeat.
2. Choose [Array Shapes...](ctl:ArrayShapes).
3. Set the number of rows and columns and the spacing of each, and press OK.

The shapes you selected stay, as the first place of the first row. Every other place gets a copy of all of them, as Duplicate makes it: connectors between selected shapes are copied with them, glued as before. The copies are drawn in front, row by row. Afterwards only the copies are selected, not the shapes you started from.

### The Array Shapes dialog {#array-dialog}

| Box | What it does |
|---|---|
| Spacing | The distance of a row or column, in the drawing's units. A positive number goes right and up, a negative one left and down. |
| Number | How many rows or columns there are, the first one included. |
| Between shape centers | The spacing runs from one center to the next. |
| Between shape edges | The spacing is the gap between the box around the selected shapes and the next one. |
| Match primary shape's rotation | Rows and columns follow the axes of the shape you selected first, not the page. |

The dialog opens with Between shape centers, 2 rows and 3 columns. The rows are spaced by the height of the box around the selected shapes, and the columns by its width, in the page's unit. Each time you open it, it reads the size of the selection again.

With nothing selected, it offers rows 3 in apart and columns 2 in apart, or the same lengths in millimeters on a metric page. **OK** and **Apply** then say **Select at least one shape first.**

- **Apply** makes the array and leaves the dialog open.
- **OK** makes the array and closes. After an Apply with nothing changed, it only closes.
- **Cancel** closes and takes nothing back. Undo does.

An Apply selects the copies, so a second Apply with other values arrays those copies, not the shapes you started from.

## Move shapes by a distance {#move}

Choose [Move Shapes...](ctl:MoveShapes). Under **Direction**, choose one of two ways to say where:

- **Horizontal/Vertical** takes a distance across and a distance up. Negative numbers go left and down.
- **Distance/Angle** takes a distance and an angle in degrees, counted counterclockwise from the right.

### The Move Shapes dialog {#move-dialog}

The distances count from where the shapes are, not from the corner of the page. Tick **Duplicate** to move a copy and leave the originals. The originals stay selected, not the copy.

The dialog opens with the width of the box around the selected shapes across, and its height up. For a shape 2 in wide and 0.75 in high, that is also 2.136 in at 20.55605 degrees. Each time you open it, it reads the selection again. It opens on the Direction you chose last.

With nothing selected, it offers 2 in across and 3 in up, or the same lengths in millimeters on a metric page. **OK** and **Apply** then say **Select at least one shape first.**

- **Apply** makes the move and leaves the dialog open.
- **OK** makes the move and closes. After an Apply with nothing changed, it only closes.
- **Cancel** closes and takes nothing back. Undo does.

The shapes go as a drag would take them: a shape locked against moving stays on its locked axis, and glued connectors follow. Nothing snaps.

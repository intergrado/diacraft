---
id: snap-and-glue
title: Set what shapes snap and glue to
summary: The Snap & Glue dialog: turn snapping and gluing on or off, choose what shapes snap to and what connectors glue to, and set how strongly each pulls.
keywords: snap, glue, snap & glue, snap and glue, snap to grid, guides, connection points, vertices, shape outlines, alignment box, extensions, extension lines, tangent, isometric angles, intersections, snap strength, pixels, alt+f9, dialog
description: The Snap & Glue dialog of DiaCraft: turn snapping and gluing on or off, choose what a shape snaps to and a connector glues to, and set each pull's strength.
---
As you drag a shape, it snaps: it jumps to a nearby guide, a grid line, or a handle or outline of another shape, so that shapes line up. As you drag a connector's end onto a shape, it glues: the end stays on the shape when the shape moves. The Snap & Glue dialog says what does each.

## Open the dialog {#open}

Choose the launcher of the Visual Aids group on the View tab, [Snap & Glue](ctl:SnapAndGlueDialog). The dialog opens on its General tab with the drawing's settings.

The dialog changes nothing until you choose **OK**, which applies what you changed. **Cancel** or [Esc](key:Escape) closes it with no change.

The settings are the drawing's own, except Drawing aids and the snap strengths of the Advanced tab, which are kept with your settings. The drawing's settings are saved with the drawing, and a change marks it as changed, but it is not a step of the undo list.

## General {#general}

Four boxes stand under **Currently active**:

- **Snap** turns snapping on or off for the whole drawing.
- **Glue** turns gluing on or off.
- **Dynamic grid** shows lines that help you line shapes up and space them evenly. It is the drawing's, as the box on the View tab is.
- **Drawing aids** pulls a line or a shape you draw onto level, upright or a diagonal: see [Draw shapes with the drawing tools](topic:draw-shapes#aids). It is yours and not the drawing's, so every drawing opens with your choice.

While **Snap** is clear, Dynamic grid, Drawing aids and everything under Snap to are gray and keep their ticks. While **Glue** is clear, everything under Glue to is gray and keeps its ticks.

Two columns follow:

- **Snap to** lists what a shape snaps to: Ruler subdivisions, Grid, Guides, Selection handles, Vertices, Connection points, Shape outlines, Alignment box, Shape extensions and Intersections.
- **Glue to** lists what a connector's end glues to: Guides, Shape handles, Shape vertices, Connection points and Shape geometry.

Tick the boxes you want and clear the others. **Shape extensions** turns on the lines of the Advanced tab.

With **Shape geometry** ticked, a connector's end or a line's end that you let go on the edge of a shape stays there. DiaCraft adds a connection point for it, and the point goes when nothing is glued to it any more.

**Shape vertices** does the same on a corner of a shape, and **Shape handles** on the middle handle of a side. The three boxes are clear at first.

**Shape geometry** also holds an end that you let go on a line or a connector, except at the ends and bends of that line.

While **Shape vertices** is clear, a connector's end on a corner takes the whole shape: it moves to the side that suits the connector best.

**Shape outlines** also pulls the end of a line that you draw with the Line tool, or drag later, onto another line or a connector. With **Shape geometry** clear under **Glue to**, the end is not glued: when you move the other line, it does not follow.

**Vertices** pulls every end that you draw or drag, also that of a connector, onto the end or a bend of another line. The end is not glued there, and a guide at that place does not hold it.

**Vertices**, **Connection points** and **Intersections** pull the end of a line and the point of a drawing tool. A shape that you drag passes them. An arrow key stops only at guides, grid lines and ruler ticks, which the sides and the middle of a shape meet.

**The tip at the pointer.** While you drag and a point comes near something it can take, a small tip names it. It says **Glue** where letting go glues, such as **Glue to Connection Point**, and **Snap** where the point only takes the place, such as **Snap to Vertex**.

The tip goes when the point moves away. **Show other ScreenTips** of Options, Advanced turns it off.

The **Snap** box of the Visual Aids group and the **Snap on** or **Snap off** mark of the status bar turn the same switch. See [Use the drawing grid and the rulers](topic:use-the-grid) for the grid itself.

## Advanced {#advanced}

**Shape extension lines** lists the dotted lines a drawing tool can follow out of a shape on the page. Examples are Center axes, Linear extension and Tangents inside curves. The next section shows how to draw along one.

**Isometric angles (deg)** takes the angles of the isometric lines once **Isometric angle lines** is ticked. Type up to 10 numbers from -360 to 360, separated by commas, such as `30, 90, 150`. An angle turns counterclockwise from level. **OK** names an entry that is no such number.

**Snap strength** has six rows: Rulers, Grid, Guides, Points, Geometry and Extensions. Each has a slider from **Weak** to **Strong** and a box of **Pixels**. They set how far, in pixels of the screen, that kind of target pulls a shape.

These six numbers are yours and not the drawing's. They hold in every drawing, in those that are open too, and at the next start. **OK** keeps them with your settings. The other choices of this tab belong to the drawing.

A low number makes that kind pull only when the shape is close; a high number makes it pull from farther away. The slider and the box move together. The box takes a whole number from 0 to 999, three digits at most; past the slider's end, the slider stays at Strong.

Extensions also sets how far the alignment lines of the dynamic grid pull. A box that does not hold a whole number from 0 to 999 is marked, and **OK** says which row to correct.

**Which kind wins.** When several kinds pull at once, the order is fixed. A kind that is in reach wins over every kind after it, even a nearer one. A slider changes only how far its kind reaches.

- **A shape that you drag** goes to a guide first, then to the handles and outlines of other shapes, then to alignment lines, the grid and the rulers. Beside an upright guide, a handle in reach still sets how high the shape stands, and beside a level guide its place across.
- **The end of a line and the point of a drawing tool** go to connection points, vertices, handles, crossings and outlines first. Guides, alignment lines, the grid and the rulers come after.

## Draw along an extension line {#extension-lines}

1. On the General tab, tick **Shape extensions**. On the Advanced tab, tick the lines you want. Center axes and Linear extension are ticked at first.
2. Choose a [drawing tool](topic:draw-shapes), such as Line or Arc.
3. Move the pointer near a side or a curve of a shape. Short dotted lines show where it can go on.
4. Move along one of them. The line runs to the pointer, and the point you draw lands on it.

The lines of the last three sides you went near stay, so you can draw to the place where two of them cross. With **Intersections** ticked, a line also stops where it crosses another shape.

A line you draw turns red while its end is on the tangent of a curve. Hold Alt to draw without any snapping. The end of a line that you drag with the Pointer Tool follows the same lines.

The lines run from the end of a side that is nearer to the pointer. Segment end points, Segment midpoints and Ellipse center points are places and not lines: the point you draw jumps to them.

## From a program {#program}

A program reads the settings with [Snap & Glue Settings](cmd:snap.settings) and changes them with the same command the dialog's **OK** sends, which opens no dialog. It turns Drawing aids with [Drawing Aids](cmd:window.drawingAids).

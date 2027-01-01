---
id: shape-operations
title: Combine and cut shapes with the shape operations
summary: Unite, combine, fragment, intersect, subtract, join and trim shapes, offset and smooth their paths, and fit a shape's box to what it draws.
keywords: operations, shape operations, update alignment box, union, unite, merge, combine, fragment, intersect, subtract, cut out, hole, join, trim, offset, outline, fit curve, smooth, simplify, boolean
description: Build new shapes from the outlines of others in DiaCraft: unite, combine, fragment, intersect, subtract, join and trim, offset a path, or smooth it.
---
The shape operations make new shapes out of the outlines of the shapes you select. They are under [Operations](ctl:DrawShapeOperations) on the Draw tab, and in the Shape Design group of the Developer tab.

## Before you start {#before}

- **The first shape you select counts.** A new shape takes the text and the format of the first shape, and Subtract cuts the others out of it. Click it first, then hold Shift and click the others.
- The shapes must all be on the page, or all inside the same group.
- One shape is enough. It gives way to a plain shape, without master or Shape Data.
- A group takes part with all its shapes, but not in Fit Curve.
- Guides, containers, lists, embedded objects and locked layers cannot take part. Only Union and Subtract take connectors.
- A picture counts as its box. DiaCraft asks, then removes it. Offset keeps it.
- Each operation is one Undo step, and selects its last shape.

When an operation cannot be done, the status bar says why and nothing changes.

## Operations on areas {#areas}

- [Union](ctl:ShapesObjectUnion) makes one shape of the outline round all the shapes, and deletes them. Lines and connectors among them go.
- [Combine](ctl:ShapesObjectCombine) makes one shape of all their outlines. Where the shapes overlap there is a hole.
- [Fragment](ctl:ShapesObjectFragment) cuts the shapes into a new shape for each area their outlines make. Lines cut the areas they cross. The pieces have no text.
- [Intersect](ctl:ShapesObjectIntersect) keeps only the area every shape covers, and deletes the rest.
- [Subtract](ctl:ShapesObjectSubtract) cuts the other shapes out of the first one and keeps its words and format. The shapes are deleted. Lines and connectors after the first cut nothing and just go.

## Operations on lines {#lines}

- [Join](ctl:ShapesObjectJoin) makes one shape of lines whose ends meet: each chain of joined lines is one path of the new shape.
  - When a path stays open, nothing is filled.
- [Trim](ctl:ShapesObjectTrim) cuts lines and outlines into a new shape for each piece, so that you can delete the pieces you do not want. It cuts them where they cross, touch or meet themselves, and where the ends of others lie on them.
  - Where two lines run along each other, each keeps its own copy of the shared stretch.
  - A closed outline that is cut anywhere is also cut where it begins.
  - A piece that is straight or one arc has two ends, which you can drag and glue.

## Offset {#offset}

[Offset](ctl:ShapesObjectOffset) draws new lines a distance away from the outlines of the shapes selected: one outside and one inside a closed outline, one on each side of a line. The shapes you selected stay, and the new lines have their line format and no fill.

1. Choose Offset. The **Offset** dialog opens.
2. Type the **Distance**, in the units of the page. The box holds your last distance, or 0, selected.
3. Choose **OK**.

An inside line that would vanish, because the distance is more than half the shape is wide, is not made. A line that crosses itself has no two sides, and is refused.

## Fit Curve {#fit-curve}

[Fit Curve](ctl:FitCurveDialog) redraws the paths of the shapes selected with fewer, smoother pieces, for example a pencil stroke. Each shape stays the same shape, with its text and data.

1. Choose Fit Curve. The **Fit Curve** dialog opens.
2. Type the **Tolerance**: how far the new path may be from the old one, in the units of the page. A larger tolerance gives fewer pieces.
3. Tick **Periodic splines** to let a closed path be smooth where it closes. Tick **Circular arcs** to draw what is round as arcs, and **Break at abrupt changes** to keep sharp corners.
4. Choose **OK**.

A tolerance of 0 changes nothing. Fit Curve is on the Draw tab only.

In both dialogs nothing changes until **OK**. When the operation is refused, the dialog says why and stays open. **Cancel** or [Esc](key:Escape) closes it.

## Update Alignment Box {#alignment-box}

[Update Alignment Box](ctl:ShapesObjectUpdateAlignmentBox) makes the box of each shape the box of what it draws. Use it after you change a shape's points, or when a shape draws past its box. Nothing you see moves. Only the box, its handles and the pin change.

1. Select one or more shapes. A group takes the box of its members and of its own lines.
2. Choose **Update Alignment Box**, the last row of Operations. The shapes stay selected.

Some shapes are left as they are, and the status bar says why:

- a shape whose size is locked against this (`LockCalcWH`);
- a line or a connector, whose box runs between its ends;
- a guide or a picture;
- a shape whose formulas would move a point.

A shape whose `UpdateAlignBox` cell is 1 is fitted again when you let go of one of its control handles. The `NoAlignBox` cell hides the box line of a selected shape, and `NoObjHandles` hides its handles.

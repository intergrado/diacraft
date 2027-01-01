---
id: draw-shapes
title: Draw shapes with the drawing tools
summary: Draw rectangles, ellipses, lines, arcs, freeform curves and pencil strokes, reshape a drawn shape by its points, and use the Drawing Tools button.
keywords: draw, drawing tools, rectangle, ellipse, circle, square, line, arc, freeform, curve, pencil, path, close, segment, split button, last tool, edit points, vertex, vertices, reshape, control point, connector
site: no
---
The drawing tools draw shapes of your own: a rectangle, an ellipse, a line, an arc, a smooth freeform curve or a pencil stroke. Each one you draw is one step that Undo takes back, and the new shape is selected.

## Choose a drawing tool {#tools}

The six tools are on the Home tab, in the Tools group, under [Drawing Tools](ctl:DrawingToolsMenu). With the Developer tab on, the same button is in its Shape Design group.

- [Rectangle](ctl:RectangleTool) ([Ctrl+8](key:Cmd+8))
- [Ellipse](ctl:EllipseTool) ([Ctrl+9](key:Cmd+9))
- [Line](ctl:LineTool) ([Ctrl+6](key:Cmd+6))
- [Freeform](ctl:FreeformTool) ([Ctrl+5](key:Cmd+5))
- [Arc](ctl:ArcTool) ([Ctrl+7](key:Cmd+7))
- [Pencil](ctl:PencilTool) ([Ctrl+4](key:Cmd+4))

A tool stays on after you draw, so you can draw several shapes in a row. Choose the [Pointer Tool](ctl:PointerTool) ([Ctrl+1](key:Cmd+1)) or press [Esc](key:Escape) to go back to selecting shapes.

## The Drawing Tools button keeps your last tool {#button}

Drawing Tools is a split button with two parts:

1. The main part, with the icon and the name of a tool, turns that tool on with one click.
2. The arrow beside it opens the menu of the six tools.

The main part shows the drawing tool you chose last: from the menu, by its key or with the main part itself. In a new window it is Rectangle. Choose Ellipse from the menu once, and one click on the main part turns it on again.

The tool the button keeps belongs to the window, not to the drawing. Choosing a tool adds no step to Undo, and a new drawing opened in the same window keeps it. The Home tab's button and the Developer tab's button keep the same tool.

## Draw a shape {#draw}

1. Choose a tool.
2. Press on the page where the shape begins, drag, and let go where it ends.

- The Rectangle, Ellipse, Line and Arc tools draw between the place you pressed and the place you let go. Hold Shift for a square, a circle, or a line at a step of 45 degrees, wherever you let go. The Pencil with Shift draws such a line too; the Arc and the Freeform ignore it.
- An arc is a quarter of an ellipse from where you pressed to where you let go, so a level or upright drag draws it straight.
- An arc keeps its shape when you resize it: a shape made twice as wide holds a curve twice as wide.
- The Freeform tool turns the whole stroke into one smooth curve.
- The Pencil turns each stroke into one line or one arc. A stroke that follows a bow becomes an arc; a flat one, a corner or a wave, a straight line. A loop makes no shape.
- A rectangle or an ellipse you draw has no connection points, so a connector joined to it is glued to the whole shape: see [Connect shapes](topic:connect-shapes).

While you drag, the outline shows what will be drawn. Press Esc during the drag to drop it.

A click that does not move draws nothing. It selects the shape under it, or on empty paper clears the selection.

## Drawing aids pull onto a direction {#aids}

With **Drawing aids** ticked in [Snap & Glue](ctl:SnapAndGlueDialog), which it is at first, a line or an arc that you end near level, upright or a diagonal goes exactly onto it.

The same holds when you later drag an end of a straight line or a straight connector with the Pointer tool.

A rectangle or an ellipse that you end near a diagonal of its start comes out as an exact square or circle. A dotted line shows the direction past the end.

The pull reaches 12 pixels to each side of the direction, at any zoom. The start still snaps to the grid, and the end is then on the direction and not on the grid.

An end that glues, or that meets a point, the edge of a shape or an extension line, stays there. An end on a guide goes where the direction crosses the guide. Hold Alt, or clear the box, to draw just where you point.

To draw in line with a shape, along the tangent of a curve or at a fixed angle, turn on extension lines: see [Draw along an extension line](topic:snap-and-glue#extension-lines).

## Lines, arcs and curves have two ends {#ends}

A line, an arc, a freeform curve and a pencil stroke of one segment have a start and an end instead of a box. A rectangle, an ellipse, a closed path and a path of two or more segments have a box with resize handles.

- Select a line with the [Pointer Tool](ctl:PointerTool) and drag the handle at either end to move that end.
- Let the end go on a shape or a connection point, and it stays joined to it when the shape moves. The line keeps its form between its ends: it does not turn corners as a connector does.
- To join an end as you draw it, start the drag on a connection point, or let go on one. The point lights up when the end will join it.
- Hold Alt while you draw to turn the snap off. The end then joins a connection point only when you press or let go right on it.
- Flip Horizontal and Flip Vertical mirror a line, an arc or a curve, and its bulge goes to the mirrored side.

## Go on from a path and close it {#path}

With Line, Arc, Freeform or Pencil on and one open path selected, press on either end point to draw the next segment as part of the same shape. A line, arc or curve that gets a second segment then has a box, and loses any joins at its ends.

A click on an end point selects it instead, and the next drag moves it.

Let go over the path's first point to close it, and the closed shape takes the fill. The two ends of the path are marked while one of these tools is on.

The path you selected shows a square at each corner and end. With Line, Arc or the Pencil, drag a corner to move it.

## Edit the points of a shape {#edit-points}

The [Pencil](ctl:PencilTool) also reshapes a shape by its points. Choose it and select one shape. The shape shows a square at each vertex and a control point, a round mark, in the middle of each segment. A curve also shows a control point at each of its inner points.

While the marks show, the shape has a box but no handles. Each change below is one step that Undo takes back.

- **Move a vertex.** Press a square and drag it. The outline shows where the shape will be, and its box follows the outline. The vertex snaps as a shape does. Hold Alt to turn the snap off, or press Esc during the drag to leave the vertex where it was.
- A drag from the end of an open path, or from either end of a line, draws on instead. Click that point first, so that it is selected, and the next drag moves it.
- **Add a vertex.** Hold Ctrl and click the outline where the new vertex goes. A straight segment becomes two; an arc becomes two arcs on the same curve.
- **Delete a vertex.** Click a square to select it, then press [Delete](key:Delete). The next segment then starts from the vertex before it. On a closed shape, deleting the first vertex makes the last corner the first one. A path keeps at least two vertices.
- **Bend a segment.** Drag its control point. A straight segment becomes an arc, and it stretches with the shape when you resize it. An arc stays an arc wherever you let go: on the straight line between its ends it lies flat and keeps its control point.
- **Make an arc straight again.** Delete the vertex at the end of the arc, then add it back with Ctrl+click and drag it to its place. Or draw the side again.
- **Change an arc.** Hold Ctrl and press the control point of an elliptical arc to show two yellow handles. Drag one to turn the arc's axis or to change how flat the arc is.
- **Shape a curve.** Drag one of the control points of a freeform curve. It moves, and the curve bends toward it. The number of control points stays the same.
- **Shape an ellipse.** An ellipse shows four control points, squares at the ends of its two axes. Drag one to turn the ellipse and change the length of that axis. The other axis stays square to it and keeps its length.
- **Shape a connector.** A connector shows a square at each end and a control point on its middle leg. Drag an end to join it to another shape, or drag the control point to move that leg. A straight or curved connector shows its ends only.

A shape inside a group has points too. Click the group, then click the shape again, so that it alone is selected. The group grows to fit a point that you drag past its edge. With the group itself selected, there are no points, and a drag with the Pencil that starts on the group moves it.

Press [Esc](key:Escape) once to clear the selected vertex and a second time to leave the Pencil.

A line, arc or curve keeps its two ends while it has one segment, so moving a vertex or bending it keeps its ends. Adding a vertex gives it a box. A line joined to a shape at an end counts as a connector and has no points to edit.

**With the keyboard**, select a vertex or a control point, then press [Tab](key:Tab) or Shift+Tab to move to the next or the previous one.

- The arrow keys move the selected vertex or control point by the same step as a shape, and Shift with an arrow moves it by one screen point.
- A control point of a curve or of an ellipse can only be moved. Delete and Insert leave it as it is, and the status bar says so.
- [Insert](key:Insert) adds a vertex at the middle of the next segment. At the last vertex of an open path there is no next segment, and the status bar says so.

A mark is gray, and does nothing, when a cell of the point is protected or it is bound to a control handle. Point at the vertex to read why. A shape whose vertices are locked shows squares only, and a drag from one of them draws a new line.

A group, a picture and a shape on a locked layer have no points to edit. A shape in a group whose members are locked has none either.

---
id: rotate-and-flip-shapes
title: Rotate and flip shapes
summary: Turn shapes a quarter turn left or right, mirror them across or up and down, turn them by any angle with the rotation handle, and reverse a connector.
keywords: rotate, turn, rotation, angle, degrees, pin, point turned about, 90, quarter turn, flip, mirror, horizontal, vertical, upside down, rotation handle, reverse ends, ctrl+l, ctrl+r, ctrl+h, ctrl+j
description: Turn shapes in DiaCraft a quarter turn to the left or right, flip them across or upside down, or turn them by any angle with the rotation handle.
---
DiaCraft turns and mirrors shapes from the Home tab, from the keyboard and with the pointer. Each turn or flip is one step of Undo, and connectors glued to the shapes you turn or flip follow them.

## A quarter turn, or a flip {#menu}

Open [Position](ctl:PositionMenu) in Home, Arrange, then [Rotate Shapes](ctl:ShapesRotateGallery):

- [Rotate Right 90°](ctl:ShapesRotateRight) turns the shapes a quarter turn clockwise, and [Rotate Left 90°](ctl:ShapesRotateLeft) a quarter turn the other way.
- [Flip Vertical](ctl:ShapesFlipVertical) turns the shapes upside down, and [Flip Horizontal](ctl:ShapesFlipHorizontal) mirrors them left to right.
- [Reverse Ends](ctl:ShapesReverseEnds) swaps the two ends of the connectors and lines selected. See [Connect shapes](topic:connect-shapes#reverse).

One shape turns about its own center of rotation, its pin, which is in its middle unless you moved it. Several shapes turn, or flip, together as one, about the middle of the box round them all. The text of a shape is not mirrored: it stays readable.

The rows run on keys too. [Ctrl+L](key:Cmd+L) rotates left and [Ctrl+R](key:Cmd+R) rotates right. Ctrl+H flips horizontally and Ctrl+J vertically; on a Mac these two are Shift+Command+H and Option+Command+J.

## Flipping a connector or a line {#flip-lines}

A flip of a connector or a line mirrors both of its ends. For one connector they change places: across with [Flip Horizontal](ctl:ShapesFlipHorizontal), and up and down with [Flip Vertical](ctl:ShapesFlipVertical). An arrowhead stays with the end that has it.

A glued end lets go of its shape, and the connector stays where the flip put it, with its route drawn again. It keeps its glue when you select it together with every shape it is glued to: then it follows them. Undo gives the glue back.

A connector is left as it is when a lock holds one of its ends, and the status bar says why. A turn never lets go of glue: a glued end stays on its shape.

## Any angle {#handle}

A shape you select has a round rotation handle above it. Drag the handle round the shape to turn it. Close to the shape the angle goes in steps of 15 degrees, and the farther out the pointer is, the finer the steps: 5 degrees, then 1, then a tenth.

Press [Esc](key:Escape) during the drag to leave the shape as it was. Several shapes selected have one handle, and turn together.

To type an angle, use the Size & Position pane: View, Task Panes, Size & Position.

## The point a shape turns about {#pin}

Point at the rotation handle and the pin shows: a small ring with a plus in it, which is the point the shape turns about. Drag the pin to move that point. The shape stays where it is.

- The pin jumps to a corner, the middle of a side or the center of the shape's box when it comes near. Hold Alt to put it anywhere.
- Hold Shift to keep it level with, or straight above or below, where it was.
- Press [Esc](key:Escape) during the drag to put it back. Undo puts it back after it is let go.

With several shapes selected the pin shows in the middle of the box round them. Drag it to choose the point their next turn is about. DiaCraft does not save that point, and it goes back to the middle when you select again.

The nine places of a single shape's pin are also in [Size & Position](topic:size-and-position#shape).

## Lists and their rows {#lists}

A list and its rows are one body. Turn or flip a list box, a tree control, a menu bar or another list, and its rows turn or flip with it, in one step of Undo.

A lock against turning the list holds the rows too. A row on a locked layer stops the whole turn, and the status bar says which.

A class or entity list that is turned keeps its rows laid out along its own sides. A row you drop on it or insert stands under the last one, and turns with the list. The lanes of a flowchart or a pool do not turn.

## Shapes that do not turn {#locked}

A shape locked against turning has no rotation handle, and the rows and keys leave it as it is. When every shape selected is locked, the turn or flip is refused and the status bar says why. See [Lock and protect shapes](topic:locked-shapes).

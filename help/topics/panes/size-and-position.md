---
id: size-and-position
title: Place and size shapes by number
summary: The Size & Position pane shows where the shapes selected are and how big, and moves, sizes and turns them to the numbers you type.
keywords: size & position, size and position, position, x, y, width, height, angle, pin, pin pos, begin x, begin y, end x, end y, length, line, guide, orientation, measurements, units, arithmetic, exact size
description: Use DiaCraft's Size & Position pane to read and type the exact place, width, height and angle of the shapes you select, or the ends and length of a line.
---
Size & Position shows the place, size and angle of the shapes selected, and changes them to the numbers you type. Use it when a drag is not exact enough.

## Open the pane {#open}

On the View tab, in the Show group, choose **Task Panes**, then [Size & Position](ctl:SizeAndPositionWindow). The pane's title names the shape selected, such as **Size & Position - Rectangle**. With nothing selected, it says to select a shape. See [Open and arrange the task panes](topic:task-panes).

## A shape {#shape}

| Box | What it is |
|---|---|
| X, Y | Where the shape's pin is on the page, from the ruler's zero |
| Width, Height | The shape's size along its own sides |
| Angle | How far the shape is turned |
| Pin Pos | Nine buttons: which point of the shape is its pin, a corner, the middle of a side or the center |

The pin is the point a shape turns about and is placed by. **Pin Pos** keeps X and Y as they are and moves the shape, so that the point you choose lands where the pin was. Text, connection points and glued ends go with the shape. A shape locked against moving stays.

To move the pin and keep the shape still, drag the pin on the shape: see [Rotate and flip shapes](topic:rotate-and-flip-shapes#pin).

## A line {#line}

A line or a connector has **Begin X**, **Begin Y**, **End X** and **End Y**, the places of its two ends, then **Length** and **Angle**. An end glued to a shape follows that shape, so its boxes are grayed: move the shape, or take the glue off first. With both ends glued, Length and Angle are grayed too.

A connector drawn as a wide arrow or as two lines side by side also has **Width**, how wide it is. A drag of its yellow handle changes the width too.

## A guide {#guide}

With one [guide](topic:show-and-hide#guides) selected, the pane shows **X**, **Y**, **Angle** and **Orientation**, and no size. X and Y are the guide's pin.

A typed Y moves a level guide and a typed X an upright one, and shapes glued to the guide go with it. The other box changes the pin and moves nothing you see. A guide between the outer two of a distribution is locked, so a typed place does not move it.

**Orientation** offers **Horizontal**, **Vertical** and **Rotated**. Horizontal and Vertical turn the guide about its pin, and shapes glued to it are let go where they stand. DiaCraft's guides are level or upright, so Angle takes only 0 or 90.

## A guide point {#guide-point}

With one [guide point](topic:show-and-hide#guide-points) selected, the pane shows where it is, and typing X or Y moves it. A guide point has no size and no angle. With several guides selected, the boxes are grayed.

## Type a value {#type}

Click a box, type, then press [Enter](key:Enter) or move to another box. [Esc](key:Escape) puts the old value back.

- Lengths are in the page's measurement units, at its drawing scale: the units the rulers show. You can type another unit, such as `25 mm` or `2 in`, and arithmetic, such as `3 in + 1 cm`.
- An angle is in degrees.
- A comma is refused: write decimals with a point.
- A value too large for the page is refused in words, and nothing changes.

Each value you type is one step that [Undo](cmd:edit.undo) takes back.

## Several shapes {#several}

With several shapes selected, a box shows a value only when every shape has it, and is empty where they differ. What you type goes to every shape:

- X or Y puts each shape's pin at that place;
- Width or Height gives each shape that size, keeping its pin;
- Angle turns each to that angle.

A value goes to the shapes the box showed when you clicked it, even if the selection changes before you press Enter.

## Grayed boxes {#greyed}

A box that cannot be used is grayed, and its tip says why. That is so for Width and Height when a line is among the shapes, and for the boxes of a shape that cannot move or turn by itself. It is so for Pin Pos for a line, which has no pin of its own.

With more than 5,000 shapes selected, the boxes are grayed and say so.

A shape locked by Protection keeps what the lock holds: see [Lock and protect shapes](topic:locked-shapes).

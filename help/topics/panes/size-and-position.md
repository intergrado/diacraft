---
id: size-and-position
title: Place and size shapes by number
summary: The Size & Position pane shows where the shapes selected are and how big, and moves, sizes and turns them to the numbers you type.
keywords: size & position, size and position, position, x, y, width, height, angle, pin, pin pos, begin x, begin y, end x, end y, length, line, block arrow, wall, pipe, thickness, side handle, guide, orientation, measurements, units, arithmetic, exact size
description: Use DiaCraft's Size & Position pane to read and type the exact place, size and angle of shapes, the ends and length of a line, and the height of a wall.
---
Size & Position shows the place, size and angle of the shapes selected, and changes them to the numbers you type. Use it when a drag is not exact enough.

## Open the pane {#open}

On the View tab, in the Show group, choose **Task Panes**, then [Size & Position](ctl:SizeAndPositionWindow). The pane's title names the shape selected, such as **Size & Position - Rectangle**. See [Open and arrange the task panes](topic:task-panes).

## A shape {#shape}

| Box | What it is |
|---|---|
| X, Y | Where the shape's pin is on the page, from the ruler's zero |
| Width, Height | The shape's size along its own sides |
| Angle | How far the shape is turned |
| Pin Pos | Nine buttons: which point of the shape is its pin, a corner, the middle of a side or the center |

The pin is the point a shape turns about and is placed by. **Pin Pos** keeps X and Y as they are and moves the shape, so that the point you choose lands where the pin was. Text, connection points and glued ends go with the shape. A shape locked against moving stays.

To move the pin and keep the shape still, drag the pin on the shape: see [Rotate and flip shapes](topic:rotate-and-flip-shapes#pin).

## A shape with two ends {#line}

A line, arc, connector, block arrow, wall or pipe has **Begin X**, **Begin Y**, **End X**, **End Y**, **Length** and **Angle**. A glued end grays its boxes, and two glued ends gray Length and Angle.

**Height** is how thick a block arrow, wall or pipe is, or how far an arc bows out, and the ends stay put. A straight line and a plain connector have none, so the box is gray. A held height goes back, with the reason in the status bar. A wide arrow's Height is its width.

## Handles at the sides {#side-handles}

A handle in the middle of each long side makes the shape grow to both sides, each drag one step **Size Object**. Very short shapes have none. A drawn arc has one handle on its bow instead: it bows the arc more, less or the other way.

## A guide {#guide}

With one [guide](topic:show-and-hide#guides) selected, the pane shows **X**, **Y**, **Angle** and **Orientation**, and no size. X and Y are the guide's pin.

A typed Y moves a level guide and a typed X an upright one, and shapes glued to the guide go with it. The other box changes the pin and moves nothing you see. A guide at any other angle moves by both.

A guide between the outer two of a distribution is locked, so a typed place does not move it.

**Angle** turns the guide about its pin, and shapes glued to it stay glued. **Orientation** shows **Horizontal** at 0 degrees, **Vertical** at 90 and **Rotated** at every other angle.

## A guide point {#guide-point}

With one [guide point](topic:show-and-hide#guide-points) selected, the pane shows where it is, and typing X or Y moves it. It has no size and no angle. With several guides selected, the boxes are grayed.

## Type a value {#type}

Click a box, type, then press [Enter](key:Enter) or move to another box. [Esc](key:Escape) puts the old value back.

- A number alone is in the unit the box shows, at the page's drawing scale. Type another unit, such as `25 mm`, and the box keeps it. Arithmetic works, such as `3 in + 1 cm`.
- An angle is in degrees.
- A formula begins with an equals sign: `=MAX(1 in, 2 cm)`.
- Write decimals with your region's mark, a comma or a point. A point is read everywhere, a mark of thousands nowhere.
- A value too large for the page is refused.

Each value you type is one step that [Undo](cmd:edit.undo) takes back.

## Several shapes {#several}

With several shapes selected, the boxes show the values of the one with the thicker frame, which is the one you chose first. What you type goes to every shape:

- X or Y puts each shape's pin at that place;
- Width or Height gives each shape that size, keeping its pin;
- Angle turns each to that angle.

With only shapes with two ends selected, the boxes show the last chosen one's values. A typed value goes to each, a Length about each begin.

A value goes to the shapes the box showed when you clicked it, even if the selection changes before you press Enter.

## Grayed boxes {#greyed}

A box that cannot be used is grayed, and its tip says why. That is so for Width and Height when a line is among other shapes, and for the boxes of a shape that cannot move or turn by itself. It is so for Pin Pos for a line, which has no pin of its own.

A shape locked by Protection keeps what the lock holds: see [Lock and protect shapes](topic:locked-shapes).

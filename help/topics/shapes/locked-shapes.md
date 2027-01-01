---
id: locked-shapes
title: Lock and protect shapes
summary: Lock a shape against moving, sizing, turning, deleting, selecting, formatting or theme changes with Protection, and see what each lock stops.
keywords: lock, locked, protection, protect, prevent changes, cannot delete, cannot resize, cannot select, cannot format, does not move, will not move, stuck, position, rotation, aspect ratio, theme, developer, LockMoveX, LockWidth, LockDelete, LockSelect, LockFormat, LockGroup, begin point, end point, shape data, group formatting, ungroup
site: no
---
A shape can be locked against changes you make by accident. Each lock stops one kind of change. A drawing or a stencil can set the locks, and so can you, with the **Protection** dialog.

When you change several shapes and one of them is locked, the other shapes change and the locked shape stays as it is. The status bar names the locked shape and says why, for example "Rectangle.1 is locked against turning and flipping, so it was not turned". A delete or a cut says nothing about a shape locked against deletion.

When every shape is locked, nothing changes and there is no step to undo. DiaCraft refuses the change and the status bar says why. A delete of shapes locked against deletion alone says nothing. A program that asks for the change gets an error.

> A lock is not a password. The locks stop changes made with the drawing window, the ribbon, the panes and a program that drives DiaCraft. They do not stop a change that you type in the ShapeSheet, and you can clear a lock in the Protection dialog.

## Set the locks {#dialog}

1. Turn on the Developer tab in the Options dialog, if it is not shown.
2. Select the shapes to protect.
3. On the Developer tab, in the Shape Design group, choose [Protection](ctl:ShapeProtection).
4. Tick the locks you want, and clear the ones you do not want. **All** ticks every box, and **None** clears every box.
5. Choose **OK**.

The locks are set in one step, so one undo takes them all back. **Cancel** or [Esc](key:Escape) changes nothing.

When you select several shapes, a box shows a dash if some of the shapes have the lock and some do not. Leave the box as it is, and each shape keeps its own lock. Press the box once to lock all the shapes, and once more to free them all.

## The boxes {#boxes}

| Box | What the lock guards |
|---|---|
| Width, Height, Aspect ratio | The size of the shape, or its proportions when you resize it |
| X position, Y position | Moving the shape left and right, or up and down |
| Rotation | Turning and flipping the shape |
| Begin point, End point | The ends of a line or a connector |
| Text, Format | Editing the shape's text, and changing its line, fill and text format |
| From selection | Selecting the shape |
| From deletion | Deleting the shape |
| From group formatting | The format of a group reaching this part of it |
| From replacement | Swapping the shape for another one |
| From theme colors, From theme effects, From theme fonts, From theme connectors, From theme index | A theme changing the shape |

A drawing or a stencil can hold more locks than the dialog shows, such as locks against cropping, editing the points of a shape and editing a group. The dialog leaves them as they are. The ShapeSheet shows all of them, in its Protection section.

## Move {#stops}

A shape can be locked against moving left and right, up and down, or both. On the locked axis, the shape stays where it is:

- **A drag.** The pale copy of the shape goes only where the lock lets it go, so it shows where the shape lands. A shape locked on one axis moves along the other only.
- **The arrow keys.** An arrow along the locked axis does nothing.
- **The X and Y fields of Size & Position.** A value for a locked axis is not used.
- **Align.** A shape locked left and right is not aligned left, centered or right. It can still be aligned to the top, the middle or the bottom.
- **A page tab.** A locked shape is not moved to another page. A copy to another page keeps the lock.

When nothing moves, DiaCraft refuses the move. The status bar names the shape and says how it is locked, for example "Sheet.4 is locked against moving left and right, so it moved up or down only". A locked shape that stays where it is does not join a container or a class by lying in it.

In DiaCraft's organization charts, each part of a position is locked, so the parts of a card do not come apart.

### What still moves {#follows}

- A group moves all its parts. Select the whole group and drag it: a locked part goes with it. In an organization chart, drag the position, not one of its parts.
- A connector glued to a shape follows the shape, even when the connector is locked.
- The layout of an organization chart places its positions, even when they are locked.
- A shape in a container follows the container that you move, but only in the directions its own locks leave free. It still belongs to the container.

## Size {#size}

- A shape locked in width keeps its width when you drag its handles or type a size in Size & Position. Its height changes.
- A shape locked in height keeps its height. Its width changes.
- A shape locked in proportion grows and shrinks by the same amount in both directions. When you drag one side, the other direction follows.
- A shape locked in width and height, or in one of them and in proportion, keeps its size.

A thin line runs through each handle that a lock holds. On a shape locked in width these are the corners and the left and right handles. On one locked in height they are the corners and the top and bottom handles. A shape that keeps its size has the line in all eight.

A locked end of a line has the mark too.

While you drag a handle, the outline and the status bar show the size the shape will have. A side that a lock keeps stays where it is.

With several shapes selected, the handles of the box around them stretch all of them, and each shape shows how it will end up.

A line or a connector locked in width, or with a locked begin or end point, stays as it is. When the locks leave every shape in the box as it is, the handles of the box take no press.

A handle that a lock leaves nothing to change takes no press, so a drag from it usually moves the shape. These are the top and bottom handles of a shape locked in height, and the left and right ones of a shape locked in width. A corner handle still changes the side that is free.

## Turn and flip {#turn}

A shape locked against turning does not turn and does not flip. So does a line locked in width, or with a locked begin or end point. When you flip several shapes, the locked shape stays where it is, and the other shapes flip around the middle of all of them.

A shape locked against turning has no rotation handle, and a press there goes to what lies under it. The box around several shapes keeps its rotation handle while one of them can turn. A line locked in width, or with a locked begin or end point, counts as locked here.

## Line ends {#ends}

A line or a connector can lock its begin point, its end point or both. A locked end stays where it is when you drag it, and when you type its place or the line's length in Size & Position.

A line locked in width keeps its length and its direction, so neither end moves. A locked end that is glued to a shape still follows the shape.

A second segment turns a line into a shape with a box, which has no ends. So a line with a locked end, or locked in width, is not drawn on, closed or given a new point.

## Delete and cut {#delete}

A shape locked against deletion stays when you press [Delete](key:Delete) or cut it, and every other shape you selected goes, in one step. DiaCraft says nothing about the shapes that stay. When every shape you selected is locked, nothing goes and there is no step to undo.

- A cut puts what it takes on the clipboard, so the shapes that stay are not on it. A cut that takes nothing still copies what you selected, so you can paste a copy.
- When you delete or cut a whole group, all its parts go, the locked parts too. A part that you select inside the group and delete by itself stays.
- [Undo](cmd:edit.undo) gives back what a delete or a cut took, and selects again what was selected before it.

### Containers and lists {#containers}

- **A container:** its frame and its free shapes go. A locked shape stays on the page, out of any container, with everything it holds. A locked container inside it keeps its shapes.
- **A container or a list locked against deletion, selected by itself:** it stays, and its free shapes go. A container also locked with Lock Container keeps all its shapes.
- **A list with a locked item, selected by itself:** the list and the locked items stay, and the free items go. When every item is locked, or the list has Lock Container or is on a locked layer, nothing goes.
- **A container round a classifier, such as a UML Class, with a locked member:** that member is selected after.

### Cross-functional flowcharts and BPMN pools {#flowcharts}

Delete the frame, or select everything, and the whole flowchart or pool goes but what is locked. The locked lanes, the locked phases and the locked shapes stay on the page.

- With the frame selected, a locked lane keeps all the shapes it holds, a container with its shapes too. Nothing is selected after.
- With everything selected, each shape is asked by its own lock, so a locked lane keeps only its locked shapes. What stays is selected.
- A lane that stays is in no frame afterwards. It is a shape of its own that you can move and put shapes into.
- Lock Container changes nothing here. A lane, a list or a frame on a locked layer refuses the delete, and DiaCraft says which shape it is.

**The list of lanes.** With no locked shape in it, the whole flowchart goes with the list. The frame stays when it or a phase is locked or on a locked layer, when it holds a shape outside its lanes, and when it is a pool. With a locked shape in it, the list stays and its free lanes go.

## Select {#select}

A shape can be locked against selection. This lock works only when the drawing protects its shapes: tick **Shapes** in [Protect Document](#document). Then a click, a drag around shapes, Select All and Select by Type pass over the locked shape.

## Format {#format}

A shape locked against formatting keeps its fill, line, shadow and other effects, gradient, Quick Style and text format. Format Painter does not paint it. You can still type a format in the ShapeSheet. A container or a cross-functional flowchart locked this way still takes another style, and a container's heading can go to another side.

A part of a group can be locked against formatting from its group. When you format the group, that part keeps its look. You can still format the part when you select it by itself.

## Text {#text}

A shape locked against text editing opens no text box: typing, F2 and a double click say why in the status bar. Spelling and **Replace** leave its words as they are. **Symbol** and **Field** on the Insert tab still add to the text. You can still change the format of its text, unless formatting is locked too.

## Shape Data {#data}

A shape locked against changes to its Shape Data fields keeps its fields: you cannot add, remove or redefine them. You can still type a value into a field in the Shape Data window.

The lock also stops [shape data sets](topic:shape-data-sets#protected): Apply to the shape, or Delete of a set it has, is refused as a whole, and a message says so.

## Groups {#groups}

A group locked against deletion can still be ungrouped.

A group can be locked against changes to its parts. You cannot ungroup it, add a shape to it or take one out, delete or cut one of its parts, or group some of its parts by themselves. You can still delete the whole group.

## Protect the document {#document}

Protect Document locks parts of the whole drawing. Open [Drawing Explorer](topic:drawing-explorer), right-click the first row and choose **Protect Document...**, tick the boxes you want and choose **OK**. The boxes are kept in the drawing's file.

| Box | What it stops |
|---|---|
| Styles | Making, changing, renaming and deleting a style. **Define Styles...** and **Delete Style** are grayed. A shape can still take a style. |
| Backgrounds | Deleting a background page. Its page setup, opening it and changing its shapes still work. |
| Shapes | Selecting a shape whose **From selection** box is ticked. |
| Master shapes | Making, changing, renaming and deleting a master. You can still drop a shape, which brings its master with it. |
| Preview | Making a new picture of the drawing when it is saved. A file keeps the picture it has, and a file with none gets none. |

DiaCraft refuses a change that a box stops and says which box. Clear the box in Protect Document to make the change. Undo and Redo work as usual. A copy that you open of a protected file has the **Preview** box cleared.

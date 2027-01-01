---
id: group-behavior
title: Change a group's members and behavior
summary: Add a shape to a group, take one out or delete a part of it, and set with Behavior what a click or double click does and whether it takes dropped shapes.
keywords: group, fill a group, color a group, colour a group, add to group, remove from group, member, take out of a group, delete a part, ungroup, behavior, group behavior, select, group first, members first, accept dropped shapes, add shape to groups on drop, snap to member shapes, edit text of group, resize, non-printing, handles, alignment box, developer, arrange, double click, double-click, go to page, display help, shapesheet
site: no
---
A group keeps its shapes together. You can add a shape to a group or take one out without ungrouping it. The **Behavior** dialog sets how a shape, and above all a group, acts when you click it, drag it, drop another shape on it and snap to it.

## Add a shape to a group {#add}

The [Group](ctl:ObjectsGroupMenu) menu on Home, Arrange holds the rows below. The **Group** menu of a shape's right-click menu has them too.

1. Select the group together with the shapes you want in it. Hold **Shift** or **Ctrl** while you click them. To put a group into another group, select the other group first.
2. Choose **Group**, then [Add to Group](ctl:ObjectsAddToGroup).

Each shape stays where it is. It becomes a part of the group, in front of the other parts, and the group's box grows to hold it.

When more than one group is selected, the first group you selected takes all the others, and they keep their own parts. The row is grayed unless a group is selected with at least one other shape.

## Take a shape out of a group {#remove}

1. Click the group, then click the shape inside it, so that only that shape is selected.
2. Choose **Group**, then [Remove from Group](ctl:ObjectsRemoveFromGroup).

The shape stays where it is, just in front of the group it left, and the group's box fits what is left. When the group is itself a part of another group, the shape moves up into that one.

A group with one shape left is still a group. When you take out its last shape, or all its shapes together, the group goes: its shapes stand where it stood, in their order. One step of Undo brings the group back.

DiaCraft refuses these, and the status bar says why:

- A group locked against changes to its parts takes no shape and gives none up. See [Lock and protect shapes](topic:locked-shapes#groups).
- A shape on a locked layer is not added or taken out, and a group that holds one does not change.
- A part that a stencil shape came with stays in it. A shape that you added yourself can be taken out again.
- A container that draws itself from parts keeps its parts. To put a shape in a container, see [Containers](topic:containers).
- A connector or a line cannot go into or out of a group that is flipped.

## Delete a part of a group {#delete}

1. Click the group, then click the part inside it, so that only that part is selected.
2. Press **Delete**.

The rest of the group stays where it is. You can also delete a part that a stencil shape came with, such as the top of a cube. It stays deleted when you save the drawing and open it again, and when you copy the shape. Undo brings it back.

A part that a stencil shape came with is not copied or cut by itself. Select the whole shape instead.

## Color a group {#colour}

A fill, a line or a shadow that you give a group goes to its parts. A group that draws something itself takes it too: the front of a cube, or a box that holds shapes.

The top and the side of a cube stay a little lighter and darker than its front. A part that you select by itself takes the color alone.

## The Behavior dialog {#dialog}

1. Turn on the Developer tab in the Options dialog, if it is not shown.
2. Select one or more shapes.
3. On the Developer tab, in the Shape Design group, choose [Behavior](ctl:ShapeBehavior).
4. Change the boxes you want, then choose **OK**.

The tabs are Behavior, Double-Click, Connector, which shows only when every shape selected is a connector, and Placement.

The boxes are written in one step, so one undo takes them all back. **Cancel** or [Esc](key:Escape) changes nothing. A box that you did not change leaves each shape as it is. Every box is a cell of the shape, so the ShapeSheet shows the same values.

With several shapes selected, a box shows a dash if the shapes differ, and a press ticks it for all of them. A box that fits none of the shapes is grayed, and its tip says what it is for. A box that fits some of them is written to those shapes only.

## The Behavior tab {#boxes}

| Group of boxes | Box | What it does |
|---|---|---|
| Interaction style | Line (1-dimensional), Box (2-dimensional) | Makes the shape a line with two ends, or a box. See [Line or box](#line-or-box) |
| Selection highlighting | Show shape handles, Show control handles, Show alignment box | Which handles and which line a selected shape shows |
| Resize behavior | Use group's setting, Reposition only, Scale with group | How a shape follows the resizing of its group (see [Resizing a group](#resize)) |
| Connector splitting | Connector can be split by shapes, Shape can split connectors | Whether a shape dropped on a connector cuts it in two |
| Miscellaneous | Non-printing shape | Leaves the shape out of a printout, a PDF and a picture of pixels |
| Miscellaneous | Add shape to groups on drop | The shape joins a group that takes drops when you let it go over the group |
| Group behavior | Selection | What a click on a group picks: the group only, the group first and then a member, or the members first |
| Group behavior | Group data | Where the group's own drawing stands: in front of its members, behind them or hidden |
| Group behavior | Edit text of group | Typing on the group goes to its own text, not to a member |
| Group behavior | Snap to member shapes | The members are targets for snap and glue, so a connector can join a member's point |
| Group behavior | Accept dropped shapes | The group takes the shapes you let go over it |

## Line or box {#line-or-box}

A line has two ends, a box has a frame. Changing the **Interaction style** leaves the shape drawn where it was, at the same size and angle.

- A line takes its ends at the middles of its left and right sides, also when it is higher than wide.
- A connector glued to the shape lets go and stays where it was. Changing back does not glue it again.
- A connector or a guide keeps the way it is handled, and both choices are grayed.
- A box that a `GUARD` formula holds stays a box, and **Line (1-dimensional)** is grayed. The tip says why.
- A line of a stencil, such as a wall or a pipe, can become a box.

## The Double-Click tab {#double-click}

This tab sets what a double click on a shape does. Choose one entry, then choose **OK**.

| Entry | What a double click does |
|---|---|
| Perform default action | Edits the text of the shape. A group of your own, or one from a file, opens no text: press F2 to write on it |
| Perform no action | Nothing |
| Edit shape's text | Edits the text of the shape |
| Open group in new window | For a group. It opens in [a window of its own](topic:windows-of-a-drawing#group) |
| Open shape's ShapeSheet | Opens the ShapeSheet of the shape |
| Display help | The words in the box are kept with the shape. DiaCraft opens no help file, and the status bar says so |
| Go to page | Shows the page you choose. With **Open in new window**, it opens in a new window of the drawing |

**Open group in new window** is grayed for a plain shape, and **Custom**, **OLE verb** and **Run macro** for every shape. DiaCraft starts no other program and runs no macros. A shape that holds one of these from a file keeps it until you choose another entry and choose **OK**.

With several shapes selected that differ, no entry is marked, and **OK** writes nothing until you choose one. The choice is the `EventDblClick` cell of the shape.

## The Connector tab {#connector}

This tab shows when every shape selected is a connector. It sets how the connectors are routed and how their line jumps look.

| List | What it sets |
|---|---|
| Style | The routing style. **Page Default** follows the page |
| Direction | The flow of an Organization Chart, Flowchart, Tree or Simple style, grayed for the others |
| Appearance | Straight or curved legs, or the page's |
| Reroute | When a connector may take a new path |
| Add line jumps to | Where the connector gets line jumps |
| Style, under Line jumps | The look of a jump |

A list that the connectors differ on is blank, and **OK** leaves it as it is until you choose.

Where the connector crosses another, **Add line jumps to** says which of the two jumps:

- **As page specifies**: the page's setting decides.
- **Always**: this connector jumps, whatever the page says. When both connectors say Always, the page decides.
- **Always to other**: the other connector jumps in its place, unless that one is set not to.
- **To neither**: no jump at the crossing, whatever the other connector says.
- **Never**: this connector never jumps. The other one still may.

## The Placement tab {#placement}

This tab sets how a layout places a shape, and what happens when you drop it on others.

| Part | Choices |
|---|---|
| Placement behavior | Let the application decide, Lay out and route around, Do not lay out and route around |
| Placement | Do not move during placement, Allow other shapes to be placed on top |
| Move shapes on drop | Plow as page specifies, Plow no shapes, Plow every shape, Do not allow other shapes to move this shape away on drop |
| Interaction with connectors | Route through horizontally, Route through vertically |

While **Let the application decide** is chosen, the other parts are grayed. Choose another behavior to use them.

DiaCraft keeps the placement and drop settings in the drawing, and its layout and drop do not act on them yet. It does read the two **Route through** boxes: a connector may then run through the shape.

To plow is to push other shapes aside when you drop this one on them. DiaCraft keeps your choice and pushes no shape yet:

- **Plow as page specifies**: as **Move other shapes away on drop** in Page Setup says.
- **Plow no shapes**: never, whatever the page says.
- **Plow every shape**: always, whatever the page says.

A connector or a line has no placement behavior: the tab opens, and what is in it is gray. With both kinds selected, the tab shows and sets the other shapes only.

## Resizing a group {#resize}

When you size a group by its handles, or type a size for it, its parts follow. The **Resize behavior** of each part says how.

To size or turn one part alone, click the group and then the part. The part has its own handles, also in a group that is turned or flipped, and they lie as the part does. The group fits itself round its parts afterwards.

Select such a part together with a shape outside the group, and one box goes round both, turned as the first one you selected. Drag a corner to size them all by one factor, or the rotation handle to turn the whole group with that shape.

- **Scale with group**: the part gets bigger or smaller with the group.
- **Reposition only**: the part moves with the group and keeps its size. The group still comes to the size you asked for, so the part may stick out over its edge or stop short of it.
- **Use group's setting**: the part gets bigger or smaller with the group, as with **Scale with group**.

A connector or a line always follows by its two ends. A part whose size is held by a formula follows the formula.

When you group shapes, DiaCraft writes such formulas for them. Choose **Reposition only** for one, and DiaCraft turns its size formulas into plain numbers.

A part that you drag, move with the arrow keys or size by its handles goes on following the group from its new place and size. A number that you type for one part in **Size & Position** stays as you typed it: a part with a typed width keeps that width when you resize the group.

## Drop a shape into a group {#drop}

A shape joins a group when you let it go with the pointer inside the group's box. The group must have **Accept dropped shapes** ticked, and the shape **Add shape to groups on drop**.

This holds for a shape you drag on the page and for a master from a stencil. The group is marked while the pointer is over it.

The shape joins as Add to Group adds it. The move and the joining are one undo step. Pasting, duplicating, the arrow keys, typed positions and the commands of a program place a shape and never join it. A connector, a line and a guide never join a group.

A member that you drag out of its group stays a member, and the group's box grows to hold it. Use Remove from Group to take it out.

## Members that a drag does not move {#hold}

The ShapeSheet cell `DontMoveChildren` of a group keeps its members where they are. A drag that starts on a selected member moves nothing, and the status bar says why. The arrow keys, **Size & Position**, Align and every command still move the member. Drag the group to move it with its members. The dialog has no box for this cell.

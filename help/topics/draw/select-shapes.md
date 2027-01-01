---
id: select-shapes
title: Select shapes
summary: Select shapes by clicking, with a box or a loop drawn round them, all at once, or by their type, role or layer with Select by Type.
keywords: keyboard, tab, shift+tab, enter, select, selection, select all, ctrl+a, area select, lasso, lasso select, marquee, box, rubber band, select by type, connectors, containers, groups, pictures, layer, partially
description: Select shapes in DiaCraft by clicking, by drawing a box or a loop round them, all at once, or by their type, role or layer with Select by Type.
---
Most commands work on the shapes you select. The selection shows as a box with handles round the shapes. The Select menu in the Editing group of the Home tab has four ways to select beside a click.

## Click and drag {#click}

With the [Pointer Tool](ctl:PointerTool):

- Click a shape to select it, and click bare page to select nothing.
- A shape with no fill is taken by its outline. A click in its empty inside goes to what lies behind it.
- Hold Shift or Ctrl and click to add shapes.
- Drag from bare page, or from an empty inside: a gray box follows the pointer. The shapes wholly inside it are selected when you let go.
- Click a selected group again to select the shape inside it under the pointer.

A container or a list with no fill is taken by its title too. Tab and Enter, Select All, a box drawn round it and Drawing Explorer select any such shape.

The shape you selected first is the one others line up with: see [Align and space shapes](topic:align-and-space-shapes#align).

## From the keyboard {#keyboard}

While the drawing has the keyboard:

- [Tab](key:Tab) moves a dotted outline to the next shape, and [Shift+Tab](key:Shift+Tab) to the one before. The order goes from the back of the drawing to the front, round and round.
- [Enter](key:Enter) selects the outlined shape alone, and [Shift+Enter](key:Shift+Enter) adds it to the selection.
- [Esc](key:Escape) takes the outline away and clears the selection. A click takes it away too.
- A group is one stop. A shape that a click cannot select has no turn.

The view moves when the outlined shape is not wholly in the drawing area. Tab does not leave the drawing: [F6](key:F6) goes to the Shapes window and the task panes. On Windows and Linux, a tap of Alt or [F10](key:F10) shows the KeyTips of the ribbon.

## Select All {#all}

[Select All](ctl:SelectAll) selects every shape of the page on view, and every guide with them. Guides that are hidden, or on a locked layer, stay out.

[Delete](key:Delete) removes shapes and guides in one step. The arrow keys, a drag, Copy, Cut, Paste and Duplicate take both too. A command such as Group or a fill leaves the guides as they are.

Select All takes every shape of the page, however many there are. Delete, the arrow keys, Copy and the other commands for shapes then work on all of them.

## Area Select and Lasso Select {#area}

- [Area Select](ctl:AreaSelect) draws a box with each drag, even from a shape that is not selected, so you can select shapes that lie on a big one.
- [Lasso Select](ctl:LassoSelect) draws a loop of any shape with each drag, shown as a dotted trail. The loop closes itself when you let go, and the shapes wholly inside it are selected.

Both tools stay on, so you can select several times in a row. While one is on:

- Drag a selected shape to move what is selected. A pale copy goes with the pointer, and the shapes move when you let go.
- Click a shape to select it, and click bare page to select nothing.
- Hold Shift or Ctrl as you draw or click to add to the selection.
- Press [Esc](key:Escape) to clear the selection. The tool stays on.

When you are done, choose [Pointer Tool](ctl:PointerTool) or another tool. The Select menu shows which tool is on. Lasso Select is on the Draw tab too.

To select the shapes a box or a loop only touches as well, tick **Select shapes partially within area** in File, Options, Advanced.

## Select by Type {#by-type}

[Select by Type](ctl:SelectByTypeDialog) opens a dialog that selects every shape of the page that is of a kind you tick. Choose one of three ways first:

- **Shape type:** Shapes, Groups, Guides, OLE objects, Metafiles, Bitmaps and Ink objects. A picture is a bitmap or a metafile.
- **Shape role:** Connectors, Containers and Callouts.
- **Layer:** the layers of the page, and **{No Layer}** for the shapes on none. See [Put shapes on layers](topic:layers).

The ticks of one list add up. **OK** selects what the chosen list asks for, and nothing when no box is ticked.

## What is never selected {#never}

A click, a box, a loop, Select All and Select by Type pass over a shape on a locked layer, and over one that is only on hidden layers. While the drawing protects its shapes, a shape protected against selection is passed over too: see [Lock and protect shapes](topic:locked-shapes#dialog).

Selecting changes nothing in the drawing and adds no step to Undo.

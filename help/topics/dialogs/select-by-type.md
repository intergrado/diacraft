---
id: select-by-type
title: Select shapes by type, role or layer
summary: The Select by Type dialog selects every shape of the page on view by its type, by its role or by its layer.
keywords: select by type, select, selection, type, role, layer, shapes, groups, guides, ole objects, metafiles, bitmaps, pictures, ink, connectors, containers, callouts, no layer, select all
description: Use DiaCraft's Select by Type dialog to select every shape on a page by type, role or layer: groups, pictures, guides, connectors, containers or callouts.
---
Select by Type selects many shapes at once by what they are, so that you can move, format or delete them together. It looks at the page on view.

## Select shapes by type {#select}

1. On the Home tab, in the Editing group, choose **Select**, then [Select by Type](ctl:SelectByTypeDialog).
2. Choose **Shape type**, **Shape role** or **Layer**. The dialog opens on Shape type. The other two lists are grayed.
3. Tick what you want in the list:
  - **Shape type**: Shapes, Groups, Guides, OLE objects, Metafiles, Bitmaps and Ink objects. A metafile and a bitmap are kinds of picture.
  - **Shape role**: Connectors, Containers and Callouts.
  - **Layer**: the layers of the page and **{No Layer}**, the shapes on none. When the page has no layers, the list says so.
4. Choose **OK**.

**All** ticks every box of the list in use, and **None** clears them. When a page has many layers, type part of a name in the **Search layers** box to find one. A tick stays while the search hides its row, and All and None act on the whole list.

**OK** selects what is ticked, and nothing when nothing is ticked. **Cancel** or [Esc](key:Escape) selects nothing and keeps your selection. [Enter](key:Enter) is OK while nothing in the dialog has the keyboard.

With the keyboard, [Tab](key:Tab) moves through the three choices and the list in use. The arrow keys move in a list, and [Space](key:Space) ticks a box or picks a choice.

The selection is all the dialog changes: nothing in the drawing is edited, and the undo list is not touched.

## Select a guide {#guides}

Tick **Guides** to select every guide of the page, guide points and lines together. This is how you take hold of a [guide point](topic:show-and-hide#guide-points), which a click does not select.

- Press [Delete](key:Delete) to remove all the selected guides in one step; one Undo brings them all back.
- A shape that is held to a guide stays where it is when the guide is removed, no longer held. One Undo brings the guides and the hold back.
- Drag one of the selected guides and they all move by the same distance, in one step. A line moves across its own direction only.
- Tick **Shapes** as well to select the shapes with the guides. Delete then removes both in one step, and the commands for shapes act on the shapes alone.

[Size & Position](ctl:SizeAndPositionWindow) says how many shapes and guides are selected.

## One list at a time {#combine}

A shape is selected when it has one of the ticked types, one of the ticked roles, or sits on one of the ticked layers, whichever list is in use. The ticks of the other two lists are not used, and they are kept while the dialog is open.

The dialog looks only at the shapes at the top of the page, not inside groups: a shape in a group is never selected on its own.

## What is passed over {#passed-over}

- A shape on a locked layer, or only on hidden layers, is never selected.
- A shape locked against selection is passed over while the drawing protects its shapes. See [Lock and protect shapes](topic:locked-shapes#dialog).
- On a page with more shapes than one selection reads, the status bar says how many were left out; the commands of the ribbon still reach them.

## Other ways to select {#other-ways}

[Select All](ctl:SelectAll) selects every shape of the page and every guide. [Area Select](ctl:AreaSelect) and [Lasso Select](ctl:LassoSelect) select what you draw round; with **Select shapes partially within area** ticked in Options, they also take the shapes they touch. See [Set DiaCraft's options](topic:options#advanced).

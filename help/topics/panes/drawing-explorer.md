---
id: drawing-explorer
title: See what a drawing holds in Drawing Explorer
summary: Drawing Explorer lists a drawing's pages, shapes, layers, masters, styles and patterns as a tree, selects a shape, renames with F2 and opens the ShapeSheet.
keywords: drawing explorer, explorer, tree, pages, background pages, shapes, layers, groups, members, masters, styles, fill patterns, line patterns, line ends, rename, F2, select, find shape, delete layer, visible, active, shape data, shapesheet, developer
description: Drawing Explorer shows a DiaCraft drawing as a tree of pages, shapes, layers, masters, styles and patterns, with right-click menus and renaming by F2.
---
Drawing Explorer shows a drawing as a tree. Use it to find a shape, work on a layer, rename things or make a pattern.

## Open the pane {#open}

On the Developer tab, choose [Drawing Explorer](ctl:DrawingExplorer). When the Developer tab is not showing, tick it in File, Options, Customize Ribbon: see [Set DiaCraft's options](topic:options#customize-ribbon). It opens at the right, like the other panes: see [Open and arrange the task panes](topic:task-panes).

## The tree {#tree}

The first row is the drawing, by its name, such as Drawing1. Under it, a branch for each of:

- **Foreground Pages** and **Background Pages**. Each page has a **Shapes** folder and a **Layers** folder.
- **Styles** and **Masters**. A hidden master is listed, but not one a data graphic or a set of colors keeps for itself.
- **Fill Patterns**, **Line Patterns** and **Line Ends**, the masters that draw a pattern or a line end.

Click a branch or a folder to open or close it. A page, a group and a layer open with the arrow at their left, or with a double-click. A group has its own **Shapes** folder with its members.

A layer opens on the shapes that are on it, members of groups too. A layer with no shape has no arrow. A page with many shapes is read in parts, and the list fills in as it goes.

Shapes, layers, styles and masters are listed by name, as text: `Sheet.10` stands before `Sheet.2`. Pages keep their own order. A shape with no name shows as `Sheet.` and its ID. A branch with nothing in it is not shown, except those of patterns.

## Go to a page or a shape {#select}

- Click a page: the drawing area shows it, as a click on its page tab does.
- Click a shape, in a **Shapes** folder or under a layer: DiaCraft shows its page, selects the shape alone and brings it into view. A member of a group is selected inside its group, also when the group is set to Group only.

The row of a shape you select on the page is marked, when its folder is open. A shape locked against selection, or on a layer that is locked or hidden, is not selected, and the status bar says so. This holds for a member of a group too.

## Menus of shapes and layers {#menus}

Right-click a shape's row to select the shape and open its menu:

- **Shape Data...** opens the [Shape Data pane](topic:shape-data).
- **Layer...** opens [Assign to Layer](topic:layers).
- **Delete Shape**, one step to undo.
- **Show ShapeSheet** opens the [ShapeSheet window](topic:shapesheet-window).
- **Rename** types a new name.

A shape that cannot be selected, such as one on a locked layer, has the first three rows grayed.

A layer's row has:

- **Visible** shows or hides the layer.
- **Active** makes new shapes join the layer. It is grayed for a locked layer.
- **Delete Layer** removes the layer and keeps its shapes.
- **Rename** types a new name.

With the keyboard, move to a row and press Shift+F10 or the Menu key.

A master's row also has **Edit Master**, which a double-click does too, and **Delete Master**: see [Edit a master](topic:edit-masters#edit).

## Menus of the drawing, pages and layers {#page-menus}

These rows have menus too:

- The drawing: **Properties...**, [Protect Document...](topic:locked-shapes#document) and **Show ShapeSheet**.
- **Foreground Pages** or **Background Pages**: **Insert Page...**, for a page of that type, and **Reorder Pages...**
- A page: **Page Setup...**, **Ruler & Grid...**, **Delete Page** and **Show ShapeSheet**.
- A **Layers** folder: **Layer Properties...** See [Put shapes on layers](topic:layers).
- **Styles** and each style: [Define Styles...](topic:styles). A style also has **Delete Style**.
- **Masters**: **New Master...** and [Show Document Stencil](topic:shapes-window#document-stencil).
- **Fill Patterns**, **Line Patterns** or **Line Ends**: **New Pattern...** A pattern: the rows of [Make your own patterns](topic:own-patterns).

## Rename with F2 {#rename}

Click a page, a shape, a layer, a master, a pattern or a style you made, or move to its row with Tab, and press F2. Type the name, then press Enter or Tab, or click elsewhere. Press Esc to leave the old name.

When DiaCraft cannot take a name, such as one that another shape has, the box stays and the status bar says why. Type another name, or press Esc. If you click elsewhere without changing what is in the box, the old name stays.

- A shape takes a new name, not new text.
- Formulas and links that read the shape by its old name read it by `Sheet.` and its ID, so no value changes.
- Folders and built-in styles keep their names.
- Two shapes of one level cannot have one name.

## Open a ShapeSheet {#shapesheet}

Right-click the first row, a page, a style or a master, and choose **Show ShapeSheet**.

A master opens the sheet of its first shape, where its cells are. Other rows open their own.

The sheet opens in [the ShapeSheet window](topic:shapesheet-window), under the drawing area.

---
id: the-developer-tab
title: The Developer tab
summary: Turn on the Developer tab, open a shape's ShapeSheet, combine shapes, protect them and open Drawing Explorer. Its macro and control groups are grayed.
keywords: developer tab, developer, turn on developer, shapesheet, show shapesheet, operations, union, combine, protection, drawing explorer, macros, code, add-ins, controls, stencil
description: Turn on the Developer tab to open ShapeSheets, combine and protect shapes and use Drawing Explorer. Its code, macro and form control groups are grayed.
---
The Developer tab is for people who build shapes and stencils: it reaches the cells behind each shape and the tools that make new shapes from old ones. It is off until you turn it on.

## Turn the tab on {#turn-on}

1. Choose **File**, then **Options**.
2. Choose **Customize Ribbon**.
3. Tick **Developer** in the list of main tabs, and choose OK.

The tab shows after View. Untick the box to hide it again. While the tab is on, the right-click menus of a shape and of the page start with **Show ShapeSheet**. They do too with [Run in developer mode](topic:options#advanced).

## Shape Design {#shape-design}

- [Show ShapeSheet](ctl:ShowShapeSheet) opens the ShapeSheet of the shape selected, or of the page when no shape is selected. Its arrow chooses [Shape](ctl:ShowShapeSheetShape), [Page](ctl:ShowShapeSheetPage) or [Document](ctl:ShowShapeSheetDocument). See [The ShapeSheet Design tab](topic:shapesheet-design-tab).
- [Drawing Tools](ctl:DeveloperDrawingTools) draws rectangles, ellipses, lines, freeforms, arcs and pencil lines. The button is named for the tool it draws, Rectangle at first. See [Draw shapes with the drawing tools](topic:draw-shapes#tools).
- [Operations](topic:shape-operations) makes new shapes from the shapes selected: Union, Combine, Fragment, Intersect, Subtract, Join, Trim, Offset and Update Alignment Box. The same menu is on the Draw tab, with Fit Curve as well.
- [Group](ctl:ObjectsGroupMenu) groups and ungroups shapes, as Home, Arrange, Group does.
- [Protection](ctl:ShapeProtection) locks shapes against moving, sizing, deleting and other changes. See [Lock and protect shapes](topic:locked-shapes#dialog).
- [Behavior](ctl:ShapeBehavior) sets what a click on the shapes selected picks, and how a group takes a shape dropped on it. See [Change a group's members and behavior](topic:group-behavior#dialog).

**Shape Name** is grayed. To rename a shape, select it in [Drawing Explorer](topic:drawing-explorer#rename) and press [F2](key:F2).

## Show/Hide {#show-hide}

[Drawing Explorer](ctl:DrawingExplorer) opens a pane with a tree of the drawing: its pages, styles, masters and patterns. Choose a page there to show it, or right-click the drawing, a style or a master to open its ShapeSheet.

[Master Explorer](ctl:MasterExplorer) opens a pane with the shapes of the master in front. It is grayed while the drawing is in front: see [Find the parts of a master](topic:edit-masters#explorer).

[Document Stencil](ctl:DocumentStencil) shows or hides the stencil of the drawing's own masters in the Shapes window: see [The Document Stencil and master names](topic:edit-stencils).

## Stencil {#stencil}

[New Stencil (US Units)](ctl:NewBlankStencilUS) and [New Stencil (Metric)](ctl:NewBlankStencilMetric) make an empty stencil that is open for editing, and show it in the Shapes window. See [Stencils in the Shapes window](topic:edit-stencils#window).

## Grayed groups {#not-yet}

- The **Code** group: DiaCraft does not run or record macros, and a drawing's macros do nothing in it.
- The **Add-ins** and **Controls** groups.
- The **Tools** group.

Each of these is grayed, and its tip says "Not available yet".

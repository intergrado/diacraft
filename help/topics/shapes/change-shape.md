---
id: change-shape
title: Change a shape into another
summary: Replace the shapes selected with another master from Change Shape, keeping their text, data, look, place and connectors.
keywords: change shape, replace shape, swap shape, switch shape, convert shape, master, rectangle to ellipse, decision, keep text, keep connectors
description: Turn the shapes you select into another master in DiaCraft with Change Shape, and keep their text, data, colors, place and the connectors glued to them.
---
[Change Shape](ctl:ReplaceShape), in the Editing group of the Home tab, replaces the shapes you select with another master: a process step becomes a decision, a rectangle an ellipse. The shapes keep what you gave them, so you need not draw them again.

## Change shapes {#change}

1. Select the shapes to change.
2. Open [Change Shape](ctl:ReplaceShape). It lists the masters of every stencil open in the Shapes window that the shapes can become.
3. Choose a master.

All the shapes selected change in one step of Undo, and stay selected. It is grayed while nothing is selected.

## What the new shape keeps {#keeps}

- Its place and angle, its place in front of or behind other shapes, and its layers.
- Its text, its shape data, its hyperlinks and the fill, line and text format you gave it.
- The theme of the page, when it followed it.
- Its data graphic, with every item at its usual place round the new shape.
- Its name, when you gave it one.
- Its connectors: an end glued to a connection point goes to the new shape's point nearest the old one, and an end glued to the whole shape stays glued.
- Its place in a container, a list or a callout, and its comments.
- The milestones and marks that stand on it, when it is a timeline.

Its outline and its connection points are the new master's. Its size is the new master's when the old shape had its own master's size, and stays as it was when you had resized it.

A drawing made with an earlier version of DiaCraft keeps the shapes it was made with, their connection points too. To renew one, change it to the same shape: select it, open Change Shape and choose the master of the same name.

A shape drawn along a line, such as a road or a block arrow, keeps its two ends and takes the new master's thickness. A connector or a line that becomes one is filled as the new master is, unless you gave it a fill of its own.

The changed shape gets a new ID, the next free one on the page, and the formulas of the page that named the old shape name the new one. The links that went to the old shape go to the new one, and an issue you told Check Diagram to ignore stays ignored.

## When a shape is not changed {#skipped}

A shape is left as it is, and the status bar says why, when:

- It is a line or a connector and the master is not, or the other way round.
- It is a picture or a guide.
- It is a part of a group made from one master: change the whole group, or ungroup it first.
- It is a group of shapes you made: change the shapes inside it, or ungroup it first.
- It shows a data graphic that is missing from the drawing: choose **No Data Graphic** for the shape first.
- It is locked against being replaced, or on a locked layer.

When none of the shapes can change, nothing happens and the status bar says why. A drawing or a page can also be locked against replacing shapes: then Change Shape is grayed or refused.

## Limits {#later}

The list shows every master that fits, not only the ones related to the shapes selected. A group master's shapes are the new master's: what you edited inside the old group is not kept.

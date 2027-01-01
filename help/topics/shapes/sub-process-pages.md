---
id: sub-process-pages
title: Sub-process pages
summary: Give a step of a process a page of its own, link a shape to a page, move steps out to a new page, and open a page from its shape.
keywords: sub-process, subprocess, sub process, process page, step page, create new, link to existing, create from selection, drill down, collapsed, marker, decompose
site: no
---
A step of a large process can have a page of its own. The Subprocess group on the Process tab makes such a page, links a shape to one, and moves shapes out to one.

The tie between the shape and its page is an ordinary hyperlink, so it works in other programs that read the file.

A control is grayed where it cannot work, and its tip says why, such as **Select a shape first.**

## Make a page for a step {#make}

Select one shape and click [Create New](ctl:SubprocessCreateNew).

- A page is added after the other pages, set up like the page you are on. It is named after the shape's text, and a shape with no text is given the page's name.
- You stay on the page you were on, with the shape selected.
- A BPMN task becomes a collapsed sub-process.
- Choosing it again makes another page and leads the shape to it. The first page stays.

## Link a shape to a page {#link}

Select one or more shapes and open [Link to Existing](ctl:SubprocessLinkToExisting). Under **Pages in This Document** choose a page. A tick marks a page that every selected shape links to. A second choice replaces the link.

- [Browse to Other Document...](ctl:SubprocessBrowseToOtherDocument) links the shapes to a file. DiaCraft does not open such a link, and the browser version grays it.
- [Edit Link](ctl:SubprocessEditLink) opens the Hyperlinks dialog of the one selected shape. See [Add hyperlinks to shapes](topic:add-hyperlinks).

## Move steps out to a page {#move}

Select two or more shapes, or a container, and click [Create from Selection](ctl:SubprocessCreateFromSelection).

- The shapes move to a new page, and one shape takes their place. It is linked to the page, and the connectors that crossed to the moved shapes end on it.
- A connector between two moved shapes goes with them.
- A BPMN pool stays on the page you are on. The shapes move without their pool and lanes.
- The shapes of a cross-functional flowchart arrive in a copy of that flowchart, each in its own lane and phase. When a file does not say which shapes are its lanes, they arrive without the swimlanes, and the status bar says so.
- A lane or a phase alone is not moved, and the status bar says so.

## Open a page and go back {#open}

A shape with a page of its own has a small square with an arrow at its lower right corner. Click it with the Pointer Tool, or in Presentation Mode, to open the page. A tap does the same. Hold the pointer over it to read the page's name. The square is not printed or exported in a picture.

By keyboard, select the shape, press [Tab](key:Tab) until the square is focused, and press [Enter](key:Enter). Ctrl and click on the shape, or its right-click menu, open the page too.

To go back, choose [Undo](cmd:edit.undo), since opening a page is a step, or click the page's tab.

## Delete a page or a shape {#delete}

Deleting a page keeps the shapes that lead to it. The status bar says how many still link to it, and their squares go until you undo. Deleting a shape keeps its page.

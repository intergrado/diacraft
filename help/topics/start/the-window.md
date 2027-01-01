---
id: the-window
title: The DiaCraft window
summary: The parts of the window: the title bar, the ribbon, the Shapes window, the drawing area, the page tabs, the status bar, the panes and the File view.
keywords: window, layout, parts, screen, tour, title bar, search, find a command, quick access toolbar, save, undo, redo, ribbon, shapes window, drawing area, page, canvas, page tabs, status bar, panes, task panes, shapesheet, file view, backstage
site: no
---
The window has the same parts in the desktop app and in the browser version. From the top, they are:

- the title bar;
- the ribbon;
- a row of tabs, one for each open drawing, when more than one is open;
- the drawing area, with the Shapes window at its left and the panes at its right;
- the page tabs, with the lower scroll bar at their right, and the status bar.

The drawing area has a scroll bar at its right. See [Scroll the page](topic:zoom-and-pan#scroll).

The File view takes the whole window when you open it.

## The title bar {#title-bar}

The strip at the top holds, from the left:

- The Quick Access Toolbar, described below.
- The drawing's name and then DiaCraft's, such as *Drawing1 - DiaCraft*. A star in front of the name means the drawing has unsaved changes.
- **Search**, a box that finds commands and leads into help. See [The Search box](#search).
- **Comments**, which opens and closes the Comments pane. A number on it says how many comments the drawing holds.
- **Account**, which is grayed.

When DiaCraft draws the window's frame itself, the window's own buttons are at one end of the bar. Then drag an empty part of the bar to move the window, and double-click it to fill the screen or bring the window back.

## The Search box {#search}

Type a few words and choose what DiaCraft finds. Click the box, or use [Search](cmd:window.search). In a window too narrow for the box, a magnifier at the right of the title bar takes its place, and it opens the box over the bar.

### What the list shows {#search-list}

Before you type, the list shows up to five commands you last ran from the box, newest first, then up to five of your recent drawings. As you type, it shows up to five commands, then **Search help for** your words, then the recent drawings whose names hold every word.

A command matches when each word you type starts a word of its name, of its tab or group, or of one of its keywords, so *add image* finds Pictures. When nothing matches, a word of five letters or more may have one small mistake.

Commands of tabs that are not showing are found too. A control that does nothing, a command that needs a value typed, and a command that only a program can use are not listed.

A grayed row cannot run now: point at it, or choose it, to see why. A command that finds nothing to change says so in the status bar. A row with an arrow at its end holds more. A menu opens its items at the side; a gallery or a color menu opens its tab and drops there.

In a translated window, the box finds a command by its name in the display language, and also by its English name and search words. A command with no translated name shows in English.

### Use the keys {#search-keys}

- [Down](key:Down) and [Up](key:Up) move through the rows. [Enter](key:Enter) runs the row reached, or with none reached the first command.
- On a split button's row the box runs the button, unless you moved to the row with the arrows: then [Enter](key:Enter) or [Right](key:Right) opens its list.
- [Right](key:Right) opens a menu row's list, and [Left](key:Left) closes it.
- [Esc](key:Escape) closes the list and keeps your words. Press it again to empty the box and go back to where you were.
- [Tab](key:Tab) moves the keyboard on to the next control, and [Shift+Tab](key:Shift+Tab) to the one before.
- [F1](key:F1) on a row opens the help of its command, and the list stays open.

### What a command acts on {#search-context}

The box keeps your selection, and the text you are editing with its selected characters. A command you run from the box acts on them, so [Bold](ctl:Bold) from the box makes the selected words bold and the text edit goes on. Choosing **Search help for** your words opens the Help pane's search.

## The Quick Access Toolbar {#quick-access-toolbar}

Buttons at the left of the title bar, whatever tab is open. They can stand in a row below the ribbon instead, or be hidden ([Show it below the ribbon](topic:the-ribbon#qat-place)). A new window has these three, and you can add more ([Add a button](topic:the-ribbon#qat-add)):

- [Save](cmd:file.save) saves the drawing to its file. A drawing that has no file asks for a name and a type first.
- [Undo](cmd:edit.undo) takes back your last change, and [Redo](cmd:edit.redo) makes it again ([Ctrl+Y](key:Cmd+Y) too). Each names its step, such as Undo Drop On Page. Undo also selects what was selected before the step, on the page you saw then, and Redo what was selected right after it. After the Undo of a dropped shape, nothing is selected.
- The arrow beside Undo, [Undo Several Steps](cmd:window.undoList), takes back several steps at once. It opens a list of your steps, newest first, and the foot says how many a press takes back, such as Undo 3 Actions. The list is grayed while there is nothing to undo, and Redo has no list.
  - Point at a row, and it and every row above it are marked, then click. The foot of the list says how many steps that takes back.
  - By keyboard, [Up](key:Up), [Down](key:Down), [Page Up](key:PageUp), [Page Down](key:PageDown), [Home](key:Home) and [End](key:End) move the mark, and [Enter](key:Enter) takes the steps back.
  - [Esc](key:Escape) or a click elsewhere closes the list and changes nothing.

The arrow after the buttons, **Customize Quick Access Toolbar**, lists common commands to add or take away ([The arrow](topic:the-ribbon#qat-arrow)). Buttons that find no room stand in a menu under **More Controls**. Its KeyTips are in [The ribbon and its tabs](topic:the-ribbon#keytips).

## Repeat {#repeat}

[Repeat](cmd:edit.repeat) does your last action again, in a step of its own. Press [F4](key:F4), or press [Ctrl+Y](key:Cmd+Y) or the button beside Undo when there is nothing to redo. The button then reads **Repeat** and the name of the step, or **Can't Repeat** in gray.

- A shape drawn with a tool, a text box and a picture inserted come again at the same place and in the same size. On another page they come at the same place there.
- A format of a shape or its text, an order, Align and Distribute go again on the shapes selected. So does a size, place or angle typed in **Size & Position**.
- A copy made by dragging with Ctrl goes on by the same way. Drag a copy one inch to the right, press F4 three times, and four copies stand in a row, one inch apart. Duplicate and Paste make one copy more.
- Words typed into a shape, once you have closed its text, go into every shape you have selected, in place of its own words. With nothing selected, the status bar says so.
- A move, Rotate Left and Right, the flips, a shape dropped from a stencil, Delete, Cut, Undo, a change of pages and a layout are not repeated.
- Only what you did in this window counts. After a change that a program made, the button reads **Can't Repeat**.

## The ribbon {#ribbon}

Under the title bar, **File** and the tabs, from Home to Help. Some tabs come only while they are needed, such as Org Chart while the drawing holds an organization chart. **Share** and **Comments** at the right end of the tab row are grayed: use the Comments button of the title bar. See [The ribbon and its tabs](topic:the-ribbon).

## The Shapes window {#shapes}

At the left of the drawing area, the Shapes window holds the open stencils and their shapes, which you drag onto the page. [Shapes](ctl:ShapesWindow) in View, Task Panes minimizes it to a narrow strip and brings it back. See [Use the Shapes window](topic:shapes-window).

## The drawing area {#drawing-area}

The page you draw on, with rulers along its top and left and the grid behind the shapes. Right-click the page or a shape for its menu.

From the keyboard, [Shift+F10](key:Shift+F10) or the Menu key opens the menu of the first shape selected, at its middle. When nothing is selected, it opens the page's menu just below where you last clicked the drawing area. [Esc](key:Escape) closes the menu.

See [Zoom and move around the page](topic:zoom-and-pan) and [Use the drawing grid and the rulers](topic:use-the-grid#ruler-grid).

## The tabs of the drawings {#drawing-tabs}

Above the drawing area, one tab for each open drawing, or for each window of it. The row shows from two tabs on. Choose a tab to go to its drawing. See [Work with several drawings at once](topic:several-drawings).

## The page tabs {#page-tabs}

Under the drawing area, one tab for each page: click a tab to show its page, and drag it to move the page. Background pages come last, after a line.

**All** lists every page, and **Insert Page**, the plus after it, adds one set up like the page on view and shows it. Right-click a tab to insert, delete, rename or duplicate a page, or to reorder the pages. See [Work with pages and the page tabs](topic:page-tabs).

## The status bar {#status-bar}

The strip at the foot of the window shows the page number, the size of the one shape selected and the zoom. **Snap on** or **Snap off** says whether shapes snap as you drag them: click it to change it.

A small mark with a number means DiaCraft could not show part of the drawing exactly as the file says: click it for the notes. See [Read and use the status bar](topic:status-bar).

## The panes {#panes}

The panes open at the right of the drawing area: Size & Position, Format Shape, Pan & Zoom, Drawing Explorer, Shape Data, Comments, Accessibility and Help. View, Task Panes opens Size & Position, Pan & Zoom and Shape Data, and [F3](key:F3) opens Format Shape. See [Open and arrange the task panes](topic:task-panes).

Drag the title of a pane to an edge of the drawing area to dock it there: at the left, the right, the top or the bottom. Each pane has a close button and a menu, which lets it hide by itself, float or share a space with another pane. Drag the edge of the panes to size them.

## The ShapeSheet window {#shapesheet}

[Show ShapeSheet](ctl:ShowShapeSheet) on the Developer tab, or the shape's menu, opens the cells of a shape, a page or the drawing in a tab under the drawing area. While it has the keyboard, the ShapeSheet Design tab shows. See [The ShapeSheet window](topic:shapesheet-window).

## The File view {#file-view}

**File** opens the File view. Its rail at the left has **Home**, **New**, **Open**, **Info**, **Save**, **Save As**, **Print**, **Export** and **Close**. **Back**, or [Esc](key:Escape), returns to the drawing.

At the rail's foot are **Account**, which is grayed, and **About**, which shows DiaCraft's version. Then come **Feedback**, which opens a new issue in your browser ([Get help](topic:get-help#report)), and **Options**. See [The File view](topic:the-file-view).

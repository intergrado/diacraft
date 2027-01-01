---
id: task-panes
title: Open and arrange the task panes
summary: Open and close the panes, dock them at any side of the drawing, let them hide by themselves, share a space or float, move one to another screen, and size them.
keywords: task panes, panes, dock, docking, dock at left, dock at top, autohide, auto hide, hide, strip, autofit, float, floating, float window, dock window, second screen, monitor, f6, stack, share, tabs, move up, move down, width, height, resize, size & position, format shape, pan & zoom, drawing explorer, shape data, comments
description: Open DiaCraft's task panes, dock them at the left, right, top or bottom of the drawing, let them hide by themselves, share a space or float over the drawing.
---
A task pane shows one thing about your drawing, such as the size of the shape selected or the comments. You keep it open while you work on the page. The panes open at the right of the drawing area, and you can put each of them at another side.

## The panes and where they open {#open}

| Pane | Opens from |
|---|---|
| Size & Position | View, Task Panes, [Size & Position](ctl:SizeAndPositionWindow) |
| Format Shape | [F3](key:F3), or **Format Shape** in a shape's right-click menu, with a shape selected |
| Pan & Zoom | View, Task Panes, [Pan & Zoom](ctl:PanAndZoomWindow), or the status bar's Pan & Zoom Window button once ticked |
| Drawing Explorer | [Drawing Explorer](ctl:DrawingExplorer) on the Developer tab |
| Shape Data | View, Task Panes, [Shape Data](ctl:ShapeDataWindowShowHide), or [Shape Data Window](ctl:ShapeDataWindow) on the Data tab |
| Shape Data Sets | **Shape Data Sets...** in the Shape Data window's right-click menu |
| Comments | [Comments Pane](ctl:CommentsPaneSplitButton) on the Review tab, or **Comments** in the title bar |
| Accessibility Assistant | [Check Accessibility](ctl:AccessibilityChecker) on the Review tab |
| Help | [Help](ctl:Help) on the Help tab |
| External Data | [External Data Window](ctl:ExternalDataWindow) on the Data tab. [The External Data window](topic:external-data-window) opens below the drawing |

A box in the Task Panes menu is ticked while its pane is open: choose it again to close the pane. **Navigation**, the last row of that menu, is grayed, and its tip says "Not available yet". The Developer tab shows once you tick it in File, Options, Customize Ribbon: see [Set DiaCraft's options](topic:options#customize-ribbon).

When a key opens a pane, the keyboard goes to the pane's title. [Tab](key:Tab) moves on through the pane, and [Esc](key:Escape) goes back to the drawing with your selection kept.

To close a pane, choose the cross at the right of its title. The title of Size & Position holds the name of the shape selected.

## Dock a pane at a side of the drawing {#dock}

Drag the pane's title to an edge of the drawing area. When the pointer is just inside the edge, the pane shows in its place there and the page moves aside. Let go to leave it there.

- The pane docks at the left, the right, the top or the bottom.
- Press [Esc](key:Escape) while you drag to put the pane back where it was.
- Or open the pane's menu, the button with three dots, and choose **Dock at Left**, **Dock at Right**, **Dock at Top** or **Dock at Bottom**. A right-click on the title opens the same menu.

The Shapes window and the External Data window dock in the same way. For the Shapes window, right-click its heading to open the menu.

At the left, above and below the drawing the title of a pane runs up its left edge.

## Stack the panes {#stack}

Several panes can dock at one side. At the left and the right they stand one above another, and above and below the drawing side by side. A pane that opens goes to the end of the side it was docked at last.

Drag the line between two panes to make one larger and the other smaller. A pane keeps a least size. Double-click the line to make the panes equal again. With the keyboard, move to the line with Tab and press an arrow key.

## Let two panes share a space {#share}

Each pane's title has a menu, the button with three dots named after the pane, such as **Size & Position options**. For docked panes it holds:

- **Share a space with**, followed by the name of each other docked pane. The pane joins that pane's space, and the space shows tabs along its bottom, one for each pane. Choose a tab to bring its pane to the top.
- **Take a space of its own**, which takes the pane out of a shared space. It is grayed while the pane has a space to itself.
- **Move the space up** and **Move the space down**, which move the pane's whole space one place. Above and below the drawing they are **Move the space left** and **Move the space right**. Each is grayed at the end of the row.
- **Close**, which closes the pane.

## Let a pane hide by itself {#hide}

Choose **AutoHide** in the menu of a docked pane. The pane folds to a narrow strip with its title, and the drawing has the room.

- Rest the pointer on the strip, or click it, to open the pane over the drawing. The page does not move.
- Move the pointer away, and the pane folds again after a moment. It stays open while you type in it or a list of it is open.
- With the keyboard, press [F6](key:F6) until the pane opens. With a finger, tap the strip, and tap beside the pane to fold it.
- Choose **AutoHide** again to turn it off.

In a small window, panes at opposite sides fold in the same way when the drawing would have no room between them. They come back when the window is larger.

## Float a pane over the drawing {#float}

A pane can float over the drawing in a frame of its own, apart from the docks. The Shapes window floats the same way.

- Drag the pane's title away from the edges and let go over the drawing.
- Or open the pane's menu and choose **Float Window**.
- Move a floating pane by its title. Drag an edge or a corner to size it.
- Double-click its title, or choose **Dock Window** in its menu, to put it back at the side it was docked at last.
- With the keyboard, press [F6](key:F6) until a pane's menu button has the focus, then [Alt+Space](key:Alt+Space) to open its menu. The first row is Float Window or Dock Window: press Enter on it.

A floating pane stays whole inside the DiaCraft window, even when the window gets smaller. It goes back to its place when the window is larger again. A pane you close while it floats floats again where it stood when you open it. The Help pane does not float.

**AutoFit**, in the menu of Size & Position and Shape Data, makes the floating pane as high as its rows. It is on at first for Size & Position. When you change the height of the pane by an edge, AutoFit turns off.

## Move a pane to another screen {#outside}

A pane can leave the DiaCraft window and stand beside it, or on another screen. The drawing then has the whole window.

- Drag the pane's title past the edge of the DiaCraft window and let go.
- Or float the pane, open its menu and choose **Move Out of the Window**.
- To bring it back, drag its title over the DiaCraft window and let go. Or choose **Move Back Into the Window** in its menu.
- Double-click its title to dock it.

The pane works as before. Shortcuts such as [Ctrl+Z](key:Cmd+Z) act on the drawing while the pane is in front. To move or delete shapes with the keyboard, choose the drawing first.

The pane stays in front of the DiaCraft window, and goes away while that window is minimized. On a Mac it is also hidden while you work in another app. It closes with DiaCraft.

It comes back into the window when you unplug its screen. While a dialog is open, a pane that covers the DiaCraft window goes away, and it returns when you close the dialog.

The Shapes window moves out in the same way, by its heading. Drag its shapes to the page from there. The Help pane stays in the DiaCraft window.

In a browser, and on Linux with Wayland, every pane stays in the window. On such a Linux desktop, start DiaCraft with `env -u WAYLAND_DISPLAY diacraft` to move a pane out.

## Change the width or the height {#width}

Drag the edge of the panes that lies at the drawing. At the left and the right the panes are 280 points wide when they first open. They can be from 200 points up to 45% of the window's width, and no more than 460 points. Above and below the drawing they can take up to half the height.

To make room for the drawing, close the panes you do not need, let two of them share a space, turn on AutoHide, or float one.

## What DiaCraft keeps {#kept}

DiaCraft remembers how you arrange the panes, and shows them so the next time you start it: where each is docked or floats, its size, its tabs, AutoHide and AutoFit. A pane that shows the result of a check or a comparison starts closed. With two DiaCraft windows open, the next start has what you changed last.

The arrangement belongs to DiaCraft and not to a drawing. Every drawing shows the same panes. Opening or moving a pane does not mark the drawing as changed and adds nothing to the undo list.

The changes you make in a pane are edits like any other, and [Undo](cmd:edit.undo) takes them back one at a time.

A program that drives DiaCraft arranges the panes with the commands the pane's menu and its tabs run. They are [Dock a Pane](cmd:window.paneDock), [AutoHide](cmd:window.paneAutoHide), [AutoFit](cmd:window.paneAutoFit), [Show a Pane's Tab](cmd:window.paneTab), [Move a Pane's Space](cmd:window.paneMove) and [Float Window](cmd:window.paneFloat).

---
id: windows-of-a-drawing
title: Open a drawing in several windows
summary: Open the same drawing in more than one window, switch between the windows with tabs, a menu or keys, and close a window.
keywords: new window, windows, switch windows, next window, previous window, close window, tabs, several windows, second window, same drawing, view tabs, ctrl+tab, ctrl+f6, f6
site: no
---
A drawing can be open in several windows at once. Each window has a page, a zoom and a selection of its own. Every window shows every change you make in any of them. Use a second window to work on one page while you look at another.

## Open a window {#new}

Choose [New Window](ctl:WindowNew). The new window opens on the page you are looking at, at the same zoom, with the same boxes and nothing selected, and comes to the front. It needs an open drawing. A drawing has at most eight windows.

With one window, the drawing is named as it always was. With several, each window is the name, a colon and a number: `plan.vsdx:2`. A new window takes the next number. When a window closes, the numbers after its own go down by one.

## The row of tabs {#tabs}

With two or more windows, a row of tabs shows above the drawing, one tab for each window and each [master you edit](topic:edit-masters#window). The windows of one drawing stand together, in the order they were opened, and other drawings have their tabs in the same row. Choose a tab to show its window. The tab in front is marked.

A name that is too long for its tab is cut before its number, so the number always shows. The row scrolls when the tabs do not fit. The page tabs below the drawing belong to the window in front.

## What each window keeps {#keeps}

| Each window keeps | Every window shares |
|---|---|
| The page on view | The shapes, and the undo and redo list |
| The zoom and the middle of each page | The mark that the drawing has unsaved changes |
| The selected shapes and the open text box | AutoConnect and Snap & Glue |
| A drag that is under way | The tool, the Format Painter, the panes and the dialogs |
| Ruler, Grid, Page Breaks, Guides, Connection Points | |

The file keeps the boxes of the window with the lowest number. A box turned in another window changes that window alone, not the drawing.

Undo and Redo work on the drawing, whichever window you use. When you change the page or the shapes in one window, the others show the result when you switch to them. To see several windows at once, [put them side by side](topic:windows-side-by-side).

## Switch windows {#switch}

[Switch Windows](ctl:WindowSwitchWindowsMenuWord) lists the windows of every open drawing in the order of the tabs, with a tick on the one in front. Choose a name to show that window. The Switch Windows button at the right of the status bar opens the same list.

In the ribbon's list, KeyTips number the first nine windows: press Alt, W, W, then a number from 1 to 9.

| To show | Windows and Linux | A Mac | The browser version |
|---|---|---|---|
| The next window | [Ctrl+F6](key:Cmd+F6) or [Ctrl+Tab](key:Ctrl+Tab) | [Command+F6](key:Cmd+F6) | [Ctrl+F6](key:Cmd+F6) |
| The window before | [Ctrl+Shift+F6](key:Cmd+Shift+F6) or [Ctrl+Shift+Tab](key:Ctrl+Shift+Tab) | [Shift+Command+F6](key:Cmd+Shift+F6) | [Ctrl+Shift+F6](key:Cmd+Shift+F6) |

The keys go round: after the last window comes the first. They work while you type in a shape, and send the text first. A browser keeps Ctrl+Tab for its own tabs. A Mac keeps Control+Tab and Control+F6 for itself, so those keys are not in the last two columns.

## Open a group in a window of its own {#group}

A window can show the shapes of one group alone, as large as they fit. Right-click the group, choose **Group**, then **Open** with the group's name. Some groups open their window at a double click. The tab shows the group's name and **GROUP** in angle brackets.

- The paper has no edge. The group's own figure and words, and the rest of the page, are not shown.
- What you draw, drop or paste there goes into the group.
- Undo works on the whole drawing.
- A command that shows or adds a page brings the window of the page to the front.
- A command that lays out a whole page is refused: use it in the drawing's window.

When you delete the group or take it apart, its window closes. A [locked group](topic:locked-shapes#groups) opens too, but takes no new shape.

## Close a window {#close}

Choose the cross on a tab, or the last row of the Switch Windows list, **Close Window**. You can also press [Ctrl+F4](key:Ctrl+F4) or [Ctrl+W](key:Cmd+W) on Windows and Linux, and [Command+W](key:Cmd+W) on a Mac. A browser keeps Ctrl+W for its own tabs: choose the cross there. In a [window of its own](topic:files-in-the-browser#own-window), DiaCraft gets the key.

While the drawing has other windows, only this one closes. Nothing is asked, because no change is lost.

The last window of a drawing closes the drawing. If it has changes that are not saved, DiaCraft asks about them first: see [Close a drawing](topic:save-a-drawing#close).

Opening another drawing, with New or Open, closes no window. The drawing comes in a tab of its own: see [Work with several drawings at once](topic:several-drawings).

---
id: several-drawings
title: Work with several drawings at once
summary: Open several drawings in one window, each in a tab of its own, switch between them, copy from one to another, and close them.
keywords: several drawings, tabs, tab, two drawings, open drawings, switch, next drawing, close tab, already open, many files, multiple documents, copy between drawings, ctrl+tab, ctrl+f6, ctrl+f4, ctrl+w
site: no
---
Each drawing you open has a tab of its own in the DiaCraft window. New and Open never close or replace a drawing you are working on, so they ask nothing.

## Open another drawing {#open}

Choose [New](cmd:file.new), [Open](cmd:file.open), a template, a sample or a recent drawing. The drawing opens in a new tab, in front of the others.

You can also drop files on the window, or on the page in the browser version: each drawing among them gets a tab, in the order you dropped them. A file that you [double-click](topic:open-a-drawing#double-click) in your file manager gets a tab too.

- The blank drawing that DiaCraft starts with gives way while you have changed nothing in it. It leaves no empty tab.
- A file that is open already is not opened again. Its tab comes to the front, with your changes, and the status bar says that it is open already.
- **Open a copy** and a template file always start a new drawing.

At most 20 drawings can be open. DiaCraft then says so: close one to open another. If there is too little memory for one more drawing, closing a drawing makes room.

## The row of tabs {#tabs}

With two or more tabs, a row shows above the drawing. The drawings stand in the order you opened them. A drawing that you opened [in several windows](topic:windows-of-a-drawing) has a tab for each window, side by side.

- A star in front of a name means that the drawing has changes that are not saved.
- Two files of the same name also show their folders, such as `plan.vsdx (north)`. Point at a tab to see the whole path.

## Put the tabs in order {#order}

Drag a tab along the row. The drawing moves with all its windows, and a line shows where it will land. Press [Esc](key:Escape), or let go off the row, to keep the old order. At an end of a long row, rest the pointer there and the row scrolls.

Right-click a tab for its menu: **Close**, **Close Others**, **New Window** and **Copy Path**. **Close Others** asks about each drawing with unsaved changes in turn, and **Cancel** stops there.

With the keyboard, move to a tab with the [Tab](key:Tab) key. The Left and Right arrows go along the row, [Enter](key:Enter) shows the tab, and [Delete](key:Delete) closes it. [Shift+F10](key:Shift+F10) opens its menu.

By touch, drag a finger along the row to scroll it. Hold a tab to open its menu, then slide your finger to move the tab.

A program moves a tab with [Move Tab](cmd:window.moveDrawing).

## Many tabs {#many}

When the tabs do not fit, the row scrolls and the **All tabs** button stands at its right end. It lists every window, the one in front ticked. Choose one to show it.

## Switch between drawings {#switch}

Choose a tab, or a name in the [Switch Windows](ctl:WindowSwitchWindowsMenuWord) list of the View tab or the status bar.

| To | Windows and Linux | A Mac | The browser version |
|---|---|---|---|
| Show the next tab | [Ctrl+F6](key:Cmd+F6) or [Ctrl+Tab](key:Ctrl+Tab) | [Command+F6](key:Cmd+F6) | [Ctrl+F6](key:Cmd+F6) |
| Show the tab before | [Ctrl+Shift+F6](key:Cmd+Shift+F6) or [Ctrl+Shift+Tab](key:Ctrl+Shift+Tab) | [Shift+Command+F6](key:Cmd+Shift+F6) | [Ctrl+Shift+F6](key:Cmd+Shift+F6) |
| Close the tab in front | [Ctrl+F4](key:Ctrl+F4) or [Ctrl+W](key:Cmd+W) | [Command+W](key:Cmd+W) | [Ctrl+W](key:Cmd+W) in a window of its own or in full screen; in a browser tab, the cross on the tab |

In the browser version, Ctrl+Tab and Ctrl+W work in a window of its own and in full screen. A browser tab keeps them: see [Files in the browser version](topic:files-in-the-browser#own-window).

Text you are typing goes to its drawing before the switch. While a dialog, a question, a file chooser or Presentation Mode is open, finish or close it first. In the browser version, no tab switches or closes while the browser is still saving a drawing.

Each drawing with unsaved changes has a [recovery copy](topic:reopen-drawings#recovery) of its own. The changes after the last copy are lost when a page dies: save often.

## What each drawing keeps {#keeps}

| Each drawing keeps | The window shares |
|---|---|
| The page on view, the zoom and the selection | The ribbon, the tool and the Format Painter |
| The undo and redo list | Which panes are open, and where |
| The stencils in the Shapes window | What you copied, and My Shapes |
| The star for unsaved changes, and the recovery copy | Your settings in Options |

A stencil file that is open in the drawing on view is open in the next drawing you open from a file too. A stencil you are editing stays with its drawing. The other drawings read its file as you last saved it.

## Copy from one drawing to another {#copy}

1. Select the shapes and choose [Copy](cmd:edit.copy).
2. Go to the tab of the other drawing.
3. Choose [Paste](cmd:edit.paste).

See [Copy and paste shapes](topic:copy-and-paste).

## Close a drawing {#close}

Choose the cross on its tab, press the tab with the middle button, or choose **Close** in the File view. If the drawing has changes that are not saved, DiaCraft asks about them first. The other drawings stay open. See [Close a drawing](topic:save-a-drawing#close).

When you close DiaCraft, it asks about each drawing with unsaved changes, one after another, and shows each as it asks. **Cancel** keeps all of them open.

## From a program {#programs}

A program opens a tab with [Open in a New Tab](cmd:window.openDrawing), which answers with the number of the drawing. Its `file.new` and `file.open` replace the drawing in front, with no question.

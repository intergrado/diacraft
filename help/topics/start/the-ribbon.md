---
id: the-ribbon
title: The ribbon and its tabs
summary: Open a tab, fold the ribbon away to the tab row, and use the menu a right click opens on its tabs or body.
keywords: ribbon, tab, tabs, tab row, collapse, fold, expand, quick access toolbar, customize, options, right click, menu
site: no
---
The ribbon runs across the top of the window, under the title bar. Each tab opens a page of groups, and each group holds the controls for one kind of work.

## Open a tab
Click a tab to show its groups. The tab you open stays until you choose another. If the window is too narrow to show all the tabs, open **More tabs** to choose one of the hidden tabs. A double click on a tab other than File folds the ribbon away to the tab row. Click a tab or **Expand the Ribbon** to show the groups again.

On the desktop, to try the translated tab row, close DiaCraft and set `display_language` in the `[interface]` section of `config.toml`, then reopen DiaCraft. Choose `"da"` for Danish, `"fr"` for French, `"de"` for German, `"it"` for Italian, `"es"` for Spanish or `"sv"` for Swedish. Use `"auto"` to follow a supported system language or `"en"` for English. This changes only the tab row, not the contents of the tabs or the language of your drawing.

## Fold the ribbon away {#fold}
The small control at the lower right of the ribbon body folds the ribbon to the tab row, and the control at the right end of the tab row unfolds it. [Collapse the Ribbon](cmd:window.ribbon) does the same from the ribbon's menu, and the command can also unfold it.

## The ribbon's menu {#the-ribbon-menu}
A right click on the tab row or on the ribbon body opens a menu with four rows:

- **Add to Quick Access Toolbar** is greyed: the toolbar cannot be changed yet.
- **Customize the Ribbon...** opens the Options dialog on Customize Ribbon.
- **Collapse the Ribbon** folds the ribbon to the tab row.
- **Hide Quick Access Toolbar** is greyed: the toolbar cannot be changed yet.

A right click on a tab opens the same menu.

## Customize the ribbon {#customize}
[Options](cmd:window.options) opens the Options dialog on Customize Ribbon when you choose **Customize the Ribbon...** in the ribbon's menu. The page lists the tabs and turns the Developer tab on or off for this window. The other sections of the dialog are listed and quiet.

## What the ribbon does not do yet
The Quick Access Toolbar holds Save, Undo and Redo. The tip of Undo names the step it would take back, such as Undo Drop On Page, and the tip of Redo the step it would put again. The toolbar cannot be changed: adding a command to it, hiding it and placing it below the ribbon are not built. The two menu rows that would do that are greyed. A control without a command is drawn quiet, and its tip says why.

---
id: the-ribbon
title: The ribbon and its tabs
summary: Open a tab, use the keys of the ribbon, fold it away to the tab row, and use the menu a right click opens on it.
keywords: ribbon, tab, tabs, collapse, fold, expand, quick access toolbar, customize, options, right click, menu, long menu, scroll, arrow, keytips, keyboard, alt, f10, access keys, language, display language, translation, german, french, spanish, italian, danish, swedish, portuguese, interface language
site: no
---
The ribbon runs across the top of the window, under the title bar. Each tab opens a page of groups, and each group holds the controls for one kind of work.

## Open a tab
Click a tab to show its groups. The tab you open stays until you choose another. If the window is too narrow to show all the tabs, open **More tabs** to choose one of the hidden tabs.

A double click on a tab other than File folds the ribbon away to the tab row. Click a tab or **Expand the Ribbon** to show the groups again.

## Show the ribbon in your language {#language}
DiaCraft's window comes in several languages. DiaCraft starts in your system's language when it is one of these, and in English otherwise.

1. Choose **File**, then **Options**, then **Language**.
2. Under **Display language**, choose **Use the system's language** or a language by its own name.
3. Choose **OK**. The window changes at once.

See [Set DiaCraft's options](topic:options#language). The command [Display Language](cmd:window.displayLanguage) does the same for a program that drives the window. For one run, start DiaCraft with `--lang de` or the variable `DIACRAFT_LANG`; in the browser version, add `?lang=de` to the page's address. Neither is saved.

The names of stencils and of their shapes stay in English. The text of your drawing and its language do not change.

## Use the keyboard {#keytips}
KeyTips are small boxes of one or two characters. They sit on the tabs, on File, on the buttons of the Quick Access Toolbar, on Search, and on the account, Share and the arrow that folds the ribbon away. Show them, then type what a box shows. How you show them depends on where DiaCraft runs:

- **Windows and Linux:** tap Alt alone or press [F10](key:F10).
- **The browser version:** press Alt and the period key together, or Control and the period key on a Mac. The key to press is the one where a US keyboard has the period, whatever your keyboard types there. Alt alone and F10 stay with the browser.
- **A Mac:** KeyTips are off until you turn them on. Choose File, Options, Advanced, Show KeyTips with, and pick Option or Shift+Option. Then tap that key. F10 does not show them on a Mac.

- A tab's key opens the tab and shows a box on each of its controls. `H` opens Home. While a container is selected, `JC` opens Container Format, and while the ShapeSheet window has the keyboard, `JS` opens ShapeSheet Design. A drawing with an org chart has `O` for Org Chart, and a page with swimlanes has `S` for Cross-Functional Flowchart.
- `L` opens the Developer tab and the boxes go: that tab has none, and what you type next goes to the drawing.
- `F` opens the File view and shows a box on each entry of its left column. A key does what a click on the entry does: `A` is Save As, `B` is About, `T` is Options. Esc leaves the File view. When the File view is already open, the key that shows KeyTips shows these boxes.
- `N`, `O` and `P` open the New, Open and Print pages, which then show boxes of their own. Esc goes back to the boxes of the left column.
  - On New, `D` is a blank drawing.
  - On Open, `O` is Browse and `Y3` to `Y9` open the first drawings listed.
  - On Print, `P` prints. `N` moves to the plus button of Copies, and `H` and `J` to those of the first and the last page, where Space or Enter changes the number. At the highest value they move to the minus button.
- On the toolbar, `1` saves, `2` opens the [list of steps](topic:the-window#quick-access-toolbar) beside Undo with its first row marked, and `3` redoes. `Q` goes to [Search](cmd:window.search), the box in the title bar.
- A control's key does what a click on it does. A control with a menu opens the menu, with a box on each item that has a letter. Type it to do what a click on the item does, or to open its sub-menu with boxes of its own.
- The arrow keys with Enter or Space reach and run every item too. The keys of Font and Font Size put the keyboard in the box.
- In a narrow window a group folded into one button has its own key on the button, such as `ZF` for Font. It opens the group, with a box on each of its controls.
- While the ribbon is folded away, a tab's key shows the tab over the page until you finish.
- A key of two characters is typed one character after the other. After the first, only the boxes that start with it stay.
- A grayed box is a control that cannot be used now. The keys of the account (`ZP`, and `G` in the File view), of Share (`ZS`) and of the arrow that folds the ribbon away (`ZR`) are grayed. So is `2` while there is nothing to undo.
- [Esc](key:Escape) goes back one level, and on the first level hides the boxes. The key that shows them and a click hide them too.
- On Windows and Linux, Alt held with `H`, `F` or `Q` goes there at once.

[KeyTips](cmd:window.keyTips) shows or hides the first level for a program that drives the window, and on a Mac [Show KeyTips With](cmd:window.macKeyTips) makes the same choice as the row in Options.

Some controls have no letter: pictures and color swatches in menus, and the controls of DiaCraft's own on the File view's pages.

## Long menus {#long-menus}
A menu or a list with more rows than the window holds shows an arrow in a narrow strip at its lower edge. Once you are past the top, a strip at the upper edge shows that rows are above.

- Rest the pointer on a strip to scroll that way. Press it to scroll by a page. The wheel scrolls the list too, and so does a finger.
- The arrow goes when you reach the end, and no row moves under the pointer.
- With the keys, [Down](key:Down) and [Up](key:Up) move from row to row and the list follows. [Home](key:Home) and [End](key:End) go to the first and the last row, and [Page Up](key:PageUp) and [Page Down](key:PageDown) by a page. In a box you type in, those keys stay in the box.

## Fold the ribbon away {#fold}
The small control at the lower right of the ribbon body folds the ribbon to the tab row. The control at the right end of the tab row unfolds it. [Collapse the Ribbon](cmd:window.ribbon) folds it from the ribbon's menu, and the command can also unfold it. [Ctrl+F1](key:Cmd+F1) folds and unfolds the ribbon too.

## The ribbon's menu {#the-ribbon-menu}
A right click on the tab row, on the ribbon body or on a control opens a menu with six rows:

- **Add to Quick Access Toolbar** adds the control you right-clicked. It is grayed for a menu, a gallery or a box with a list.
- **Customize Quick Access Toolbar...** opens its page of the Options dialog ([Choose and order the buttons](topic:options#quick-access-toolbar)).
- **Customize the Ribbon...** opens the Options dialog on Customize Ribbon.
- **Collapse the Ribbon** folds the ribbon to the tab row.
- **Hide Quick Access Toolbar** takes the toolbar away ([Hide it](topic:the-ribbon#qat-hide)). While it is hidden the row reads **Show Quick Access Toolbar**.
- **Show Quick Access Toolbar Below the Ribbon** moves the toolbar under the ribbon ([Show it below the ribbon](topic:the-ribbon#qat-place)). While it is there, the row is **Show Quick Access Toolbar Above the Ribbon**. It is grayed while the toolbar is hidden.

A right click on a tab opens the same menu.

## Customize the ribbon {#customize}
[Options](cmd:window.options) opens the Options dialog on Customize Ribbon when you choose **Customize the Ribbon...** in the ribbon's menu. The page lists the tabs and turns the Developer tab on or off for this window. A section of the dialog that is not built yet is listed grayed.

## The Quick Access Toolbar {#qat}
The Quick Access Toolbar holds Save, Undo and Redo at first. The tip of Undo names the step it would take back, such as Undo Drop On Page, and the tip of Redo the step it would put again. The arrow beside Undo opens a list of the steps, to take back several at once ([The Quick Access Toolbar](topic:the-window#quick-access-toolbar)).

You can add any button or check box of the ribbon to it, show it below the ribbon or hide it. Choose all its buttons and their order in [Options](topic:options#quick-access-toolbar). The toolbar stays as you made it after a restart.

### Add a button {#qat-add}
Right-click the control on the ribbon and choose **Add to Quick Access Toolbar**. A press on the new button does what the control does.

### Remove a button {#qat-remove}
Right-click the button on the toolbar and choose **Remove from Quick Access Toolbar**.

Buttons that find no room stand in a menu under **More Controls**. With KeyTips, the buttons are numbered from the left: 1 to 9, then 01 to 09, then 0A to 0Z.

### The arrow {#qat-arrow}
The arrow after the toolbar, **Customize Quick Access Toolbar**, opens a list: New, Open, Save, Print, Undo, Redo, Spelling and Find. A tick stands by each command that is on the toolbar. Choose a command to add it or to take it away. The list stays open, so you can tick several. The arrow stays when every button is gone.

Under the list are **More Commands...**, which opens [the page of Options](topic:options#quick-access-toolbar), the row that moves the toolbar below the ribbon or above it, and **Hide Quick Access Toolbar**. You can also open the list by keyboard: [Tab](key:Tab) to the arrow, press [Space](key:Space), and use the arrow keys.

### Show it below the ribbon {#qat-place}
Choose **Show Quick Access Toolbar Below the Ribbon** in the ribbon's menu or in the toolbar's, or **Show Below the Ribbon** in the arrow's list. The toolbar becomes a row of its own under the ribbon, and under the tab row while the ribbon is folded. The drawing area is that much lower.

The same rows are then called **Show Quick Access Toolbar Above the Ribbon**, and put it back on the title bar.

### Hide it {#qat-hide}
Choose **Hide Quick Access Toolbar** in the arrow's list, the ribbon's menu or the toolbar's. The toolbar and its KeyTips go. [Save](cmd:file.save), [Undo](cmd:edit.undo) and their keys work as before. To get it back, right-click the ribbon and choose **Show Quick Access Toolbar**.

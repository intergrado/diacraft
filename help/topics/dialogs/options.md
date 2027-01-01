---
id: options
title: Set DiaCraft's options
summary: The Options dialog: ScreenTips, colors, spelling, recovery copies, language, the Developer tab, the Quick Access Toolbar, drawing, selecting and the start.
keywords: options, settings, preferences, language, display language, regional format, translation, autorecover, recovery copies, customize ribbon, developer tab, advanced, connection points, screentips, tooltips, recent documents, keytips, customize quick access toolbar, more commands, reorder buttons, reset toolbar, collapse search box, proofing, spelling options, custom dictionaries, color theme, dark mode, light mode, freeform smoothing, user name, initials, shift+enter
description: The Options dialog of DiaCraft: choose the display language, what ScreenTips show, how often recovery copies are saved, and set selecting and the start.
---
The Options dialog holds the settings that are yours rather than a drawing's. Most are kept with your settings for the next time you start DiaCraft; the few that are not say so below.

## Open the dialog {#open}

Choose **File**, then **Options** at the foot of the File view's rail. The File view closes behind the dialog. You can also right-click the ribbon and choose [Customize the Ribbon...](ctl:RibbonCustomize), which opens the dialog on Customize Ribbon.

The list at the left names ten pages: General, Proofing, Save, Language, Accessibility, Advanced, Customize Ribbon, Quick Access Toolbar, Add-ins and Trust Center. General, Proofing, Save, Language, Advanced, Customize Ribbon and Quick Access Toolbar work; the others are grayed.

## General {#general}

Under **User Interface options**:

- **ScreenTip style** chooses what the tips of the ribbon, the Quick Access Toolbar, menus and the File view show. See [ScreenTips](topic:screentips).
  - **Show feature descriptions in ScreenTips** is the start: the name, the key, what the control does and **Learn more**.
  - **Don't show feature descriptions in ScreenTips** shows the name, the key and why a grayed control cannot be used.
  - **Don't show ScreenTips** shows no tips.
- **Collapse the Search box by default**: on, the title bar shows a magnifier in place of the search box.
- **Show Mini Toolbar on selection**: on at first. Words you select by a drag, a double click or a triple click show the [mini toolbar](topic:mini-toolbar#select).
- **Color theme** chooses the colors of the window: the ribbon, the panes and the area around the page. The page of the drawing keeps its own.
  - **Use system setting** is the start: the window follows your computer's light or dark look, and changes with it at once. Where the platform does not report one, as Linux does not yet, the window is light.
  - **Light** and **Dark** stay as they are whatever your computer shows.

Under **Personalize your copy of DiaCraft**:

- **Name** and **Initials**: empty at first. The comments you add carry them: see [Your name](topic:comments#author). With no name, they are by **Author**, with the initial **A**.
  - Empty initials are made from the first letters of the name's words, three at most, and the empty box shows them in gray.
  - A name has at most 255 characters and initials at most 8. OK refuses more in words, and the dialog stays open on this page.

Your name stays on this computer. It goes into a drawing only with a comment you add.

## Proofing {#proofing}

These settings are what the spelling check skips and flags. **OK** sends [Proofing Options](cmd:proofing.options), and they are kept with your settings.

Under **When correcting spelling**:

- **Ignore words in UPPERCASE**, **Ignore words that contain numbers** and **Ignore Internet and file addresses** leave those words alone. They are on at first.
- **Flag repeated words**: on at first, a word written twice in a row is flagged.
- **Suggest from main dictionary only**: off at first. When on, your own dictionaries are not used.
- **Custom Dictionaries...** opens your word lists. See [Your words](topic:check-spelling#words).

Under **When checking as you type**:

- **Check spelling as you type**: on at first, a red wavy line marks a wrong word while you edit a text.
- **Hide spelling errors**: off at first. It works only while the check as you type is on.
- **Check grammar (DiaCraft)** is grayed: DiaCraft has no grammar check yet.

**AutoCorrect Options...** opens the window of the rules, the replacement list and the exceptions. See [Correct text as you type](topic:autocorrect).

## Save {#save}

DiaCraft writes **recovery copies** of a drawing that has unsaved changes, and in the desktop app of a stencil you are editing. They keep your work when the program or the browser tab ends without saving. Under **Recovery copies**:

- **Save AutoRecover information every n minutes**: ticked at first, with ten minutes in the desktop app and two in the browser. Type a whole number from 1 to 120 in the box, or clear the check box to write no copies. The box is grayed while the check box is clear.
- **Keep the last version of a drawing I close without saving**, in the desktop app: ticked at first. DiaCraft then keeps such a drawing for seven days: see [Recover work](topic:reopen-drawings#recovery). The box above does not affect it. If you clear it while versions are kept, OK asks: **Remove** deletes them, **Keep** leaves them until they are seven days old.

A number outside 1 to 120 is refused in words, and the dialog stays open on this page. OK sends [AutoRecover Interval](cmd:window.recoveryInterval) and [Keep the Last Version](cmd:window.keepLastVersion) for what you changed, and both choices are kept with your settings.

Under **Exported pictures**, in the desktop app, **Open a picture after exporting it** is ticked at first. While it is, a picture you export opens with your system's program for its type: see [Export a drawing](topic:export-a-drawing#export). OK sends [Open a Picture After Exporting It](cmd:window.openExported) when you change it, and the choice is kept with your settings.

A copy is a file of its own in a folder of the program's, or a record in your browser's own storage. It is never your drawing's file, and a drawing you have not changed gets none.

After an unexpected close the next start lists the copies, and File, [Recover Drawings](cmd:window.recover) lists them again: see [Recover work after an unexpected close](topic:reopen-drawings#recovery). The browser version keeps no versions of drawings you close without saving.

## Language {#language}

Under **Editing languages**, keep the languages you write in: **Add a language**, **Remove** and **Set as Preferred**. The preferred one is the language of new drawings. OK sends [Editing Languages](cmd:language.editing), and the choice is kept with your settings. See [Set the language of text](topic:set-the-language#editing).

A marked language that has no dictionary offers **Add a dictionary from a file...**: choose an `.aff` file and its `.dic` file, or a `.zip` or `.oxt` archive.

The desktop programs find the other file of a pair beside the first and keep the dictionary with your settings. The browser version asks for one file at a time, uses the dictionary at once, and keeps it only until you close the page.

Under **Display language**, choose the language of the window:

- **Use the system's language (now: ...)** follows your system, or your browser, and shows English when none of its languages is offered. It is the start.
- **English**, or another language by its own name: Dansk, Deutsch, Español, Français, Italiano, 日本語, Português (Brasil), Svenska or 简体中文. The whole window is translated. The names of stencils and shapes stay in English.

Under the list, a translated language says that an AI translated it, with a link to how to send a correction.

OK sends [Display Language](cmd:window.displayLanguage), and the window changes at once. The browser version fetches a translation the first time that language is shown, and shows English until it has come. For Japanese or Simplified Chinese it fetches a typeface too, and shows English until both have come. The choice is kept with your settings.

Under **Regional format**, choose how the dates of print headers and footers are written: **As the system** (the start) or **As the display language**. OK sends [Regional Format](cmd:window.regionalFormat).

## Customize Ribbon {#customize-ribbon}

The **Main Tabs** list shows the ribbon's tabs in the order they stand. Tick **Developer** to show the Developer tab, where the ShapeSheet, Drawing Explorer, Protection and the shape operations are.

The Developer box is kept with your settings, so the tab is there at the next start too. The other tabs are ticked and grayed, because they always show.

## Advanced {#advanced}

A short note under a box says what it does, where its name does not say all. What you set here is kept with your settings, unless a note or this topic says otherwise.

Under **Editing options**:

- **Select shapes partially within area**: off at first. On, Area Select, Lasso Select and a net dragged with the Pointer Tool also select the shapes they only touch.
- **Pressing ENTER commits shape text**: off at first, so [Enter](key:Enter) starts a new line in a text you type on the page and [Ctrl+Enter](key:Cmd+Enter) ends it. On, Enter ends the text too, and [Shift+Enter](key:Shift+Enter) starts a new line. See [Type and edit text on a shape](topic:edit-text#finish).
- **Minimum distance between doubled connection points**: when you double a shape's connection points ([Ctrl+Alt+K](key:Cmd+Alt+K)), no new point comes closer than this to another. An edge with no room is left as it is. Type a length with its unit, or a number in millimeters. It is 3 mm at first, and it takes 0.254 mm to 50.8 mm.
- **Enable AutoConnect**: on at first. Off, no drawing shows the AutoConnect arrows, and the **AutoConnect** box of the View tab is grayed. See [AutoConnect](topic:visual-aids#autoconnect).
- **Freeform precision**: how near the curve of the Freeform tool stays to the way of the pointer, from 0 (**Tight**) to 10 (**Loose**). It is 5 at first. A low number keeps small bends of your stroke. A high number gives a simpler curve with fewer points.
- **Freeform smoothing**: how much the Freeform tool smooths a stroke before its curve is fitted, from 0 (**Tight**) to 10 (**Loose**). It is 5 at first.
- **Zoom with the mouse wheel**: off at first. On, the wheel zooms the drawing without Ctrl, and Ctrl with the wheel (Command on a Mac) scrolls it. See [Zoom with the wheel or a pinch](topic:zoom-and-pan#wheel).
- **Maximum number of undos**: how many steps each drawing keeps for Undo, from 0 to 1,000. It is 1,000 at first. A smaller number lets the oldest steps go at once, in every open drawing. With 0, no step is kept and Undo is gray.

Under **Display**:

- **Show Shapes window ScreenTips**: on, a shape in the Shapes window shows its name when the pointer rests on it. It is on at first.
- **Show other ScreenTips**: on at first. It covers the tips that the ScreenTip style and the box above leave out. Those are the tips of the status bar, the panes, the page tabs, the dialogs and the prompt of a shape data field.
- **Show shortcut keys in ScreenTips**: on (the start), a tip's title says the key of its command.
- **Show Action Tags on shapes**: on at first. Off, no [action tag](topic:shape-menu-and-data#action-tags) shows, and its actions stand in the shape's right-click menu.
- **Enable transitions**: on at first. Shapes glide to their new places when a layout moves them, and the view glides when you press a place in the Pan & Zoom pane. Off, both jump. They also jump while your system asks programs for less motion. See [What you see when shapes move](topic:align-and-space-shapes#glide).
- **Show this number of Recent Documents**: how many recent drawings the File view shows, from 0 to 50; Home shows ten at most. Type a number, or use **Less** and **More**. With 0 the File view shows none, but the list keeps them, so a larger number brings them back. See [Open a recent drawing](topic:reopen-drawings#menu).
- **Show New screen on launch**: on, DiaCraft starts on the File view's Home page, and **Back** shows the new drawing; off, it starts on the drawing. It takes effect the next time you start DiaCraft.
- **Show KeyTips with**, in the desktop app on a Mac only: what shows the letters over the ribbon, **Off**, **Option** or **Shift+Option**. Esc or the same tap hides them. See [The ribbon and its tabs](topic:the-ribbon#keytips).

Under **General**:

- **Run in developer mode**: off at first. It changes nothing in a drawing. It is not the Developer tab, whose box is in Customize Ribbon. With it on, the right-click menus of a shape and the page start with **Show ShapeSheet**. Define Shape Data then shows Name, Sort key, Move Up and Move Down: see [Define a shape's data fields](topic:define-shape-data#developer-mode).

## Quick Access Toolbar {#quick-access-toolbar}

This page chooses the buttons of the [Quick Access Toolbar](topic:the-window#quick-access-toolbar) and their order. The toolbar is yours and not a drawing's: it is the same for every drawing. You can also open the page with [Customize Quick Access Toolbar...](ctl:RibbonCustomizeQuickAccess) in the ribbon's menu or in the toolbar's own.

At the left are the commands you can add. **Choose commands from** offers:

- **Popular Commands**: the ones often added.
- **All Commands**: every command that can be a button.
- Each tab of the ribbon by its name, with the commands on that tab.

Type in the box over the list to see only the commands whose names hold your words. In a translated window you can type the name in the window's language or in English. Point at a command to see where it stands on the ribbon and what it does.

At the right is the toolbar, in order.

- **Add** puts the chosen command after the chosen button, or at the end. It is grayed for a command that is on the toolbar already, and on a toolbar of 64 buttons.
- **Remove** takes the chosen button off.
- **Move Up** and **Move Down** move the chosen button one place.
- **Reset** gives Save, Undo and Redo again, shown and above the ribbon.
- **Show Quick Access Toolbar below the Ribbon** moves the toolbar from the title bar to under the ribbon.

A double click adds a command at the left or removes a button at the right. By keyboard, [Tab](key:Tab) to a list, then use [Up](key:Up), [Down](key:Down), [Home](key:Home), [End](key:End), [Page Up](key:PageUp) and [Page Down](key:PageDown), or type the first letter of a name. [Enter](key:Enter) adds or removes.

Nothing on the toolbar changes until you choose **OK**.

## OK and Cancel {#ok}

Nothing changes until you choose **OK**, which applies each setting you changed and leaves the others. **Cancel** or [Esc](key:Escape) closes the dialog and changes nothing. A distance outside the range, or a name or initials that are too long, are refused in words, and the dialog stays open so you can correct them.

The settings are kept in the same way in the desktop app and in the browser version. None of them is part of a drawing, so changing them never marks a drawing as changed.

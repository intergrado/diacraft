---
id: edit-masters
title: Edit a master
summary: Open a master in a window of its own, change its shapes, and put the changes back into the master and every shape that uses it.
keywords: edit master, master window, update master, close master, save master, side by side, master properties, prompt, search words, keywords, master parts, instances, connection points, close master window, icon size
site: no
---
A master is the pattern that the shapes dropped from a stencil are made from. You change a master in a window of its own, and you decide whether the changes go back into the master and into every shape that uses it.

In the Shapes window, right-click a master of the Document Stencil or of a stencil open for editing: **Edit Master** holds **Edit Master Shape**, **Master Properties...** and **Edit Icon Image...**. See [Change the masters of a stencil](topic:shapes-window#masters).

## Open a master {#edit}

In [Drawing Explorer](topic:drawing-explorer#menus), right-click a master and choose **Edit Master**, or double-click the master.

[Edit Master](cmd:master.edit) opens a master in a master window. Give `master` as the master's id or its name. Leave out `stencil` to edit a master of the drawing, or give the id of a stencil that is open for editing.

- The window is a document of its own with one page. The page holds the master's shapes, with the ids they have in the master. The window becomes the active document.
- A master that is open in a window already is made the active document, and no second window is made. At most 8 master windows are open at once.
- The commands that work on shapes work in the window. The commands that add, copy, move or delete pages are refused, because the window has one page.
- A master window is not a file. For a program [Save](cmd:file.save) is refused in it, because the window is saved with its drawing. An export or a print from it never writes over the drawing's file.

## Work in the window {#window}

The window has a tab beside the tabs of the drawing. It is named after the master and what the master belongs to, such as **Box (Document Stencil)**. A star before the name marks changes that are not in the master.

- To go back to the drawing, choose its tab. The page, the zoom and what you selected are as you left them. Choose the master's tab to go on there.
- The window opens with the rulers and without the grid. The boxes of the **View** tab change this window alone.
- A master has one window, with one page. [New Window](ctl:WindowNew) and the commands of the page tabs are not there.
- To see the drawing and the master at once, [put the windows side by side](topic:windows-side-by-side).

## Find the parts of a master {#explorer}

The **Master Explorer** is a pane that lists the shapes of the master in front as a tree: the master's name, its shapes and, under a group, its members. Show it with [Master Explorer](ctl:MasterExplorer) on the Developer tab.

The box is grayed while the drawing is in front. The pane closes then, and it comes back with the next master window until you close it.

- Click a row to select the shape on the master's page. A member of a group is selected inside its group.
- A shape you select on the page marks its row and opens the groups above it. The groups of the page start open.
- Press Enter on a row to edit the shape's text. The arrow keys, Home and End move between the rows, and Left and Right close and open a group.
- Right-click a row and choose **Show ShapeSheet**.

A master with more than 5,000 shapes lists the first 5,000, and a last row says so.

## Close the window {#close}

Choose the cross on its tab, or press [Ctrl+F4](key:Ctrl+F4). A window with no changes closes at once. With changes, DiaCraft asks whether to update the master and the shapes that use it.

- **Yes** puts the changes into the master, and every shape that uses it follows.
- **No** closes the window and drops its changes.
- **Cancel** keeps the window open.

Only **Yes** adds an undo step to your drawing. Opening the window, and closing it in any other way, adds none.

The question comes too when you close the drawing or DiaCraft.

## Save while the window is open {#save}

[Save](cmd:file.save) saves the drawing, also with the master's window in front. Changes in that window are not in the file until you close the window and choose **Yes**. DiaCraft says so before it saves. Close the window, and save again to keep them.

## Put the changes back {#update}

**Yes** at the question updates the master. For a program, [Close Master Window](cmd:master.close) ends a window. It needs `update`, which is true or false. Give `document` to close a window that is not the active one, as the list of documents names it.

- With `update` true, the window's shapes, page sheet and connection points go into the master, and the shapes that use the master follow. It is one undo step of your drawing, named **Master Changes**.
- Undo brings back the master and the shapes as they were. It also opens the window again with your changes and its own undo steps, so that you can go on there. Redo makes the update again and closes the window, unless you changed something in it.
- For a script or an agent, [Undo](cmd:edit.undo) opens the window with `window` true, and otherwise only names the master.
- With `update` false, the changes are dropped. Nothing changes and there is no undo step.
- Without `update`, DiaCraft refuses and the window stays open.
- An update that is refused leaves the window open and the document as it was.

If DiaCraft ends unexpectedly while a window has changes, the recovery copy keeps them. They come back in one more master at the end, "Box (recovered)" for a master called Box: see [Recover work after an unexpected close](topic:reopen-drawings#recovery).

## What an update changes {#changes}

- Each shape that uses the master gets a member for each shape you added to the master, and loses the member of each shape you deleted. A member keeps what you set on it, even when you moved its shape into another group.
- When you move or resize a shape in a master of several loose shapes, every shape that uses it takes the new places and sizes. A part you moved by hand keeps its place, unless you move that very part in the master. The pin of each shape stays where it is.
- When a master of one shape gains a second one, each shape that uses it becomes a group about its pin. When only one shape is left, each group becomes that shape again.
- A shape keeps what you set on it, such as a fill of its own. A shape you put into an instance by hand stays at the end of it.
- A cell of the master that now holds another number reaches each shape that kept the old number as its inherited value. This covers the cells of rows too, such as the text size, a point of the outline or a Shape Data value. A shape with a number of its own keeps it.
- A row or section that you deleted from the master is taken off each shape that holds no value of its own in it.
- A connector that was glued to a connection point the master lost is glued to the whole shape. A connector glued to a point that only moved follows it.
- A shape you delete from the master is taken away from each shape that uses it, as a delete takes a shape. A connector glued to it stays, and its glued end becomes a plain point where it was. The answer counts these ends as `ends_unglued`. Comments on the shape and its links to data go with it.
- A shape you dropped into the window from another master is made a plain shape of this master. Its look stays as it was.
- Styles, colors and fonts that you used in the window are added to the drawing.
- The master's icon is drawn again from its new shapes, where the master has one and you did not set it by hand: see [Icons](#icons).
- When the master belongs to a stencil open for editing, the update is an undo step of your drawing too: see [Undo in a stencil](topic:edit-stencils#undo).
- A drawing that took the master earlier keeps its own copy as it was. The next drop from the stencil brings the changed master into that drawing beside the old one, with a number after its name, such as Box.4.
- When the master belongs to the drawing, the stencil it came from stays as it is. The next drop from that stencil brings the stencil's master in beside yours. To use your master for later drops too, turn on `match_by_name` in its [properties](#properties).

DiaCraft refuses an update, and changes nothing, in three cases:

- The update would reach more than 100,000 shapes, or add and take away more than 1,000,000 members.
- A shape that uses the master holds another shape that uses it.
- The window holds no shape.

## Master properties {#properties}

[Master Properties](cmd:master.properties) changes the master's own settings in one undo step, named **Master Properties**. Give `master`, and at least one of these.

- `name`: the new name, as [Rename Master](cmd:master.rename) writes it: a name that is taken gets a number.
- `prompt`: up to 512 characters about the master, which a screen reader says of its tile.
- `keywords`: the words a shape search finds the master by, up to 1,000 characters. An empty text takes them away.
- `icon_size`: a whole number from 0 to 4, as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double.
- `align_name`: a whole number from 0 to 3, as the file keeps it: where the name stands under the icon, 1 left, 2 center, 3 right.
- `match_by_name`: true or false. With true on a master of the drawing, a drop of a stencil's master of the same name uses the drawing's master and its look. With false, a stencil's master that is not the same comes in beside it.

A master that is open in a master window is refused. Close the window first. [Rename Master](cmd:master.rename) and [Delete Master](cmd:master.delete) refuse such a master too.

The dialog of the Shapes window is titled **Master Properties**, and **New Master** for an empty master. It holds the name, the prompt, the icon size, where the name stands under the icon, and the search words. It has **Match master by name on drop** too.

**Show live preview in Shapes Window** is always on: DiaCraft always shows the shape itself. **OK** writes what you changed in one step, and nothing where you changed nothing. A program opens the dialog with [Master Properties...](cmd:window.masterProperties). It gives `stencil`, and `master` for one that is there.

## List the shapes of a window {#parts}

[Master Parts](cmd:master.parts) lists the shapes of the active master window as a tree. Each shape has an id, a name and a type, which is shape, group, guide or foreign. A group lists its members.

At most 5,000 rows are listed, and the answer says when more were left out. It is refused when the active document is not a master window.

## Icons {#icons}

A master has an icon of 32 by 32 points, which DiaCraft and other programs show for it. DiaCraft draws it from the master's shapes, or keeps a picture you made.

- [Update Icon](cmd:master.update_icon) draws the master's shapes as its tile is drawn, whole and in proportion. An update of the master draws the icon again.
- [Edit Icon](cmd:master.icon) takes a picture of 32 rows of 32 colors and keeps it as you made it. An update and a save leave it alone.
- [Icon Pixels](cmd:master.icon_pixels) answers the picture, or what the shapes would draw, and changes nothing.

**Edit Icon Image...**, under **Edit Master** on a master's menu, opens the editor, titled **Edit Icon**. For a program it is [Edit Icon](cmd:window.iconEditor): give `master` as the master's id or its name, and `stencil` for a master of a stencil that is open for editing.

- The **Pencil** colors one point, or a line of them as you draw. The **Bucket** colors every point of one color that touches the one you press, edge to edge.
- The left mouse button draws with the **Left button** color and the right one with the **Right button** color. A finger draws with the left one. Each color can be **Transparent**.
- **From Shape** puts the picture of the master's shapes into the editor. **Undo** and **Redo**, or Ctrl+Z and Ctrl+Y, take back the editor's own steps.
- **OK** keeps the picture as one step, called **Edit Icon**, and nothing when you changed nothing. **Cancel** leaves the icon as it was.
- By keyboard, the arrows move a marked point, Space uses the tool with the left color and Shift+Space with the right one. Escape is Cancel and Enter is OK.

## Run the commands {#not-yet}

Commands do the same work, from the command line, the control channel or an agent. See [Run DiaCraft from the command line](topic:use-diacraft-cli) and [Connect an AI agent over MCP](topic:agents-and-mcp).

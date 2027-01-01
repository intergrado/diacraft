---
id: edit-stencils
title: The Document Stencil and master names
summary: The masters of your drawing as a stencil, and how to add, rename, delete, move, cut and paste masters there or in a stencil of your own.
keywords: document stencil, masters, drawing masters, rename master, delete master, master in use, unused master, hidden master, pattern, line end, shapes, stencil, edit stencil, new stencil, save stencil, save stencil as, close stencil, copy of a stencil, undo in a stencil, universal name, plain shape, show document stencil, new master, add master, master from shapes, copy master, cut master, paste master, move master
site: no
---
Every shape you drop from a stencil is an instance of a master that the drawing keeps. The Document Stencil lists those masters, and two commands rename or delete one. The same commands change the masters of a stencil of your own, which you make, edit, save and close with the commands further down.

In the Shapes window you work on the masters of a stencil open for editing from their menu and by key: see [Change the masters of a stencil](topic:shapes-window#masters). The same work is done by commands, for the command line and for agents.

## The Document Stencil {#document}

The Document Stencil is the stencil of the masters your drawing holds. It is made from the drawing each time it is asked for, so it follows every drop, undo and delete at once.

- It lists the masters in the order the drawing keeps them.
- A hidden master is left out.
- A master that is a fill pattern, a line pattern or a line end is left out too, even when a shape uses it. The Line and Fill choices still offer it.
- Its id is `document`. Give that id to the commands that take a stencil. [Drop Shape](cmd:shape.drop) then drops an instance of one of its masters, and brings in or matches no master.
- A list of stencils shows it only when you ask for it, and shows it first. With no drawing open it is not listed.
- Two masters of the drawing never get one name from a drop, a paste or Change Shape. A new master whose name is taken, in capitals or not, gets a number after its name, such as **Box.4**. A drawing that a file gave two masters of one name keeps them.

The Document Stencil is always open for editing. A stencil that comes with DiaCraft cannot be changed. Save As makes a copy of it that you can edit.

[Show Document Stencil](cmd:document_stencil.set) with `on` true keeps with the drawing that the Document Stencil shows. [Document Stencil Settings](cmd:document_stencil.settings) answers whether it does. A drawing that says nothing does not show it. The setting is no undo step, undo does not turn it, and every format keeps it.

## Rename a master {#rename}

[Rename Master](cmd:master.rename) gives a master of the drawing a new name. It is one undo step, named **Master Properties**.

- A name is 1 to 255 characters, with no control character such as a tab or a new line.
- A name that another master of the stencil holds, in capitals or not, is taken with a number after it: **star** beside **Star** becomes **star.1**. A hidden master counts. The answer holds the name given.
- The universal name stays as it was, so other drawings and formulas still find the master by it. A master that has none gets its old name as its universal name.
- Shapes whose name is the master's old name follow it. A name with a point and digits keeps the digits, as **Box.7** becomes **star.1.7**.
- A shape keeps its name when another shape of its page holds the new one. A shape with another name is left alone.
- A `USE` can find a master by its name when the master has no universal name. DiaCraft then writes the old name as the universal name, so the `USE` still finds the master. Another master that holds that name stops this, and the rename is refused.
- A master with another universal name that a `USE` finds by its name is refused. Change that `USE` to the universal name, then rename the master.

If the name breaks a rule, DiaCraft says which one and changes nothing.

## Delete a master {#delete}

[Delete Master](cmd:master.delete) takes masters out of the drawing. Name one or up to 256 in one call. The call is one undo step, named **Delete Master**, and undo brings the masters and their shapes back as they were.

Shapes that are instances of a deleted master become plain shapes. Each stays where it was, as big as before, with its text, its formatting and its glue. [Master Uses](cmd:master.uses) answers how many shapes that would be, and changes nothing.

A master that something else uses stays. DiaCraft says what uses it, as in "Ring is used by 1 style in this drawing: change them first".

- A style, a page, another master, a data graphic or the drawing's own sheet may name it, as a pattern, a line end or a color set.
- So may a shape that names it by `USE` and is no instance of it. A pattern that shapes have is deleted all the same: see [Make your own patterns](topic:own-patterns#change).
- A master that is open in a master window stays until the window is closed.
- A delete that would change more shapes than an update of a master may is refused.

If one master of the call stays, or is not in the drawing, nothing is deleted. The saved file holds no part for a master that was deleted.

## Add a master {#add}

[New Master](cmd:master.new) adds an empty master to the Document Stencil or to a stencil open for editing. [Add Master](cmd:master.from_shapes) makes one from shapes on a page.

- A new master has no shapes. Its page sheet has the size and the scale of the stencil's page.
- Without a name it is called **Master.0**, then **Master.1**, and so on. A name another master holds is refused, in capitals or not.
- Give a prompt, search words, an icon size, a name alignment and a match-by-name flag to set them at once. [Master Properties](cmd:master.properties) changes them later.
- Add Master copies the shapes you name, a group with its members, into one master. A shape that was an instance becomes a plain shape, so the master takes from no other master.
- The lower-left corner of the shapes' joint box goes to the origin of the master's page, and the page takes the size of that box.
- The shapes stay on your page. Give `take` as true to take them off it in the same step, with the connectors glued to them, as Delete does. If one of them is locked against deletion, DiaCraft says so and changes nothing.
- The master is named after the master its first shape stood for, or **Master.0** and on.
- Each of these is one step of Undo, named **Drop On Stencil**, and so is a Copy Master.

[Copy Master](cmd:master.copy_to) adds copies of masters of another stencil. The source is the Document Stencil, one of DiaCraft's own stencils, an open stencil file, or a stencil you edit.

- A copy is always added, even when the stencil holds the master already. A name the stencil holds gets a number, such as **Box.4**.
- A copy keeps the master's identity, so a drawing that took the master before still finds it. Its unique id is renewed when the stencil holds one that starts the same.
- Give `at` to put the first copy at a place. Counting starts at 0, and a place past the end is last.

Each command is one undo step of your drawing, in a stencil of your own too: see [Undo in a stencil](#undo). A stencil file that is open to read only is refused, as [Rename Master](cmd:master.rename) refuses it, and so is a stencil that comes with DiaCraft. A stencil holds at most 4,096 masters.

## Cut and paste masters {#cut-paste}

[Cut](cmd:master.cut) puts masters on the clipboard and deletes them in one step, as [Delete Master](cmd:master.delete) does. Where the delete is refused, nothing is cut and the clipboard stays as it was.

[Paste](cmd:master.paste) adds what the clipboard holds as masters. Masters that [Copy Master](cmd:stencil.copy) or Cut left there come back as copies, in order. Any other shapes you copied become one new master, as Add Master makes it. A paste adds no shape to your page.

## Move masters {#move}

[Move Master](cmd:master.move) puts masters at a place among the others. Give `to` from 0, and a place past the end puts them last. The moved masters keep their order in the stencil. A move that changes nothing is no undo step.

## Drag shapes into a stencil {#drag}

Edit the stencil first: right-click its title and choose [Edit Stencil](cmd:stencil.edit).

- Drag shapes from the page onto the stencil's tiles. A bar shows where the master goes. The shapes leave the page; hold Ctrl (Command on a Mac) to copy them instead.
- Drag a tile within the stencil to move its master.
- Drag a tile onto another stencil's title to copy its master there. Rest on the title to open that stencil, and let the tile go where it belongs.

## Stencils in the Shapes window {#window}

- **New Stencil (Metric)** and **New Stencil (US Units)** make an empty stencil that is open for editing, and show it. They are at the foot of More Shapes and on the Developer tab.
- A stencil with changes that are not saved has a small pencil at the right of its title. A save takes the pencil away.
- Right-click a stencil's title for **Edit Stencil**, **Save** and **Save As...**. **Edit Stencil** has a tick while you edit. A stencil that comes with DiaCraft has it grayed.
- **Save** works while you edit. A stencil with no file yet asks for one, and the dialog starts in My Shapes.
- **Save As...** works on every stencil. A copy of a stencil you do not edit stands where the original stood, and the window shows it.
- **Close**, and **Edit Stencil** turned off, ask before they throw changes away: **Save**, **Don't Save** or **Cancel**.

## Make a stencil {#new}

[New Stencil](cmd:stencil.new) makes an empty stencil that is open for editing. It is called **Stencil1**, and the next one **Stencil2**, and so on in the session. Give `units` as `metric` or `us` to choose millimeters or inches for its page sheet. Without it the stencil takes the units of your system's measurement region.

- The new stencil has no file and no unsaved mark. It is listed in the Shapes window's list of stencils at once.
- Make its file with [Save Stencil As](cmd:stencil.save_as). The type offered first is `.diacraft-stencil`.
- At most 16 stencils are open at once, files and new ones together. DiaCraft says so and asks you to close one.

## Edit a stencil file {#edit}

A stencil file that is open is read only. [Edit Stencil](cmd:stencil.edit) reads the file again as a document that you can change, so that a save writes into the file as it is. Give it the stencil's id, as the list of stencils shows it.

- If the file changed on the disk since DiaCraft opened it, the file is read as it is now, and the answer says so.
- The stencil's masters are renamed and deleted with [Rename Master](cmd:master.rename) and [Delete Master](cmd:master.delete), which take the stencil's id as `stencil`. The list of stencils shows each change at once, and so does a drop from it.
- A delete in a stencil works as in a drawing: instances in the same stencil become plain shapes, and any other use keeps the master.
- A stencil that comes with DiaCraft is not edited: see "Copies of DiaCraft's stencils" below.

Edit Stencil with `on` set to false ends the editing, and the stencil is read only again. With unsaved changes DiaCraft refuses and says to save them or to give `discard` as true, which drops them and lists the file as it is. A new stencil has no file to go back to: close it instead.

## Save a stencil {#save}

[Save Stencil](cmd:stencil.save) writes a stencil that is open for editing to its own file.

- A `.vssx` or `.vssm` file is changed where the stencil changed: a renamed master changes its row in the list, and a deleted master's part leaves the file. Parts that DiaCraft does not read stay as they were.
- A `.diacraft-stencil` file is written from the stencil, and keeps what did not change.
- If something else changed the file since you opened it, DiaCraft says so and writes nothing. Give `force` as true to write over it.
- A new stencil has no file, so Save says to use Save As.

## Save a stencil as a file {#save-as}

[Save Stencil As](cmd:stencil.save_as) writes the stencil to a file you name, and that file is the stencil's file from then on. Its title is the file's name without its type. The types are `.diacraft-stencil`, `.vssx` and `.vssm`. A stencil is not saved as an OpenDocument drawing or as a diagram file: DiaCraft says so, and writes nothing.

If another open stencil stands on that file, DiaCraft asks you to close it first or to choose another name.

## Copies of DiaCraft's stencils {#copies}

A stencil that comes with DiaCraft cannot be changed, but Save Stencil As makes a copy of it that you can edit. Give it the stencil's id and a path. A stencil file that is open and read only is copied the same way.

- The copy holds the masters a drop would make, in the units of your drawing. Masters that are not a shape, such as a report or a swimlane, are left out, and the answer counts them.
- The copy takes the original's place: it opens for editing, called by the original's title, and the original closes. It is listed after DiaCraft's own stencils.
- If the copy cannot be written, the original stays open as it was.
- A stencil with more than 4,096 masters you can see is not copied: DiaCraft says so and writes no file.

## Close a stencil {#close}

[Close Stencil](cmd:stencil.close) closes a stencil. A stencil with unsaved changes is refused, and says so. Give `discard` as true to close it and drop the changes. A stencil with a master window open is refused until the window is closed.

Closing the DiaCraft window asks about each stencil you edit that has unsaved changes: **Save**, **Don't Save** or **Cancel**. See [Save a drawing](topic:save-a-drawing#unsaved).

If DiaCraft ends unexpectedly, the next start of the desktop app offers the stencil again with its changes: see [Recover work after an unexpected close](topic:reopen-drawings#recovery).

## Undo in a stencil {#undo}

A change of a stencil is a step of your drawing's undo history, among the changes of the drawing and in the order you made them. [Undo](cmd:edit.undo) takes it back and [Redo](cmd:edit.redo) makes it again. The list of stencils follows at once, so a renamed master has its old name back.

- Undo of such a step changes the stencil only. Your drawing and what is selected in it stay as they are.
- A new change, of the drawing or of any stencil, ends what you could redo in all of them.
- A stencil keeps its last 200 steps. Older ones leave the list of your drawing too.
- When you close a stencil or end its editing, its steps leave the list, and the drawing's own stay.
- When you make or open another drawing in place of this one, a stencil you edit keeps its changes and its unsaved mark. Its steps go with the drawing you left.
- An update from a master window of a stencil is one step, named **Master Changes**. The window has undo steps of its own while it is open, and [Undo](cmd:edit.undo) of the update opens it again.

[Run in Document](cmd:document.run) refuses Undo and Redo in a stencil, and says to undo in the drawing.

A stencil you are editing stays with the drawing it is open in, with its unsaved changes. Go back to that drawing's tab to work on it. Another drawing you open from a file opens the stencil's file read-only, as you last saved it.

## Stencils that are not yours to change {#shipped}

A stencil file that is open is not open for editing until you run Edit Stencil on it. Until then DiaCraft says that it is not open for editing, and changes nothing. A stencil that comes with DiaCraft says that it cannot be changed, and offers Save As for a copy.

## Run the commands {#not-yet}

The commands of this topic also run from the command line, the control channel or an agent. See [Run DiaCraft from the command line](topic:use-diacraft-cli) and [Connect an AI agent over MCP](topic:agents-and-mcp).

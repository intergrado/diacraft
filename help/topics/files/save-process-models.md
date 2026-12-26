---
id: save-process-models
title: Save a drawing as a BPMN process model
summary: Save or export the BPMN shapes and flows of a drawing as a .bpmn file that other modeling tools open, and read what the file does not hold.
keywords: bpmn, process model, save as, export, model, business process, pool, lane, flow, simulation, shape data, pages, interchange, modeler
site: no
---
A `.bpmn` file holds the processes of a drawing as a model that other modeling tools open. DiaCraft writes the BPMN shapes and flows with their places, names, colors and shape data.

## Save or export {#save}

- [Save As](cmd:file.save_as) offers **BPMN process model (.bpmn)** after the `.drawio` types. The new file is the drawing's own, and [Save](cmd:file.save) writes to it from then on.
- **Export** in the File view writes a copy, and the drawing and its own file stay as they were.

A drawing you opened from a `.bpmn` file is saved as a process model first, under the file's name and in its folder.

Save writes every page that holds a BPMN shape. A drawing with no BPMN shape is refused in words, and nothing is written.

## The Export Process Model card {#card}

Once you have given the name, DiaCraft asks on a card what to write.

| Choice | What it does |
|---|---|
| **All pages with BPMN shapes** | Every page that holds a BPMN shape. This is the choice at first. |
| **Current page** | The page on view alone. It is grayed when the page holds no BPMN shape. |
| **From** and **To** | A range of pages, by the numbers on the page tabs. |
| **Include shape data** | The shape data of the BPMN shapes goes into the file. Ticked at first. |
| **Simulation scenarios** | The scenarios of a [simulation](topic:process-simulation#bpmn-files) go into the file. Ticked at first: clear it to leave them out. Grayed when the drawing has none. |

Choose **OK** to write the file, or **Cancel** to write nothing. The card keeps your choices until you close DiaCraft.

Tab moves through the choices, Escape is **Cancel**, and Enter is **OK** while you are not typing in a box.

## Before you hand a drawing on {#other-programs}

A drawing opened from a `.bpmn` file can hold settings of the program that made it, and technical details such as the date of a timer. A save writes them back. A drawing handed on holds them too. No page shows them, and they may hold a password.

- **To take them out,** open the File view, choose **Info**, and use the button under **From a BPMN file**.
- **An agent or a program** can use [Remove Settings of Other Programs](cmd:document.remove_bpmn_settings) and [Remove Technical Details of BPMN Files](cmd:document.remove_bpmn_details).
- **To leave the settings out of one exported `.bpmn` file only,** clear **Include shape data** on the card. The technical details stay in that file, because the process would say something else without them.

Pictures, PDF files and web pages never hold either.

## Replace the Model? {#card-replace-model}

A `.bpmn` file from another tool can hold things that the new file would not have. Examples are a nested lane, an element that no diagram shows and a setting that you took out.

Before a save or an export replaces such a file of the same model, DiaCraft lists those things and asks:

- **Save Under Another Name...** (what Enter does) asks for a new name, and the old file stays as it is.
- **Replace** writes the file, and the listed things are gone.
- **Cancel** (or Escape) writes nothing.

Settings and technical details that came through to the new file are not listed, so a file you open, change and save raises no question for them. DiaCraft does not ask again for the file you have saved to, and it does not ask for a file of another model.

## What the file does not hold {#notes}

After a save or an export, a card over the drawing says what the file holds. Its first sentence always says that fonts, line styles, effects, themes, layers, comments and links are not in it.

Then it has a sentence for each thing that did not go into the file. Examples are a shape that is not a BPMN shape, and a line with a loose end.

When the file lacks something you drew, the drawing stays unsaved. Closing it then says *Some of this drawing is not in its file.* Save it as a `.diacraft` drawing to keep all of it: see [DiaCraft's own files](topic:diacraft-files).

See also:

- [Save in another format](topic:save-across-formats) and [Export a drawing](topic:export-a-drawing);
- [Open a BPMN or XPDL process model](topic:open-process-models).

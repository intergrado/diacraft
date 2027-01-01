---
id: opendocument-drawings
title: OpenDocument drawings
summary: Open and save OpenDocument drawings (.odg), drawing templates (.otg) and flat drawings (.fodg), and what to do when a change cannot be saved into one.
keywords: odg, otg, fodg, opendocument, odf, open document, drawing, template, flat, xml, open, save, refused, cannot save, undo, signature
description: DiaCraft opens and saves OpenDocument drawings (.odg), templates (.otg) and flat drawings (.fodg). See what Save keeps and what to do when a save is refused.
---
DiaCraft opens and saves OpenDocument drawings. Save writes your changes into the drawing's own file and keeps the rest of the file as it was.

## The three types {#types}

| Type | What it is | Opens as |
|---|---|---|
| `.odg` | An OpenDocument drawing, a package of several parts | The drawing itself. Save writes it back as an `.odg`. |
| `.otg` | An OpenDocument drawing template | A new drawing made from the template, with no file yet |
| `.fodg` | A flat OpenDocument drawing: the whole drawing in one XML file | The drawing itself. Save writes it back as a flat file. |

DiaCraft tells the type of a file by what is in it, not by its name.

## Save an OpenDocument drawing {#save}

[Save](cmd:file.save) writes only what you changed into the file: a shape you moved, a text you typed, a shape you added. The parts of the file that your changes did not touch keep their bytes. After the save, DiaCraft reads the file back and compares it with the drawing.

A drawing opened from an `.odg` is saved as an `.odg` by Save, whatever you do to it. To save it as another type, use [Save As](cmd:file.save_as): it offers every type DiaCraft can write.

When you delete a picture or an embedded object, such as a chart or a table, its files leave the drawing at the next save. They stay when another shape or a fill still uses them. If you bring the shape back with [Undo](cmd:edit.undo), the next save writes it again.

A deleted page that you bring back after a save is saved again too, in its place and with its background, notes and layers.

A copy of an embedded object has files of its own in the `.odg`, so you can change one and keep the other.

The words of a shape you add to an `.odg` drawing keep their font, size, color and lists in other programs. Some formats have no place in an `.odg`, such as a size of its own for Arabic or Hebrew letters. DiaCraft keeps them in its own data, and the save says so.

Words that LibreOffice keeps on one line stay on one line in DiaCraft too, also when they are wider than their shape. To break them into lines, make their text block narrower with the [Text Block](ctl:TextBlockTool) tool.

Words that have no color of their own in the file are white on a dark shape and black on a light one. They change with the fill of the shape. Give them a color with [Font Color](ctl:FontColorGallery) and they keep it, whatever the fill is.

DiaCraft does not show the numbers of a numbered list, and its pictures, PDF files and VSDX copies have none: the drawing keeps the list, and LibreOffice shows the numbers.

## Tables {#tables}

A table of an `.odg` drawing opens with its cells, fills, lines and words. It is one shape: you move, size, copy and delete it whole. When you make a table smaller, each row stays as high as its words need. A comment, a link or a connector belongs to the whole table, not to one cell.

To type in a cell, double-click it, or click it in a selected table and type. [Tab](key:Tab) keeps your words and opens the next cell, and [Shift+Tab](key:Shift+Tab) the one before. [Esc](key:Escape) closes the cell and leaves the table selected.

Find, Replace, Spelling and the letter and paragraph looks work in cells. Bold, size or color on the whole table go to every cell, in one step of Undo.

### Rows that grow {#table-rows}

When a drawing opens, each row is made high enough for its words. This does not count as a change, and the file stays as it was.

A row grows when your words need more room than the old ones did and more than the row has. The rows below move down, and the table gets taller. Connectors glued to the table follow. Other shapes stay where they are, so a table can grow over them.

The row gets shorter again when you delete words, but never shorter than it was when you opened the drawing or last changed the size of the table.

Save writes your words into the table of the file. It writes the heights of the rows too when a row grew, or when the table would open with other heights.

### Change the look of a cell {#table-look}

A table keeps the fills and lines of its cells, and its rows and columns. While it is selected, the commands that would change its look are grayed. They are every color and row of the Fill and Line menus, and the whole Effects menu.

Rotate Text, Change Shape and Convert to Group are grayed too. The tip of each says why. To change a cell, take the table apart:

1. Select the table.
2. Choose [Ungroup](ctl:ObjectsUngroup). Each cell becomes a shape with its words.
3. Change the shapes as you like.

A solid line round a cell goes with the cell. Other lines, such as dashed ones, become shapes of their own.

The file then holds shapes in place of the table, and grouping them makes no table again. [Undo](cmd:edit.undo) brings the table back.

| DiaCraft says | What to do |
|---|---|
| Click a cell to type in it. | Click the cell, then type. |
| This is the last cell. DiaCraft does not add rows yet. | Press [Esc](key:Escape) to close the cell. To add a row, ungroup the table and copy the shapes of a row. |
| A table of an OpenDocument drawing keeps its own fills and lines. Ungroup it to change them. | Choose Ungroup, then change the shapes. |
| The words of a table turn only with the whole table. Ungroup it to turn them on their own. | Turn the whole table, or choose Ungroup and turn the words of one cell. |
| A new shape would replace the cells of a table and their words. Ungroup it to change one cell. | Choose Ungroup, then use Change Shape on the cell. |
| A table is a group already. Ungroup it to get its cells as shapes. | Choose Ungroup. |
| A data graphic cannot be put on a table. Put it on a shape beside the table. | Draw a shape beside the table, and give the data graphic to that shape. |

### Turned and flipped tables {#table-turned}

LibreOffice Draw turns only the lines of a turned table: its cells and words stay upright. It shows a flipped table unflipped. To turn a table for LibreOffice Draw, ungroup it, group the shapes again and turn the group.

### What a table does not show {#table-limits}

- A table with more than 5,000 cells shows as a picture or a box, and you cannot type in it. So does a table that takes the tables of a drawing past 20,000 cells.
- A table, a picture or a shape inside a cell is not shown.
- A gradient, a pattern or a picture that fills a cell shows as one color.

The file keeps all of these, and the notes of the drawing name them.

### Tables in other types {#table-types}

A `.diacraft` or `.vsdx` copy keeps the table, so an `.odg` saved from the copy holds a table again. That includes words that another program changed in the `.vsdx`. When the other program changed more than words, the `.odg` gets a group of shapes, and DiaCraft says so.

A `.drawio`, `.svg` or `.pdf` file shows the cells, lines and words of the table as shapes.

## Older drawings {#older}

An older OpenDocument drawing says where a connector begins and ends, but not the way it takes. DiaCraft draws that way when it opens the drawing, with the words of the connector on it. This does not count as a change, and the file stays as it was until you edit the drawing.

## Cubes, cans and other shaded shapes {#faces}

A cube, a can or a sheet with a turned corner has faces that are lighter or darker than its fill. DiaCraft shows them as LibreOffice Draw does. When you give the shape another fill or the drawing another theme, the faces change with it.

## When a change cannot be saved {#refused}

Some changes cannot be written into an OpenDocument file. Then Save writes nothing, a message names the change that cannot be written, and your drawing keeps all its changes. Choose one way out:

1. Undo that change with [Undo](cmd:edit.undo), then save again, or
2. Save the drawing with Save As as a `.diacraft` file, which keeps every change.

The file on the disk stays as it was until a save works.

## How large a drawing may be {#size}

An `.odg` file holds a page of about 5,000 BPMN tasks with their flows, and fewer when the tasks have long texts. Save does not write a larger drawing: a message says so, and the file stays as it was.

Save a larger drawing with [Save As](cmd:file.save_as) as a `.vsdx` file, which holds about 8,000 such tasks on a page, or as a `.diacraft` file.

## Flat drawings {#flat}

A `.fodg` holds the drawing in one XML file. Save writes your changes back into that file, as a flat file, whatever it is called. The title and the other [properties](topic:reopen-drawings#properties) of the drawing go into it too.

The print header and footer, shape data sets, linked data and diagram rules are kept in the file too. A shape that you link to data gets no data graphic there, because a flat file has no place for one. Another program that saves the file may leave them out.

Parts kept from another program's file have no place in a flat file. Save writes the file without them, says so and keeps the drawing unsaved. To keep them, save the drawing with Save As as a `.diacraft`, `.odg` or `.vsdx` file.

Save refuses some changes in a flat file and names them: a new master or theme, or a changed style. See [When a change cannot be saved](#refused).

Save As does not offer the flat type. It writes a `.diacraft` file, an `.odg` or `.otg` package, a diagram or a VSDX type, and leaves the `.fodg` as it was.

## Templates {#templates}

Opening an `.otg` starts a new drawing made from it, and the template file is not changed. To make an OpenDocument template, save a drawing with Save As as an `.otg`. See [Make and change a template](topic:make-a-template).

## Another program's save {#other-programs}

After you save a drawing as an `.odg`, a message may say that it holds behavior that another program's save would drop. Examples are shapes with formulas that read other shapes, or shapes with data rows.

DiaCraft keeps them in the file. Another program that saves the file can drop them, give the shapes new numbers and route the connectors again. Keep a `.diacraft` copy of a drawing that other people edit elsewhere.

A drawing that came from a VSDX file or a `.diacraft` file is written as a whole new `.odg`. What it holds that an OpenDocument drawing has no place for is kept inside the file in DiaCraft's own way, and a card says so after the save. See [Save in another format](topic:save-across-formats).

## BPMN files {#bpmn}

An OpenDocument drawing states every color of every shape, also the ones no one chose. So a `.bpmn` file saved from a drawing that went through an `.odg` leaves out a white fill or a black line, even one you chose. Every other color is in it.

To keep white fills and black lines, [save the process model](topic:save-process-models) from a `.diacraft` copy that was never an `.odg`.

## Shapes inside a hyperlink {#links}

Another program can put a shape inside a hyperlink. DiaCraft shows the shape on the page, and you edit it like any other. The hyperlink stays round the shape in the file when you move, copy or group it.

DiaCraft does not list that hyperlink with the links of the shape and does not follow it. To give the shape a link you can click in DiaCraft, see [Add hyperlinks to shapes](topic:add-hyperlinks).

## Signed drawings {#signatures}

DiaCraft keeps the signature of a signed drawing as it is, and does not sign files itself. Once you change the drawing and save it, the signature no longer matches the file.

A stencil is never saved as an OpenDocument file.

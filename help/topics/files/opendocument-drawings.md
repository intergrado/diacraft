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

A copy of an embedded object has files of its own in the `.odg`, so you can change one and keep the other.

The words of a shape you add to an `.odg` drawing keep their font, size, color and lists in other programs. Some formats have no place in an `.odg`, such as a size of its own for Arabic or Hebrew letters. DiaCraft keeps them in its own data, and the save says so.

Words that LibreOffice keeps on one line stay on one line in DiaCraft too, also when they are wider than their shape. To break them into lines, make their text block narrower with the [Text Block](ctl:TextBlockTool) tool.

Words that have no color of their own in the file are white on a dark shape and black on a light one. They change with the fill of the shape. Give them a color with [Font Color](ctl:FontColorGallery) and they keep it, whatever the fill is.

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

An `.odg` file holds a page of about 1,900 BPMN tasks with their flows, and fewer when the tasks have long texts. Save does not write a larger drawing: a message says so, and the file stays as it was.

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

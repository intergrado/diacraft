---
id: save-drawio-diagrams
title: Save a drawing as a .drawio diagram
summary: Save or export any drawing as a .drawio file or inside an SVG or PNG picture, every page, and read what the file could not keep.
keywords: drawio, dio, save, save as, export, diagram, convert, file, compressed, summary, svg, png, picture, image
site: no
---
DiaCraft writes a whole drawing as a `.drawio` file: every page, with its layers, shapes and groups, fill and line, connectors and what they are glued to, text, data, links, pictures and page colours.

## Save As {#save-as}

1. Choose [Save As](cmd:file.save_as).
2. Choose the type for `.drawio` files. It comes after the OpenDocument types.
3. Give a name and save.

The file becomes the drawing's own, and [Save](cmd:file.save) writes it again. A stencil is not offered this type.

DiaCraft reads the file again, in memory, before it writes it. A drawing too large for that, with very many shapes above all, is not written: the message says why, and a file that was there stays as it was. Save such a drawing as a `.diacraft` file.

If the drawing holds a macro project, DiaCraft asks before it saves, since a `.drawio` file cannot hold one. Leave the macros out and the diagram is written; the drawing keeps the project.

## Save inside a picture {#pictures}

Two more types keep the whole diagram inside a picture: `.drawio.svg` and `.drawio.png`. Programs that show pictures show the drawing, and diagram programs that read such files open it with every page. They come after the `.drawio` type in Save As and in Export. In Export the picture shows the page on view. A Save shows the first page.

On a Mac the name in the dialog may show only `.svg` or `.png` while you choose one of these types. A line under the list of types says what the file is saved as, such as "Saved as .drawio.svg".

Save As has no plain SVG or PNG type. There a name that ends in `.svg` or `.png` is saved as the diagram inside that picture: `plan.png` is saved as `plan.drawio.png`, and the message names the file. If that file is there, DiaCraft asks before it replaces it. Export has the plain picture types too, so there such a name writes a plain picture.

A diagram too large for such a picture, more than 64 MiB of diagram inside an SVG or a picture of more than 256 MiB, is not written: the message says why, and a file that was there stays as it was.

## Save a diagram you opened {#opened}

A diagram you open is a new drawing with no file. [Save](cmd:file.save) offers the `.drawio` type first, with the diagram's name, in the folder it came from, or, for a diagram that came inside a picture, that picture first. You may choose another type, such as `.diacraft`. Nothing is written over a file until you agree.

A diagram that came compressed is saved compressed. Every other drawing is saved plain.

In a browser that only downloads files, a card asks for the name. If you give the name of the diagram you opened, DiaCraft asks before it saves, because your browser may keep both files.

## Export a copy {#export}

1. Choose [Export](cmd:file.export), in the File view or on the View tab.
2. Choose the type for `.drawio` files and give a name.

Export writes a copy with every page, whichever page is on view. The drawing, its file and its unsaved changes stay as they were. An export never writes the drawing's own file. A macro project is left out, and the card says so.

## Export the current page as Excalidraw {#excalidraw}

Choose **Export**, then **Excalidraw scene** to create an editable copy of the page on view. Choose **Editable Excalidraw SVG** or **Editable Excalidraw PNG** to embed the scene in a picture of that page. Other pages and DiaCraft's formulas and master shapes are not included. Keep a DiaCraft drawing for work you want to open and edit here.

## Read the card {#card}

After each save or export of a diagram, inside a picture or not, a card over the drawing says what the file could not keep, with counts. Its first sentence is always there: formulas, master shapes and other ShapeSheet data are not in the file. Close the card with its button. It takes no keys from the drawing.

## What the file keeps {#kept}

- A shape locked against moving, resizing, turning, deleting or text editing keeps that lock, and a shape whose aspect ratio is locked keeps it. Connectors keep these locks too.
- Text that is not in the middle of its shape, such as the text of a Basic Ellipse, keeps its place: the file holds it as margins. A text turned against its shape is placed in the shape, and the card says so.
- A connector end glued to another connector or to a line is written as glue to it. One that floats at the middle of a connector floats there again.
- A connector with a route too long to write is saved straight or shortened, and the card says so.

## Open the file again {#again}

DiaCraft opens a `.drawio` file it wrote as a new drawing. The shapes keep how they look, but not their formulas or their master shapes. Each page keeps its measurement units: DiaCraft writes them in the file, on every page. A connector end glued to a line or to another connector opens glued to a connection point added there, at the same place. To keep everything for later work, save a `.diacraft` copy too.

## From the command line {#command-line}

The command line converts a drawing without the window. Add `--compressed` for compressed pages:

```sh
diacraft-cli convert plan.diacraft --out plan.drawio
diacraft-cli convert plan.diacraft --out plan.drawio --compressed
diacraft-cli convert plan.diacraft --out plan.drawio.png
```

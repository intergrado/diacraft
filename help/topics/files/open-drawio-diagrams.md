---
id: open-drawio-diagrams
title: Open a .drawio diagram
summary: Open a .drawio or .dio diagram, or one inside an SVG or PNG picture, as a new drawing, see what was left out, and save it again.
keywords: drawio, dio, open, import, diagram, convert, file, svg, png, picture, image
site: no
---
DiaCraft opens a diagram saved as `.drawio` or `.dio`, or inside a picture as `.drawio.svg` or `.drawio.png`, as a new drawing. Opening reads the file and does not change it.

## Open a diagram

1. Open the File view and choose [Open](cmd:file.open).
2. Choose a file that ends in `.drawio` or `.dio`. The list of file types has an entry for them. A diagram that has another name, such as `.xml`, opens from All files: DiaCraft reads what is in the file, not its name.

In the desktop app you can also drop the file onto the drawing window. If the open drawing has changes, DiaCraft asks whether to save them first: Cancel keeps the drawing and its changes, and Don't Save opens the dropped file, leaving the drawing on disk as it was.

If there is too little memory to calculate the diagram or route its connectors, DiaCraft tells you and keeps your current drawing open.

The drawing takes the file's name. It has no file of its own yet, so it shows no unsaved mark until you change it.

A file that DiaCraft saved keeps the measurement units of each page, and opens in them. A file from elsewhere says nothing about units, so each page is measured by its paper size: an ISO size such as A4 or A3 in millimetres, and a US size such as Letter, Legal or Tabloid in inches. A page of any other size, or with no paper size, follows the measurement region of your system, as a new drawing does. A shape whose aspect ratio the diagram holds fixed opens with that lock.

## Diagrams inside pictures {#pictures}

Some programs save a diagram inside a picture: an SVG or a PNG that shows the drawing and also holds the whole diagram. DiaCraft opens such a file as the diagram, as it opens a `.drawio` file, whether you choose it in Open or drop it on the window. It looks at what is in the file, not at its name. Open lists these files under All files, and a `.drawio.svg` also among the SVG files.

The drawing is made from the diagram inside, and the picture around it is not kept. The drawing takes the file's name without its picture type, so `flow.drawio.png` is `flow`. A picture that holds no diagram is not opened as a diagram.

## Import a Mermaid flowchart {#mermaid}

Open or drop a `.mmd` or `.mermaid` file to make a new editable drawing. You can also paste source beginning with an explicit header such as `flowchart LR` into an open drawing. The importer supports basic rectangles, decisions, `-->` arrows and arrow labels, with one statement per line. It lays out the result by node order, not exactly as the original renderer does. Other diagram types, subgraphs and custom styles are refused rather than silently left out. Save the result as a DiaCraft drawing; the source stays unchanged.

## What opens

- Every page, with its layers.
- Shapes with their fill, line, shadow, locks and groups. A shape drawn by a stencil that the file holds keeps that outline and its connection points. Colours, line styles, text and pictures inside the stencil are not kept.
- Connectors, glued to their shapes, with their line ends and labels. A connector that ends on another connector is glued to a connection point DiaCraft adds there, so its end follows. DiaCraft routes a right-angle connector that has no bends of its own.
- The text of shapes and connectors, and their data, links and tooltips.
- Pictures that the diagram holds itself, page colours and background pages. A page colour becomes a background page of its own.

A picture that the diagram only names by a web address is not downloaded. It opens as an empty box that keeps the address as a link. GIF pictures are kept and saved but drawn as a placeholder. SVG and WebP pictures are shown, and stay SVG and WebP when you save the drawing as an OpenDocument or a VSDX file. Such a file also holds a PNG copy of each, which other programs can show.

## What is not read yet

The shapes of stencil libraries are not available yet. A shape from a library opens as a rectangle that keeps its name.

## Read the card

A card over the new drawing says what was left out, drawn plainly or routed again, with counts. Close it with its button. It goes when you make or open another drawing.

## Save the drawing

Choose [Save](cmd:file.save). DiaCraft asks for a name and offers the `.drawio` type first, with the diagram's name, in the folder it came from. A diagram that came inside a picture is offered as that picture first, then as `.drawio`. You may choose `.diacraft`, a VSDX or an OpenDocument type instead. The diagram you opened stays as it was unless you save over it and agree to that.

[Save a drawing as a .drawio diagram](topic:save-drawio-diagrams) says what the file keeps.

## From the command line

The command line converts a diagram without the window:

```sh
diacraft-cli convert flow.drawio --out flow.diacraft
```

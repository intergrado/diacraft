---
id: file-formats
title: Open and save drawing files
summary: Open VSDX, OpenDocument and diagram files, and choose what a drawing is saved as.
keywords: file formats, open, save as, convert, vsdx, odg, otg, fodg, drawio, dio, excalidraw, scene json, stencil, template, macros, export
path: guides/file-formats
seo_title: Open and convert Visio, draw.io and .odg files
description: Open Visio, draw.io and OpenDocument drawings, then save an editable copy as a .vsdx, .drawio, .odg or .diacraft file. See what each can hold.
h1: Open and save *drawing files*
---
Use **File**, **Open** to revise a drawing. Save updates an existing VSDX or OpenDocument drawing in its own format. A template, a draw.io diagram you open or an Excalidraw drawing starts a new drawing, and your first save asks for a name.

## Visio drawings, stencils and templates {#vsdx}

- **Drawings** use `.vsdx` or `.vsdm`. Use Save As with a new name if you want a separate working copy.
- **Stencils** use `.vssx` or `.vssm`. To use their shapes in a drawing, open the stencil from the Shapes window and drag a shape onto the page.
- **Templates** use `.vstx` or `.vstm`. Opening a template starts an untitled drawing. Its first save asks for a name of its own.

The formats ending in `m` can carry a macro project. DiaCraft preserves the project as file data and never runs it. If you choose a VSDX type that cannot carry macros, Save As asks whether to leave them out. Cancel to keep the project.

## OpenDocument drawings {#opendocument}

Open an `.odg` to edit a packaged drawing. Open an `.otg` to start a new drawing from a template. If an edit cannot be written to the requested format, DiaCraft explains why and leaves the existing file intact.

A `.fodg` holds its drawing in a single XML file. Save writes edits back to that file. Save As writes the drawing as another type and leaves the `.fodg` as it was; no Save As writes a `.fodg`. Save says which data a `.fodg` could not keep.

## Open and save a draw.io diagram {#drawio}

DiaCraft opens and saves `.drawio` files. Choose **File**, **Open** and select a `.drawio` or `.dio` file. Plain and compressed diagrams, and diagrams kept inside `.drawio.svg` and `.drawio.png` pictures, open as new drawings with their pages, layers, shapes, connectors, text, data, pictures and page colors. Read the import summary to see which items DiaCraft simplified or left out.

Shapes, words and lines open at the size the diagram gives them. A page scale in the diagram says how the page prints, so it becomes the print zoom. A save writes the page scale and the paper back.

A page opens with the printer paper it names. When it covers several sheets, its print margins are 0, so it prints on the same sheets as before.

Connectors run as the diagram draws them. DiaCraft routes a connector when you move a shape it is glued to, or reset it. The shapes of the flowchart, basic, block arrow, BPMN, C4, cloud and Kubernetes libraries open as DiaCraft’s own shapes. A shape that carries its own stencil is drawn with its outline and connection points.

In a label that wraps, a word longer than its shape stays whole and stands out of it.

A BPMN event, task, gateway or data object opens with the kind it has in the file. Shape Data shows the kind, such as a timer event or a user task. A `.drawio` save writes the kind back. If you change it in Shape Data, the save writes the new kind.

Save As writes any drawing, except a stencil, as a `.drawio` file with every page. Export writes a copy with every page and leaves your drawing as it was. A card then says what the file could not keep. Formulas, master shapes and other ShapeSheet data are not in it, and DiaCraft opens its own file as a new drawing.

The first Save of a diagram you opened offers a `.drawio` file of the same name, and a compressed diagram stays compressed. You can choose `.diacraft`, VSDX or OpenDocument instead. Nothing is written over your original file until you agree. From a terminal, `diacraft-cli convert plan.vsdx --out plan.drawio` does the same conversion.

## Open an Excalidraw drawing {#scene-json}

Choose **File**, **Open** and select an Excalidraw `.excalidraw` file, or a `.json` file that holds an Excalidraw scene or shapes copied in Excalidraw. A PNG or SVG with a scene inside works too. It opens as a new drawing of shapes you can edit, with its text, groups, arrows, freehand strokes and pictures, and a card lists what was approximated.

Save As gives it a file of its own, first offered as an Excalidraw scene; choose `.diacraft` to keep everything you add. See [Open an Excalidraw drawing](topic:open-scene-json) and [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes).

## Choose another format {#another-format}

Choose **File**, **Save As** and pick a type. Select `.diacraft` to keep editing in DiaCraft’s native format, or save a VSDX drawing as an OpenDocument drawing and an OpenDocument drawing as a VSDX type. Where the new type cannot hold part of a drawing, the save tells you what, in words.

To share a finished page, use **File**, **Export** for a picture, a PDF, a Mermaid flowchart or an Excalidraw scene. A picture is a PNG, JPG, GIF, TIFF, BMP, SVG, EMF or WMF file. Export also writes every page as a web page or as slides, and a `.drawio` or `.bpmn` copy of the drawing.

| The drawing came from | Save writes | Save As can write |
|---|---|---|
| A VSDX drawing, `.vsdx` or `.vsdm` | The same file | Any of the six VSDX types, a `.diacraft` file, `.drawio`, `.excalidraw`, `.odg` or `.otg` |
| A draw.io diagram you opened, `.drawio` or `.dio` | A new file, first offered as `.drawio` | A `.drawio`, `.diacraft`, `.excalidraw`, VSDX or OpenDocument drawing |
| A drawing you saved as `.drawio` | The same file | A `.drawio`, `.diacraft`, `.excalidraw`, VSDX or OpenDocument drawing |
| An Excalidraw scene you opened, `.excalidraw`, `.json` or inside a picture | A new file, first offered as `.excalidraw` | An `.excalidraw`, `.diacraft`, `.drawio`, VSDX or OpenDocument drawing |
| A drawing you saved as `.excalidraw` | The same file, with one page | An `.excalidraw`, `.diacraft`, `.drawio`, VSDX or OpenDocument drawing |
| A BPMN process model you opened, `.bpmn` | A new file, first offered as `.bpmn` | A `.bpmn`, `.diacraft`, `.drawio`, `.excalidraw`, VSDX or OpenDocument drawing |
| A drawing you saved as `.bpmn` | The same file, with the BPMN shapes and flows only | A `.bpmn`, `.diacraft`, `.drawio`, `.excalidraw`, VSDX or OpenDocument drawing |
| An OpenDocument drawing, `.odg` | The same file | `.odg`, `.otg`, a `.diacraft` file, `.drawio`, `.excalidraw` or a VSDX type |
| A flat OpenDocument drawing, `.fodg` | The same flat file | A `.diacraft` file, `.drawio`, `.excalidraw`, `.odg`, `.otg` or a VSDX type |
| A DiaCraft drawing, `.diacraft` | The same file | The three `.diacraft` kinds, the six VSDX types, `.drawio`, `.excalidraw`, `.odg` or `.otg` |

Save As can also write any drawing as a BPMN process model, `.bpmn`, which holds its BPMN shapes and flows.

An `.excalidraw` file holds one page. Save As writes the page on view, and Save writes that page again.

A stencil is never saved as an OpenDocument file. See [Convert drawings from the command line](topic:command-line).

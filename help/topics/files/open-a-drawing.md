---
id: open-a-drawing
title: Open a drawing
summary: Open a drawing, a template or a stencil file with the Open page, the Open dialog or a drop, and see what each type of file opens as.
keywords: open, file, drawing, open dialog, browse, drop, drag, import, load, vsdx, vsdm, odg, otg, fodg, drawio, svg, graphml, diacraft, template, stencil, types, formats, vdx, vsx, vtx, legacy xml, ctrl+o, ctrl+f12, double-click
description: Open DiaCraft, VSDX, OpenDocument, .drawio and SVG files in DiaCraft from the Open page, the Open dialog or a drop, and see what each type opens as.
---
DiaCraft opens its own files and the files of other diagram programs. Opening reads a file and never changes it: the file changes only when you save.

## Open a file {#open}

1. Choose [Open](cmd:window.openView). The File view opens on its Open page, with your recent drawings.
2. Choose a drawing under **Recent**, or choose **Browse** to show the Open dialog.
3. In the dialog, choose the file and then **Open**.

[Open](cmd:file.open) shows the Open dialog at once, without the Open page. [Open a recent drawing](topic:reopen-drawings) says more about the Open page and its list.

The file opens in a tab of its own. The drawings you have open stay open with their changes, so DiaCraft asks nothing. A file that is open already is not opened twice: DiaCraft shows its tab. See [Work with several drawings at once](topic:several-drawings).

## Double-click a file {#double-click}

When your system opens the file's type with DiaCraft, you can double-click the file in your file manager.

- **While DiaCraft is open,** the file opens in a tab of its window, and the window comes to the front. If your system keeps the window behind, its button in the taskbar asks for your attention. A question or a dialog in the window comes first: the file opens when you have answered it.
- **While DiaCraft is not open,** it starts with the file.

This is the same on Windows, Linux and a Mac. On Windows and Linux, `diacraft --new-window` and the file's name open a second window instead, and DiaCraft started with no file always opens a new window. A copy of DiaCraft that keeps its settings beside the program opens each file in a window of its own.

## The types DiaCraft opens {#types}

The Open dialog lists the types in this order:

1. DiaCraft's own files;
2. the VSDX and OpenDocument types;
3. `.drawio` and `.dio` diagrams, then SVG pictures, then Excalidraw scenes;
4. DOT graphs, GraphML graphs, BPMN process models, XPDL process models and Mermaid diagrams;
5. the legacy XML types, `.vdx`, `.vsx` and `.vtx`;
6. **All files**.

| The file | Opens as |
|---|---|
| A drawing: `.diacraft`, `.vsdx`, `.vsdm`, `.odg` or `.fodg` | The drawing itself. Save writes it back to the same file, in its own type. |
| A template: `.diacraft-template`, `.vstx`, `.vstm` or `.otg` | A new drawing made from the template, with no file. The template is not changed. |
| A stencil: `.diacraft-stencil`, `.vssx` or `.vssm` | The stencil file itself. To use its shapes in a drawing, open it in the Shapes window instead. |
| A diagram: `.drawio`, `.dio`, `.drawio.svg` or `.drawio.png` | A new drawing, with a card that says what was left out. |
| An SVG picture: `.svg` or `.svgz` | A new drawing with the picture in the middle of its page. |
| An Excalidraw scene in `.excalidraw`, `.json`, PNG or SVG | A new drawing of editable shapes, with a card. See [Open an Excalidraw drawing](topic:open-scene-json). |
| A DOT graph: `.dot` or `.gv` | A new drawing of editable shapes and glued connectors, with a card. See [DOT graphs](topic:open-graph-files#dot). |
| A GraphML graph: `.graphml` | A new drawing of editable shapes, containers and glued connectors, with a card. See [GraphML files](topic:open-graph-files#graphml). |
| A BPMN 2.0 process model: `.bpmn` | A new drawing of BPMN shapes, pools and glued connectors, with a card. See [BPMN models](topic:open-process-models#bpmn). |
| An XPDL process model: `.xpdl` | A new drawing of BPMN shapes, pools and glued connectors, with a card. See [XPDL models](topic:open-process-models#xpdl). |
| A Mermaid flowchart, sequence diagram or class diagram: `.mmd` or `.mermaid` | A new drawing of editable shapes and glued connectors, with a card. See [Mermaid diagrams](topic:open-graph-files#mermaid). |
| A legacy XML drawing or template: `.vdx` or `.vtx` | A new drawing, with a card that says what was left out. See [Open a legacy XML drawing](#legacy-xml). |
| A legacy XML stencil: `.vsx` | A new stencil with no file, with the same card. |

The card over a new drawing says what was approximated or left out.

Scenarios for a simulation come with a BPMN model, with the times, costs and people that they give to its steps. Calendars and expressions in them stay in the drawing, but no run uses them.

DiaCraft reads what is in a file, not its name. A drawing whose name ends in another type still opens as what it is, so a file that the dialog does not list can be opened from **All files**. A file that is no drawing is refused in words.

DOT graphs, GraphML graphs, BPMN models, XPDL models and Mermaid diagrams are the exceptions: their names must end in `.dot` or `.gv`, `.graphml`, `.bpmn`, `.xpdl`, or `.mmd` or `.mermaid`. An XPDL model may end in `.xml` too.

See also:

- [DiaCraft's own files](topic:diacraft-files), [VSDX drawings, stencils and templates](topic:vsdx-files) and [OpenDocument drawings](topic:opendocument-drawings);
- [Open a .drawio diagram](topic:open-drawio-diagrams), [Open an Excalidraw drawing](topic:open-scene-json), [Open a DOT, GraphML or Mermaid file](topic:open-graph-files) and [Open a BPMN or XPDL process model](topic:open-process-models);
- [Make and change a template](topic:make-a-template) and [Open and use stencil files](topic:stencil-files).

## Open a legacy XML drawing {#legacy-xml}

The legacy XML drawing format came before VSDX. Its files end in `.vdx`, `.vsx` and `.vtx`.

1. Choose **Browse**, and choose the file's type or **All files** in the dialog.
2. Choose the file and then **Open**. A drawing or a template opens as a new drawing, and a stencil as a new stencil.
3. Read the card. It counts what was left out, such as macros and embedded objects.
4. Choose **Save** to keep the result. DiaCraft asks for a name and offers its own types and the VSDX types.

A page that gives no width or no height gets that of a new page, made to the drawing's scale. You can then export it or save it in another format.

DiaCraft does not write the legacy XML types, and the file you opened stays as it is. If the file is damaged, the message names the line and the column.

## Drop a file on the window {#drop}

In the desktop app, you can also drag a file from your file manager and drop it on the window. A drawing, a template, a stencil file or a diagram opens as it does from the Open dialog, in a tab of its own. When you drop several, each gets a tab, in the order you dropped them.

A picture, a plain SVG drawing among them, is placed on the page on view instead, as one step you can undo: see [Add pictures and SVG drawings](topic:pictures). A picture that holds a diagram opens as the diagram.

In the browser version, drop the file on the page. See [Files in the browser version](topic:files-in-the-browser).

## While a file is read {#reading}

A large file takes a moment to read. A card says **Opening** and the file's name, and after two seconds how long it has taken. Your drawing stays on view until the other one is ready.

**Cancel**, or [Esc](key:Escape), stops waiting and opens nothing. If there is too little memory to open the file, DiaCraft says so. Closing a drawing or a stencil makes room.

## When a file does not open {#refused}

DiaCraft says in a message why it did not open a file, and the drawing you had open stays open. The message names the cause:

- the file is not there, or you may not read it;
- it is no drawing DiaCraft opens, or it was made by a newer DiaCraft. Of an OpenDocument file the message says what it is instead, such as a presentation or a spreadsheet;
- it is damaged or too big to open safely.

[Troubleshooting](topic:troubleshooting#open) says what to do for each.

When DiaCraft opens a file but cannot show all of it exactly as the file says, a small mark with a number appears in the status bar. Click it for the notes. See [Troubleshooting](topic:troubleshooting#looks).

## Open a copy {#copy}

To start a new drawing from a file without touching the file, right-click it on the list of recent drawings and choose **Open a copy**. The copy has no file until you save it. See [Open a recent drawing](topic:reopen-drawings#menu).

## From a program {#programs}

A program opens a file in a tab of its own with [Open in a New Tab](cmd:window.openDrawing) and its `path`. With `file.open` the file takes the place of the drawing in front.

To change a template, a program opens the template file itself: `file.open` with `edit_template` set to true. The window has no control for that. See [Run DiaCraft from the command line](topic:use-diacraft-cli).

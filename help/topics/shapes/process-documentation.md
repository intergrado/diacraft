---
id: process-documentation
title: Document a business process
summary: Write the processes of a BPMN drawing as one web page, PDF or Word document, from the window, a script or the command line.
keywords: process documentation, document, bpmn, report, web page, html, pdf, word, docx, export, flow order, lane, roles, branches, command line, diacraft-cli
site: no
---
DiaCraft writes the processes of a BPMN drawing as one document: a web page, a PDF or a Word document. Write it from the window, from the command line, or from a script or a program.

## Write it from the window {#window}

1. Select **Process**, then **Export**, then **Process Document**. To write a Word document, select [Word](ctl:ExportToWord) instead: it opens the same card with **Word** chosen.
2. Type a **Title** and a **Subtitle**, or keep those shown.
3. Tick the pages to tell. **All process pages** ticks the pages that hold BPMN shapes, and **None** unticks every page.
4. Under **Tell about**, **Order**, **Diagram** and **Table of contents**, choose what the document holds.
5. Choose the **File type**. For a PDF or a Word document, choose the **Paper** too.
6. Select **Save...** and give the file its name.

With **Remember these choices in the drawing** ticked, the next card starts with your choices. It is one step that [Ctrl+Z](key:Cmd+Z) takes back. With **Open when done** ticked, a web page or a PDF opens when it is written. In a browser, the file is downloaded.

In the list of pages, move with the arrow keys and tick with [Space](key:Space). [Enter](key:Enter) saves and [Esc](key:Escape) cancels.

## Write it from the command line {#write}

1. Save the drawing.
2. Run `diacraft-cli document order.vsdx --out order.html`.

The ending of the file gives the type: `.html`, `.htm`, `.pdf` or `.docx`. The command changes nothing in the drawing.

```sh
diacraft-cli document order.vsdx --out order.pdf --page 1 --order name
```

A program or a script sends the command `process.document` with the `path` of the file to write.

## Word {#word}

A Word document tells the same as the web page. Its headings are numbered, the links of the branches go to their elements, and each page's diagram is a picture on a sheet of its own. Your word processor fills in the page numbers of the table of contents when you update it.

The desktop app and the command line write Word, with no office program. The browser version does not, and **Word** is grayed there.

## What the document holds {#holds}

- The title, the line under it, the author and a table of contents.
- One chapter for each page, with its description and its diagram.
- One section for each pool, and one for the elements in no pool.
- Each task, event and gateway, with its lane, its description, who answers for it and where each branch goes.
- The messages and notes of a page, and at the end the resources of the drawing.

A page without BPMN shapes shows its diagram and a table of the shapes that hold Shape Data.

In a diagram, click a shape to go to its section. This works in the web page and in the PDF. In a PDF, click the name of a pool to go to its section.

## The order of the elements {#order}

The elements follow the flow of the process. A branch is told to its end, and what follows a join comes after all its branches. A loop is told once. What no start event reaches comes last.

You can choose the order by name instead, or the order in which the shapes were added.

## Choose what it holds {#choose}

Give the choices as options of the command line, or as parameters of `process.document`.

| Choice | Option |
|---|---|
| Pages | `--page N`, once for each page |
| Title and subtitle | `--title`, `--subtitle` |
| Order | `--order flow`, `name` or `drawing` |
| Kinds of element | `--kinds activities,gateways,events,data` |
| Diagrams on upright sheets | `--portrait` |
| Leave out notes | `--no-notes` |
| Grays | `--black-and-white` |
| No table of contents | `--no-contents` |
| No other Shape Data | `--no-shape-data` |
| Only the resources in use | `--used-resources` |
| Paper of a PDF or a Word document | `--paper a4` or `letter` |

## Keep the choices for the next time {#keep}

The command `process.document_set` keeps choices in the drawing. The next run repeats them, and so does the command line. It is one step that [Ctrl+Z](key:Cmd+Z) takes back.

The option `--no-saved` leaves the kept choices aside for one run. The command `process.document_options` tells what the drawing keeps and what a run would use.

To write the documentation of single shapes, see [Draw business process diagrams](topic:business-process-diagrams#documentation).

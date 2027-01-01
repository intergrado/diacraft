---
id: export-a-drawing
title: Export a drawing
summary: Write a page or chosen shapes as a picture, or the drawing as a web page, a presentation or another format, without changing the drawing.
keywords: export, picture, image, jpg, jpeg, gif, tiff, emf, png, svg, pdf, vector, web page, html, htm, presentation, pptx, slides, drawio, excalidraw, mermaid, mmd, flowchart, share, publish, resolution, dpi, transparent, outlines, open in browser, shape data, hidden page
aliases: export-a-picture, export-a-presentation, export-a-web-page
description: Export a DiaCraft page or chosen shapes as a picture or PDF, or the whole drawing as a web page or presentation. The drawing and its file stay as they were.
---
Export writes a copy of your drawing for people who do not use DiaCraft: a picture, a web page or the slides of a presentation. The drawing, its file and its unsaved changes stay as they were.

## Export {#export}

1. Show the page you want to export.
2. Choose **Export** in the File view, or [Picture](ctl:ExportPicture) in the Export group of the View tab. Both run [Export](cmd:file.export).
3. In the Export dialog, choose a type, give a name, and choose **Save**. A PNG, JPG, GIF, TIFF or BMP picture then asks its [output options](#options), and a PDF asks [how to publish](#publish-pdf).

A name typed with no ending is saved as a PNG picture. While the file is made, the window says that it is exporting, and you can go on working. When it is done, the window says *Exported* and the file's name.

In the desktop app, a picture (PNG, JPG, GIF, TIFF, BMP, SVG, EMF or WMF) then opens with your system's program for its type. To only write the file, clear **Open a picture after exporting it** in [Options, Save](topic:options#save). When no program can open it, the window says so, and the file stays.

In the browser version, an export of handwritten words first fetches the handwriting face and waits for it. See [Write the labels by hand](topic:hand-drawn#handwritten-labels).

## Output options {#options}

After you name a PNG, JPG, GIF, TIFF or BMP picture, a card asks its options: **PNG Output Options**, **JPG Output Options** and so on. SVG, SVGZ, EMF, EMZ, WMF and WMZ ask nothing. Choose **OK** to write the file, or **Cancel** to write nothing. Until you close DiaCraft, each type keeps the choices of your last **OK**.

With shapes selected when you choose Export, the picture holds only them. With none selected, it holds the box round every shape of the page, those of its background pages too. An SVG then holds the whole page.

| Group | Choices |
|---|---|
| **General** for PNG | **Data format** (interlaced or not), **Color format**, **Color reduction**, **Background color** and **Transparency color**. |
| **General** for JPG | **Operation**, **Color format**, **Background color** and **Quality** from 0 to 100. |
| **General** for GIF | **Data format**, **Color reduction**, **Background color** and **Transparency color**. |
| **General** for TIFF and BMP | **Data compression**, **Color format**, **Color reduction** and **Background color**. |
| **Transformation** | **Rotation**, **Flip horizontal** and **Flip vertical**. |
| **Resolution** | **Screen** and **Source** (your display's), **Printer** (your default printer's, or 600) or **Custom**, from 32 to 400 pixels per inch each way. |
| **Size** | **Screen**, **Printer**, **Source** or **Custom** in pixels, centimeters or inches. A custom size keeps the drawing's proportion inside it. |

A grayed box shows what your choice gives. Some choices change others: Group 4 compression makes the color format **Bi-level**, and **RLE** compression needs 16 or 256 colors. A number out of range is named under its box, and the card stays.

**Transparency color** makes every pixel of that color see-through, the white fill of a shape too. A Bi-level PNG shows only black or white as see-through.

## Close while a file is being written {#closing}

If you close DiaCraft while it is exporting, or writing a report as a CSV file, the window waits for the file. It stays open, says which file it waits for, and closes by itself when the file is written. An unsaved drawing is asked about first, as always.

Press close again to stop waiting. DiaCraft asks *... is still being written. Close without it?*: **Wait**, the default, or **Close**. **Close** writes no file, and a file of that name stays as it was. If the file cannot be written, the window stays open and says why.

In the browser version, the page also asks before you leave it while a file is being written.

## The types {#types}

| Type | What you get |
|---|---|
| PNG image (.png) | A picture of pixels, with the [output options](#options) you choose. |
| SVG drawing (.svg) | The page on view, or the shapes selected, as lines and shapes that stay sharp at any size. Each shape keeps its alt text. |
| JPG image (.jpg), GIF image (.gif), TIFF image (.tif), BMP image (.bmp) | A picture of pixels, with the [output options](#options) you choose. |
| Enhanced Metafile (.emf), Windows Metafile (.wmf) | The same part as lines and shapes, at its true size, for programs that take metafiles. |
| Compressed Enhanced Metafile (.emz), Compressed Windows Metafile (.wmz), Compressed SVG image (.svgz) | The .emf, .wmf or .svg file, compressed and often much smaller. Programs that read these types insert it as it is. |
| PDF document (.pdf) | The pages you choose, with working links and a contents list. See [Publish as PDF](#publish-pdf). |
| Web page (.html) | Every page as one web page, with working links and shape data. See [Web page](#web-page). |
| Presentation (.pptx) | Every page as a wide slide, with the page's name as its title. See [Presentation](#presentation). |
| The `.drawio` types | The whole drawing as a diagram, alone or inside an SVG or PNG picture. See [Save a drawing as a .drawio diagram](topic:save-drawio-diagrams#export). |
| BPMN process model (.bpmn) | The processes of the drawing's BPMN pages, as a model that other tools open. See [Save a drawing as a BPMN process model](topic:save-process-models#card). |
| The Excalidraw types | The page on view as an Excalidraw scene, alone or inside a PNG or SVG picture. See [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes#export). |
| Mermaid flowchart (.mmd) | The page on view as a text that many wikis and note programs draw. See [Mermaid flowchart](#mermaid). |

A picture of pixels (PNG, JPG, GIF, TIFF, BMP) and a PDF leave out what does not print. That is a shape marked as not printing, and a shape on a layer whose **Print** box is clear. An SVG, an EMF and a WMF keep them.

In an SVG or a PDF, letters are text where the font allows it, so you can select and search them. The SVG keeps the page's alt text too.

An SVG holds the shapes of hidden layers, not drawn. Delete them first if nobody is to have them.

A picture shows the page on view, or the shapes selected on it. To export another page, show it first. A PDF can hold every page: see [Publish as PDF](#publish-pdf).

## What a program can ask for {#programs}

A program that drives DiaCraft, through MCP or the control channel, names the part and the choices in [Export](cmd:file.export) itself:

- the page, the box round every shape on it, or the shapes it names;
- the choices of a picture made of pixels: its colors, compression and quality, its size and pixels to the inch, its background, and a turn or a flip;
- a PDF of every page, the page, the part in view, the shapes it names or a range of pages, with the choices of the [Options](#publish-options) dialog;
- a web page and the other types beside the pictures.

## Publish as PDF {#publish-pdf}

After you name a .pdf file, the **Publish as PDF** card asks how to make it.

| Choice | What it does |
|---|---|
| **Standard (publishing online and printing)** | The file as you would print it. Chosen each time the card opens. |
| **Minimum size (publishing online)** | A smaller file: pictures are stored at no more than 150 pixels per inch, and photographs as JPEG. Lines and letters are the same. |
| **Open file after publishing** | Desktop only. Your program for PDF files then opens the file. Clear at first, then kept. |

Choose **Publish** to write the file, **Options...** to choose what goes in it, or **Cancel** to write nothing.

### Options {#publish-options}

| Choice | What it does |
|---|---|
| **All** | Every page that prints. |
| **Current page** | The page on view. |
| **Current view** | The part of the page the drawing area shows. |
| **Selection** | The shapes selected when you chose Export, on a page of the same size. |
| **Page(s)** | The pages **From** and **To** name, counted among the pages that print. |
| **Color as black** | Every color that is not white is drawn black. |
| **Include background** | Draws the background pages behind their pages. Ticked at first. |
| **Document properties** | Puts the title, subject, keywords and author of the drawing in the file. Ticked at first. |
| **Document structure tags for accessibility** | Gives a screen reader the pages, the shapes' words and alt text, and the links. Ticked at first. |
| **PDF/A compliant** | Writes the file in the archive format PDF/A. While it is ticked, **Document properties** is grayed and keeps its tick. |

**PDF/A compliant** stays as you set it until you close DiaCraft. The other choices go back to the ones above when the card opens again.

### What is in the PDF {#publish-contents}

- A page for each page published, as large as the drawing's page.
- A link on each shape that has one, to the address or to the page of this drawing it names. A link to a shape goes to that shape's page. A link to a page that is not in the file is left out.
- A contents list: the drawing's name, with a line for each page under it.
- A shape on a layer whose **Print** box is clear is left out, and so is a shape marked as not printing. A hidden layer whose **Print** box is ticked is in the file. See [Layers](topic:layers).
- Lines, fills, shadows, glows and other effects are drawn as they look on the page.

## When something is left out {#left-out}

A few things cannot always be drawn exactly, such as an EMF or WMF picture that DiaCraft cannot read in full. The message then says how many kinds of things on the page were left out or drawn approximately. The status bar's notes say what the drawing area cannot show either: see [Troubleshooting](topic:troubleshooting#looks).

## Replace a file {#replace}

When the name you chose is a file that is there already, the Export dialog asks before it replaces it. If DiaCraft adds the ending to a name you typed and a file of that name is there, DiaCraft asks: **Replace** or **Cancel**.

If an export cannot be written, the message says why. A file that was there stays as it was.

## Web page {#web-page}

A web page is one file that opens in any browser. Each page is a section with its name, the shapes keep their links, and the file needs nothing else: no script, no folder of pictures, nothing fetched from anywhere.

1. In the Export dialog, choose **Web page (.html)** and give a name. A name that ends in .html or .htm is a web page.
2. On the **Save as Web Page** card, choose what to publish, then choose **OK**. **Cancel** writes nothing.

On the desktop, with **Open in browser after saving** ticked, the page then opens in your web browser. If the browser cannot be started, the window says so, and the file stays where you saved it.

### The card {#card}

| Choice | What it does |
|---|---|
| **All**, **Current page**, **From** and **To** | Which pages go in the file. All is every page but the background pages. From and To take the page tabs' numbers. |
| **Page title** | The title of the page and its first heading. It starts as the drawing's name. |
| **Include shape data** | A closed **Shape data** table under each page that has shape data to show. Ticked at first. |
| **As text**, **As outlines** | As text, the letters stay text you can select and find. As outlines, they look the same on any computer. |
| **Open in browser after saving** | The desktop only. Ticked at first. |

The card keeps your choices, except the title, until you close DiaCraft.

### What is in the web page {#what}

- A heading with the title and, when there is more than one page, a list of links to the pages.
- Each page as a picture that shrinks to fit the window, with its background pages behind it. The alt text of the page and its shapes stays for screen readers.
- Links. A shape's default link works with a click when it goes to a web, FTP or mail address, a page of this drawing or a shape of it. Any other address is left out. See [Add hyperlinks to shapes](topic:add-hyperlinks).
- A marker on each shape that leads to another page of the drawing. It is a small square with an arrow, in the shape's lower right corner or right of a very small shape. A click opens that page, also when the shape itself links to a web address. A page you leave out of the file has no marker.
- Under each page, the closed Shape data table with the shape, the label and the value of each row that is shown. Hidden rows, and the shapes on hidden layers, are left out.
- The documentation of a BPMN shape, flow or lane is whole in that table, with its lists, tables, links and bold words formatted. See [Write documentation](topic:business-process-diagrams#documentation).

The page has no reports, no search box, no style sheet of your own and no other picture formats, and a click on a shape shows no details. The browser's own Find searches the text and the table.

## Presentation {#presentation}

A presentation is a .pptx file that presentation programs open. Choose **Presentation (.pptx)** in the Export dialog.

- **One slide for each page**, in the order of the page tabs, whichever page is on view. A page with nothing on it has a slide too.
- **The title** is the page's name. A long name is set smaller, so that it fits above the picture.
- **The picture** is the page on white paper, as large as fits under the title and never stretched. Its background pages are drawn behind it, and have no slides of their own.
- **The alt text** of the picture is the page's alt text, or its name when it has none. See [Alt Text](topic:page-setup#alt-text).
- **A page marked hidden** by the `UIVisibility` cell of its ShapeSheet has a hidden slide, which a slide show skips. The window names such pages when it is done.

Each slide is a picture: its shapes, links and shape data cannot be used in the presentation program. Keep the drawing to make changes, and export it again. DiaCraft writes presentations and does not open them.

The presentation holds the drawing's document properties. They are its title, subject, author, last editor, manager, company, category, keywords, comments, dates and custom properties. A few kinds of custom property have no place in it, and the window says how many were left out.

> Read the properties before you send the file to other people. See [Edit the drawing's properties](topic:reopen-drawings#properties).

## Print to a PDF {#pdf}

A PDF made by Export holds the page at its own size, on one sheet. To get what a printer would put on paper, sheet by sheet, use Print and choose **Save as PDF** as the printer. See [Print a drawing](topic:print-a-drawing#printer).

## From the command line {#command-line}

The command line takes these choices:

- the page, by its number;
- the pixels to the inch of a PNG;
- letters as outlines in an SVG or a PDF;
- no white paper under the drawing;
- the part, the size, the colors and the other choices of a picture;
- the pages of a PDF, and its choices.

It writes the same web pages and presentations, of every page or of one. It also writes a page as a [Mermaid flowchart](#mermaid).

```sh
diacraft-cli export plan.diacraft --page 2 --dpi 300 --out plan-page2.png
diacraft-cli export plan.diacraft --text outlines --transparent --out plan.svg
diacraft-cli export plan.diacraft --out plan.html
diacraft-cli export plan.diacraft --page 2 --out page2.pptx
diacraft-cli export plan.diacraft --page 2 --out page2.mmd
diacraft-cli export plan.diacraft --pages 2-3 --contents-name "Ground floor" --out plan.pdf
```

See [Run DiaCraft from the command line](topic:use-diacraft-cli#export) and [Convert drawings from the command line](topic:command-line#export-a-page).

In the browser version, the file is written where you choose, or downloaded. The web page card has no tick for opening it. See [Files in the browser version](topic:files-in-the-browser#export).

## Mermaid flowchart {#mermaid}

A Mermaid flowchart is a text that describes shapes and the links between them. Many wikis and note programs draw it. Choose **Mermaid flowchart (.mmd)** in the Export dialog, or give a name that ends in `.mmd` or `.mermaid`. DiaCraft writes the page on view. The command line and automation write it too.

In the browser version the file is downloaded.

When the file is written, a card says what was left out or changed. A stencil is not exported as a flowchart. To put the text on the clipboard instead, see [Copy to Mermaid](topic:copy-and-paste#mermaid).

**What is written**

- Flowchart shapes, each with its form and its text. A shape Mermaid does not have is written as a box.
- Connectors with both ends glued, with their text, their dotted or thick line and their arrowheads.
- Containers and swimlanes, as subgraphs with their titles.
- The alt text of the page, as the title and the description.

**What is left out**

The text holds no places, sizes, colors or fonts. Pictures, loose text, lines that join nothing and shapes on hidden layers are left out. So are phases of a swimlane and shapes with no text and no connector. Shape data, links and comments are not in it.

The program says each kind of thing it left out, and how many. A page with no shape to show is refused. So is a page with more than 10,000 shapes, 10,000 connectors or 32 containers one inside another.

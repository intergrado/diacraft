---
id: start-from-template
title: Start a drawing from a template
summary: Start a new drawing from the File view, blank or from a template, and read what each template's picture shows.
keywords: new, template, blank, drawing, flowchart, network, org chart, swimlanes, create, gallery
site: no
---
A template gives a new drawing its page, its theme if it has one, and the stencils its kind of diagram needs. Some templates also put a first shape or frame on the page.

## Start a drawing

1. Open the File view and choose New.
2. Choose a tile from Featured, or open Templates and select a category. Its detail opens, with the name, the category, a description, a larger picture and the page size.
3. Select Metric Units or US Units when both are offered. The page size changes to match.
4. Choose Create.

DiaCraft asks about unsaved changes first. Choose Close, or press [Escape](key:Escape), to go back to the gallery and make nothing.

Blank Drawing starts with an empty portrait page and the Basic Shapes stencil. [New drawing](key:Cmd+N) starts one in the regional units. Use File, New to choose the units yourself.

Opening a template file also starts a new drawing made from it. The template file itself is not changed.

## Find a template {#search}

Type in **Search templates** to filter the local catalogue by name, category, description, ID or keyword. Every search word must match the beginning of a word. Press [Down](key:Down) to reach the first result and [Enter](key:Enter) to open its details. [Escape](key:Escape) clears a search and restores the gallery. Programs can search the same catalogue with [Templates](cmd:template.list).

## When DiaCraft starts {#at-start}

DiaCraft starts on a new blank drawing that is not saved. Close it, or open a file, and DiaCraft asks nothing while you have changed nothing in it. When you start DiaCraft with a file, it shows that file. To start on the File view's Home page instead, choose File, Options, Advanced, and tick **Show New screen on launch** ([Show New screen on launch](cmd:window.newScreenOnLaunch)). The choice is kept with your settings and takes effect at the next start. Back, or Escape, then shows the new drawing.

> In the browser version everything stays on your own computer: your drawings are in the page, and your settings are in your browser's local storage.

## Template setup {#template-setup}

Choose **Organization Chart Wizard** to build a reporting hierarchy from a CSV, TSV or XLSX employee file. **Start with an empty chart** creates the page and opens the organization stencil. On an existing organization chart, choose [Import](ctl:OrgChartDataImport) on the Org Chart tab.

1. Choose your employee file. A .txt file uses commas by default. Select TSV for tab-separated text.
2. Select the table and indicate whether its first row holds headings. A workbook can offer worksheets and named ranges.
3. Choose the unique employee identifier, the column containing each supervisor’s identifier, the display name and an optional title. Check any columns to keep as Shape Data. The number beside a heading identifies its column.
4. Review the employee and page counts. Finish creates one page per executive and connects each supervisor to their reports. When a supervisor is missing, Yes starts the affected branch on another page. Employees caught in a cycle and their reports are omitted with Yes. No and Cancel stop the import.

A duplicate or empty identifier needs correction before finishing. In a drawing you already opened, an import uses an empty page or adds pages after existing content. One Undo removes the imported chart.

If a drawing is already open, **Cancel** keeps that drawing and its undo history. With no drawing open, or with the untouched blank page shown at startup, Cancel leaves the empty template page. On Finish, answer the save question if the current drawing has unsaved changes. You can cancel creation while the progress indicator is visible. When a running setup offers Stop, use it to keep the diagram built so far. If creation fails, correct the input or retry from setup.

## Use the keyboard

Press [Tab](key:Tab) to move from tile to tile, and [Enter](key:Enter) to open the detail of the tile that has the focus.

## Read the picture

Every template's picture is drawn inside the same frame: a pale sheet with a dark edge, a teal line under the top and a small teal mark in the upper left. The picture is a sketch of the kind of diagram. It is not a picture of the page you get.

| Sketch | Shown by |
|---|---|
| Steps and a decision | Flowchart templates |
| Lanes with steps across them | Cross-Functional Flowchart |
| A hub with devices around it | Network diagrams |
| Boxes in three levels | Organization Chart |
| Rooms and doors | Floor Plan and related plans |
| Milestones on an axis | Timeline and Gantt Chart |
| A bed with rows of plants and a planting key | Raised Bed Garden |
| An enclosure of spaces, a switch symbol and a load | Residential Electrical Panel |

Other templates show two boxes joined to a third. The frame has the same shape whether the template's page is upright or on its side.

## What is not available yet

The New page has no sample diagrams and no folder of your own templates.

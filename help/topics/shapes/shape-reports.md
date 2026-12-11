---
id: shape-reports
title: List the shapes of a page in a report
summary: Run a report on the current page and place it as a table, including a bill of materials with part quantities.
keywords: report, shape report, schedule, door schedule, window schedule, equipment list, valve list, table, inventory, shape data
site: no
---
A shape report lists the shapes of one kind on the page, with their text and their Shape Data, one row each. The **Bill of materials** instead counts instances of each master. DiaCraft places the list on the page as a table that you can move, restyle and type in.

The bill of materials counts a part placed from a stencil once, not the shapes that make up its drawing. It does not count freehand shapes or other report tables. For building services, open **Plumbing** or **Pipes and Valves** under [Building Plan stencils](topic:building-services). For a breaker box, start with a [Residential Electrical Panel enclosure](topic:electrical-panels).

## Run a report

1. Go to the page you want listed.
2. Choose Review, then [Shape Reports](ctl:ShapeReports).
3. Choose a report. The dialog shows what it lists and its columns.
4. Choose **Run**.

The table appears in the middle of the page and is selected. One undo step takes it back. If nothing on the page is of the report's kind, the dialog says so and the page stays as it was.

## The reports {#list}

| Report | Lists the shapes whose data says they are |
|---|---|
| Door schedule | doors |
| Window schedule | windows |
| Space report | spaces |
| Asset report | furniture, equipment, computers and printers |
| Move report | the same assets, with the space each belongs to |
| Equipment list | process equipment |
| Pipeline list | pipelines |
| Valve list | valves |
| Instrument list | instruments |

Each report lists the shape's text first, then the Shape Data fields of its kind in a fixed order. A field that is hidden on a shape is left empty, except the space an asset belongs to in the Move report. These columns are DiaCraft's own choice and may change.

## Drop a report shape {#drop}

The floor plan and process stencils have report shapes, such as Door schedule and Equipment list. Dropping one runs its report: the table lands where you drop it, and the report shape itself is not added. If nothing matches, the status bar says so.

## Limits {#limits}

A report reads at most 20,000 shapes of the page, groups and their members included, and lists at most 500 rows. A cell holds at most 160 characters of plain text. When a report stops at a limit, it says so.

A report's own table is never listed by a later report.

## What is not available yet {#not-yet}

You cannot make, change, remove or browse for report definitions yet. A report cannot be written to a workbook, a web page or an XML file, and there are no subtotals or custom grouping and sorting. Programs can run a report with [Run Shape Report](cmd:report.run) and list the reports with [List Shape Reports](cmd:report.list).

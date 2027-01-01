# Target-app parity: DiaCraft vs the reference app

> **Last reviewed:** 2026-12-29

This page measures DiaCraft against its target, the desktop edition of the reference app. It gives one score for each area of
the feature list and links the pages that hold the detail.

## Headline

| Number | Value | Kind |
|---|---|---|
| Feature breadth | 70% weighted (P0 100%, P1 89%, P2 44%) over 979 rows | measured (`cargo xtask parity` over the checklist rows); each D, P or M score is an estimate that rests on its evidence |
| Ready for real work | 0% | estimated: a small diagram can be drawn, formatted, saved and opened again, but much of the reference app is missing |

## How it is measured

- **Target.** The target is the reference app's desktop edition. Its features and menu tree come from public documentation
  only, cited by address and date.
- **Clean room.** The reference app was never taken apart. What it does comes from public documentation and public sample
  files.
- **Files.** The files DiaCraft writes are tested by opening them in the reference app, in LibreOffice Draw and in draw.io.
- **Unverified claims.** A claim about how the reference app behaves stays marked unverified until research has observed it.
- **Evidence.** Evidence ranks strongest first: the reference app as research observed it, public sample files as an oracle,
  the published schema, independent readers such as LibreOffice, round-trip stability, and public reports.
- **Rows.** [`parity-checklist.md`](parity-checklist.md) scores every row of the feature inventories in `/`.
  [`parity-evidence.md`](parity-evidence.md) says what each done or partial row rests on.
- **Grades.** A row is graded by behaviour, not by whether a menu item exists. Scores err low.
- **Area scores.** The scores below are the checklist's summary, measured by `cargo xtask parity` on the date of the status
  line.

## Areas of the feature list

| Area | Score | What works | What is missing | Evidence |
|---|---|---|---|---|
| Document | 91% | Pages and page tabs, background pages, page setup, drawing scales, the grid, rulers, guides and snapping, layers, undo, several drawings and several windows on one drawing, each in a tab or side by side, and printing with headers and footers. | A print zoom set in the window, printing the grid, and the grid of sheets a click zooms to in the print preview. | [Document rows](parity-checklist.md#document-pages-and-page-tabs) |
| Shapes | 90% | The Shapes window and its stencils, selecting (also from the keyboard), moving, sizing, turning, arranging and grouping shapes, the drawing tools, shape operations, text formatting, callouts, containers, hyperlinks and ScreenTips. | The text ruler, auto zoom on small text, cropping and adjusting pictures, and inserted charts and objects. | [Shapes rows](parity-checklist.md#shapes-shapes-window-and-stencils) |
| Connectors | 83% | The Connector tool, AutoConnect, glue to points, to edges and to shapes, right-angle, straight and curved routes, routes around shapes, line jumps, text on a connector, Reverse Ends and paths edited by hand. | Connection points added and moved by hand, points that face inward or outward, and shapes that make room for a dropped one. | [Connectors rows](parity-checklist.md#connectors-drawing-connectors) |
| ShapeSheet | 65% | The ShapeSheet window of a shape, page, style, master or drawing shows formulas or values, edits cells, and inserts and deletes rows and sections. A command sets any cell. Action tags of shapes and pages open their menus. | Formula tracing, the Style Explorer, AutoComplete, a cell referenced by a click, and functions or cell names picked from a list. | [ShapeSheet rows](parity-checklist.md#shapesheet-opening-a-sheet) |
| Styling | 88% | Themes, variants, theme colours, theme effects and connector styles, Quick Styles, named styles, the Format Painter, gradient and pattern fills, line styles, shadows, and DiaCraft's own line ends and dash styles. | The Color Palette dialog, a theme's background colour, and ready-made bevel and 3-D looks. | [Styling rows](parity-checklist.md#styling-themes) |
| Diagram kinds | 57% | Templates with their stencils and units, flowcharts with swimlanes, calendars, timelines and Gantt charts, org charts, floor and site plans, and DiaCraft's own UML, BPMN, C4, network, database and wireframe shapes. | PivotDiagrams, the education templates, mind-map arrangement, Gantt charts and timelines that follow a changed date, the ribbon tabs of most templates, and much of the engineering and database behaviour. | [Diagram kinds rows](parity-checklist.md#diagram-kinds-starting-from-a-template) |
| Data | 63% | Shape Data and shape data sets, import of workbooks and text files, the External Data window, rows linked to shapes, refresh with its conflicts, and data graphics with bars, icon sets, callouts and Color by Value. | The Data Visualizer, database export, shape reports of a person's own, and live connections to database and server sources. | [Data rows](parity-checklist.md#data-shape-data) |
| Process | 69% | Diagram checks by the templates' rule sets, with the Issues window and ignored issues. A step's own page, opened by a marker. A process document as a web page, PDF or Word document. Who does what in a BPMN drawing. | Workflow diagrams for server products. | [Process rows](parity-checklist.md#process-checking-a-diagram) |
| Automation | 12% | A command runs by its id. The command line, the MCP server and the control channel share the commands. A file's VBA project is kept on save. | Macros, add-ins, an object model and the developer tools. Running VBA is out of scope by policy. | [Automation rows](parity-checklist.md#automation-macros) |
| Review | 52% | Comments with replies and the Comments pane, the accessibility check, alt text, the spelling check with its settings, the shape in focus and the shape selected said by a screen reader, and Presentation Mode in part. | Track Markup, ink, the Diagram Navigation pane, a whole page read by a screen reader, and some language tools. | [Review rows](parity-checklist.md#review-comments) |
| Backstage | 57% | Open, Save, Save As, Close and Exit, the recent drawings, part of the file properties, picture export with its output options, PDF publishing with options, recovery copies, most pages of Options, the ribbon, command search, KeyTips and help. | A compatibility mode, saving in an older format, CAD drawings, some contextual tabs and some settings. | [Backstage rows](parity-checklist.md#backstage-open-save-and-close) |
| Cloud | 0% | Nothing. | Files in the cloud, sharing and working together, cloud protection and the online services. | [Cloud rows](parity-checklist.md#cloud-files-in-the-cloud) |

## Beyond the feature list

| Area | State | Details |
|---|---|---|
| Window | The whole window is drawn: ribbon, Shapes window, drawing area, panes, File view and dialogs. Many controls work. The others are greyed. | [UI parity](ui-parity.md) |
| File formats | VSDX, OpenDocument, draw.io, Excalidraw and `.diacraft` files open and save. BPMN models open and save. DOT, GraphML, XPDL, Mermaid and the older XML types open. The older binary types do not open. The cells of an OpenDocument table take words. | [File format parity](file-format-parity.md) |
| Process simulation | DiaCraft's own: the feature list has no row for it. A BPMN process is checked and run, and tables tell its counts, times, waits, costs and use of people. | [Simulation](commands/diagrams.md#simulation) |
| Platforms | Desktop builds for Linux, macOS and Windows, and a browser version. | [Hardware parity](hardware-parity.md) |
| Languages | The window speaks English and nine other languages, each of them whole. Help and the website come in English and four of them: Brazilian Portuguese, French, German and Spanish. The names of stencils and shapes are in English. | [Localization parity](localization-parity.md) |
| Agents | The command line and the MCP server run the window's commands through one registry. A real MCP client has run them. An MCP tool also hands an agent the picture of a page. | [Command line](cli.md), [MCP server](mcp.md) |

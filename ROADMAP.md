# DiaCraft roadmap

> **Last reviewed:** 2026-12-17

DiaCraft aims to do what the reference app does: the desktop diagramming application whose files DiaCraft opens and saves. It also adds what that app lacks: Linux, macOS and browser builds, control by agents through a command line and an MCP server, and a free licence.

The reference app was never taken apart. What it does comes from public documentation and public sample files. The files DiaCraft writes are tested by opening them in it, in LibreOffice Draw and in draw.io.

## Where it stands

DiaCraft 0.3.0 is an early release. A drawing can be drawn, formatted, arranged, themed, set up and saved, and much of the reference app is still missing. The [changelog](https://diacraft.dev/changelog) says what each release brought.

| Area | Where it stands | Details |
|---|---|---|
| Features | 60% weighted feature breadth over 978 rows: 99% of P0, 78% of P1 and 33% of P2, measured by `cargo xtask parity`. | [Parity checklist](docs/parity-checklist.md) |
| Window | The whole window is drawn. Formatting, arranging, drawing tools, page setup, themes, layers, containers, comments and the panes work; many other controls do nothing yet. | [UI parity](docs/ui-parity.md) |
| File formats | VSDX, OpenDocument, draw.io, Excalidraw and `.diacraft` files open and save. DOT, GraphML, BPMN, Mermaid and older XML files open; `.vsd` files do not. | [File format parity](docs/file-format-parity.md) |
| Platforms | Run on Linux, on two Macs and on one Windows 11 machine. The browser version runs in headless Chrome and Firefox. | [Hardware parity](docs/hardware-parity.md) |
| Languages | The ribbon, mini toolbar, right-click menu and some dialogs come in seven more languages, the rest in English. Spelling is checked as you type. | [Localization parity](docs/localization-parity.md) |
| Automation | The command line, the MCP server and the window run the same commands. An agent's files can be kept to the folders a person grants. | [Command line](docs/cli.md), [MCP server](docs/mcp.md) |

**Stencils.** <!-- generated: stencils count -->275 built-in stencils with 6,883 masters, and the 95 templates of File, New. Another 97 masters do not show in a stencil, such as parts and forms that come with another master and masters kept so older drawings open.<!-- end generated --> The [stencil list](docs/stencils.md) names them.

## Next releases

### 0.3.0

0.3.0 fixes many faults that a review of the program's code found. Some of them could lose or overwrite a person's work, or let a program that drives the window go past the folders it was given. The release also puts the code and the docs in order, and brings the libraries up to date.

It adds no new tools to the window. These are the main things that work differently on purpose:

- A draw.io container is drawn behind the shapes it holds, as draw.io draws it.
- A new drawing has print margins of a quarter of an inch, and a page larger than its paper prints on sheets that overlap by the margins.
- A new freehand line, or a new result of Fit Curve, can differ very slightly.
- A very large glow, soft edge or inner shadow is left out of a picture or a print from a smaller size than before. This keeps the memory it needs in bounds.

The [changelog](https://diacraft.dev/changelog#release-0-3-0) has the whole list.

### 0.3.1

0.3.1 is planned to mend the faults that are known and not mended in 0.3.0. One of them is that Save can refuse a very large drawing for which it has the room. It is also planned to bring the items below. A number leads to the issue on GitHub.

#### What people asked for

- **Help beside a dialog.** A dialog opens in the space beside the Help pane, not under it ([#29](https://github.com/intergrado/diacraft/issues/29)).
- **Several drawings.** One window holds several drawings, each in a tab ([#31](https://github.com/intergrado/diacraft/issues/31)).
- **Plumbing.** The stencils get fittings for drain, waste and vent lines ([#40](https://github.com/intergrado/diacraft/issues/40)).
- **Finding shapes.** A stencil opens from the search results. A catalogue shows every shape, in Help and on the website ([#40](https://github.com/intergrado/diacraft/issues/40)).
- **SVG text.** The text of an exported SVG picture stays in place in Inkscape ([#111](https://github.com/intergrado/diacraft/issues/111); contributed by sribalan98, [pull request 121](https://github.com/intergrado/diacraft/pull/121)).
- **Masters with a picture.** A master that holds a picture can be dropped from a stencil ([#119](https://github.com/intergrado/diacraft/issues/119)).
- **draw.io shapes.** Ten more of draw.io's built-in shapes open with their own outlines (contributed by foah, [pull request 115](https://github.com/intergrado/diacraft/pull/115)).
- **Older XML drawings.** A drawing that gives no page size gets one when it opens (contributed by Djelli96, [pull request 54](https://github.com/intergrado/diacraft/pull/54)).

#### Business process diagrams (BPMN)

- **Sub-processes.** A sub-process has a page of its own ([#102](https://github.com/intergrado/diacraft/issues/102)).
- **Drawing.** An event can be attached to the edge of an activity, and connection rules say which shapes a flow can join. Shapes hold resources and formatted documentation. File, New has starter templates.
- **Checks.** Check Diagram has the whole set of BPMN checks.
- **Files.** A diagram is saved as a BPMN 2.0 file, with the settings of other programs and the standard's technical details kept. XPDL files open.
- **Simulation and report.** DiaCraft simulates a process, keeps its scenarios in the form of the BPSim standard, and writes a report of the process as a web page, PDF or Word document.

#### Drawing and text

- **Off-page references.** Dropping an Off-Page Reference links two pages ([#88](https://github.com/intergrado/diacraft/issues/88)).
- **Swimlanes.** A bar shows where a dragged lane will land ([#93](https://github.com/intergrado/diacraft/issues/93)).
- **Layers.** Shapes bring their layers with them to another page ([#107](https://github.com/intergrado/diacraft/issues/107)).
- **The hand-drawn look.** It has a button on the Design tab, and labels in handwriting. In 0.3.0 only the ShapeSheet or a command turns it on. A hand-drawn Excalidraw scene keeps its look when it is opened and saved.
- **Underline and strikethrough** can be double ([#94](https://github.com/intergrado/diacraft/issues/94)).
- **Symbols.** More Symbols shows any character of a font by Unicode block, and has a tab of special characters ([#105](https://github.com/intergrado/diacraft/issues/105)).
- **AutoCorrect** mends words as you type.

#### Org charts

- **People as a table.** The people of a chart are exported as a CSV table that the import reads back ([#103](https://github.com/intergrado/diacraft/issues/103)).
- **Pictures.** A folder of pictures goes on many positions at once ([#104](https://github.com/intergrado/diacraft/issues/104)).

#### The window

- **Keyboard.** Tab goes from shape to shape ([#89](https://github.com/intergrado/diacraft/issues/89)).
- **Undo.** A list beside the Undo button takes back several steps at once ([#101](https://github.com/intergrado/diacraft/issues/101)).
- **Quick Access Toolbar.** Commands are added, removed and put in another order, and the toolbar can stand below the ribbon ([#100](https://github.com/intergrado/diacraft/issues/100)).
- **Search** finds commands and shapes when a word has a small typo ([#109](https://github.com/intergrado/diacraft/issues/109)).
- **Find and Replace** can match character width and Kana type ([#91](https://github.com/intergrado/diacraft/issues/91)).
- **Pan & Zoom** shows the page as it is drawn ([#92](https://github.com/intergrado/diacraft/issues/92)).
- **Rulers.** A drag moves the rulers' zero point ([#95](https://github.com/intergrado/diacraft/issues/95)).
- **Options** has boxes for the window's colors, AutoConnect, freeform smoothing and Enter that ends text editing ([#98](https://github.com/intergrado/diacraft/issues/98)). It also takes the name and initials for your comments ([#99](https://github.com/intergrado/diacraft/issues/99)).

#### Files and pictures

- **Mermaid.** Sequence diagrams ([#58](https://github.com/intergrado/diacraft/issues/58)) and class diagrams ([#59](https://github.com/intergrado/diacraft/issues/59)) open, and a flowchart is saved as Mermaid text ([#60](https://github.com/intergrado/diacraft/issues/60)).
- **GIF and TIFF** pictures are drawn in the desktop app, not shown as a placeholder ([#106](https://github.com/intergrado/diacraft/issues/106)).
- **Export.** A page is exported as JPG, GIF, TIFF, BMP, EMF or WMF too, and the export to PDF has more options.

#### Languages, programs and the browser

- **Languages.** The rest of the window and the command line's help come in German, French, Spanish, Brazilian Portuguese, Japanese and Simplified Chinese. The help topics and the website come in the first four. All of it is translated with AI. What programs read, such as the MCP server's answers and formula names, stays in English.
- **Pictures for agents.** A tool of the MCP server hands an agent a picture of a page, with or without the app ([#108](https://github.com/intergrado/diacraft/issues/108)).
- **The browser version.** The download is smaller.
- **Proofs.** More properties of the code are proved with Kani.

### 0.3.2

0.3.2 is planned to bring these items:

#### Working together and data

- **Live sharing.** People draw together in one drawing at the same time.
- **Live connections.** Shapes are linked to SharePoint lists and SQL databases, over connections tried against a test service.
- **Database diagrams.** An SQL script opens as a diagram of its tables.
- **Diagrams from a table.** A diagram is made from the rows of a table.

#### Masters, stencils and mind maps

- **Masters and stencils.** The Shapes window edits masters and stencils, shows the Document Stencil and keeps My Shapes. In 0.3.0 only commands do this.
- **Masters from SVG files.** An SVG file becomes a master.
- **Mind maps.** They have a tab and an outline of their own.
- **Layouts.** Re-Layout Page has two more layouts, network and mind map.

#### Files

- **DXF.** DXF drawings open, and a page is saved as a DXF drawing.
- **Older binary files.** Drawings, stencils and templates of the reference app's editions 2000 to 2010 (`.vsd`, `.vss` and `.vst`) open as new drawings, with their pictures. The format has no public description, so the reader is worked out from public sample files.
- **Excalidraw.** Libraries open as stencils ([#62](https://github.com/intergrado/diacraft/issues/62)), and a PNG or SVG picture opens as the scene it holds ([#64](https://github.com/intergrado/diacraft/issues/64)). Contributors are working on both.
- **Damaged files.** A damaged file opens as a repaired copy.
- **Links.** A link can hold a drawing.

#### The window

- **Open and Save As.** The Open page offers Read-Only, Copy and Recover. Save As has a page of its own in the File view.
- **Arrange All and Cascade** show the windows of a drawing together.
- **Dates** can be shown in other calendars.
- **Pen and touch.** Pen pressure makes a drawn line thicker, and the touch gestures are tried on a device with a digitizer.

### Later

- **The milestone 0.3.** An `.odg` drawing comes back from `.diacraft` with the same content, and a drawing is checked before a save. The release 0.3.0 does not complete it. [Gaps](docs/gaps.md) lists what is left.
- **Connectors that route around shapes.** A right-angle or curved connector goes round the shapes in its way, and is routed again when a shape moves. What is left is the live picture of the routes while a shape is dragged.
- **The ShapeSheet window.** It reads and edits cells, rows and sections. AutoComplete, a reference by a click and the `.odg` round trip of its edits come next.
- **Other operating systems.** FreeBSD, OpenBSD and NetBSD come last, at the lowest priority.

## Milestones

No hours or dates are given until M1 sets the parity count. The order is not the scope: a feature that comes late stays in the count.

| Milestone | Delivers | State |
|---|---|---|
| M0 Foundations | Repository, workspace, gates, CI, rules, an empty window, control channel, command line and MCP skeleton | Done |
| M1 Baseline | Feature and format inventories, ShapeSheet spec, sample files, ranked common formats | Running |
| M2 Open and view | Current VSDX formats read, formula engine, rendering, viewer | Running |
| M3 First real editor | Drop, move, resize, rotate, text, glued connectors with rerouting, undo, Shapes panel, opening stencils, saving `.vsdx` | Running |
| M4 Diagram depth | Layers, containers and lists, themes, ShapeSheet window, printing, control handles and right-click shape actions | Not started as a milestone |
| M5 Libraries | Original stencils and templates, and the calendar, timeline and Gantt generators | Running |
| M6 Formats | Legacy binary and XML formats, CAD, other exports, common diagram formats | Started |
| M7 Data | Shape Data, data graphics, linking, reports, the org-chart layout engine | Started |
| M8 Automation | Validation rules and plug-ins; VBA macros stay out of scope | Started |
| M9 Reach | Review, accessibility, localization, packaging | Started |
| 0.2 First public release | DiaCraft's own `.diacraft` format as the default for new drawings, with `.vsdx` and `.odg` kept first-class | Released |
| 0.3 | An `.odg` drawing comes back from `.diacraft` with the same content, and a drawing is checked before a save | Next |
| Other operating systems | FreeBSD, OpenBSD and NetBSD | [FreeBSD 14](docs/development.md#freebsd-14) started. OpenBSD and NetBSD remain at the lowest priority. |

## Beyond the reference app

- **AI agents in the app.** A chat pane where a person talks to an agent, which reads and changes the drawing through the app's commands. It is an idea, not designed or scheduled.
- **MCP directories.** Each release has six `.mcpb` bundles and an entry for the official MCP Registry, `app.diacraft/diacraft`. They are not yet tried in a host.
- **Doubling and halving connection points.** A key, a right-click row and a ribbon row double the connection points of an edge or of the selected shapes, and halve them again. Connectors stay glued.
- **Decorative connector styles.** DiaCraft's own 30 line ends and 20 dash styles, for a connector or any line.
- **Shared engines.** DiaCraft shares engines with the other Craft apps through craft-libs. [Architecture](docs/architecture.md#shared-libraries) lists them in their order.

## Out of scope by policy

DiaCraft does not run VBA macros or COM add-ins (owner, 2026-11-07), as the other Craft apps do not. Running macros from files is a common route for malware. A VBA engine and the reference app's object model are each a large project.

A drawing's VBA project, with its signature parts, is kept byte for byte by every save. It is never run, read or edited. Saving the drawing as a macro-free type asks first.

Automation goes through the commands that the window, the control channel, the command line and the MCP server reach. Plug-ins will go through the shared Craft plugin host when craft-libs has one.

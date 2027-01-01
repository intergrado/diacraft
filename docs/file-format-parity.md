# File format parity

> **Last reviewed:** 2026-12-17

This page lists every file type in scope and how far DiaCraft supports it. The help topic `guides/file-formats.md` tells people
which files open and save; this page gives the status and its evidence.

The target is the reference app's desktop edition. The reference app was never taken apart: what it does comes from public
documentation and public sample files. The files DiaCraft writes are tested by opening them in the reference app, in LibreOffice
Draw and in draw.io. No file the reference app made is committed or used as a fixture.

**Headline:** DiaCraft opens and saves Visio drawings, stencils and templates (`.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx`, `.vstm`), OpenDocument drawings and templates (`.odg`, `.otg`, `.fodg`) and its own `.diacraft` files.

It also opens and saves draw.io diagrams, Excalidraw scenes and BPMN 2.0 process models, and opens DOT, GraphML, Mermaid and
the older XML types. A page exports as a picture, a PDF, a web page, a presentation or a Mermaid flowchart. Support is measured by tests built in code and, for
the formulas, by public sample files.

## Levels

| Level | Meaning |
|---|---|
| Full | DiaCraft opens and saves the type, and a save keeps what an edit did not touch. |
| Partial | DiaCraft opens or saves the type, and names what it approximates or leaves out. |
| Open only | The type opens as a drawing with no file. Nothing saves it. |
| Export only | DiaCraft writes the type. Nothing opens it. |
| None | DiaCraft neither opens nor saves the type. |

## Support table

| Format | Types | Open | Save | Round trip | Level | Evidence |
|---|---|---|---|---|---|---|
| VSDX | `.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx`, `.vstm` | Into the model with their formulas. Parts DiaCraft does not model keep their bytes. An embedded document leaves with its last shape. A read has a memory budget of 2.6 GB; a larger file is refused in words. | All six types, by Save, Save As and `convert`. A drawing with no file is written from the model. | A save patches the file's own bytes where an edit touched them. Unknown parts, the order of cells and the spelling of names stay as read. | Full | Tests built in code from `-*.md`: the writer's tests in `integration-tests/crates/vsdx/it/write/write.rs`, the save check in `integration-tests/crates/engine/it/io/check/save_check_splice.rs`, held parts in `integration-tests/crates/engine/it/io/disk/vsdx_held_parts.rs` and memory peaks in `integration-tests/crates/engine/it/io/disk/vsdx_save_peak.rs`, with fuzz properties. Formulas are checked against public sample files. |
| OpenDocument Graphics | `.odg`, `.otg`, `.fodg` | Styles, pages, master pages, layers, shapes with shaded faces, text frames, pictures with crop and transparency, text with runs, lists and fields, glued connectors, groups, linked shapes, tables. Words run as in LibreOffice. Flat `.fodg` opens by every route. | In their own format. Save writes an opened file back in place, a flat file as a flat file. Save As writes `.odg` or `.otg`, never `.fodg`. Changed words of a table go into its cells. | A save into the opened file changes only what an edit touched. What the format cannot say, such as glue to a guide, rides in DiaCraft's own data, which another program may drop. Comments stay on their shapes. | Partial | Tests built in code: `integration-tests/crates/odg/it`, the engine's `integration-tests/crates/engine/it/io/formats/odgfile/odg_visit_shapes.rs` and its siblings, a byte-for-byte oracle over seven template families, and fuzz targets of the reader and the writer. LibreOffice Draw opens the files DiaCraft writes and converts them to PDF. |
| DiaCraft's own | `.diacraft`, `.diacraft-stencil`, `.diacraft-template` | By every route, recognised by its bytes. It is read part by part within the memory budget. Damage confined to pictures opens with a note. A template opens as a drawing with no file. | Save and Save As. It is the format of a drawing with no file. A PNG that a file held beside an SVG, WebP or TIFF picture is saved with it. | Two processes write the same bytes. `diacraft-cli roundtrip --via diacraft` sends a VSDX file through it and back and reports the content check. | Full | `integration-tests/crates/native/it` (the spec's vectors, hostile packages, cost and memory under `ulimit -v`), `crates/native/fuzz`, and the engine's `integration-tests/crates/engine/it/io/formats/nativefile/native_*.rs` (open, save, the content stamp, reopen equivalence). The format is in [`diacraft-format.md`](diacraft-format.md). |
| draw.io | `.drawio`, `.dio`, `.drawio.svg`, `.drawio.png` | As a drawing with no file: pages, layers, shapes, glued connectors, text, data, pictures and page colours. Pages print on [draw.io's sheets](commands/file.md#opening-a-drawio-file). Seven libraries open as DiaCraft's shapes. 65 shapes, wide arrows and links keep their outline; others are rectangles. | Every page, plain or compressed, by Save, Save As, Export and `convert`. The answer counts each class of thing the file cannot hold. | Library shapes are saved by name with their settings. BPMN elements keep their kind in Shape Data. The rest is written [where and as draw.io draws it](commands/file.md#saving-a-drawio-file). | Partial | Built in code, with no draw.io file of anyone's: `integration-tests/crates/mxfile/it/model/text_vectors.rs`, `integration-tests/crates/mxfile/it/model/picture_vectors.rs`, `integration-tests/crates/engine/it/io/formats/drawiofile/drawio_open.rs`, the save routes in `integration-tests/crates/engine/it/io/formats/drawiofile/drawio_save_route.rs` and `integration-tests/apps/diacraft-cli/it/convert/convert.rs`, and the window's `integration-tests/crates/ui-egui/it/files/drawio_window.rs`. |
| Excalidraw | `.excalidraw`, `.excalidraw.png`, `.excalidraw.svg` | A scene, alone or inside a PNG or SVG picture, opens as a drawing of editable shapes, as the [mapping](scene-json-import.md) says. A scene copied in Excalidraw pastes as shapes. | One page as a scene, by Save, Save As, Export and the command line. Export also writes it inside a PNG or SVG picture. | A scene DiaCraft opened keeps each element's `id` and `seed`, and opens its hand-drawn look as sketched shapes and its hatches as fill patterns. A save writes the look and the hatches back. Its frames are then rectangles. | Partial | `integration-tests/crates/scenejson/it`, `integration-tests/crates/engine/it/io/formats/scenejsonfile/scenejson_open.rs`, `integration-tests/crates/engine/it/io/clipboard/excalidraw_save.rs` and `integration-tests/crates/engine/it/io/clipboard/excalidraw_write.rs`, with fuzz targets. [Excalidraw scenes](#excalidraw-scenes) says what a scene keeps. |
| Graphviz DOT | `.dot`, `.gv` | Nodes open as editable shapes and edges as glued connectors, with labels, colours, arrowheads and sizes. A file with a layout keeps it; any other is laid out. | No | None | Open only | `integration-tests/crates/dot/it`, `integration-tests/crates/engine/it/io/formats/dotfile/dot_vectors.rs`, and `integration-tests/crates/engine/it/io/formats/dotfile/dot_open.rs`, which checks that a curved edge stays attached when its target moves. |
| GraphML | `.graphml` | A page for each graph. Nodes keep their outlines, colours and labels, groups become containers and data becomes Shape Data. A file that places every node keeps its layout. | No | None | Open only | `integration-tests/crates/graphml/it` and `integration-tests/crates/engine/it/io/formats/graphmlfile/graphml_vectors.rs`. [Gaps](gaps.md) lists what is approximated or left out. |
| BPMN 2.0 | `.bpmn` | Each diagram is a page of BPMN stencil shapes: pools, lanes, glued flows, envelopes and expanded sub-processes. Colors, labels, roles, resources, categories, conditions, Shape Data and BPSim scenarios come in. A model with no diagram is laid out. | BPMN shapes and flows by Save, Save As, Export and `convert`, with the simulation scenarios as BPSim 2.0 and without the results of a run. The answer counts each class of thing the file cannot hold. | A file that DiaCraft wrote keeps its ids, places and Shape Data. Settings of other programs and technical details that no shape shows are kept and written back ([BPMN models](#bpmn-models)). | Partial | `integration-tests/crates/bpmn/it`, `integration-tests/crates/bpsim/it/incoming.rs` and `integration-tests/crates/engine/it/io/formats/bpmnfile`, whose folders `round`, `settings_round` and `details_round` hold drawings, the settings and the technical details in them to the way there and back, also by way of `.diacraft`, `.vsdx` and `.odg`. The fuzz targets `bpmn_read`, `bpmn_write` and `model_open`, and Kani proofs. |
| XPDL 1.0 to 2.2 | `.xpdl`, and `.xml` with an XPDL root | As a drawing of BPMN stencil shapes, pools and glued connectors, where the file puts them. Each page of the file is a page, and one without places is laid out. The answer counts what is left out ([XPDL packages](#xpdl-packages)). | No | None | Open only | Tests built in code: `integration-tests/crates/bpmn/it/xpdl.rs` and the folder `xpdl` beside it, with each limit and hostile files, and `integration-tests/crates/engine/it/io/formats/bpmnfile/xpdl_open.rs`. Two fuzz targets and two Kani proofs. |
| Mermaid | `.mmd`, `.mermaid` | Flowcharts, sequence diagrams and class diagrams open, and their text pastes as shapes. Every bracket form and shape name of a flowchart opens. Other Mermaid diagrams are refused. | No Save. Export and `convert` write one page as a flowchart, and the answer counts what the text cannot hold ([Export as Mermaid](commands/file.md#export-as-mermaid)). **Copy as Mermaid** and **Copy Page as Mermaid** put the text on the clipboard. | The text holds no places: a written flowchart is laid out again when it opens. | Partial | `integration-tests/crates/mermaid/it`, `integration-tests/crates/engine/it/io/formats/mermaidfile/mermaid_vectors.rs`, `sequence_vectors.rs` and `class_vectors.rs` beside it and `integration-tests/crates/engine/it/io/export/mermaid_export.rs`. [Gaps](gaps.md) lists what is approximated or left out. |
| Older XML | `.vdx`, `.vsx`, `.vtx` | A drawing, or a stencil for a `.vsx`: pages, shapes, masters, styles, connections, text, pictures, cells and formulas. A page with no size gets a blank drawing's. A connector with no path is routed. What is left out is counted. | No. Save writes a file of another type. | None | Open only | Vectors composed for as tests of the reader (`integration-tests/crates/vdx`), command tests, a fuzz target and Kani proofs. No other reader has been compared. |
| Older binary | `.vsd`, `.vss`, `.vst` | No | No | None | None | None |
| Web drawing | `.vdw` | No | No | None | None | None |
| CAD | `.dxf`, `.dwg` | No | No | None | None | None |
| Pictures | `.svg`, `.svgz`, `.emf`, `.wmf`, `.emz`, `.wmz`, `.pdf`, `.xps`, `.png`, `.jpg`, `.gif`, `.tif`, `.bmp` | An SVG or SVGZ file opens as a drawing of one picture. PNG, JPEG, GIF, BMP, TIFF, EMF, EMF+, WMF, EMZ, WMZ and an `.odg`'s StarView (`.svm`) pictures are drawn. An unusual TIFF or BMP shows as a placeholder. | A page, its content or shapes export as PNG, JPG, GIF, TIFF, BMP, SVG, EMF, WMF or PDF, and as EMZ, WMZ or SVGZ. | None | Partial | Tests built in code, pixel tests by record class in `crates/render`, a fuzz test and timed hostile tests. No real picture file is read by a test. |
| Web page | `.html` | No | Every page, or the pages asked for, as one file of inline SVG with links and a table of shape data. | None | Export only | `integration-tests/crates/engine/it/io/export/html_export.rs`. |
| Process document | `.html`, `.docx`, `.pdf` | No | A document to read about the drawing's process: its pages with their pictures, the steps and their Shape Data. The browser version writes no `.docx`. | None | Export only | `integration-tests/crates/engine/it/solutions/process_doc`. |
| Presentation | `.pptx` | No | A wide slide for each page that is not a background: the page's name as its title and the page as a picture with its alt text. Shapes cannot be edited. | None | Export only | The vectors, read back by DiaCraft's own package and XML readers. The decks are checked against the published schemas and converted by LibreOffice. |
| Other diagram formats | Lucidchart export, Gliffy, Dia, PlantUML; objects embedded in office documents | No | No | None | None | None |

## Which format a save writes

- A drawing with no file saves as `.diacraft`.
- A drawing opened from a VSDX or an OpenDocument file saves in that file's format.
- A drawing opened from any other type has no file. Its Save asks for a name, and offers `<stem>.drawio` for a draw.io file.
- Save As and `convert` write any type the table saves. A drawing saved across the VSDX and OpenDocument formats is written by
  the model writer of the target.
- An `.odg` save is refused for memory from about 350,000 top-level shapes after one whole-drawing edit. Shapes with detailed
  outlines or many formulas reach the limit much sooner: a page of BPMN Tasks above about 5,000, and a garden above about 1,100
  plants of Curly Endive ([gaps](gaps.md) F226 and F275). Save As writes such a drawing as a `.diacraft` file.

## Tables of an OpenDocument drawing

[Tables in an `.odg`](commands/file.md#tables-in-an-odg) holds the rules. The [gaps](gaps.md) F400 and F402 to F407 say what is missing.

| File | What it holds of a table |
|---|---|
| `.odg`, `.fodg` | The table of the file. As long as no word and no size changes, the table keeps its bytes. Changed words go into their cells, with the row heights and column widths that the table needs to open as drawn. |
| `.diacraft`, VSDX | A group of shapes with the table of the file beside it. An `.odg` saved from it holds the table again, with words that another program changed in the VSDX file. |
| `.drawio`, `.svg`, `.pdf` | The cells, lines and words, as shapes. A `.drawio` file gets no draw.io table. |

## Connector labels

How a connector's label moves and turns when a connected shape moves, in each kind of drawing.

- **A connector drawn in DiaCraft.** Its label starts halfway along the line, on a curved connector halfway along the curve.
  A moved label keeps its fraction of the path and its distance to the side. A turned label keeps its angle on the
  page. Both survive a save and a reopen of a `.diacraft`, `.vsdx` or `.odg` file.
- **draw.io.** Ordinary labels stay horizontal. A rotated label keeps its angle on the page. A label within 3 degrees of its
  line is laid along the line and follows it. A label placed off centre follows the route.
- **VSDX.** DiaCraft keeps the label's angle formula or its nonzero local angle. A numeric angle turns with the connector's
  frame. Rerouting sets a label with the default angle upright.
- **`.odg`.** A label on an untransformed connector on the page reads horizontally to the right. A label on a symmetric bend
  can be kept left or right of centre by padding on one side. LibreOffice Draw keeps the text editable on the connector.

## Line ends and dashes of another program

An `.odg` of another program shows its line ends and dashes as the nearest of DiaCraft's. The file keeps its own marker and dash
([lines, fills and styles](commands/file.md#lines-fills-and-styles-in-an-odg)).

## Words longer than their shape

- **draw.io.** A label that wraps breaks between words only, so a long word stands out of its shape. DiaCraft draws it so, and a
  `.drawio` save writes the label back as it was.
- **VSDX and `.odg`.** Other programs break a word that is longer than its text block. A save gives such a label a block as wide as
  its longest word ([What a VSDX save writes](commands/file.md#what-a-vsdx-save-writes)). The drawing in DiaCraft keeps its own block.

## Words on a dark fill of a theme

On one of DiaCraft's own themes, words that follow the theme turn light on a dark fill. Other programs take the color from the
theme's lists alone.

- **VSDX.** A save gives such a shape the Quick Style numbers that ask the lists for the color DiaCraft shows
  ([Themes](commands/themes.md)). The drawing in DiaCraft does not take them.
- **`.odg`.** The file says that the shape follows the theme, and another program shows its own color.

## Letters that draw nothing

Pasting can leave the markup of a page in a label: letters of size 0, or in a color with no opacity.

- **draw.io.** DiaCraft holds them as hidden words: it does not draw them, Find does not find them, and a `.drawio` save
  writes them back.
- **VSDX.** A `.vsdx` file has no hidden text. DiaCraft's data in the file keeps the words, so other programs do not see them,
  and the save says how many there are.
- **`.odg`.** They are written as hidden text, and stay hidden when the file is opened again.

## VSDX label on a retained bend

VSDX Save As keeps the direction of an off-centre label on a DiaCraft bend glued at both ends. The label must follow the line
between the ends with no local turn and use the standard size and pin formulas. A label with its own sizing, pin or rotation
formulas keeps them. This was measured on four variants of such a label.

The block of the label is as large as its words in the file, as [every connector's label](commands/connectors.md#the-label) has it.

## Flowcharts with lanes in a VSDX file

A drawing with a flowchart with lanes, or a BPMN pool, holds the marks by which other programs know it.

- **Each save** as `.vsdx`, `.vsdm`, `.vstx` or `.vstm` gives the document and the parts the marks they lack, whether or not the
  drawing was edited. So a drawing of an earlier version gets them by one save.
- **Masters.** In the file each part is an instance of a master. DiaCraft takes these masters out when it opens the file, so no list
  of masters shows them.
- **What stays.** What the file says already stays as it is. A part another program made is not changed, but for the count of the
  lanes on its frame. No shape moves and no look changes. A second save writes the same page and document parts.
- **What does not work.** In another program, its own commands that turn the lane titles or change the style of the flowchart may
  change nothing in the picture.
- **Rules:** [Swimlanes](commands/containers.md#swimlanes).

## Line spacing of a text from an ODG

- An `.odg` of another program shows its lines as far apart as that program does. A spacing in percent is a share of the height
  of the font there, and a share of the size of the letters in every other drawing
  ([text in an `.odg`](commands/file.md#text-in-an-odg)).
- The space between two paragraphs is the larger of the space after the upper one and the space before the lower one there, and
  the two together in every other drawing.
- The drawing keeps this in an `.odg`, a `.diacraft` and a VSDX file. In a VSDX file it is in DiaCraft's data, so other programs
  show the lines closer together, and the paragraphs farther apart when both have a space.
- A `.drawio` file does not keep it.
- The lines of a drawing made in DiaCraft stand about 12 % farther apart in LibreOffice. Two paragraphs that both have a space
  between them stand closer together there.

## Text-run colour in an existing ODG

- Save As of an unedited `.odg` copies every entry but `meta.xml`, which takes the time of the save.
- An edit of another shape's label keeps a text run's colour formula, such as `RGB(18,52,86)`, in the file.
- An edit of the text that owns such a formula keeps the formula too, in Save and in Save As.
- A `.diacraft` drawing keeps the formula, and so does an `.odg` written from it. The `.odg` holds the displayed colour for other
  programs and the formula in DiaCraft's data.
- See-through letters are read and written as `loext:opacity`, which LibreOffice shows
  ([text in an `.odg`](commands/file.md#text-in-an-odg)), in `.odg`, `.otg` and `.fodg` files.
- Letters that name no colour are white on a dark ground and black on a light one, as LibreOffice draws them. They follow the
  fill when it changes, and the file does not say the colour worked out. A `.vsdx` saved from the drawing holds white for the
  letters drawn white. An `.odg` written anew names the colour of its letters, so LibreOffice draws them as DiaCraft does.

## Line and fill colours in an existing ODG

- Save As of an unchanged drawing copies every entry but `meta.xml`, which takes the time of the save.
- On reopen, each line, fill and text colour formula is kept.
- A colour another program changed replaces only that cell's formula. The other formulas stay.

## Org chart style families

The twelve families of the Org Chart tab are cells of each position. DiaCraft's own readers and writers give these results
(`org_style.rs` and `orgchart_files.rs` in `integration-tests/crates/engine/it/draw/relayout/`); no other program has opened these files.

| Format | What a family keeps | What it does not keep |
|---|---|---|
| `.diacraft` and VSDX | Geometry with its formulas, gradient stops, line, shadow, text block, text colour, size and alignment, the user rows and the picture. A family can be changed or taken off after a reopen. | None found |
| `.odg` written from the model | The same look for all twelve families, the people, the links and the pictures. A position that is one shape with a picture keeps its words in the picture. | None found |
| `.odg` opened from a file and saved into it | The default look, each family put on a chart or changed to another, a chart laid out again, and a position's picture added, changed or deleted. | None found |

## Excalidraw scenes

`.excalidraw` scenes open as drawings ([mapping](scene-json-import.md)). A PNG or an SVG that carries a scene opens as that
scene, untied to the picture ([scenes in pictures](scene-json-import.md#scenes-in-pictures)).

One page of a drawing saves as a scene by Save As, Save, Export, `file.save_as`, `file.export`, and the command line's
`convert` and `export` (`--page N`). `.excalidraw.png` and
`.excalidraw.svg` are pictures of the page with the scene inside them. **Copy as Excalidraw** and **Copy Page as Excalidraw** put
the same scene on the clipboard. Holds the mapping.

| Part of a page | What the scene holds |
|---|---|
| Rectangles, ellipses, diamonds | The same kinds of element, with their place, turn, corner radius, line, fill and transparency |
| Any other outline | A line for each figure, curves within a quarter of a pixel, in a group; a hole is filled (counted) |
| Connectors and lines | An arrow or a line through the route's points, with the nearest of the editor's 14 line ends; glue to a box, a picture or a text |
| Text | Bound to its box or arrow when it stands there, else free in a group. It keeps its first size, colour and font. A font the editor lacks becomes Liberation Sans (counted). A page's handwritten labels are in Excalifont |
| Hand-drawn look | `roughness` 1 or 2 for a shape the drawing sketches, and `hachure` or `cross-hatch` for a hatched fill ([how](commands/file.md#excalidraw-scenes)) |
| Pictures | PNG, JPEG, GIF, WebP, BMP and SVG with their flip and crop; any other as a grey rectangle (counted) |
| Groups, links, locks | Nested groups, the first web or email link, and the lock against selection |
| Background pages | One colour is the scene's background colour; any other is written behind the page, locked |
| Not in the file, said once | Formulas, master shapes, shape data and layers; also line jumps, sizes of line ends, the drawing scale, page size, print setup, comments, macros and properties |
| Look, counted when left out or changed | Fill patterns that are no hatch, hatches that lose their ground or direction, gradients, effects, text formats, and the added weight and the curves of a sketch |
| The rest, counted when left out or changed | Other pages, shapes on hidden layers, fields, some glue, containers, other links and protections, and lines past 75,000 pixels |

A scene that DiaCraft opened and saves again keeps each element's `id` and `seed`. [Gaps](gaps.md) says what is missing.

## BPMN models

What a `.bpmn` file keeps on its way through DiaCraft, as the file commands [read](commands/file.md#bpmn-models) and
[write](commands/file.md#saving-and-exporting-a-model) it.

- **A file that DiaCraft wrote** keeps its ids, places and Shape Data. When the answer counts nothing, the file opens as the
  drawing that was saved, and a second save gives the same file. The content of a sub-process that the file shows open, or draws
  with its steps, and the sizes of labels come in too.
- **Settings of other programs and technical details** that no shape shows are kept in the drawing, and stay in `.diacraft`,
  `.vsdx` and `.odg` files. A save writes them back. The file then says the same for each step, flow, page and resource that is
  still there.
- **A save over a fuller file of the same model** asks first. It names a setting or a detail only when the file written would lack
  it.

## XPDL packages

An XPDL package opens as a drawing with no file, of the same shapes as a BPMN model ([how it is read](commands/file.md#xpdl-packages)). The
namespace of its root says which of the four versions it is in. A file of a later version is refused in words, and so is a file
in an encoding that is not read ([Encodings of XML files](commands/file.md#encodings-of-xml-files)).

| Version | What it brings into a drawing |
|---|---|
| 1.0 | Tasks, gateways, sub-processes, calls and the flows between them. It has no pools, no events and no places, so its page is laid out. |
| 2.0 | Also pools, lanes, events, message flows, notes, groups, data objects and associations, with their places, their paths and their pages. |
| 2.1 | Also sub-processes and calls that are shown open, and lanes that list the lanes inside them. |
| 2.2 | Also business rule tasks, global activities, event sub-processes, gateways that start on several events, events that do not interrupt, data stores, data associations and pools of several participants. |

| In the package | What becomes of it |
|---|---|
| Performers, participants, applications, data fields, parameters, deadlines, simulation figures and web services | Left out. The answer names each kind once. |
| Extended attributes | Left out and counted, with their names. |
| Colors and line styles | Left out and named. The shapes have the colors of DiaCraft's own BPMN shapes. |
| The text of a condition | Left out and counted. The connector says that it has a condition. |
| The steps of a sub-process that is drawn closed | Not drawn. The sub-process is counted. |
| A step that chooses between its flows or waits for them, without a gateway | Drawn as it is, and counted. |
| A step that calls an application, and a flow for exceptions | A plain task and a plain flow, both counted. |
| The envelope of a message flow | Not drawn, and counted. |
| A flow to a step of another process | Drawn when one step of the package alone has that id. |
| A data input or output with no name, placed at the corner of the page | Not drawn, and counted. A line to it stays when its path says where it ends. |
| A path with its bends alone | Gets its two ends at the borders of its shapes. |
| Lanes that hold lanes | The innermost are the lanes of the pool. The others are counted. |
| Hidden elements, and flows between two pages | Not drawn, and counted. |
| Places of several programs | Those of the program that places most elements are used. The others are counted. |

## Cell order of a VSDX file

A VSDX save keeps the order of the `Cell` elements it read, in every sheet and row, on both writers. The order travels through
`.diacraft`. A cell DiaCraft adds takes the order of the reference app's own files: the ten transform cells first, a row in the
order of its section. Whether the reference app lays such a file out as the original is unverified until research opens one.

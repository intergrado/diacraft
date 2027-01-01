# Diagram commands

<!-- generated: commands diagrams -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `bpmn.detach_event` | Detach Event |  |  | id: whole number, the shape, a BPMN event that is attached to an activity; page: whole number, optional, the id of the page (default: the first page with the shape). The event stays where it is and no longer follows the activity. Answers {id, page, detached}, and an event that is attached to nothing answers detached false and is no undo step. An event on the edge of an expanded sub-process comes off the edge. A shape that is no event is refused | edit |
| `bpmn.documentation` | Documentation |  |  | id: whole number, optional, the shape: a BPMN element, a flow or a lane (default: the page itself, whose own documentation is read); page: whole number, optional, the id of the page (default: the first page with the shape, and without a shape the first page that is not a background). Reads the documentation as Markdown and changes nothing. Answers {id, page, text, blocks, plain, links_dropped, pictures}. Its text is what is stored, and blocks is what the formatted outputs show, each {kind, level, number, runs} with kind one of paragraph, heading, quote, code, rule, list_item and table. A run is {text, bold, italic, strike, code, link}, and what is not set is left out. plain is true for a text past a limit, whose blocks are its lines as typed. links_dropped counts the links left as plain words, and pictures those shown as their alternative text. A shape that is no BPMN element and one that holds no documentation answer an empty text and no blocks | query |
| `bpmn.graph` | BPMN Process |  |  | page: whole number, optional, the id of the page (default: the first page that is not a background). Answers {page, elements, flows, pools, order, plain_lines}, each shape by its id. Each element is {shape, kind, name, pool, lane, scope, attached_to, subprocess}, each flow {shape, kind, name, from, to, condition} and each pool {shape, name, lanes}. Its order lists the events, activities and gateways as the process flows, and plain_lines counts the connectors that are no BPMN flow | query |
| `bpmn.may_join` | BPMN Flow Check |  |  | page: whole number, optional, the id of the page (default: the first page with both shapes, and without a shape the first page that is not a background); from: whole number, optional, the shape the flow is to leave (default: none, the end is loose); to: whole number, optional, the shape it is to lead into (default: none, the end is loose); kind: text, optional, sequence or message, the flow to ask about (default: the first of a sequence flow, a message flow and an association that BPMN allows). Answers {page, allowed, flow, reason, words} and changes nothing. Its flow is sequence, message or association, and null when an end is at a shape that is no BPMN element, where every connector is allowed. A flow that BPMN forbids has allowed false, a reason that is a fixed word, and the words a person reads | query |
| `bpmn.process` | Process Properties | Process > BPMN |  | page: whole number, optional, the id of the page (default: the first page that is not a background). Reads the description, version and author of the page's process and changes nothing. Answers {page, name, description, version, author, held, bpmn}. A value that the page does not give is empty, held is false for a page with none of the three rows, and bpmn is true for a BPMN page | query |
| `bpmn.process_set` | Process Properties | Process > BPMN |  | page: whole number, optional, the id of the page (default: the first page that is not a background); description: text, optional, at most 32,768 characters, in lines; version: text, optional, one line of at most 255 characters; author: text, optional, one line of at most 255 characters. Changes the values that are named, in one step Process Properties, and an empty value clears one. The first change makes the three rows of the page's Shape Data together. A call that changes nothing makes no step. Answers as bpmn.process does | edit |
| `bpmn.raci` | Resources of an Activity |  |  | ids: array of whole numbers, the activities, at most 4,096: tasks and sub-processes; page: whole number, optional, the id of the page (default: the first page with all of them). Answers {page, activities}, each activity {id, name, responsible, accountable, consulted, informed} with an array of names for each role. A name may be one that the drawing's list lacks | query |
| `bpmn.raci_set` | Resources of an Activity |  |  | ids: array of whole numbers, the activities, at most 4,096: tasks and sub-processes; page: whole number, optional, the id of the page (default: the first page with all of them); responsible: array of names, optional, who does the work from now on, each a name of the drawing's list in any letter case. An empty array empties the role, and a role that is not given stays; accountable: array of names, optional, who answers for it; consulted: array of names, optional, who is asked before it; informed: array of names, optional, who is told when it is done; add: object, optional, {responsible, accountable, consulted, informed}, each optional and an array of names put at the end of the role, whose other names stay; remove: object, optional, the same with names taken out of the role. It takes a name that the list lacks too. A role is given in one of the three forms only, and holds at most 32 names. All of the activities change, in one undo step, or none. Answers {page, changed, activities}: how many activities changed, and the activities as bpmn.raci gives them. What an activity says already is no undo step | edit |
| `bpmn.resource_add` | Resources |  |  | name: text, 1 to 100 characters without a semicolon or a line end, that no other resource has in any letter case; kind: text, optional, role (the default) or entity. Adds a resource at the end of the drawing's list, which holds at most 256. Answers {resource, resources, unlisted}: the number of the new one, and the list as bpmn.resources gives it | edit |
| `bpmn.resource_delete` | Resources |  |  | resource: whole number, the number of a resource of the list; clear: true or false, optional, whether it is taken out of the activities that name it (default false, and one that activities name is refused, with their number). Its data in the drawing's simulation goes in the same undo step. Answers {changed, entries, resources, unlisted}: how many activities were rewritten, how many entries of the simulation went, and the list as bpmn.resources gives it | edit |
| `bpmn.resource_set` | Resources |  |  | resource: whole number, the number of a resource of the list; name: text, optional, its new name, written on every activity that names it in the same undo step, on every page; kind: text, optional, role or entity. Give a name, a kind or both. Answers {changed, resources, unlisted}: how many activities were rewritten, and the list as bpmn.resources gives it. What a resource is already is no undo step | edit |
| `bpmn.resources` | Resources |  |  | none | query |
| `calendar.configure` | Configure Calendar | Insert > Calendar |  | id: whole number, the shape: a calendar of Calendar Shapes (Month, Week, Multiple week, Day, Thumbnail month or Year), an Appointment or a Multi-day event; page: whole number, optional. The id of the page (default: the first page holding the shape); month: whole number, optional, 1 to 12, the month of a Month or a Thumbnail month; year: whole number, optional, 1 to 9999. The year of a Month, a Thumbnail month or a Year; start: text, optional, a date as YYYY-MM-DD, the first day of a Week, a Multiple week or a Multi-day event; end: text, optional. A date as YYYY-MM-DD, the last day of a Multiple week or a Multi-day event (a range holds at most 371 days); date: text, optional, a date as YYYY-MM-DD, the day of a Day or an Appointment; first_weekday: text, optional. The day weeks begin on, monday to sunday; shade_weekends: true or false, optional, whether Saturdays and Sundays are tinted; title: true or false, optional. Whether the title band shows; language: text, optional, the language of the day and month names, English, Deutsch, Español, Français, Italiano, Nederlands or Português; subject: text, optional. What an Appointment or a Multi-day event is; location: text, optional, where it is; start_time: text, optional, an Appointment's start as hh:mm, 24 hours; end_time: text, optional, its end as hh:mm. What is left out keeps what the shape holds, and a shape built before is built again in the place of its old cells, all in one undo step | edit |
| `gantt.chart` | Gantt Chart Options | Gantt Chart > Manage |  | id: whole number, the shape: a Gantt Chart frame; page: whole number, optional. The id of the page (default: the first page holding the frame); tasks: whole number, optional, 0 to 200. It is how many tasks the chart has (default: 5 on a frame with no chart, else the ones it has, adding or taking away the last); start: text, optional. The timescale's first day as YYYY-MM-DD (default: today, or the chart's); finish: text, optional, the day after the timescale's last as YYYY-MM-DD (default: two weeks after the start, or the chart's); working_days: array of text, optional. The days people work, monday to sunday (default: monday to friday); day_start: number, optional, the hour a working day starts, 0 to 24 (default: 8); day_end: number, optional, the hour it ends (default: 16); minor: text, optional. The unit of the timescale's lower row, days, weeks, months or years (default: days); major: text, optional, the unit of its upper row (default: weeks); duration: text, optional. The unit durations are written in, days or weeks (default: days). The chart is built again from the frame's top-left corner in one undo step, its tasks and links kept, with at most 400 cells in a row of the timescale | edit |
| `gantt.task` | Gantt Chart Task | Gantt Chart > Tasks |  | action: text, link, unlink, outdent, indent, `new`, delete, scroll_to_task, scroll_to_start, scroll_to_finish, scroll_left or scroll_right; ids: array of whole numbers, task bars, milestones, rows or text entries of one Gantt chart. With link each task is linked to the next named, finish to start, and the other actions take the first. A frame or a scale cell names the chart for the scrolls and for `new`, which then adds a task at the end; page: whole number, optional, the id of the page (default: the first page holding the shapes). The chart is built again in one undo step | edit |
| `garden.repeat` | Repeat Plants |  |  | id: whole number, the shape of the plant, which has the word plant in its User.DiaCraftPart row and a Spacing; rows: whole number from 1 to 50, the rows of the block. The plant's own row is the first and the others are below it; columns: whole number from 1 to 50, the columns of the block. The plant's own column is the first and the others are to its right, and rows times columns is at most 400; page: whole number, optional, the id of the page of the plant (default: the first page with it). Places a block of plants of the same variety, with the same data, whose centres are one spacing apart, as one undo step. It answers {page, block, ids, rows, columns, spacing, message?}: block is the number of the block, ids are the copies in the order of the block. Refused in words, with nothing changed: no plant at id, no Spacing, a count out of range, or a block past the page's shape limit | edit |
| `orgchart.arrange` | Arrange Subordinates | Org Chart > Layout |  | id: whole number, the shape that is the manager (a position, or any member of one); arrangement: text, one of horizontal (its reports side by side under it), vertical_right, vertical_left or inherit (the page's layout again). With vertical_right or vertical_left the reports are in a column to the right or the left of its middle line, or for a chart that flows across the page below or above it; page: whole number, optional. The id of the page. The choice is written into the position's ShapePlaceStyle and the chart is laid out again, in one undo step | edit |
| `orgchart.change_family` | Change Family | Org Chart > Shapes |  | family: text, one of outline, shaded, round, tab, stack, raised, spacious, side-bar, underline, split or compact (an org chart stencil's id is taken too). The page keeps the family as its choice (its user row DiaCraftOrgFamily, saved with the drawing), so a position dropped on it later takes that family, and a page with no position takes the choice alone. Every position of the page moves to the master of the same kind in that family's stencil, keeping its Shape Data, text, picture and reporting lines. It takes that master's size round its pin, so its centre stays, in one undo step, Apply Style (none when nothing changes). The kind is the position's marker: a family with no master of that kind takes its Staff card, and the next change gives the kind back. A style of orgchart.styles the page wears is put on again over the family given. A picture moves to the frame of the master it takes: on a Vacancy, whose frame has no size, it is kept and not drawn (pictures_held), and a Compact card, which has no frame, keeps none (pictures_dropped). The answer is {page, family, positions, changed, stood_in, style, pictures_held, pictures_dropped, layout, steps, layout_refused}. Its steps names the undo steps made, in order. Its layout_refused says why the chart refused the layout, the family change done (null when it did not); layout: true or false, optional, default true (Change Style's Apply Automatic Layouts to Shape Styles). True lays the chart out again after the change, as a second undo step, Layout, when a position changed and the layout moves one. False leaves every position where it is; page: whole number, optional, the id of the page (default: the first page that holds a position) | edit |
| `orgchart.change_style` | Change Style | Org Chart > Shapes |  | style: text, an id of orgchart.styles, or default to take the family off and give the positions back what they had. Every position of the page and every connector that links two of them is styled, in one undo step (none when nothing changes). Text, Shape Data, picture, links and places are kept, and a family with no photo slot holds a picture and does not show it. A tall family makes a card as wide as it is high or wider into one four wide to five high (its height times 1.25, its width the old height) with the pin kept. The next family gives the size back unless it was resized. It is refused whole, with nothing changed, for a chart of more than 5000 positions, and for a position or connector on a locked layer, with LockFormat or holding a GUARD formula in a cell the style writes. LockWidth, LockHeight and LockAspect stop a tall family. The answer is {page, style, positions, connectors, made_tall, pictures_not_shown}, and orgchart.styles lists the families, each {id, name, board, row, column, inks, tall, photo}; page: whole number, optional, the id of the page (default: the first page that holds a position) | edit |
| `orgchart.export` | Export Organization Data | Org Chart > Organization Data |  | path: text, the file to write, whose name must end in .xlsx or .csv in any letter case. Another type is refused before anything is read, and so is the drawing's own file, and the file is written whole or not at all; scope: text, optional. With all (the default, unless page is given) every page that is not a background, in the drawing's order, and with page one page; page: whole number, optional, the id of the page, which alone means scope page (left out with scope page, the first page that holds a position); hidden: true or false, optional (default false). Whether the hidden Shape Data fields are written too, in columns after the shown ones. The file has a heading record and one record for each position: Unique_ID, Calendar, Department, E-Mail, Name, Telephone, Title, Reports_To, Master_Shape and then each other field. A workbook has one sheet, every cell a text but Master_Shape. A CSV file is UTF-16 little-endian, its first bytes FF FE and never the UTF-8 mark, with commas, CR LF and a quote before a value a spreadsheet would run. Answers {path, bytes, scope, pages, positions, columns, mapping, cut, notes, message}: columns is the headings, mapping what orgchart.import takes to read the file back, notes what was guarded, cut, left out or would make the import refuse the file. A drawing with no position writes no file and answers positions 0 and message. It changes nothing in the drawing, records no undo step and is refused inside a batch | edit |
| `orgchart.import` | Import Employee Data | Org Chart > Organization Data |  | path: employee file, CSV, TSV or XLSX; format: csv, tsv or xlsx (optional for matching extensions); choice: zero-based worksheet or named range, default 0; headers: use first row as headings, default true; fingerprint: optional file fingerprint from the selection step. It rejects changed input; mapping: column indices identifier, reports_to, name, optional title, properties (array) and master_shape (the kind of card: 0 Executive, 1 Manager, 2 Position, 3 Consultant, 4 Vacancy, 5 Assistant, 6 Staff, any other value leaving the kind to the place in the chart), optional when the file has the headings Unique_ID, Reports_To and Name in any letter case, which are then read with no mapping; disconnected: reject (the default), yes, no or cancel. With yes the rooted branches are placed, and no or cancel leave the drawing alone; page: optional foreground page. An occupied page is kept and pages are added. Returns positions, links, page ids and zero-based data row to shape mappings. At most 512 employees, 32 selected properties and 64 executive pages. | edit |
| `orgchart.info` | Organization Chart | Org Chart |  | page: whole number, optional, the id of the page (default: the first page that holds a position); ids: array of whole numbers, optional, shapes to say more of (the selection), at most 1024; quick: true or false, optional. Stop looking for positions at the first page that holds one: the answer's pages and document_positions are then that page's, and complete is false. The answer is {page, positions, links, in_loops, roots, layout, spacing, pages, document_positions, complete, style, family, chosen, selected}. It says how many positions the page has, how many connectors link two of them, how many positions are in a reporting loop and the first positions nothing reports to. Then come the page's layout (one of the six of orgchart.layout, or null), the spaces in paper inches, how many positions each page holds, and how many the drawing holds (and whether every shape was looked at). Its style is the style family the page's positions wear: an id of orgchart.styles, default when none, or mixed. Its family is the chart's: an id of orgchart.change_family, the family a position dropped on the page takes (the page's choice, else the family its positions of the ten families share, else outline). Its chosen says whether the page holds a choice (true once orgchart.change_family ran on it). For each shape named it says whether it is a position or a member of one (position_id: the position), its kind, its manager, how many reports it has, how its reports are arranged, what its picture is and its style | query |
| `orgchart.layout` | Org Chart Layout | Org Chart > Layout |  | layout: text, one of top_to_bottom, bottom_to_top, left_to_right, right_to_left (each manager's reports side by side under it) or hanging_right, hanging_left (each manager's reports in a column to one side). It is the layout of the whole chart, and it also clears each manager's own arrangement; spacing: number, optional, more than 0, paper inches. The space between positions both ways (default: the page's); page: whole number, optional, the id of the page. The positions move (their sizes are kept), the connectors are glued at the points that face each other and routed again, and the choice is written into the page's PlaceStyle, in one undo step. A chart of more than 20000 positions is refused in words, and so is one whose every position is on a locked layer | edit |
| `orgchart.link` | Link Position to Manager | Org Chart > Layout |  | id: whole number, the shape that is to report (a position, or any member of one); manager: whole number, the position it reports to (or any member of it); page: whole number, optional, the id of the page. A connector is made from the manager to the position, the connector that linked it to another manager is taken away, and the chart is laid out again, in one undo step (shape.drop of a position onto another does this). A manager that reports to the position, directly or through others, is refused in words: it would close a loop | edit |
| `orgchart.picture_delete` | Delete Picture from Position | Org Chart > Picture |  | id: whole number, the shape (a position, or any member of a position that is a group); page: whole number, optional, the id of the page. Takes the picture away and gives the text the whole position again | edit |
| `orgchart.picture_hide` | Hide Picture on Position | Org Chart > Picture |  | id: whole number, the shape (a position, or any member of a position that is a group); hidden: true or false, optional (default true). It hides the picture and keeps it, or shows it again; page: whole number, optional, the id of the page | edit |
| `orgchart.picture_set` | Insert Picture on Position | Org Chart > Picture |  | id: whole number, the shape (a position, or any member of a position that is a group); path: text, the picture file. PNG, JPEG, BMP, GIF, TIFF, EMF, WMF, EMZ or WMZ is drawn (a GIF's first frame, a TIFF's first page, a TIFF or a BMP that DiaCraft does not draw is kept and drawn as a placeholder), and the budgets are those of insert.picture; page: whole number, optional, the id of the page. The picture goes in a square at the left of a position that is one shape, its proportions kept, and the text moves to the right of it. On a position that is a group it goes in the group's picture frame member, its proportions kept, and the text stays where it is. A frame of no size keeps it undrawn (the answer's note says so), and a group with no frame is refused. A picture the position has is replaced (Change Picture) and shown. The answer's id is the position's, and its held is true when the picture is kept undrawn on a frame of no size | edit |
| `orgchart.pictures_from_folder` | Multiple Pictures | Org Chart > Picture |  | folder: text, the folder that holds the pictures, each file named after a person as the chart names them (`Jane Doe.jpg`); page: whole number, optional, the id of the page, default the first page with a position | edit |
| `orgchart.relayout` | Re-Layout Org Chart | Org Chart > Layout |  | spacing: number, optional, more than 0, paper inches (default: the page's); page: whole number, optional, the id of the page. Lays the chart out again keeping the layout options already applied: the page's layout and each manager's own arrangement. A call whose every position is on a locked layer and that changes nothing fails | edit |
| `orgchart.styles` | Org Chart Styles | Org Chart > Shapes |  | none | query |
| `page.avoid_page_breaks` | Avoid Page Breaks | Home > Arrange > Position |  | on: true or false, the page's AvoidPageBreaks: with it on, Auto Space does not leave a shape across a page break; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.breaks` | Page Breaks | View > Show |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.layout` | Layout Settings | Design > Layout |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.relayout` | Re-Layout Page | Design > Layout |  | style: text, optional, flowchart, hierarchy, compact_tree, radial or circular (default: the page's own, which is a flowchart where it holds none); direction: text, optional. For a flowchart or a hierarchy it is top_to_bottom, bottom_to_top, left_to_right or right_to_left. For a compact_tree it is down_right, right_down, right_up, up_right, up_left, left_up, left_down or down_left: the first word is the way the shapes of a parent run, the second the way each level is set off; alignment: text, optional. For a hierarchy it is start, center or end (left, middle, right, top and bottom are taken for them): where a parent is over its children; spacing: number, optional, paper inches. The space between shapes both ways (AvenueSizeX and AvenueSizeY of the page); spacing_x: number, optional, the space along x; spacing_y: number, optional, the space along y. These win over spacing; block_x: number, optional, BlockSizeX in paper inches; block_y: number, optional, BlockSizeY; depth: whole number, optional, 0 to 3, PlaceDepth; flip: whole number, optional, 0 to 15, PlaceFlip. These are kept in the page for a file and the layout does not read them; connector_style: text, optional, right_angle or straight. It is the style of the connectors, written only with apply_routing; appearance: text, optional, straight or curved, written the same way; apply_routing: true or false, optional (default false). It writes the style and the appearance, each the one given or the page's. On the whole page they go to the page's RouteStyle and LineRouteExt, so that the connectors follow it and a connector that holds a style of its own keeps it. With ids they go to the cells of the connectors named and not to the page: a connector between two shapes named that is not named itself keeps its style. With it false nothing of the routing style is written; enlarge_page: true or false, optional, the page's ResizePage. The page is enlarged to take the drawing in, by whole sheets of its paper; ids: array of whole numbers, optional, the shapes to lay out (default: every shape of the page); page: whole number, optional. The id of the page (default: the first page that holds the shapes named, else the first page that is not a background). The shapes keep their sizes and none overlaps another, the corner of the diagram stays where it was, every glued end stays as it is, on its point or on the whole of its shape, and the connectors glued to the shapes are routed again, and the choice is written into the page's cells (PlaceStyle and the others). A shape on a locked layer is left where it is and said in the answer's locked, and a call that changes nothing because every shape is on one fails. At most 20000 shapes and 10000 connectors are laid out at once, and a page with more is refused in words | edit |
| `page.spacing` | Spacing Options | Home > Arrange > Position |  | horizontal: number, optional, more than 0, paper inches. It is the page's AvenueSizeX: the space Auto Space and Re-Layout Page leave between shapes along x; vertical: number, optional, more than 0. It is AvenueSizeY, the space along y (give horizontal, vertical or both); page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page_breaks.set` | Page Breaks | View > Show |  | on: true or false, the Page Breaks box of the drawing (View, Show, Page Breaks): on draws the lines where the page passes the printer paper | edit |
| `page_breaks.settings` | Page Breaks Setting | View > Show |  | none | query |
| `panel.inspect` | Inspect Panel |  |  | page: whole number, optional, the id of one page (default: every page). Answers {enclosures: [{id, page, spaces, used: [{space, part, kind, circuit, load}], free}], symbols: [{id, page, circuit, spaces, ambiguous}], conflicts: [{id, space, taken_by}], cut}. Its enclosures are the shapes of the drawing that are enclosures, each with its spaces (8, 12 or 24), what is in each and which are free. Its symbols are the circuit symbols with the spaces of the breakers they name, and its conflicts the parts on a space that another holds. It reads at most 64 enclosures and 4,096 parts, and cut says whether a limit stopped it. It changes nothing | query |
| `process.check_diagram` | Check Diagram | Process > Diagram Validation |  | none | edit |
| `process.create_subprocess` | New Sub-Process | Process > Subprocess |  | id: whole number, the shape that gets a page of its own. A shape in a group stands for its outermost group; page: whole number, optional, the shape's page (default the first page that holds it); name: text, optional, the name of the page made, at most 31 characters, not "page" and digits, and not the name of another page. Without it the whole text of the shape on one line, each slash as a low line, up to 255 characters. A page is made each time, and the shape's link leads to the new one. Answers {page, id, target, name, link, replaced, text_added, converted}: target is the page's id, link is the name of the link's row, replaced says that the shape led to another page before, text_added says that a shape that showed no text was given the page's name, and converted says that a BPMN Task became a collapsed sub-process | edit |
| `process.document` | Process Document | Process > Export |  | path: text, the file to write, whose ending gives the type: .html or .htm for a web page, .pdf for a PDF and .docx for a Word document, which the browser version does not write, in any letter case. Another type is refused before anything is read, so is the drawing's own file, and the file is written whole or not at all; title: text of at most 500 characters, optional. Without it the choice the drawing keeps is used, else the document's title, else the drawing's name; subtitle: text of at most 500 characters, optional. Without it the kept choice, else the document's subject; pages: text, optional. `all` for every foreground page, or an array of page ids. Without it the kept choice, else every foreground page with a BPMN element; kinds: array, optional. Any of activities, gateways, events and data (default all four); order: text, optional. flow (the default), name or drawing; landscape: true or false, optional. The pictures on landscape sheets (default true); annotations: true or false, optional. Text annotations told and drawn (default true); black_and_white: true or false, optional. Pictures in greys (default false); unused_resources: true or false, optional. Resources that no activity names are told too (default true); contents: true or false, optional. A table of contents (default true); shape_data: true or false, optional. The other Shape Data rows of each element (default true); paper: text, optional. a4 or letter, by default by the drawing's units; words: object, optional. The report's own words by key, for another language (`process.document_options` lists the keys and their English); saved: true or false, optional. false leaves the choices kept in the drawing aside. Answers {path, format, bytes, pages: [{id, name, elements}], elements, resources, sheets, links_dropped, documentation_plain, skipped}, where sheets is null for a web page and a Word document. It changes nothing in the drawing and records no undo step | edit |
| `process.document_options` | Read Process Document Options | Process > Export |  | none | query |
| `process.document_set` | Set Process Document Options | Process > Export |  | title: text of at most 500 characters or null, optional; subtitle: text of at most 500 characters or null, optional; pages: text, optional. `all`, an array of page ids or null; kinds: array or null, optional. Any of activities, gateways, events and data; order: text or null, optional. flow, name or drawing; landscape: true or false or null, optional; annotations: true or false or null, optional; black_and_white: true or false or null, optional; unused_resources: true or false or null, optional; contents: true or false or null, optional; shape_data: true or false or null, optional; paper: text or null, optional. a4 or letter. Keeps the choices given in the drawing, in one undo step when they differ from the kept ones. null puts a choice back to its default, and a choice left out stays as it is. Answers {changed, saved} | edit |
| `process.ignore_issue` | Ignore This Issue | Process > Diagram Validation |  | issue: whole number, the id of the issue as process.issues lists it. The issue is hidden until Show Ignored Issues is on, and a later check keeps it ignored. One undo step, Ignore Issue | edit |
| `process.ignore_rule` | Ignore Rule | Process > Diagram Validation |  | issue: whole number, the id of an issue, whose rule is ignored: every issue the rule raises is hidden. One undo step | edit |
| `process.import_rules` | Import Rules | Process > Diagram Validation |  | from: text, flowchart for the Flowchart Rule Set, diacraft for the DiaCraft Rule Set, bpmn for the BPMN 2.0 Rule Set, diacraft_bpmn for the DiaCraft BPMN Rule Set, the path of a drawing whose rule sets are all imported, or, in a window, drawing:&lt;id> for the rule sets of another open drawing as it stands (the id under drawings of window.state). A set whose universal name the drawing holds replaces it, so the same import twice leaves one set. Answers {imported, rule_sets}. One undo step | edit |
| `process.issue_shapes` | Issue Shapes | Process > Diagram Validation |  | issue: whole number, the id of an issue. Answers {page, shape, shapes}: the page and the shape of the issue and the shapes its fix works on, which for an overlapping shape are the shape and every shape it overlaps and for a doubled one the shapes of its group, as the page stands, in the page's order | query |
| `process.issues` | Issues | Process > Diagram Validation |  | show_ignored: true or false, optional, whether ignored issues are listed (default the drawing's own setting, Show Ignored Issues). Answers {issues, ignored, show_ignored, last_validated, rule_sets_active, unread_rules}. unread_rules is true while the drawing holds rules that DiaCraft cannot read. Each issue is {id, rule_set, rule, name_u, category, description, page, shape, ignored, ignored_by, note, fix}. Its ignored_by is issue or rule or null, and note says shape not found, page not found or not checked by DiaCraft where that is so. Its fix is {action, command, params} for the issue's one fix button or null, worked out as the drawing stands. Its action is delete_connector, change_to_message_flow, change_to_sequence_flow, select_both, select_all, edit_text or create_page. The order is the pane's: the rules in order, and each rule's issues in order | query |
| `process.link_subprocess` | Link to Sub-Process | Process > Subprocess |  | ids: array of whole numbers, the shapes of one page that lead to the page. A connector or a line is passed over, and a shape on a locked layer is passed over and listed in skipped. With every shape named on one, the call is refused; to: whole number, the id of the page, which is not a background page; page: whole number, optional, the shapes' page (default the first page that holds them all). A shape that leads to another page has that link written anew, and its other links stay. Answers {page, ids, target, name, added, replaced, converted, skipped}: ids are the shapes whose links changed, added counts the links made, replaced counts the links written anew, converted is the ids of the BPMN Tasks that became collapsed sub-processes, and skipped is {id, why} for each shape passed over | edit |
| `process.move_to_subprocess` | Move to Sub-Process | Process > Subprocess |  | ids: array of whole numbers, the shapes that move to a page of their own: two or more, connectors counted, or one container. A shape in a group stands for its outermost group, and a swimlane or a pool is refused. The order counts only where flows reach several of the shapes: the one named first gives the place of the shape left; page: whole number, optional, the shapes' page (default the first page that holds them all); name: text, optional, the name of the page made, at most 31 characters, not "page" and digits, and not the name of another page (default the name of an added page); master: text or whole number, optional, the master of the shape left in their place, by the id or the name of a built-in master or of the drawing's own (default BPMN's Sub-Process for BPMN shapes, else Subprocess). Answers {page, id, target, name, moved, reglued, stayed, copied, lanes, notes}: id is the shape left, target is the page's id, moved is {from, to} for each shape and connector moved, with its id on both pages, reglued is {id, end} for each connector's end now glued to the shape left, stayed is the ids of the named connectors that stay, copied is {from, to} for those of them with a copy on the new page, lanes is the ids of the frames of the cross-functional flowcharts copied there, and notes is what was done otherwise than asked | edit |
| `process.rule_set_enable` | Rules to Check | Process > Diagram Validation |  | rule_set: whole number, the id of the rule set as process.rule_sets lists it; enabled: true or false, whether the set is checked. One undo step, Choose Rules | edit |
| `process.rule_sets` | Rules to Check | Process > Diagram Validation |  | none | query |
| `process.show_ignored` | Show Ignored Issues | Process > Diagram Validation |  | on: true or false, whether the issues that are ignored are listed. A setting of the drawing, saved with it. One undo step | edit |
| `process.stop_ignoring_issue` | Stop Ignoring This Issue | Process > Diagram Validation |  | issue: whole number, the id of an issue that was ignored on its own. An issue that is not, one whose rule is ignored instead, is refused in words. One undo step | edit |
| `process.stop_ignoring_rule` | Stop Ignoring Rule | Process > Diagram Validation |  | issue: whole number, the id of an issue whose rule is ignored. An issue whose rule is not ignored is refused in words. One undo step | edit |
| `process.subprocesses` | Sub-Processes | Process > Subprocess |  | page: whole number, optional, the page asked about (default the first page that is not a background); ids: array of whole numbers, optional, the selection, for which the answer says whether the three commands would take it; led_from: true or false, optional (default false), whether to list the shapes of other pages whose sub-process page this is, which reads every page. Answers {page, shapes, more, led_from, can}: shapes are {id, state, target, name, link, kind} for each shape that leads to a sub-process page (state page), names a page that is not there (missing) or another document (document). kind is embedded, reusable or null, and can is {create, link, move}, each null when the command would take the ids and else why not. A lock, a swimlane, a pool and a drawing that holds as many pages as it can are told when the command runs | query |
| `shape.autospace` | Auto Space | Home > Arrange > Position |  | ids: array of whole numbers, optional, the shapes selected. When one of them is joined to another shape by a connector, the chains of the joined ones are spaced (every shape joined to them through connectors, directly or through others, selected or not). A column or a row that holds a shape named closes its gap however wide, any other keeps its gap, and the loose shapes named are left. When none of them is joined, the shapes named are spaced and every gap closes. By default it is the shapes of the page that a connector joins to another shape, where a gap of at most 4 times the space closes and a wider one is kept. Loose shapes are left; horizontal: number, optional, paper inches. The space between one column of shapes and the next (default: the page's AvenueSizeX); vertical: number, optional, the space between one row and the next (default: AvenueSizeY); page: whole number, optional, the id of the page. The leftmost column and the topmost row stay, a gap that closes becomes the space, and a column or a row that keeps its gap moves as far as the one before it. The shapes of a column or a row keep their places in it, each shape is measured with its data graphic, and with the page's AvoidPageBreaks on a shape is not left across a page break. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails | edit |
| `shape.move_off_page_breaks` | Move off Page Breaks | Home > Arrange > Position |  | ids: array of whole numbers, optional, the shapes to move (default: every shape of the page). A shape that a page break runs across goes along that axis to the side of the break it is nearer, until it is a twentieth of an inch from it. A shape too large for one sheet is left and counted; page: whole number, optional, the id of the page. A call whose every shape is on a locked layer fails | edit |
| `shape.rotate_diagram` | Rotate Diagram | Home > Arrange > Position |  | how: text, rotate_right, rotate_left, flip_horizontal or flip_vertical. The places of the shapes that connectors join turn a quarter turn or are mirrored, and no shape turns, flips or changes size. Each pair of joined shapes keeps the gap between their edges; ids: array of whole numbers, optional, the shapes selected. By default it is every joined set of the page, each turned about the middle of the box that holds its shapes, and each one that would cover a shape that stays pushed on until it is clear of it. A shape named turns about the shape it hangs from (a connector leads from that one's begin to it). A shape not named that hangs below a turned one goes along without turning, and a turned part that would cover a shape that stays goes on until it is clear of it too. A shape named with nothing upstream of it keeps its place; page: whole number, optional, the id of the page. A loose shape never moves. A connector whose two shapes turned about each other takes the sides that face each other. No end is glued again: an end glued to a connection point stays on the same point, and an end glued to the whole of a shape stays so. The glued connectors are routed again, and every call is one undo step, Rotate Diagram or Flip Diagram, even when nothing moves. A call that names nothing on a page whose every joined shape is on a locked layer fails | edit |
| `simulation.check` | Check Simulation | Process > Simulation |  | scenario: text, optional, the id of the scenario (default the first one that holds no results, and a drawing without one is checked with its rows and the defaults); page: whole number, optional, the page the run starts from (default the first page with a start event); level: whole number, optional, 1 (arrivals and probabilities), 2 (times too) or 3 (resources and costs too) (default the scenario's own level, and 1 without a scenario). Answers {scenario, page, level, can_run, findings, notes, diagram_issues}: findings are {weight, kind, page, id, resource, words}, where weight is stops (there is no run), missing (the run takes a default) or warns, and notes are {kind, page, id, resource, parameter, words} of flows and values that a run leaves out. diagram_issues is the number of open issues of the last Check Diagram, null when the drawing was never checked, and stops no run | query |
| `simulation.export` | Export Simulation Results | Process > Simulation |  | path: text, the file to write, whose name ends in .xlsx, .csv or .tsv, or in .txt with format csv or tsv, and which is not the drawing's own file. Another end is refused. The file is written whole or not at all; format: text, optional, xlsx, csv or tsv (default by the end of path, which it may not contradict). A workbook (xlsx) has a sheet for each table of the run, and csv and tsv have one table; table: text, optional, only with csv and tsv, processes, elements, resources or run (default elements); scenario: text, optional, the id of the scenario, as simulation.run takes it; page: whole number, optional, the page the run starts from, as simulation.run takes it; level: whole number, optional, 1, 2 or 3, as simulation.run takes it; events: whole number, optional, 0 to 20000000, stops the run after that many events, so that a run a person stopped is made again. Answers {path, format, tables, bytes, ended, notes}, where tables are {name, rows} of the tables written and notes are those of the check and of the run, and then of texts that were cut or got a quote before them because a spreadsheet would run them. The numbers are those of simulation.run. Times stand in the scenario's time unit and amounts of money in its currency, both named in the headings. A share is a percentage with one decimal shown in a workbook and a number from 0 to 1 in csv and tsv, whose heading then ends in (share). The file is at most 64 MiB. Nothing is written to the drawing and no undo step is made | edit |
| `simulation.rows_add` | Add Simulation Rows | Process > Simulation |  | ids: array of whole numbers, 1 to 4096 shapes of one page. Each activity gets the Shape Data rows Processing Time and Fixed Cost, and each sequence flow Probability (%), empty, after its last row. A shape that has a row keeps it; page: whole number, optional, the page of the shapes (default the first page that holds them all). Answers {page, changed, added, skipped}: added counts the rows made and skipped the shapes of other kinds | edit |
| `simulation.run` | Run Simulation | Process > Simulation |  | scenario: text, optional, the id of the scenario, as simulation.check takes it; page: whole number, optional, the page the run starts from (default the first page with a start event); level: whole number, optional, 1, 2 or 3, as simulation.check takes it (default the scenario's own level, and 1 without a scenario); events: whole number, optional, 0 to 20000000, stops the run after that many events (default none, the run goes to its end); tables: true or false, optional, whether the tables are answered (default true). Checks the process and runs it to its end in this one call, which can take many seconds for a million tokens. Nothing is written to the drawing. Answers {scenario, page, level, ended, length, created, completed, events, notes, tables}, where ended is done, duration, stopped, limit_tokens, limit_events or limit_time, length is {value, unit}, and tables are {name, columns, rows} of the processes, the elements, the resources and the run, each row a list of values in the order of the columns, times in the scenario's time unit and shares from 0 to 1. Refused in words when a finding of simulation.check stops the run | query |
| `simulation.scenario` | Scenario | Process > Simulation |  | scenario: text, the id of the scenario, such as S1. Answers {scenario, name, description, author, version, level, start, duration, time_unit, currency, seed, replications, warm_up, inherits, output_of, kept}: each setting as a run takes it, its own or that of the scenarios it takes values from, and kept names what is held and no run uses: calendars, requests, extensions and properties | query |
| `simulation.scenario_add` | New Scenario | Process > Simulation |  | name: text, optional, 1 to 255 characters, not the name of another scenario letter case ignored (default the first free of Scenario 1, Scenario 2 and so on); copy_of: text, optional, the id of a scenario whose values and settings the new one gets as its own. A drawing holds at most 64 scenarios. Answers {scenario, name} | edit |
| `simulation.scenario_delete` | Delete Scenario | Process > Simulation |  | scenario: text, the id of the scenario. The scenarios that hold the results of its runs go with it. A scenario that another takes values from is kept and the call is refused. Answers {scenario} | edit |
| `simulation.scenario_set` | Scenario Settings | Process > Simulation |  | scenario: text, the id of the scenario; name: text, optional, unlike the name of any other scenario; description: text, optional, at most 4096 characters, empty takes it out; author: text, optional, at most 255 characters; version: text, optional, at most 255 characters; level: whole number, optional, 1 (arrivals and probabilities), 2 (times too) or 3 (resources and costs too); start: text, optional, a date and time such as 2026-03-04T08:00:00 in UTC, null takes it out; duration: number or object, optional, a time above 0 as simulation.set takes a constant, null takes it out; time_unit: text, optional, year, day, hour, min, s or ms. A time keeps its meaning and a cost for each time unit is counted for the new one; currency: text, optional, three letters from A to Z, changes no number; seed: whole number, optional; replications: whole number, optional, 1 to 1000; warm_up: number or object, optional, a time of 0 or more and shorter than the duration, null takes it out. Answers {scenario, changed} | edit |
| `simulation.scenarios` | List Scenarios | Process > Simulation |  | none | query |
| `simulation.set` | Set Simulation Values | Process > Simulation |  | scenario: text, optional, the id of the scenario (default the first one that holds no results, and a drawing without one gets one in the same step); page: whole number, optional, the page of the shapes (default the first page that holds them all); ids: array of whole numbers, optional, 1 to 4096 events, activities or sequence flows, each of which must take every value given; resource: whole number, optional, the number of the resource that the values are for; arrivals: whole number, optional, 0 to 1000000000, of a start event or an activity with no incoming flow; probability: number, optional, 0 to 1, of a sequence flow or an event attached to an activity; interval: number or object, optional, the time from one arrival to the next, or until an event happens; time: number or object, optional, the processing time of an activity without content. A time is a number in the scenario's time unit, {constant, unit}, or {distribution, unit} with the distribution's numbers: beta, binomial, erlang, gamma, log_normal, negative_exponential, normal, poisson, triangular, truncated_normal, uniform, user (points of {probability, value}, and discrete) or weibull, with mean, standard_deviation, min, max, mode, shape, scale, k, probability and trials; cost: number, optional, the fixed cost of an activity or a resource; needs: object, optional, {all} or {any} of {resource, quantity}; quantity: whole number, optional, how many units of a resource there are; unit_cost: number, optional, what a resource costs for each time unit. null takes the scenario's own value out. The first fault refuses the whole call. Answers {scenario, changed} | edit |
| `simulation.values` | Simulation Values | Process > Simulation |  | scenario: text, optional, the id of the scenario (default the first one that holds no results, and a drawing without one answers from its rows and the defaults). Answers {scenario, values, unread, more}: values are {page, id, resource, kind, takes} with each value the element takes as {value, from}, where from is scenario, inherited, shape or default, and takes names those values in their order. A time is {constant, unit} or a distribution with its numbers and unit, and needs are {all} or {any} of {resource, quantity}. unread are {page, id, resource, parameter, what}. At most 4096 elements are answered, and more says that there are others; page: whole number, optional, the one page answered (default every page); ids: array of whole numbers, optional, 1 to 4096 shapes of one page, answered alone; resource: whole number, optional, the one resource answered, by its number; level: whole number, optional, 1 to 3, for which each answer also lists as missing the values of that level and below that come from a default alone. | query |
| `timeline.configure` | Configure Timeline | Insert > Timeline |  | id: whole number, the shape: a timeline, a milestone or an interval of Timeline Shapes; page: whole number, optional. The id of the page (default: the first page holding the shape); start: text, optional. A date as YYYY-MM-DD, the timeline's or the interval's start or the milestone's date; finish: text, optional, a date as YYYY-MM-DD, the timeline's or the interval's finish; scale: text, optional. The unit of a timeline's interim marks, days, weeks, months, quarters or years (at most 100 marks); first_weekday: text, optional, the day a timeline's weeks begin on, monday to sunday; fiscal_start: whole number, optional, 1 to 12. The month a timeline's fiscal year starts in, which its quarters and years count from; date_format: text, optional. The form of the dates of a timeline and of the milestones and intervals on it, d MMM yyyy (that of a drop) or a picture that Shape Data has for a date, yyyy-MM-dd or MMMM d, yyyy for one; description: text, optional, what a milestone or an interval shows under its date. A timeline places its interim marks again and moves the milestones and intervals on it to their dates, in one undo step. A timeline in a group does the same: what is dropped on it takes its date from it and stays on the page | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `bpmn.detach_event` | `{id, page, detached}`: takes a BPMN event off the activity it is attached to and leaves it where it is, in the step **Detach Event**. An event that is attached to nothing answers `detached` false and makes no step |
| `bpmn.documentation` | A query, `{id, page, text, blocks, plain, links_dropped, pictures}`: a documentation as stored and as the formatted outputs show it ([The documentation of a BPMN page](#the-documentation-of-a-bpmn-page)). |
| `bpmn.graph` | A query, `{page, elements, flows, pools, order, plain_lines}`: the process a BPMN page holds. See [the process of a BPMN page](#the-process-of-a-bpmn-page) |
| `bpmn.may_join` | A query, `{page, allowed, flow, reason, words}`: whether BPMN allows a flow between two shapes, and why not. See [whether BPMN allows a flow](#whether-bpmn-allows-a-flow) |
| `bpmn.process` | A query, `{page, name, description, version, author, held, bpmn}`: what a page says of its process. See [the description, version and author of a process](#the-description-version-and-author-of-a-process) |
| `bpmn.process_set` | The same answer: changes the values named, in one step **Process Properties** |
| `bpmn.raci` | A query, `{page, activities}`: the resources that each activity names in its four roles. See [who does what in a BPMN drawing](#who-does-what-in-a-bpmn-drawing) |
| `bpmn.raci_set` | `{page, changed, activities}`: gives, adds or takes out names of the roles of up to 4,096 activities, all of them or none, in one undo step **Shape Data** |
| `bpmn.resource_add` | `{resource, resources, unlisted}`: a role or an entity at the end of the drawing's list, and the number it got. One undo step **Resources** |
| `bpmn.resource_delete` | `{changed, entries, resources, unlisted}`: takes a resource out of the list and out of the simulation, and with `clear` out of the activities that name it. One undo step **Resources** |
| `bpmn.resource_set` | `{changed, resources, unlisted}`: another name or kind for a resource. The name goes into every activity that holds the old one, in the same undo step **Resources** |
| `bpmn.resources` | A query, `{resources, unlisted}`: the drawing's list, and the names that activities hold and the list lacks |
| `calendar.configure` | `{page, id, kind, days, first, last}`: builds the calendar again in the place of the cells it had, or dates an appointment or a multi-day event. See [calendar events](#calendar-events) |
| `gantt.chart` | `{page, frame, tasks, links, parts, primary_cells, secondary_cells, non_working}`: builds the chart again from the frame's top-left corner, with the options given over what it holds. A moved frame takes its chart along. A [typed duration](#typed-durations) sets a task's finish |
| `gantt.task` | The answer of `gantt.chart`: links, unlinks, outdents, indents, adds or deletes tasks, or scrolls the timescale, and builds the chart again |
| `garden.repeat` | `{page, block, ids, rows, columns, spacing, message?}`: a block of plants of the same variety and data, their centres one spacing apart. The plant is first, the columns go to its right and the rows below it. `block` is its number, and `ids` the copies in its order. One undo step. Refused in words, with nothing changed: no plant at `id`, no Spacing, a count out of range, or past the page's shape limit or 1,024 blocks a page |
| `orgchart.arrange` | The answer of `orgchart.layout`, with `id` and `arrangement`. `id` is the position's, whichever member was named. Writes the manager's `ShapePlaceStyle` and lays the chart out again |
| `orgchart.change_family` | `{page, family, positions, changed, stood_in, style, pictures_held, pictures_dropped, layout, steps, layout_refused}`: moves every position of the page to the family, keeping each centre, in one undo step, "Apply Style". With `layout` true it lays the chart out again as a second step, "Layout". `steps` names the steps made |
| `orgchart.change_style` | `{page, style, positions, connectors, made_tall, pictures_not_shown}`: styles every position of the page and the connectors between them, in one undo step |
| `orgchart.export` | `{path, bytes, scope, pages, positions, columns, mapping, cut, notes, message}`: writes the people of a chart to a workbook or a CSV file. `positions` counts the records, `columns` is the headings, and `mapping` reads the file back. `notes` says what was guarded, cut or left out, and what would make the import refuse the file. `message` is there only when there was no position and no file was written ([Exporting the people](#exporting-the-people)) |
| `orgchart.import` | `{positions, links, pages, rows, omitted}`: the positions and links made, the pages, and `rows`, each placed zero-based data row as `{row, page, id}`. `omitted` counts the employees left out of a cycle. An import that Stop ended adds `stopped` and `left_out`, and one that cut values adds `notes`. A `no` or `cancel` on the disconnected prompt answers `{cancelled: true, positions: 0, links: 0}` and keeps the drawing ([Importing an employee table](#importing-an-employee-table)) |
| `orgchart.info` | A query, `{page, positions, links, in_loops, roots, layout, layouts, arrangements, spacing, pages, document_positions, complete, style, family, chosen, selected}`. See [the chart's account](#the-charts-account) |
| `orgchart.layout` | `{page, positions, layout, spacing, moved, joins, routed, not_reglued, locked, locked_connectors, followers, enlarged}`: the layout of the **whole chart**. It clears every manager's own arrangement, moves the positions (their sizes are kept), glues the connectors at the sides of its flow, routes them again, and writes the choice into the page's `PlaceStyle`. A call that changes nothing because every position is on a locked layer fails. Enabled when the drawing has a position |
| `orgchart.link` | The answer of `orgchart.layout`, with `id`, `manager`, `connector` and `replaced`. Makes `manager` the manager of `id`: a connector from the one to the other, the connector that linked `id` to another manager taken away, and the chart laid out again. Linking again to the same manager is no step. A manager that reports to `id`, directly or through others, and a position that is its own manager are refused in words |
| `orgchart.picture_delete` | `{page, id, deleted}`: takes the picture away. A position with none is no step |
| `orgchart.picture_hide` | `{page, id, hidden}`: hides the picture and keeps it, or shows it again. A position with no picture is refused in words |
| `orgchart.picture_set` | `{page, id, format, drawn, shared, replaced, bytes, held, note?}`: Insert Picture and Change Picture. PNG, JPEG, BMP, GIF, TIFF, EMF, WMF, EMZ and WMZ are drawn, by the budgets and rules of [`insert.picture`](clipboard.md#pictures). A TIFF of a form DiaCraft does not draw becomes a placeholder, which `note` says. On a group the picture goes on its frame member. A frame of no size keeps it undrawn, with `held` true and a `note`. A group with no frame is refused |
| `orgchart.pictures_from_folder` | `{page, positions, given, held, files, without_picture, without_position, passed_over, notes}`: Multiple Pictures. Each position takes the picture of the file that bears its name ([Pictures from a folder](#pictures-from-a-folder)) |
| `orgchart.relayout` | The answer of `orgchart.layout`. Lays the chart out again **keeping the layout options already applied**: the page's layout and each manager's own arrangement |
| `orgchart.styles` | A query, `{styles}`: the twelve families in board order, each `{id, name, board, row, column, inks, tall, photo}` ([Org chart style families](#org-chart-style-families)) |
| `page.avoid_page_breaks` | `{page, on}`: writes the page's `AvoidPageBreaks` |
| `page.breaks` | A query, `{page, units_per_inch, x, y}`: the places along x and along y, in paper inches from the page's lower left corner, where the page passes the printer paper |
| `page.layout` | A query: the settings `page.relayout` answers, read from the page's cells. It is what the Configure Layout dialog opens with |
| `page.relayout` | `{page, style, direction, alignment, place_style, spacing, block, depth, flip, enlarge_page, avoid_page_breaks, connector_style, appearance, nodes, joins, moved, routed, locked, locked_connectors, inside_groups, followers, cells, enlarged}`: lays out the shapes. It **writes the choice into the page's cells**, leaves every glued end alone and routes the connectors again. One undo step, **Lay Out Shapes**, and none when nothing changes. A call that changes nothing because every shape is on a locked layer fails. Enabled when a drawing has a shape |
| `page.spacing` | `{page, horizontal, vertical}`: Spacing Options. Writes `AvenueSizeX` and `AvenueSizeY` (more than 0). A value the page holds is no step |
| `page_breaks.set` | The settings as `page_breaks.settings` gives them. **No undo step** |
| `page_breaks.settings` | A query, `{on, held}`: whether the drawing shows its page breaks, and what its data holds (`null` for nothing) |
| `panel.inspect` | A query, `{enclosures, symbols, conflicts, cut}`. Each enclosure is `{id, page, spaces, used, free}`, with what its spaces hold (`{space, part, kind, circuit, load}`) and which are free. Each circuit symbol is `{id, page, circuit, spaces, ambiguous}`, with the spaces of the breakers it names. `conflicts` (`{id, space, taken_by}`) are the parts on a space that another holds. At most 64 enclosures and 4,096 parts are read, and `cut` says when a limit stopped it. Changes nothing |
| `process.check_diagram` | `{issues, ignored, checked_targets, cut, cut_reason, notes, rule_sets, imported, last_validated}`: checks every foreground page against the rule sets that are active, and replaces the issues of the rules it ran. A drawing with no active rule set is given the DiaCraft Rule Set first, in the same undo step. While the drawing holds rules that DiaCraft cannot read, the first note says so |
| `process.create_subprocess` | `{page, id, target, name, link, replaced, text_added, converted}`: gives a shape a page of its own and links the shape to it ([Sub-process pages](#sub-process-pages)) |
| `process.document` | `{path, format, bytes, pages, elements, resources, sheets, links_dropped, documentation_plain, skipped}`: writes the process document as a web page, a PDF or a Word document ([Process documentation](#process-documentation)) |
| `process.document_options` | A query, `{options, saved, defaults, pages, words, types}`: what a call would use, what the drawing keeps, its pages and the types of file the build writes ([Process documentation](#process-documentation)) |
| `process.document_set` | `{changed, saved}`: keeps the choices given in the drawing, in one step **Process Document Options** ([Process documentation](#process-documentation)) |
| `process.ignore_issue` | Hides an issue until Show Ignored Issues is on |
| `process.ignore_rule` | Hides the rule of the issue: every issue it raises |
| `process.import_rules` | `{imported, rule_sets}`: imports `flowchart`, `diacraft`, `bpmn`, `diacraft_bpmn`, every rule set of a drawing at a path, or, in a window, every rule set of another open drawing, named `drawing:<id>` with the id under `drawings` of `window.state`. A set whose universal name the drawing holds is replaced, so the same import twice leaves one set. A drawing with no rule set, or with rules that DiaCraft cannot read, is refused in words. A session without a window refuses `drawing:<id>` |
| `process.issue_shapes` | A query, `{page, shape, shapes}`: the shapes the issue's fix works on. For an overlap, that is the shape and every shape it overlaps as they lie. For a doubled thing, that is the shape and every other of its group on the page |
| `process.issues` | A query, `{issues, ignored, show_ignored, last_validated, rule_sets_active, unread_rules}`. Each issue is `{id, rule_set, rule, name_u, category, description, page, shape, ignored, ignored_by, note, fix}`. See [the issues' account](#the-issues-account) |
| `process.link_subprocess` | `{page, ids, target, name, added, replaced, converted, skipped}`: links shapes to a page there is ([Sub-process pages](#sub-process-pages)) |
| `process.move_to_subprocess` | `{page, id, target, name, moved, reglued, stayed, copied, lanes, notes}`: moves shapes to a page of their own and leaves one linked shape in their place ([Sub-process pages](#sub-process-pages)) |
| `process.rule_set_enable` | Turns a rule set on or off: only an active set is checked |
| `process.rule_sets` | A query, `{rule_sets, unread_rules}`. Each rule set is `{id, name, name_u, description, enabled, hidden, rules}`. Each rule is `{id, name_u, category, description, target, ignored, filter, test, runs, why, issues}`. `runs` is false, with `why`, for a rule DiaCraft does not run |
| `process.show_ignored` | Lists the ignored issues or not. It is a setting of the drawing, saved with it |
| `process.stop_ignoring_issue` | Brings an ignored issue back. A stop for an issue that was not ignored on its own is refused in words |
| `process.stop_ignoring_rule` | Brings back the issues of the rule of the issue |
| `process.subprocesses` | A query, `{page, shapes, more, led_from, can}`: which shapes lead to a page ([Sub-process pages](#sub-process-pages)) |
| `shape.autospace` | `{page, shapes, moved, columns, rows, spacing: {x, y}, locked, inside_groups}`: spaces the shapes ([Auto Space](#auto-space)). A call whose every shape is on a locked layer fails |
| `shape.move_off_page_breaks` | `{page, shapes, moved, too_large, locked, inside_groups}`: moves shapes off the page breaks. A call whose every shape is on a locked layer fails |
| `shape.rotate_diagram` | `{page, how, shapes, moved, locked, locked_connectors, inside_groups, followers}`: turns or mirrors the places of the joined shapes, in one undo step, **Rotate Diagram** or **Flip Diagram** ([Rotate Diagram and Flip Diagram](#rotate-diagram-and-flip-diagram)) |
| `simulation.check` | A query, `{scenario, page, level, can_run, findings, notes, diagram_issues}`: whether the process can run, and what stands in its way ([Checking a process](#checking-a-process)) |
| `simulation.export` | `{path, format, tables, bytes, ended, notes}`: runs the process and writes the results to a file. No undo step ([Exporting the results](#exporting-the-results)) |
| `simulation.rows_add` | `{page, changed, added, skipped}`: gives activities and sequence flows the empty Shape Data rows of their values. `added` counts the rows, `skipped` the shapes of other kinds |
| `simulation.run` | A query, `{scenario, page, level, ended, length, created, completed, events, notes, tables}`: runs the process to its end in the one call ([Running a process](#running-a-process)) |
| `simulation.scenario` | A query, `{scenario, name, description, author, version, level, start, duration, time_unit, currency, seed, replications, warm_up, inherits, output_of, kept}`: the settings of one scenario as a run takes them |
| `simulation.scenario_add` | `{scenario, name}`: a scenario of its own, or with `copy_of` one with the values of another |
| `simulation.scenario_delete` | `{scenario}`: takes a scenario out, with its values |
| `simulation.scenario_set` | `{scenario, changed}`: sets the settings of a scenario |
| `simulation.scenarios` | A query, `{scenarios, unreadable}`, each scenario `{scenario, name, level, entries, inherits, output_of}`. `unreadable` says why the data of a file cannot be read, and is else `null` |
| `simulation.set` | `{scenario, changed}`: sets values of events, activities, sequence flows or a resource ([How a value is given](#how-a-value-is-given)) |
| `simulation.values` | A query, `{scenario, values, unread, more}`: each value that an element takes, with where it comes from ([Where a value comes from](#where-a-value-comes-from)) |
| `timeline.configure` | `{page, id, kind, start, finish, timeline, marks}`: a timeline's dates, their form and its interim marks, or a milestone's or an interval's dates and description. What stands on a timeline goes along with it |

### Where the words of a timeline stand

**No edge, tick or stem of a timeline, a milestone or an interval crosses its own dates and words.** It holds for each
choice of the menus and for a turned timeline. Lengths are for marks 9 mm high, and grow and shrink with them.

* **Below the bar**, the block of a date begins at the lower end of the tick, or at the edge of the bar for a tick that ends inside
  it. The dates of the start and the finish begin 3 mm lower. **Above** is the mirror.
* **Inside**, a date has its middle on its mark where the tick leaves the words free, and stands beside the tick where it does not.
  The start and the finish stand beside their ticks. When one date has no room, the whole row goes below the bar.
* **A date is on one line** where the way to the next date that shows has room for it. Where it has none, the date breaks in a block
  as wide as that way, and at least 0.737 in wide.
* **A date with no room is left out**: one whose words would lie over those of the date before it or of the finish. Its tick stays,
  and the date comes back with the room. The start always shows, and so does a finish that is clear of it.
* **A milestone** has its date and its description in a block each, the date over the description. They stand over the end of the
  stem. Once a person drags the handle, the stem leads to it, and the words hang below a handle under the marker.
* **An interval** has the same two blocks inside a block or a cylinder that has room for a line each. Otherwise, and for a bracket,
  they stand over it.
* **The menu and Shape Data change the words**: *Show Date*, *Show Description*, the placement of the description, and the dates and
  the description of the shape. Words that a person typed stay.
* **A person who drags the handle of a milestone or of the Today marker has chosen *Manual Caption Position***: the menu checks it in
  the step of the drag. *Automatic Caption Position* takes the words back to where a drop puts them.

The marks hold their places as numbers, which each edit that changes the length, the form or the words writes again in its own undo
step. A mark on a locked layer keeps them. Shapes of a drawing made with an earlier release keep the figure they have. Configuring a
timeline gives it marks that follow this rule.

### The form of the dates of a timeline

**A timeline shows every date in one form, which `date_format` of `timeline.configure` names.** The form is held in
`User.DateFormat` of the timeline. Its marks, and the milestones and intervals on it, show their dates in it.

* **The forms** are `d MMM yyyy`, which a drop has (28 Nov 2026), and the 17 pictures that Shape Data offers for a date, `yyyy-MM-dd`
  (2026-11-28) and `dddd, MMMM d, yyyy` among them. A picture is written without braces. Any other is refused, and the refusal
  lists them.
* **A date has no time of day**, so a picture with a time shows midnight. The names of months and days are in English.
* **A mark keeps its look**, and a caption keeps the words that a person typed.
* **What is dropped on the timeline later** shows its date in the form too. An expanded timeline takes the form of the timeline it
  zooms into. A milestone on no timeline has the form of a drop.

*Change Date/Time Formats...* on the menu of a timeline opens the Timeline dialog, whose list **Show dates as** has the 18 forms.

### What a drag along a timeline does

**A milestone or an interval that an edit moves along its timeline takes the dates of its place, in the undo step of the
edit.** It holds for a drag, the arrow keys and every command that moves the shape or changes its width.

* **The date is that of the nearest day**, by the timeline's start and finish. The shape stays where the edit put it. On a timeline
  of 1 January to 31 December 2026, a milestone in the middle of the bar is on 2 July.
* **An interval that is moved** keeps its length in days. **One whose end is drawn out** takes the date of that end, and the other
  date stays. Its finish is never before its start.
* **A locked date stays**: one in `GUARD`, or one whose formula reads a cell. An interval with one locked date keeps both when it is
  moved.
* **A shape off the bar keeps its dates**: one whose middle is past an end of the line, or more than 12 mm from it.
* **The timeline's own move changes no date**: it takes its marks along. So does an edit that moves both. A synchronized
  milestone or interval keeps the dates that it took.

### What goes along with a timeline

**After an edit that changed the ends of a timeline, what names the timeline (`User.Timeline`) stands on it as
before, in the undo step of the edit.** The step keeps its name: **Move Object** for a drag of the timeline alone, **Move
Objects** for the arrow keys. It holds for every edit that moves an end: a move, a resize, a turn, a flip, an align, a
distribute, a layout, and a move of the group that holds the timeline.

* **Along the line**, a milestone and an interval stand at the share of the line that their dates have between the timeline's
  start and finish. On a timeline of 1 January to 31 December 2027, a milestone of 1 March stands at 59/364 of the line at
  every length. So a milestone whose date was changed in Shape Data goes to it. A shape without a date, such as an interim mark,
  keeps the share of the line that it stood at.
* **Across the line**, each keeps its distance from the line. One that the same edit moved itself keeps the distance the edit
  gave it.
* **An interval** is as long as its dates are on the line, and the elapsed time keeps its share of the length.
* **A turned timeline** turns what stands on it by the same angle. A flip leaves the marks upright.
* **A mark selected with its timeline** moves once.
* **A lock holds a mark.** One on a locked layer stays. One with `LockMoveX` or `LockMoveY` stays on that axis and keeps its size
  and its turn. The answer says so in `notes`, and in `follow_notes` ([FOLLOW-NOTES](README.md)).
* **A mark in another group stays.** For a timeline in a group, the marks of that group and those of the page go along.
* **A timeline changed to another** with Change Shape keeps what stands on it (in [shapes.md](shapes.md)).

**The places are numbers that the edit writes.** No formula ties a mark to its line, as an `.odg` keeps none that reads another
shape. A copy made without its timeline names none, so it follows none. A mark of a file whose place is a formula of its own is
worked out by the evaluator, and the rule writes nothing on it. A program other than DiaCraft that moves the timeline leaves the
marks.

**The picture of a drag** shows what goes along. The rule finds the marks through the index of the page, so it reads the marks and
not the other shapes of the page. In a drawing with no timeline and no Gantt chart it looks at the list of masters alone.

### What goes along with the frame of a Gantt chart

**The parts of a chart (`User.GanttChart`) go by the distance that the frame went, in the undo step of the edit.**
That holds while the frame keeps its size and its turn: a drag, the arrow keys, an align. A resized or turned frame leaves the
parts, and `gantt.chart` builds the chart in it again. Locks, notes, numbers and the picture of a drag are those.

### Calendar events

**The width and the words of an event**.

* `calendar.configure` with a first or a last day makes a multi-day event as wide as the days it lasts. It stands in the week row
  of its first day.
* An event that runs past that row is drawn to the end of the row, and the answer's `notes` says so. Its dates are kept.
* The words of an appointment or an event are fields of its Shape Data. Words that a person typed over them stay.

### Typed durations

**A duration typed in the Shape Data of a Gantt task** counts when the chart is built again. It is a number of days, or `1h`,
`1d`, `1w` or `1m`, and the finish follows from the start.

* `h` counts hours of a working day, and `m` counts months of the calendar.
* Where the finish was changed too, the finish is taken and `notes` says so.
* A duration that cannot be read is refused in words, and nothing is written.

### The chart's account

`orgchart.info` answers for the page:

* `style` is the style family the page's positions wear: an id of `orgchart.styles`, `default` when none, `mixed` when they
  differ.
* `family` is the chart's family a drop takes, an id of `orgchart.change_family`, and `chosen` whether the page
  holds a choice.
* `positions` is how many positions the page has, `links` how many connectors link two of them, and `in_loops` how many positions
  are in a reporting loop or report to one.
* `roots` are the first positions nothing reports to, and `layout` the layout the page holds (one of the six, or `null`).
* It gives the spaces, and how many positions each page and the drawing hold.
* For each shape named (the selection), `selected` holds
  `{id, position, position_id, style, kind, manager, reports, arrangement, picture: {has, hidden}}`. A member of a position that is a group answers for its position, with `position_id`.
* `quick` stops at the first page that holds a position. It is what the window asks, to know whether the Org Chart tab shows.

## The issues' account

* `ignored_by` is `issue`, `rule` or `null`.
* `note` is `shape not found`, `page not found` or `not checked by DiaCraft` where that is so.
* `fix` is `{action, command, params}` or `null`. A program runs `command` with `params`, or reads the shapes from `process.issue_shapes`. No fix runs by itself, and the list changes at the next check.
  It is worked out as the drawing stands, so it is `null` where the fix does not fit the drawing. A rule of a file's own set with the same names has the same fix.

| `action` | Rules | `command` |
|---|---|---|
| `delete_connector` | `LooseConnector` of the DiaCraft set, `UngluedConnector` of the Flowchart set, and `SameSourceAndTarget`, `NoTargetOrSource` and `NoTargetOrSourceAssociation` of the BPMN 2.0 set | `shape.delete` |
| `change_to_message_flow` | `SequenceFlowCrossingPoolBoundary`, where BPMN allows a message flow between the two ends | `shapedata.set` of the flow's `BpmnConnectingObjectType` |
| `change_to_sequence_flow` | `MessageFlowSamePool`, where BPMN allows a sequence flow between the two ends | `shapedata.set` of the flow's `BpmnConnectingObjectType` |
| `select_both` | `OverlappingShapes` | `process.issue_shapes` |
| `select_all` | `DuplicateFlow`, `DuplicateLaneName`, `DuplicatePhaseName`, `DuplicateLinkCatch`, `DuplicatePoolName` and `DuplicateElementName` of the DiaCraft BPMN set | `process.issue_shapes` |
| `edit_text` | `LinkEventWithoutName` | `window.editText`, which a window runs |
| `create_page` | `SubProcessWithoutPage`, while the sub-process has no page | `process.create_subprocess` |

* The order is the pane's: the rules in order, and each rule's issues in order.
* Ignored issues are listed only with `show_ignored`, whose default is the drawing's own setting.

## The process of a BPMN page

`bpmn.graph` says what the BPMN shapes of a page hold, odd things too. It checks nothing: that is
[Check Diagram's](#diagram-validation). Every shape is named by its id, and `null` stands for nothing.

* `elements` are the shapes that are BPMN elements, from the back of the page to the front, a group's members after the group.
  The BPMN shapes of a master of your own count in each instance of it, like shapes of a group.
  Each is `{shape, kind, name, pool, lane, scope, attached_to, subprocess}`.
  * `kind` is `start_event`, `intermediate_event`, `end_event`, `task`, `call_activity`, `sub_process`, a gateway
    (`exclusive_gateway`, `event_gateway`, `inclusive_gateway`, `parallel_gateway`, `complex_gateway`,
    `exclusive_event_start_gateway`, `parallel_event_start_gateway`), `data_object`, `data_store`, `message`,
    `text_annotation`, `group`, `pool` or `lane`. It is `unknown` for a shape whose category and Shape Data fit no one figure.
  * `name` is the text the shape shows, else its name in the Shape Data, at most 255 characters.
  * `pool` is the frame that holds the element, and `null` for the pool drawn without a boundary. `lane` is the nearest lane,
    `scope` the nearest expanded sub-process that holds it, and `attached_to` the activity an event is attached to.
  * `subprocess` is the id of the page the shape leads to ([Sub-process pages](#sub-process-pages)). A shape whose link leads to
    another document or to a page that is not there has `null`, and beside it `subprocess_state`, `document` or `missing`.
  * What is not usual stands beside these. `event_type`, `trigger`, `task_type`, `loop` and `boundary` have the word of the
    Shape Data. The others are `true`: `compensation`, `transaction`, `ad_hoc`, `expanded`, `marker` (an exclusive gateway shows
    its X), `member` (the shape is inside a group) and `odd_words`. The last says that a row holds a word that is none of its
    items, and the first item is told.
* `flows` are the BPMN connectors in the same order, each `{shape, kind, name, from, to, condition}`.
  * `kind` is `sequence_flow`, `message_flow` or `association`, and `direction` is told for an association that has one.
  * `from` and `to` are the elements the ends are glued to. An end glued to a shape that is in no element names that shape, and a
    loose end is `null`. A master of your own holds its glue itself. An end of a flow of an instance counts while it stands on the
    shape that the master glues it to.
  * `name` and `odd_words` are as for an element.
  * `condition` is `None`, `Expression` or `Default` for a sequence flow, and `null` for the others.
* `pools` are the frames with BPMN elements in them, each `{shape, name, lanes}`. A cross-functional flowchart round BPMN elements
  is one.
* `order` lists the events, activities and gateways as the process flows: each branch to its end, and what follows a join after
  all its branches. Each pool has its own order, with what no start event reaches last in it. The elements of a sub-process follow
  the sub-process.
* `plain_lines` counts the connectors that are no BPMN flow.

A page of more than 5,000 BPMN elements or 8,000 BPMN flows is refused in words.

## Whether BPMN allows a flow

`bpmn.may_join` tells whether BPMN allows a flow from the shape `from` to the shape `to`, and why not. It draws nothing and makes
no undo step. A part of a BPMN shape stands for the shape.

* With `kind` it answers for a `sequence` flow or for a `message` flow. An association is never refused, so `kind` does not name it.
* Without `kind` it answers for a flow of the first of these kinds that BPMN allows:
  1. a sequence flow;
  2. a message flow;
  3. an association, for a text annotation and anything, for data and an event, activity or gateway, and for a catching
     Compensation event and an activity for compensation.
* `allowed` is `true` or `false`, and `flow` is `sequence`, `message` or `association`: the kind the answer is about. When none
  of the three is allowed, the answer is the sequence flow's refusal.
* `reason` is a fixed word and `words` is what a person reads. Both are `null` for a flow that is allowed.
* At a shape that is no BPMN element every connector is allowed. `flow` is then `null`.
* An end that is left out is loose. The rules about the other end hold, and those that compare the two ends wait.
* The Connector tool and AutoConnect draw a flow of the kind answered without `kind`.
  A flow that is not allowed they refuse in these words, as do the other
  commands.
* A row that holds a word that is none of its items is held against no shape: no rule that asks for a kind applies to it.

The rules are tried in the order of these tables, and the first that applies is the answer. For a sequence flow:

| `reason` | It is told when | `words` |
|---|---|---|
| `not_a_flow_object` | An end is at data, a message, a note, a group, a pool or a lane. | A sequence flow joins events, activities and gateways only. Use an association for data, a message or a note, and a message flow for a pool. |
| `into_start` | It leads into a start event. One on the edge of an expanded sub-process takes a flow from outside. | No sequence flow leads into a start event. |
| `out_of_end` | It leaves an end event. One on the edge of an expanded sub-process leads outside. | No sequence flow leaves an end event. For a message to another pool, set its result to Message and draw a message flow. |
| `event_subprocess` | An end is at a sub-process whose boundary is Event. | An event sub-process has no sequence flow in or out. Its start event starts it. |
| `compensation_activity` | An end is at an activity for compensation. | A compensation activity is outside the flow. Join it to its compensation event with an association. |
| `into_instantiating` | It leads into an Instantiating Receive task, a Receive task that instantiates, or a gateway that instantiates. | This shape starts the process, so no sequence flow leads into it. |
| `into_attached_event` | It leads into an intermediate event attached to an activity. | No sequence flow leads into an event on an activity's edge. |
| `out_of_attached_compensation` | It leaves a Compensation event attached to an activity. | Only an association leaves a compensation event on an activity's edge. |
| `into_catching_link` | It leads into a catching Link event. | No sequence flow leads into a catching link event. |
| `link_both_ways` | A Link event would have a sequence flow in and one out. | A link event has a sequence flow in or out, not both. |
| `crosses_pool` | The ends are in two pools. | A sequence flow stays inside one pool. Use a message flow between pools. |
| `crosses_subprocess` | The ends are in two scopes: one is inside an expanded sub-process and the other is not. | A sequence flow does not pass the edge of an expanded sub-process. |
| `event_gateway_target` | It leaves an event-based gateway for anything but a Receive task or a catching event with the trigger Message, Timer, Signal, Conditional or Multiple. | An event-based gateway leads to catching events and Receive tasks only. |
| `event_gateway_mix` | The event-based gateway would lead both to a Receive task and to a Message event. | An event-based gateway leads to message events or to Receive tasks, not both. |

For a message flow:

| `reason` | It is told when | `words` |
|---|---|---|
| `not_a_message_end` | An end is at a gateway, data, a message, a note, a group or a lane. | A message flow joins pools, activities and message events only. |
| `message_out_of_start` | It leaves a start event. | No message flow leaves a start event. |
| `message_into_end` | It leads into an end event. | No message flow leads into an end event. |
| `message_direction` | It leaves a catching event or leads into a throwing one. | A catching event receives messages and a throwing event sends them. |
| `event_without_message` | An end is at an event whose trigger or result is none of Message, Multiple and Parallel Multiple. The words say trigger or result, whichever the event has. | Set the event's trigger (or result) to Message first, then draw the message flow. |
| `same_pool` | Both ends are in one pool. | A message flow joins two different pools. Use a sequence flow inside a pool. |

A page too large for `bpmn.graph` is refused here in the same words.

## Process documentation

`process.document` writes the documentation of a drawing's processes as one file, a web page, a PDF or a Word document. The
ending of `path` gives the type: `.html`, `.htm`, `.pdf` or `.docx`, in any letter case. The browser version writes no Word
document ([Word document](#the-word-document)). It reads the drawing and changes nothing in it. It is also
[`diacraft-cli document`](../cli.md#document). `process.document_set` keeps choices in the drawing, and
`process.document_options` answers what the drawing holds.

### What the file holds

The file holds these parts, in this order:

1. The title, the line under it, the author and a table of contents.
2. One chapter for each page: its name, its version and author, its description and its picture.
3. On a page with pools, one section for each pool, then a section "Outside the pools" for the elements of no pool.
4. Each element with its documentation and a table of its kind, its lane, its roles and its other Shape Data rows.
5. For an element with two or more outgoing sequence flows, a table of its branches.
6. After the elements of a page, a table of its messages and a table of its notes.
7. At the end, a table of the resources, each with the activities that name it.

An expanded sub-process is an element, and its own elements follow one level deeper. A branch of the table says the flow's text,
its condition or "Otherwise" for the default flow, and where it goes. Chapters are numbered 1, 1.1, 1.1.1 and so on. A page without
a BPMN element has its name, its picture and one table of the shapes with Shape Data.

A name or a documentation is told although its row is hidden. Any other hidden row is not told. A shape whose layers are all hidden,
and a shape that a print leaves out, is neither told nor drawn. In a web page and in a PDF, a click on a shape of a picture goes
to its section. A PDF links a pool from its name alone, and keeps the links of the 5,000 largest shapes of a picture.

### The Word document

A Word document (`.docx`) tells the same as the web page of the same run, in the same order. Its headings have the outline's
numbers, so the navigation pane of a word processor shows the chapters. The table of contents is a field: the word processor
fills in the page numbers when the field is updated. Each link of a branch goes to the bookmark of its element. A page's picture
is a PNG, white behind the drawing and 2,400 pixels on its longer side. Pictures stand on landscape sheets when `landscape` is
true, and the sheet's size is `paper`. A shape in a picture holds no link. The desktop version and the command line write the
document, and they start no office program.

The browser version writes a process document as a web page or a PDF. There a path that ends in `.docx` is refused with `The
browser version writes a process document as a web page or a PDF. The desktop version writes Word too.`

### The order of the elements

With the order `flow`, the elements follow the flow of the process:

- The order starts at the start events. Each branch is told to its end, and what follows a join comes after all its branches.
- Of several branches, the one that begins with the element added first comes first.
- A flow back to an earlier element is passed over, so a loop is told once.
- What no start event reaches comes last, after what one reaches.
- A sequence flow leads from its begin to its end. An activity leads to each event on its edge. A throwing link event leads to the
  catching link event of the same name.
- Each pool and each scope is ordered by itself. An event on the edge of an expanded sub-process stands beside the sub-process.

The order `name` sorts by name without regard to letter case. The order `drawing` is the order in which the shapes were added.
Data objects and data stores stand after the flow elements.

### The choices

Each choice is a parameter that may be left out. What a call gives comes first, then what the drawing keeps, then the default.
The parameter `saved` false leaves the kept choices aside for one call.

| Choice | Values | Default |
|---|---|---|
| `title` | a text of at most 500 characters | the document's title, else the drawing's name |
| `subtitle` | a text of at most 500 characters; empty leaves the line out | the document's subject |
| `pages` | `all`, or a list of page ids, told in the drawing's page order | every foreground page with a BPMN element, else every foreground page |
| `kinds` | any of `activities`, `gateways`, `events` and `data` | all four |
| `order` | `flow`, `name` or `drawing` | `flow` |
| `landscape` | pictures on landscape sheets | true |
| `annotations` | text annotations told and drawn | true |
| `black_and_white` | pictures in greys | false |
| `unused_resources` | resources that no activity names are told too | true |
| `contents` | the table of contents | true |
| `shape_data` | the other Shape Data rows of each element | true |
| `paper` | `a4` or `letter`, for a PDF or a Word document | `a4` for a drawing in metric units, else `letter` |

A background page is told only when its id is in the list. An id that is no page of the drawing is refused.

### The kept choices and the queries

`process.document_set` takes the same choices and keeps those given in the drawing, so that the next run repeats them. `null`
puts a choice back to its default. It is one undo step, **Process Document Options**, and no step when nothing differs. It
answers `{changed, saved}`. The record is kept in the row `User.DiaCraftProcessDocument` of the drawing's sheet, in at most
64 KiB. Every format DiaCraft saves keeps it. A record that cannot be read counts as none.

`process.document_options` answers `{options, saved, defaults, pages, words, types}`. `options` is what a call without choices
would use, `saved` what the drawing keeps and `defaults` what holds without either. Each of `pages` is `{id, name, bpmn,
elements}`. `elements` is `null` for a page with too many elements to read. `types` lists the types of file the build writes:
`html`, `pdf` and, outside the browser version, `docx`.

### The answer and the limits

`process.document` answers `{path, format, bytes, pages, elements, resources, sheets, links_dropped, documentation_plain, skipped}`.
`format` is `html`, `pdf` or `docx`. Each of `pages` is `{id, name, elements}`. `sheets` is the number of sheets of a PDF and
`null` for a web page and a Word document. `links_dropped` counts the links of a documentation left as plain words. For a PDF it
also counts the links from shapes of the pictures that are left out. `documentation_plain` counts the documentations shown as
typed. `skipped` is what the pictures could not draw.

The file is written whole or not at all. It is never written over the open drawing's own file, and not inside an opened group. It
holds no date and no time, so the same drawing and choices give the same bytes. The command stops with no file left past 256 MiB
or ten minutes.

### The words

The words of the file's own are English. The parameter `words` gives others, an object of texts by key, each of at most 200
characters. An unknown key is refused. A text for a word whose English holds `{}` holds `{}` too. `process.document_options`
answers each key with its English. The keys are:

- Head and tables: `contents`, `author`, `version`, `picture_of`, `outside_pools`, `kind`, `lane`, `responsible`,
  `accountable`, `consulted`, `informed`, `sub_process_page`, `shape_data`.
- Branches, messages, notes and resources: `branch`, `condition`, `goes_to`, `otherwise`, `messages`, `from`, `message`,
  `to`, `notes`, `note`, `about`, `resources`, `name`, `activities`, `role`, `entity`, `shape`.
- Activities: `task`, `service_task`, `send_task`, `receive_task`, `instantiating_receive_task`, `user_task`, `manual_task`,
  `script_task`, `business_rule_task`, `sub_process`, `event_sub_process`, `transaction`, `ad_hoc_sub_process`,
  `call_activity`.
- Marks of an activity: `loop`, `parallel_multi_instance`, `sequential_multi_instance`, `for_compensation`, `ad_hoc`.
- Gateways: `exclusive_gateway`, `event_based_gateway`, `inclusive_gateway`, `parallel_gateway`, `complex_gateway`,
  `exclusive_start_gateway`, `parallel_start_gateway`.
- Events: `start_event`, `start_event_of`, `non_interrupting_start_event`, `non_interrupting_start_event_of`,
  `intermediate_event`, `intermediate_event_of`, `non_interrupting_intermediate_event`,
  `non_interrupting_intermediate_event_of`, `throwing_intermediate_event`, `throwing_intermediate_event_of`, `end_event`,
  `end_event_of`.
- Triggers: `trigger_message`, `trigger_timer`, `trigger_error`, `trigger_escalation`, `trigger_cancel`,
  `trigger_compensation`, `trigger_conditional`, `trigger_link`, `trigger_signal`, `trigger_terminate`, `trigger_multiple`,
  `trigger_parallel_multiple`.
- Other shapes: `data_object`, `data_store`, `text_annotation`, `group`, `pool`.

## Simulation

The `simulation` commands keep what a run of a BPMN process needs: **scenarios**, and in each the values of events, activities,
sequence flows and resources. Three of them use these values: `simulation.check` says whether the process can run,
`simulation.run` runs it, and `simulation.export` runs it and writes the results to a file. The values are BPSim 2.0 data inside the
drawing, saved in `.vsdx`, `.odg` and `.diacraft` files. Each command that writes a value is one undo step, and a call that changes
nothing is none. A check, a run and an export write nothing to the drawing. A cut or copied step keeps its values:
[Simulation values of a copy](clipboard.md#simulation-values-of-a-copy).

A person does the same in the [simulation view](window.md#simulation) of the window, which shows the results in tables below the
drawing. The help topic "Simulate a process" (`help/topics/shapes/process-simulation.md`) takes a person through the example below.

### An example from an empty process to its costs

The template Purchase Request has a finished process and no values. Each line is one call. `START`, `NO` and the other words in
capitals stand for the ids of the shapes: the event Item needed, the flow No out of Approved?, and the tasks.

```text
file.new                {"template": "bpmn_purchase_request"}
simulation.scenario_add {"name": "One clerk"}
simulation.set          {"ids": [START], "arrivals": 100, "interval": 30}
simulation.set          {"ids": [NO], "probability": 0.2}
simulation.set          {"ids": [FILL_IN, PLACE, PAY], "time": 10}
simulation.set          {"ids": [REVIEW, CHECK], "time": 5}
simulation.set          {"ids": [CHOOSE], "time": 30}
bpmn.resource_add       {"name": "Clerk"}
simulation.set          {"ids": [CHOOSE, PLACE], "needs": {"all": [{"resource": 1}]}}
simulation.set          {"resource": 1, "quantity": 1, "unit_cost": 0.5}
simulation.check        {"level": 3}
simulation.run          {"level": 3}
```

1. Before the first `simulation.set`, `simulation.check` answers `can_run: false` and "No token arrives. Give a start event its
   arrivals." At level 1 a run needs the arrivals alone. The shares, times and resources that are missing have defaults.
2. The run answers a `length` of 3280 min and a row for Clerk with a `Utilization` of 0.976 and a `Total cost` of 1600.
3. `simulation.scenario_add {"name": "Two clerks", "copy_of": "S1"}` answers the id `S2`. After
   `simulation.set {"scenario": "S2", "resource": 1, "quantity": 2}`,
   a run of `S2` at level 3 answers a `length` of 3040 min.

### Which element takes which value

| Value | Who takes it | Level |
| --- | --- | --- |
| `arrivals` | a start event, and an activity with no incoming sequence flow | 1 |
| `probability` | a sequence flow, and an intermediate event attached to an activity | 1 |
| `interval` | a start event, an activity with no incoming sequence flow, and an intermediate event that catches | 2 |
| `time` | an activity without content | 2 |
| `cost` | an activity, and a resource | 3 |
| `needs` | an activity without content | 3 |
| `quantity`, `unit_cost` | a resource | 3 |

A sub-process has content when a flow object stands in it or on the page it leads to. A call activity has none. A value that an element
does not take is not given: it stays in the drawing, and `unread` names it. Change Shape drops the values that the shape's kind does not
take after it.

### How a value is given

* A time is a number in the scenario's time unit (`min` unless the scenario has another), `{"constant": 10, "unit": "min"}`, or a distribution such as
  `{"distribution": "normal", "mean": 10, "standard_deviation": 2, "unit": "min"}`. The units are `year`, `day`, `hour`, `min`, `s` and
  `ms`. A `user` distribution has `points` of `{probability, value}`, and `discrete`.
* `needs` is `{"all": [{"resource": 1, "quantity": 2}]}` or `{"any": [...]}`, and `quantity` is 1 when it is left out. `{"all": []}` says
  that nothing is needed.
* A resource is named by its number in the drawing's list of resources.
* `null` takes the scenario's own value out.

A call with a fault changes nothing and names the first one, such as "An end event takes no processing time." or "The drawing has no
resource 9."

### Where a value comes from

`simulation.values` names in `takes` the values that each element takes, in the order of the table above, and says with each
value `from`, the first of these that has one:

1. `scenario`: the scenario states it.
2. `inherited`: a scenario that it takes values from states it.
3. `shape`: a Shape Data row of the shape holds it: Processing Time (`BpmnProcessingTime`), Fixed Cost (`BpmnFixedCost`) or
   Probability (%) (`BpmnProbability`). For `needs` it is one of each resource that Responsible names.
4. `default`: nothing says it. A sequence flow without a probability has none in the answer.

A plain number in a Processing Time row is in the scenario's time unit, and one with a unit keeps it. A row that holds words, an error
or a number out of bounds counts as empty, and `unread` says why. With `level`, each answer also lists in `missing` the values of that
level and below that come from a default alone. A value that means something when it is absent is not listed, such as the interval of
a start event whose arrivals are given.

`simulation.rows_add` gives each activity the rows Processing Time and Fixed Cost, and each sequence flow Probability (%), empty, after
its last row. A shape that has a row keeps it. It counts in `skipped` the shapes of other kinds and those whose Shape Data is protected.

### Checking a process

`simulation.check` answers `{scenario, page, level, can_run, findings, notes, diagram_issues}`. All it takes is optional:

* `scenario` is the id of a scenario. Without it the first one that holds no results is taken. A drawing without a scenario is checked
  with what its Shape Data rows and the defaults say.
* `page` is the page the process starts from. Without it the first page with a start event is taken.
* `level` is 1 (arrivals and probabilities), 2 (times too) or 3 (resources and costs too). Without it the level of the scenario is taken,
  and 1 without a scenario. A value that only a higher level reads is not looked at.

A **finding** is `{weight, kind, page, id, resource, words}`. `page` and `id` name the shape it is about, `resource` the resource, and all
three are null for the whole process. `words` is the sentence a person reads, and `kind` is a fixed word for a program.

| `weight` | Meaning |
| --- | --- |
| `stops` | There is no run. `can_run` is false when a finding has this weight. |
| `missing` | A value is missing, and the run takes its default: no time, no resources. |
| `warns` | The process runs, but hardly as it is meant: a step that no token reaches, or a need that is never met. |

A **note** is `{kind, page, id, resource, words}` and says what is drawn or given and has no part in the run. The kind `flow_left_out` is
a flow with a loose end, or a sequence flow that leaves its process or sub-process. The kind `not_read` is a value that a run cannot
read, with BPSim's name of it in `parameter`.

`diagram_issues` is the number of open issues of the last Check Diagram, and null for a drawing that was never checked. They stop no run.

### Running a process

`simulation.run` takes the same three values. It checks the process, runs it to its end within the one call, and answers `{scenario, page,
level, ended, length, created, completed, events, notes, tables}`. A finding that stops the run is a refusal in the words of the first
three.

| Answer | Meaning |
| --- | --- |
| `ended` | How the run ended, as the next table says. |
| `length` | `{value, unit}`: the time on the clock of the run at its end. |
| `created`, `completed` | The tokens that came into the processes, and those whose work was done. A token is one case, such as one order. |
| `events` | How many happenings the run worked through. |
| `notes` | The notes of the check, then those of the run. They tell of tokens that wait for ever at a join, for a message or for a resource, of more tokens at the end than came in, and of tokens still inside. |
| `tables` | A list of `{name, columns, rows}`. Each row is a list of values in the order of the columns. `tables: false` leaves them out. |

A run ends at the first of these:

| `ended` | When |
| --- | --- |
| `done` | Nothing is left that can happen. Tokens that wait for ever do not keep a run going. |
| `duration` | The duration of the scenario is over. Work that ends at that moment counts, and a token does not come in at that moment. |
| `stopped` | The number of events given as `events` is reached. |
| `limit_tokens`, `limit_events`, `limit_time` | The run made 1,000,000 tokens, worked through 20,000,000 events or reached 36,500 days. |

There are up to four tables. Times are in the scenario's time unit, a utilization is a share from 0 to 1, and a cell with nothing to tell
is null.

| Table | A row for |
| --- | --- |
| `Processes` | each pool with a step in it, and one for all that stands in no pool, which has the name of the page |
| `Elements` | each event, activity and gateway: its tokens, from level 2 its times, and from level 3 its waiting for resources and its fixed cost. The last two columns, `page` and `id`, say where it is drawn |
| `Resources` | each resource at level 3: its use and its costs, and a last row `Total` |
| `Run` | the level, the end, the length, the seed, the time unit and each note of the run |

The same drawing, scenario and seed give the same answer, to the last digit. A call cannot be stopped from outside, and a run near the
limits can take many seconds: give `events` to bound it. From the command line, [`diacraft-cli simulate`](../cli.md#simulate) runs a
drawing's process, and prints a table or writes the file.

### What a run takes of the drawing

* **A sub-process** with steps in it, or on the page it leads to, is run through. A page that two sub-processes lead to runs once for each
  use, and its steps then have a row for each. Pages that lead to each other in a ring are refused by their names. A sub-process without
  steps is one piece of work, and so is a call activity, whatever it leads to.
* **An event on the edge** of an activity waits while the activity works. It happens after its `interval`, by its `probability`, or when
  its message or signal comes.
* **A signal and a link** go by the name of their events. Two events of one name belong together, and one without a name belongs to none.
* **A message flow** between two steps carries a message. One at the edge of a pool carries none.
* **Not taken at all:** data, notes, groups, associations, and the activities that take work back (compensation).
* **Not simulated:** events with several triggers, complex gateways, event-based gateways that start a process, activities with several
  instances, transactions, ad hoc sub-processes, event sub-processes and conversations. Each stops the run, and a finding names it. So
  does a step right after an event-based gateway that is no message, signal, timer or condition event and no receive task.
* **Without effect:** a loop marker, for which a finding warns, calendars, priorities and the start date of a scenario. One call makes one
  run, whatever `replications` says.

### Exporting the results

`simulation.export` runs the process as `simulation.run` does, with the same `scenario`, `page`, `level` and `events`, and writes the
results to a file. The numbers are those of `simulation.run`, and `events` makes again a run that a person stopped. A drawing keeps no
results, so this file is how they leave DiaCraft. The command changes nothing in the drawing, makes no undo step, and cannot run inside a
batch.

| Parameter | Meaning |
| --- | --- |
| `path` | The file to write. It ends in `.xlsx`, `.csv` or `.tsv`, or in `.txt` with `format` `csv` or `tsv`. Any other end is refused. |
| `format` | `xlsx`, `csv` or `tsv`, for a `.txt` file. With another end it may only repeat what the end says. |
| `table` | `.csv` and `.tsv` hold one table: `processes`, `elements` (the default), `resources` or `run`. A workbook has every table and takes no `table`. |

It answers `{path, format, tables, bytes, ended, notes}`, where `tables` is a list of `{name, rows}` of the tables in the file. The notes
are those of `simulation.run`, and then those of texts that were cut at 32,767 characters or got a quote before them.

The file is written whole or not at all, and never over the drawing's own file. It takes at most 64 MiB. A call that fails writes
nothing and says why, such as an end of the path that does not fit, or a table that the run has not: the resources have one at
level 3 alone. The same drawing and parameters give the same bytes.

**A workbook** (`.xlsx`) has a sheet for each table: `Processes`, `Elements`, `Resources` and `Run`. A table with no row has no sheet. The
first row holds the headings. It stays in view and has a filter.

* A time is a number in the scenario's time unit, named in the heading, such as `Average time (min)`. In the sheet `Run` the unit stands
  beside the item, as in `Length (min)`.
* A count is a whole number.
* A share is shown as a percentage with one decimal. The cell holds the exact share from 0 to 1.
* An amount of money is shown with two decimals and its currency is in the heading, such as `Total cost (USD)`.
* A cell with nothing to tell is empty.

**CSV and TSV** are UTF-8 with a byte order mark, comma or tab, lines ending in CR LF, as the [shape reports](file.md#shape-reports) are
written. Numbers have a decimal point. Times are in the scenario's time unit and amounts of money in its currency, named in the headings.
A share is a number from 0 to 1, and its heading ends in `(share)`. A text that a spreadsheet would run as a formula gets a quote before
it.

### Limits of a simulation

* One run takes at most 5,000 elements, 8,000 sequence flows and 8,000 message flows, counted once for each use of a page, in at most 256
  processes and 32 sub-processes inside each other. It takes at most 256 resources and 20,000 needs. A process past a limit is refused
  in words.
* `ids` holds 1 to 4,096 shapes of one page. `simulation.values` answers at most 4,096 elements, and `more` says that there are others.
* A drawing holds at most 64 scenarios. Data past a limit of the read is kept as it is: `simulation.scenarios` says so in `unreadable`,
  and the commands that write refuse.
* A time is at most 36,500 days, `arrivals` at most 1,000,000,000, a `quantity` at most 1,000,000 and a cost at most
  1,000,000,000,000,000. An activity has at most 32 needs, and a `user` distribution at most 1,000 points.

## Diagram validation

Process, Diagram Validation checks a drawing against **rule sets** it holds, and lists what breaks them as **issues**.

* A rule set is a list of rules.
* A rule names the things it looks at: its **target**, which is the top-level shapes of every foreground page, every foreground
  page, or the document.
* It says when it applies (its **filter**), and what must be true of a target (its **test**), as two expressions of DiaCraft's
  formula language. A target that fails the test raises an issue.
* DiaCraft ships four rule sets, and runs the rules of a file when it can.
* The reference application was never taken apart, so how a check works is DiaCraft's own.

Every command that writes is one undo step, and one that is refused changes nothing. The window has five commands of its own
(`window.checkDiagram`, `window.showIssue`, `window.ignoreIssue`, `window.showIgnoredIssues`, `window.importRules`), and the pane is
`window.pane {pane: issues}`.

### A check

A check reads the drawing and works on a copy of its validation. The command puts the result in the model in one
undo step.

* **Which rules run.** Every rule of every active rule set runs whose expressions are not both empty, and use only functions the
  evaluator has or functions that only act. Functions that only act answer TRUE and do nothing, as `DOCMD` does. A rule
  of a file that uses any other function is **kept and not run**, with its issues as they are, and `process.rule_sets` says why. One
  rule of a file's own `BPMN 2.0` set is run by DiaCraft's expressions instead.
* **Which targets.** A shape target is a top-level shape of a foreground page that is neither a guide nor a deleted-member marker.
  A background page and the masters are looked at by no rule. A shape on a locked or hidden layer is checked. A group answers for
  itself.
* **What a target does.** The filter is worked out in the target's own sheet. Only TRUE (or a number that is not 0) makes the rule
  apply. A filter that cannot be worked out says the rule does not apply, and an empty filter says nothing against the target.
* The test is worked out next. FALSE (or 0) raises an issue, and so does a test that cannot be worked out. An empty test raises
  none.
* **Cost.** Each rule has one evaluation with its own step budget. So a rule that loops stops at its budget (counted as failed for
  a test, and as not applying for a filter), and says so in `notes`.
* The check as a whole stops at 10,000 issues, at 400,000 targets (a rule counts one target at least), and when it has spent five
  times one evaluation's work, giving each rule what is left. It says so.
* A page's overlapping shapes are measured once in a check, however many rule sets serve the rule.
* The rules of the DiaCraft BPMN Rule Set that compare things with each other count as targets only what they compare. Each page is
  read as a process once in a check, for all of them. The work of a read (its shapes, connections, ties and texts) is taken from what
  the check has left before the read goes on, so a check with too little left stops and says so.
* A page with more than 5,000 BPMN elements or 8,000 flows is not read as a process. The rules that need it are not run on that page,
  `notes` says which and why, and the check goes on with the other rules and pages.
* An issue raised takes the next number no issue has, and a check with no number left raises no more.
* **What it keeps.** An issue raised again for the same rule, page and shape keeps its number, its Ignored and what the file kept on
  it. An issue of a rule that ran and does not raise it again is gone. The issues of a rule that was not run, of a set that is not
  active, and of a rule the drawing does not hold any more stay.
* **A target that a rule did not come to** keeps its issues too. A rule does not come to it when:
  * the check raised all the issues it raises;
  * the rule ran out of work;
  * a page has more shapes, or pairs of shapes, than are measured;
  * the page could not be read as a process.

### The functions of a rule

Twelve functions are the vocabulary of the rules of a file and of the rule sets DiaCraft ships: `ROLE`, `ONLAYER`,
`GLUEDSHAPES`, `CONNECTEDSHAPES`, `CONTAINERMEMBERS`, `LISTMEMBERS`, `CALLOUTS`, `PARENTCONTAINERS`, `ONBOUNDARYOF`,
`SHAPESONPAGE`, `AGGCOUNT` and `FILTERSET`.

* They work **only in a check**. In a cell's formula, the formula bar and the oracle each is an unknown function, so a saved value
  stands.
* A function that answers a collection answers a **set** of shapes, which only `AGGCOUNT`, `FILTERSET` and the other set functions
  take. A set never reaches a cell or a file.
* In a check, `SHAPETEXT` reads a field as the shape shows it. In a cell, a text with a field is not worked out, and the saved
  value stands.
* `ROLE()` is 0 for an element, 1 a connector, 2 a container or list, and 4 a callout.
* `GLUEDSHAPES` and `CONNECTEDSHAPES` read the page's `Connect` records, indexed once for a page and charged by their count.
* `GLUEDSHAPES(3)` to `GLUEDSHAPES(5)` answer a connector's ends: both, the shape at its begin and the shape at its end. For any
  other shape they answer the shapes that are glued to it or it to them by a pin or a control handle, with no connector between:
  both ways, those glued to it, and those it is glued to. A glue that only the pin's formula holds counts, and a guide does not.
* `GLUEDSHAPES(0)` of a shape whose pin is on a connector's own point holds that connector too. `GLUEDSHAPES(1)` and
  `GLUEDSHAPES(2)` do not, because neither end of the connector is glued to the shape.
* The container, list, callout and on-boundary functions follow the shape's `Relationships` ties (codes 1 to 10).
* `PARENTCONTAINERS()` answers what holds the shape and what holds that in turn, each once: a container (code 4), a list (code 5)
  and a container on whose edge it sits (codes 7 to 10). So a shape in a lane of a pool has the lane, the list of lanes, its phase,
  the list of phases and the pool's frame.
* `SHAPESONPAGE()` answers the top-level shapes of the page it is asked of. Asked of a shape it answers no shape, and no error. So a
  rule for shapes names the page: `ThePage!SHAPESONPAGE()`.
* `FILTERSET(set, "expression")` works the expression out in each shape's own sheet, within the rule's budget.
* **An expression that names a Shape Data row the shape lacks is not true**, wherever the row stands in it: `IF`, `AND` or `OR`
  before the row does not help. A filter then says the rule does not apply, a test raises its issue, and `FILTERSET` leaves the shape
  out. The text inside a `FILTERSET` is an expression of its own. So a rule that asks shapes with different rows asks each kind in a
  `FILTERSET` of its own, and joins the counts with `OR`.
* That is so of a row the expression names with no sheet before it. A missing row of another sheet or of another section gives an
  error only where the expression reaches it.

### The rule sets DiaCraft ships

**The Flowchart Rule Set** has the 11 rules of the reference application's set by name and category:
`UngluedConnector`, `StartWithoutTerminator`, `EndWithoutTerminator`, `NoStartTerminator`, `NoEndTerminator`,
`UnconnectedShape`, `TerminatorInMiddle`, `TooFewOutConns`, `NonFlowchartShape`, `NoShapeText` and `OutsideCFF`. Their
descriptions and expressions are DiaCraft's own, written from the words of the specification.

The set has the universal name `Flowchart` and no name of its own, as the reference application's set has none.
`process.rule_sets`, `process.import_rules` and Rules to Check list it as Flowchart. Import Rules From calls it Flowchart Rule Set.

* A *flowchart shape* is one on the layer `Flowchart`, or with the category `Flowchart`. A connector there is one too.
* A start or end shape has the category `Start/End`, or a universal master name that begins `Start/End` or `Terminator`.
* A decision shape has the category `Decision`, or a universal master name that begins `Decision`. The rules about start, end and
  decision shapes ask every such shape, on the layer or not.
* The names are compared with `STRSAME`, with the case kept. The language's `=` turns two texts into numbers first, so any two
  texts with no digits are equal.
* The Basic Flowchart and Cross-Functional Flowchart templates hold it, active.

**The DiaCraft Rule Set** has two rules: `LooseConnector` (a connector not glued at both ends) and `OverlappingShapes`, which code
serves.

* A drawing with no active rule set is given the DiaCraft Rule Set by Check Diagram.
* The rule that flags a shape with no alt text is not here: Check Accessibility is the check for it.

**The BPMN 2.0 Rule Set** has the 76 rules of the reference application's set by name, category, target and place. The place of a rule is its `ID`, which an import keeps. The descriptions and expressions are DiaCraft's own, written from the words of the specification.

The set has the universal name `BPMN 2.0` and no name of its own. `process.rule_sets`, `process.import_rules` and Rules to Check list it as BPMN 2.0. Import Rules From calls it BPMN 2.0 Rule Set.

* A drawing made from the BPMN Diagram template or from a finished BPMN process holds it, active, with the DiaCraft BPMN Rule Set after it. `process.import_rules {from: bpmn}` puts it in any drawing. A BPMN drawing that holds neither set is opened as it is.
* The rules are about events, activities, gateways, sequence flows, message flows, associations, messages, data and sub-processes: whether each has the flows it needs, and whether each flow joins what it may join.
* **How a kind is read.** A rule reads the kind of a shape from its Shape Data rows, such as `BpmnEventType`, `BpmnGatewayType`, `BpmnTaskType` and `BpmnConnectingObjectType`. The case of the letters does not count, and the ticks of the shape's menu are not read. A shape without the row is no target of the rule.
* **Results that look odd are meant.** They are the reference application's. The rules that ask how deep a shape stands pass a shape in four or more expanded sub-processes, each in the next. The rules about a missing start or end event read the top level of the whole page and not of each pool, so a page with a start event in one pool and an end event in another passes.
* **A file's own set `BPMN 2.0`** is run by the file's expressions, but for the rule `FlowToFromMessages`. Its test calls a function that no public page documents, so a check works out DiaCraft's own expressions for it. The drawing keeps the file's text.
* A flow with a loose end or with both ends on one shape, and a flow of the wrong kind between two pools or inside one pool, have a fix button ([the issues' account](#the-issues-account)).

**The DiaCraft BPMN Rule Set** (`DiaCraftBPMN`) holds DiaCraft's own checks of a BPMN drawing, beyond the rules of BPMN 2.0. A drawing made from the BPMN Diagram template or from a finished BPMN process holds it, active, and `process.import_rules {from: diacraft_bpmn}` puts it in any drawing. Each rule has a fixed `ID`, which an import keeps. Doubled things, a link event with no name and a sub-process with no page have a fix button ([the issues' account](#the-issues-account)).

Eight of the 22 rules are expressions. Code serves the two checks of sub-process pages and the twelve rules that compare the things of a drawing with each other. Those fourteen have empty expressions, so a program that does not know them works nothing out for them.

Two names are the same when they differ only in blanks at either end and in letter case, as two page names do. `Straße` and `STRASSE` are two names. A field counts by the words it shows, and a thing that shows no text has no name here. Each thing that shares its name raises an issue: three lanes of one name raise three. A shape in a group is compared with nothing.

A process here is what one sub-process holds directly, or one pool outside its sub-processes, or the page outside its pools and sub-processes. An event on the edge of an expanded sub-process belongs to that sub-process.

Pages (category Diagram), whose issues are on the page:

* `PageWithoutName`, "This page has no name.": a foreground page whose name is empty or blank, as a file can hold it.
* `DuplicatePageName`, "Another page has this page's name.": a foreground page. The other page may be a background page.

Names:

* `DuplicateLaneName`, "Another lane of this pool has the same name.": also two lanes that keep the label a lane is made with.
* `DuplicatePhaseName`, "Another phase of this pool has the same name."
* `DuplicatePoolName`, "Another pool of this drawing has the same name.": over all foreground pages. A cross-functional flowchart around BPMN elements counts as a pool.
* `DuplicateElementName`, "Another element of this process has the same name.": activities, events and gateways. A link event is left out, because it shares its name with its partner.

Flows:

* `DuplicateFlow`, "Another flow of this kind joins the same two shapes.": two sequence flows, two message flows or two associations from the same shape to the same shape. Plain, default and conditional sequence flows count together. A flow back is another flow, and a flow with a loose end raises nothing here.

Start events:

* `SeveralNoneStartEvents`, "This process has more than one start event with no trigger.": each start event with no trigger, when its process has two or more.

Attached events:

* `BoundaryEventNotAllowed`, "This kind of event cannot be attached to this activity.": a start or end event attached to a task or a collapsed activity. Also an event that does not interrupt, unless its trigger is Message, Timer, Escalation, Conditional, Signal, Multiple or Parallel Multiple, and an interrupting event with the trigger Terminate. The rules of BPMN 2.0 raise the other events that may not be attached (`CancelOutsideOfTransaction`, `LinkOrNoneOnBoundary` and `IntermediateThrowingOnBoundary`), and this one does not repeat them. An event that is glued to a task and stands on the edge of a sub-process is attached to the task.

Compensation:

* `CompensationWithoutAssociation`, "This compensation event is not linked to a compensation activity.": a catching compensation event attached to an activity, with no association to an activity for compensation (`BpmnIsForCompensation`) in the event's own process. An activity in another pool, outside the event's pool or in another sub-process does not count. An event that is attached to nothing is not asked.
* `CompensationStartOutsideEventSubProcess`, "This compensation start event is not in an event sub-process.": a compensation start event that does not start an event sub-process: the expanded sub-process that holds it directly lacks the `BpmnBoundaryType` `Event`, or none holds it.

Link events:

* `LinkEventWithoutName`, "This link event has no name.": a catching or throwing link event that shows no text.
* `LinkCatchWithIncomingFlow`, "A sequence flow leads into this catching link event."
* `LinkThrowWithOutgoingFlow`, "A sequence flow leaves this throwing link event."
* `DuplicateLinkCatch`, "Another catching link event of this process has the same name.": several throwing link events of one name are no issue.
* `LinkCatchWithoutThrow`, "No throwing link event of this process has this event's name."
* `LinkThrowWithoutCatch`, "No catching link event of this process has this event's name.": a partner in another pool or another sub-process does not count, for this rule and the one before it. An event with no name is raised by `LinkEventWithoutName` alone.

Event sub-processes:

* `ExpandedEventSubProcessFlow`, "A sequence flow touches this event sub-process.": an expanded sub-process with the `BpmnBoundaryType` `Event` that a sequence flow is glued to, by either end.

Gateways:

* `MixedGateway`, "This gateway both merges and splits the flow.": a gateway with more than one sequence flow in and more than one out.
* `EventGatewayTarget`, "This flow from an event-based gateway leads to an element that cannot wait for an event.": a sequence flow out of an event-based gateway that ends at a throwing event. From a gateway that starts a process, it also raises a flow that ends at anything but a receive task or a catching event with the trigger Message, Timer, Signal, Conditional or Multiple. A flow with a loose end raises nothing here.

Sub-process pages (category Sub-Process):

* `SubProcessWithoutPage`, "This sub-process leads to no page.": a shape on the page itself whose `BpmnActivityType` is `Sub-Process` and whose `BpmnIsCollapsed` is true, a Call Activity too, with no sub-process page and no link to another document ([Sub-process pages](#sub-process-pages)). A link to a page that is not there does not count.
* `ElementNotAllowedHere`, "This element cannot stand here.": the frame of a pool on a page that at least one embedded activity leads to. An activity is embedded unless its `BpmnBoundaryType` is `Call`, so a page that only call activities lead to may hold pools.

A drawing with an active rule set is not given the DiaCraft Rule Set. So a drawing from a BPMN template is checked for overlapping shapes, and for loose connectors that are no BPMN flow, only when that set is imported too. `NoTargetOrSource` and `NoTargetOrSourceAssociation` of the BPMN 2.0 Rule Set find a loose flow and a loose association.

### Overlapping shapes

Two shapes overlap when both are top-level, two-dimensional and on the same foreground page, and the areas
the page shows of them share more than 0.01 square inches.

* The area of a shape is its own closed outlines and those of its members at every depth, as one area. So a group whose figure is
  in its parts, as a BPMN task or event is, is measured by its parts. A member counts for nothing when it is deleted or a guide,
  when the layers it is on are all hidden, or when it shows no outline. A group with `DisplayMode` 0 does not draw its own figure,
  which then counts for nothing.
* An outline is read as the shape operations read it: its shown `Geometry` through its pose and the poses of its groups, so a
  turned or flipped shape is measured where it lies. The shared area is the path library's.
* Open paths, connectors, guides, deleted-member markers and shapes that show nothing on a shown layer take no part. Nor does a
  BPMN Group, an outline drawn round or across other elements on purpose.
* Two members of one group never overlap each other.
* A container or list never overlaps a shape it holds or has as a member, nor a callout its target.
* An event never overlaps the activity it is attached to, by its pin or by its text handle. Nor does a shape
  overlap the one that its pin is glued to, at a connection point. The tie that the drawing holds says so, not the place: an event
  that lies on the edge of a task with no tie overlaps it.
* **The parts of one cross-functional flowchart or pool never overlap each other**: its lanes lie under its phases. Nor does a part
  overlap a shape that stands in one of its lanes or phases. The parts of two flowcharts that lie over each other do overlap.
* The boxes are sorted and swept, so two shapes whose boxes share less than the least are never measured, and the area of a group
  is made only when its box meets another. A page that needs more than 200,000 measured pairs, or holds more than 500,000 shapes
  and members, is cut, and the check says so.
* Each shape of an overlapping pair raises an issue, and the fix of an issue is Select Both.

### The validation in files

The validation is part of the drawing.

* A `.vsdx` file's validation part is read into it and written back. It is written byte for byte while the model is as it was
  read, and as a rewritten part (or an added one, with its relationship and content type) once it is not.
* A rewritten part leaves out what is a default, as the reference application does. It leaves out an empty `Name`, `Enabled`
  for a set that is on, `Hidden` for a set that is not hidden, a `RuleTarget` of 0 and an `Ignored` that is off.
* A written `ValidationProperties` element always says `ShowIgnored`, 0 when ignored issues do not show, and gives
  `LastValidated` with no zone. With no `ShowIgnored` the reference application sets the whole part aside, rules and issues. With
  a `Z` after the time it says that the drawing was never checked.
* A part that was read with no `ShowIgnored`, or with a time that ends in `Z`, is written again at the next save, also when no
  rule changed. A file with no `ValidationProperties` element stays without one until a check or Show Ignored Issues adds it.
* A set is active unless its `Enabled` says 0. A set with no `Enabled` is active.
* A check writes `LastValidated` as the UTC time to the second, with no zone: `2031-03-07T20:05:09`. A time in a file is shown as
  it was written; one with no zone is UTC.
* `.diacraft` holds it in the `validation` element (`diacraft-format.md`, 3.10).
* An `.odg` holds it in the `validation` item of DiaCraft's document file.
* **Everything a file holds survives**: every rule set with its rules, expressions and flags, every issue, and what a rule set, a
  rule or an issue holds beside the fields the model has. An attribute or element it does not know is kept on the record it was on.
* **A part the model cannot hold exactly stays held as the bytes it is**, with a warning on open. That is:
  * a root that is not `Validation`;
  * a number or flag that is not one, or a number used twice;
  * an `IssueTarget`, `RuleInfo`, `RuleFilter` or `RuleTest` with an attribute or element the model has no field for;
  * a part over the size of a small part;
  * a count past the model's caps: 1,000 rule sets, 20,000 rules, 100,000 issues, and 64 KiB for an expression.
* Such a drawing has no rule set in the model, so Check Diagram gives it the DiaCraft Rule Set. A save writes that set as a part of
  its own beside the held bytes, which stay.
* **The drawing knows it holds such rules** while the bytes are there. Each check says so in its first note: "This drawing has
  rules that DiaCraft cannot read. They stay in the file, and this check did not use them." `process.rule_sets` and
  `process.issues` answer `unread_rules: true`. The window shows the same sentence. Import Rules From refuses such a drawing, and lists no row for it among the open ones.
* The check's own limit of 10,000 issues is separate from these caps.

### The Issues pane

The **Issues** pane (`window.pane {pane: issues}`) is a table of the issues `process.issues` lists, with the
columns Rule and Category. While ignored issues are shown it has Ignored too, and an ignored row is shaded, its words dimmer.

* A status line says when the drawing was last checked, as the local date and time in the short form of the system's region, and
  how many issues are listed and ignored. A time with no zone is read as UTC. While the drawing holds rules that DiaCraft cannot
  read, the line says so too.
* **A click on a row** goes to the issue's page and selects its shape (`window.showIssue {issue}`). An issue of a page selects
  none. An issue whose shape or page the drawing does not have selects none. The row of a deleted shape stays as it was, with
  its fix button greyed. The row of a deleted page is dimmed with the words `page not found`.
* The row selected shows its one fix button, where the issue has one: **Delete Connector**, **Change to Message Flow**,
  **Change to Sequence Flow**, **Select Both**, **Select All of Them**, **Edit Text** or **Create Its Page**
  ([the issues' account](#the-issues-account)). Each fix that changes the drawing is one undo step, refused in the words of its
  command where a lock stands against it.
* The right-click menu has Ignore This Issue, Ignore Rule, Stop Ignoring This Issue, Stop Ignoring Rule, Show Ignored Issues
  (`window.showIgnoredIssues {on?}`) and Arrange By (the order of the rules, rule, category or page).
* **The pane never checks by itself.** The check is `window.checkDiagram` (Check Diagram, or the button at the top of the pane),
  which runs `process.check_diagram`. It opens the pane when it found an issue. When it found none it shows a box that says "No
  issues were found." with OK, and opens no pane.
* `window.ignoreIssue {rule, on}` ignores or stops ignoring the issue selected in the pane (`rule` true for its rule). It is quiet,
  with the reason, when no issue is selected, or the issue is in the state the choice leads to.
* **Rules to Check** lists the drawing's rule sets that are not hidden, each ticked while it is checked, and a row turns one on or
  off.
* **Import Rules From** lists the four sets DiaCraft ships, then a line, a row for each other open drawing that holds rule sets,
  and **From a Drawing...** (`window.importRules`). A notice says what was imported.
  * **The rows of the drawings** have the names their tabs show, in the order of the row of tabs, at most 50. A drawing whose sets
    are all hidden or whose rules cannot be read has no row, and neither has a stencil.
  * **A press on a drawing's row** runs `process.import_rules {from: drawing:<id>}`. It takes all the sets of that drawing, with the
    changes that are not saved, as one undo step in the drawing in front. The other drawing stays as it is, behind.
  * **From a Drawing...** opens the file chooser and runs `process.import_rules {from: <path>}`. The chosen drawing does not open.
* Ignoring is never stopped by a locked layer, as it changes no shape.

## Re-Layout Page

Design, Layout, **Re-Layout Page** and More Layout Options lay out the shapes of a page or of a selection. Home, Arrange,
Position holds **Auto Space**, **Spacing Options**, **Avoid Page Breaks** and **Move off Page Breaks**, and View, Show holds
**Page Breaks**.

* The reference application publishes no placement algorithm, so every rule of the placement is DiaCraft's own.
* Every command is one undo step but the Page Breaks box, and one that is refused changes nothing.
* Lengths are paper inches, as in the other editing commands. The page's cells hold drawing units.

### The layout's cells

The style is written the way the reference application writes it, in the page's own cells, so it rides in VSDX
and in `.diacraft`.

* `PlaceStyle` holds the style. 1, 2, 4 and 5 are a flowchart top to bottom, left to right, bottom to top and right to left. 3 is
  radial, 6 circular, 7 to 14 the eight compact trees, and 16 to 27 the hierarchies by direction and alignment.
* `AvenueSizeX` and `AvenueSizeY` hold the spacing box's "space between shapes". The dialog's one Spacing field sets both.
* `ResizePage` holds Enlarge page to fit drawing, and `BlockSizeX`, `BlockSizeY`, `PlaceDepth` and `PlaceFlip` hold what the
  dialog's other fields hold.
* The routing style goes where says. A cell that holds what it is given is not written.
* `PlaceDepth`, `PlaceFlip` and `BlockSize` are **kept and not read**: the placement reads the spaces and the style.

### The placement

The placement is DiaCraft's layout library's.

* **A flowchart** is layers along the flow. A shape's layer is the longest path to it from a shape nothing points at. A cycle is
  broken by turning the connectors that point back.
* A connector across layers is a chain of stand-in points, counted before any is made. Sweeps order each layer, keeping the order
  with the fewest crossings. A weighted least-squares pass sets the shapes across so that connectors run straight where they can.
* **A connector across layers takes no room in the layers it skips**. The shapes are set across by the
  connectors between neighbouring layers, so they keep the column, or the row, those give them.
* **Each connector between the same two shapes has a lane of its own** past the layers it skips, whichever way it points. The
  lanes stand side by side, half the space between shapes apart, with room for the label of each. Past 64 connectors of one
  pair, the rest lie on the first. Between two layers that follow each other there is no lane, and such connectors keep one
  route. A part of the diagram is as wide as its lanes, so the parts after it in a row stand that much further on.
* **A hierarchy** is a spanning forest: each shape is reached once, by the first connector that came to it. A parent stands over
  its first, middle or last child (start, center, end). That is left, middle or right for a flow down or up, and top, middle or
  bottom for one across. Each subtree is as wide as its own children need.
* **A compact tree** is an outline, named `run` then `level`. `down_right` is a list read down the page with each level indented
  to the right. The first word is the way the shapes of a parent run, and the second the way each level is set off.
* **Radial** puts a root at the middle, its children on a ring and theirs on the next, each in the arc its subtree needs.
* **Circular** puts every shape on one circle, in the order a walk down the forest meets them.

What every style keeps:

* Shapes keep their sizes, and **no two boxes overlap**.
* The space between shapes is at least `AvenueSizeX` and `AvenueSizeY`, along the flow and across it as the direction says. For a
  flow across the page, the space across is `AvenueSizeY`.
* Separate parts of the diagram are laid out each by itself, and set in rows in the order of their places before the call.
* **The top-left corner of the diagram stays where it was.** An org chart is the exception, and keeps each root position's centre
  instead.
* The graph is the shapes and the connectors **glued at both ends** to two of them. A connector glued to a shape inside a group is
  glued to the group. A flow follows the way the connectors point, from the begin to the end.
* The order the shapes have before the call is the order the layout starts from. So a diagram laid out twice comes out the same,
  and one that is laid out changes little.
* Radial and circular read shapes that stand where the layout set them in their order round the middle, and any others from left to
  right. A radial diagram whose connectors run in a ring has no first shape: each call starts from the first shape that reads on the
  page, so a second call can turn the diagram.

### What a layout moves

The scope is "the selected part of the diagram, or the whole page when nothing is selected".

* A shape of the scope is at the top of the page's list, and is not a guide and not one-dimensional. A group is one shape.
* A shape named that is inside a group is the group's, and is counted in `inside_groups`.
* **A shape on a locked layer is left where it is**, as [the locked-layer rule](page.md) has it for the shapes a layout does not name.
  The call lists them in `locked`, and one named in `ids` is refused by the lock rule every command follows.
* **A shape that moves with another** of the scope is left too: a member of a container and a callout tied to a shape go with it.
  `followers` counts them.
* A data graphic is no shape of the scope either. It follows the shape it shows by its own place formulas (`User.DiaCraftDataHost`,
  [its place](data.md)), so the layout places the shape and the graphic goes along untouched.
* A connector between shapes that move with other shapes is not part of the graph, and is routed again.
* **A connector on a locked layer keeps its glue, its cells and its route**. The layout writes
  none of them, its ends follow their shapes by their formulas, and it still joins its shapes for the placing.
  `locked_connectors` counts them.

**One edit.** The shapes move, and the connectors of the scope are routed again once. A route made by hand
(`ConFixedCode` 3) is made again, as a route made for places that are no more cannot be kept. The cells are written. A page that
grows does so in the same edit: Auto Size, or `ResizePage` ("Enlarge page to fit drawing"), by whole sheets of its paper as Auto
Size grows it.

### The connectors' style

`apply_routing` (**Apply routing style to connectors**) says where the style and the appearance go. The style
is `RouteStyle` or `ShapeRouteStyle` (right angle 1, straight 2). The appearance is `LineRouteExt` or `ConLineRouteExt`
(straight 1, curved 2). Each is the value given, else the page's own.

* **True, the whole page:** the page's `RouteStyle` and `LineRouteExt` take them. `LineRouteExt` is not written for straight where
  the page reads 0. No connector gets cells of its own, and **a connector's own `ShapeRouteStyle` and `ConLineRouteExt` stay as
  they are**: one set to Straight Lines keeps it, and the others follow the page.
* **True, a selection (`ids`):** the connectors of the selection, those named in `ids`, take them in their own `ShapeRouteStyle`
  and `ConLineRouteExt`. The page's `RouteStyle` and `LineRouteExt` are not written, and every other connector keeps its cells.
  A connector between two shapes named that is not named itself is routed again and keeps its style.
* **False, the default:** neither the page's cells nor any connector's are written, and `connector_style` and `appearance` are
  only checked. The connectors are routed again in the style they have.
* **The imports that lay a drawing out** (DOT, GraphML, Mermaid, BPMN) write the page's cells and every connector's. DOT, GraphML and
  Mermaid flowcharts write the flowchart style of their direction (5 down the page, 6 to the right, 12 up, 13 to the left), and BPMN
  models a right angle.

### The connectors' glue

**Re-Layout Page glues no end again**. An end glued to a connection point stays on that point of the
same shape, and one glued to the whole of a shape stays glued to the whole of it. Each connector is then routed again once between
the places its ends have after the shapes move.

* Those are the places the glue gives the ends. A route that went round another shape may have moved an end glued to the whole of a
  shape to another side of it. A layout puts that end back before it routes the connector, so **a second layout of the same kind changes
  nothing**, and is no undo step.
* An end of a file's connector whose shapes the layout does not move stays where the file put it.
* This holds for the gallery and for Configure Layout, and for the DOT, GraphML and BPMN imports that lay a drawing out.
* A route made by hand (`ConFixedCode` 3) is made again, and a connector on a locked layer keeps its route.
* The reference application keeps the glue of each end too.
* **An org chart is the exception.** Its layout owns the connectors, and glues them again at the sides of its flow.

### Limits of a layout

A page is **refused in words** that name the limit and say to select part of the diagram when it has more
than:

* **20000 shapes to lay out**;
* **10000 connectors to route**, the routing of one edit;
* **60000 shapes at its top**, or **100000 glued ends**.

The counts are checked as each shape is found, before a list of them is any longer than the limit.

* A flowchart whose connectors would cross more than 400000 layers between them is refused too. A hierarchy or a radial layout of
  the same drawing is made.
* A layout that would put a shape more than a million drawing units from the page's origin is refused.
* The layout's own work is charged before each pass, at most 200 million steps. A walk of a chain or a ring of a hundred thousand
  shapes uses no stack.
* A page of 2,000 shapes and 1,999 connectors is laid out with a handful of walks of the page, and no search for a shape from its
  top.
* A session's routing past 10,000 connectors in one edit names the connectors it left, as for any other edit.

## Auto Space

### The columns and the rows

The shapes are taken in **columns** and **rows**. A column is the span of a chain of shapes whose own boxes
overlap along x, and a row the same along y. Add to this rule.

* The leftmost column and the topmost row stay. Each next one is moved so that the gap to the one before is the horizontal or the
  vertical space: `horizontal` and `vertical`, else the page's `AvenueSizeX` and `AvenueSizeY`.
* The shapes of a column or a row keep their places in it, which is "keeps their alignment as it is". A shape moves by its own
  column's change along x and its own row's along y.
* With the page's `AvoidPageBreaks` on, a shape that would land across a page break is moved off it, by the shape's own box.
* Connectors glued to the shapes follow and are routed again. Callouts and a container's members go with their shapes, and a
  shape on a locked layer is left.
* A data graphic is no shape of the scope. It follows its shape by its own place formulas, which are left as they are.
* Which gaps close is. That every gap closes holds for a selection of loose shapes only.

### What it spaces

Auto Space spaces the shapes selected. A selection that holds a joined shape spaces its chains instead.
**With nothing selected, it spaces only the shapes that a connector joins to another shape.**

* A shape is joined when it is glued to one end of a connector at the top of the page whose other end is glued to a different
  shape. A shape inside a group is its group.
* A connector with both ends on one shape, one with an end free and one with no end glued join nothing. A page of loose shapes
  does not move.
* **Before 0.2.6, Auto Space with nothing selected spaced every shape of the page.**
* **A call that moves nothing is no undo step.** A page of loose shapes, or shapes spaced already, leave the drawing, the undo
  list and the revision as they were. The reference application adds an undo step even then.

### A data graphic in a shape's extent

**A shape's data graphic counts in its extent.** The box Auto Space measures for a shape is the shape's own box
joined with the box of its data graphic. The graphic is the one at the top of the page whose `User.DiaCraftDataHost` names the
shape, or a shape inside it.

* The gaps go between these joined boxes: from the right or bottom edge of one column or row, graphics counted, to the left or top
  edge of the next, graphics counted.
* Which shapes make a column or a row is read from their own boxes. So a graphic that reaches over the next shape does not join the
  two into one column.
* The graphic is not spaced on its own, and moves with its shape by its own formulas. A shape with no data graphic is measured by
  its own box.
* This holds with nothing selected and for a selection alike.
* Three 1-inch squares centred at 2, 3.5 and 6.5 inches are joined in a chain, each graphic reaching 1.3125 inches past its
  square's right edge. The squares go to 2, 4.6875 and 7.375: 0.375 inch from each graphic's end to the next square.
* **Before 0.2.6 the graphics were not counted.**

### Which gaps close

The groups are the columns and rows, grouped by the shapes' own boxes and taken in order along the axis,
left to right and top to bottom.

* A gap is measured between the boxes joins with the data graphics, as they are before the call. It is below zero
  where they overlap.
* The first group stays in every case. **A group that keeps its gap moves as far as the group before it**, so the shapes after a
  kept gap move along with the shapes before it.
* Each axis has its own spacing: `AvenueSizeX` along x, `AvenueSizeY` along y.

**(i) Nothing selected**, the joined shapes:

* A gap of **at most 4 × the spacing**, the boundary included, closes to the spacing. A gap within 1e-9 drawing units of the
  boundary counts as on it. Smaller gaps and overlaps grow to the spacing, and a wider gap is kept.
* At 0.375 inch the line is 1.5 inches. Three 1-inch squares centred at 2, 3.5 and 6.0 go to 2, 3.375 and 4.75. At 2, 3.5 and 6.5
  (a 2-inch gap) they go to 2, 3.375 and 6.375.
* The line does not grow with the shapes' size.

**(ii) A selection that holds a joined shape:** the scope is **the chains** of its joined shapes. That is every shape joined to them
through connectors, directly or through other shapes, selected or not.

* A group that holds a selected shape closes its gap, however wide. Any other keeps its gap, however narrow, and moves along. With
  the whole chain selected every gap closes.
* Loose shapes selected with the chain are left where they are. A group that holds selected and unselected shapes counts as
  selected.
* Four 1-inch squares in a chain at 2, 3.5, 6.5 and 8 with the middle two selected go to 2, 3.375, 4.75 and 6.25. At 2, 3.5, 5 and
  6.5 with the first and third selected, they go to 2, 3.5, 4.875 and 6.375.

**(iii) A selection that holds no joined shape** is spaced: every gap closes, the leftmost column and the
topmost row staying. The reference application moved nothing for such a selection in a fresh drawing. It kept the rightmost
after Ctrl+A in a drawing whose shapes had once been joined. Both stay recorded differences.

**As written, not measured:**

* A column's gap wider than 4 × the spacing is kept, as along x.
* A chain whose connectors run against its order along the axis is spaced in the order along the axis.
* A branched chain is spaced by its groups in order along each axis.

**Unchanged:** a data graphic counts in its shape's extent, and a call that moves nothing is no undo step
(the reference application adds one even then). **Before 0.2.6**, Auto Space closed every gap, and a selection of
part of a chain spaced only the shapes selected, as a set.

### Spacing Options

The Spacing Options dialog's box **Use same spacing for both** starts ticked when the page's two spaces are
equal, and clear otherwise.

* A page that holds no spacing of its own shows the default of its units: 0.375 in in a US drawing, 7.5 mm in a metric one.
* While it is ticked, the Vertical box shows what Horizontal holds and is greyed, and OK sends one `page.spacing` with both values.
* With it clear, the two boxes are independent.
* Either way OK is one undo step, a refused value changes nothing, and Cancel sends nothing.

## Page breaks

### Where the breaks are

The breaks are where the next sheet of a print of the page begins. They are the tiles the print plan works out
from the page's paper, its way, its margins, its print scale and its centring. So what the window marks is what Print Preview and
Print give.

* Neighbouring sheets share a band as wide as both margins, so a line stands at the start of the later sheet's strip.
* A page that is one sheet has none.
* A page that cannot be printed as it is (no printable area, too many sheets) has none drawn, and `page.breaks` says why.

A shape that a break runs across goes, along that axis, to the side of the break it is nearer, until the
break is 0.05 inch from it.

* It goes only when the shape then lies on one sheet: not across another break, and not past the sheets' outer edges.
* A shape too large for one sheet is left, and counted in `too_large`.
* A shape whose edge only touches a break is not across it.

### The Page Breaks box

The Page Breaks box is a setting of the drawing, **off for a drawing that holds nothing**. Each window shows
its own box, and the drawing keeps the first window's.

* It is **no undo step**, as the other visual aids are. The drawing is unsaved, no revision moves, and undo
  and redo carry the setting across.
* **The box is a fifth flag of the drawing window, `ShowPageBreaks`**, read and written as the grid and the rulers are. The
  window's value is read first, then the extension data's.
* In a drawing that keeps the box in its extension data (below), `page_breaks.set {on: true}` writes `<page_breaks on="1"/>`
  there, as the AutoConnect box does, and off takes it out. The extension data is VSDX's solution part, `.odg`'s DiaCraft document file
  and the model of a `.diacraft` file. A flat `.fodg` keeps it too.

**A drawing from a VSDX file**, and one whose drawing window holds the flag already, keep the box in the window.

* `page_breaks.set` sets the flag where the window holds it. Otherwise it puts the flag in at its place in the windows part's order,
  after `ShowGrid` and before `ShowGuides`. It makes the windows part or its drawing window as a turned grid does.
* It takes the extension data's setting out, so the box has one place and a VSDX file's DiaCraft data holds nothing the format can
  say.
* A file whose box was not turned keeps its windows part byte for byte.

**Every other drawing** keeps the box in the extension data: an unsaved one, an `.odg`, a flat `.fodg`, and a `.diacraft` of no
VSDX file. A flat drawing keeps that data and not a windows part.

* A drawing first saved as VSDX writes `ShowPageBreaks` 1 in the window of the windows part it makes, when the box is on.
* A file saved by an earlier build reads its box from the extension data, and the first turn moves it into the window.

## The layout in the window

* **Design, Layout, Re-Layout Page** opens a gallery of 14 tiles under the headings Flowchart, Hierarchy, Compact Tree, Radial and
  Circular. Each tile is a picture drawn from the engine's own layout of a small sample diagram, so a tile cannot show a placement
  the command does not make.
* The page shows a tile's layout while the pointer rests on it. The Down key moves through the tiles,
  and Enter runs the tile with the focus, which is outlined in the theme's accent. A tile under the pointer keeps its hover ring.
* **More Layout Options...** is the **Configure Layout** dialog: Style, Direction (greyed for radial and circular), Alignment
  (greyed unless a hierarchy), and Spacing. The Spacing box and the two of Spacing Options show and read a length in the page's ruler unit,
  at its drawing scale: 7.5 mm at 1:1 and 375 mm at 1:50. The commands take inches on paper.
* The dialog has the connectors' Style (Right Angle, Straight) and Appearance (Straight, Curved), and the boxes **Apply routing
  style to connectors** and **Enlarge page to fit drawing**.
* **Apply settings to** is Selection (greyed with nothing selected) or Current page. A Preview picture, and OK, Cancel and Apply,
  end the dialog. It works on a draft: nothing is sent until OK or Apply.
* **Home, Arrange, Position** holds **Auto Space**, **Auto Align & Space**, **Spacing Options...**, **Move off Page Breaks**,
  **Avoid Page Breaks** (a check box that shows the page's cell) and the rotations.
* **Spacing Options...** is a dialog of the two spaces and the box **Use same spacing for both**, from the page's own answer.
* **View, Show, Page Breaks** is a check box. With it on, a dashed line in the theme's `page_break` colour crosses the page at each
  break.
* The tiles and the items send the window's commands: `window.relayout {style?, direction?, ...}`, `window.autoSpace`,
  `window.spacingOptions`, `arrange.moveOffPageBreaks`, `arrange.avoidPageBreaks` and `view.pageBreaks`.
* These send the engine's commands for the shapes selected on the page on view, or for the whole page when none is. For Auto
  Space that is the shapes of the page joined by connectors, and for a selection that holds a joined shape, its
  chains.
* **Data, Data Graphics, Auto Space** (`SmartSpace`) runs `window.autoSpace` too, the same command as Home's.

**Files.** The layout is cells and moved pins, so **`.diacraft`**, **VSDX** and **`.odg`** hold it and read it back, from the model
writer and from a save into the file or package. A save into a flat `.fodg` refuses a change of the page's cells in words
(`this file is written in a way that DiaCraft cannot add the change to`), which Save As `.diacraft` gets round.

## Rotate Diagram and Flip Diagram

Home, Arrange, Position, **Rotate Diagram** holds **Rotate Right**, **Rotate Left**, **Flip Vertical** and **Flip Horizontal**.
The four move the shapes that connectors join so that a diagram runs another way. No shape turns, flips or changes size.

A rule marked "seen" is what was read of the reference application, in words and numbers. The others are DiaCraft's own, and may
change when more is read.

### What moves

Seen. Only a shape that a connector joins to another shape moves. A loose shape never moves,
selected or not, and neither does a connector or a line with a free end. With nothing selected (no `ids`), every set of joined
shapes turns.

### A pair keeps its gaps

Seen. Each pair of joined shapes keeps the gaps between their edges: the gap across
the page and the gap up or down it.

* A quarter turn turns the gaps with the diagram. The gap across becomes the gap up or down, and the gap up or down becomes the gap
  across, each on the side the turn puts it.
* The distance between the two middles along each direction is then that gap and half of each shape's size along it.
* Shapes whose edges touch have a gap of 0 there, and keep touching (DiaCraft's own).
* Shapes do not turn. So four quarter turns the same way, or a turn and the opposite one, put every shape back where it was (seen).
  That includes a pair whose shapes are not square and lie apart on both axes.
* Shapes in line stay in line. A flip mirrors each pair, which keeps every distance.
* Along a direction in which the two shapes overlap, the offset between their middles is kept as it is, and turns with the pair
  (seen, one turn).

**The limit of that rule.** An offset across a pair can be longer than half the two shapes' sizes added up along the other
direction. Two 2 by 1 inch shapes 1.5 inches apart across a pair that runs up and down are such a pair. A turn puts those shapes
apart along that direction, and the next turns keep that gap, so four turns put such a pair 1 inch further out.

### The pivot

With nothing selected, each joined set turns about the middle of the box that
holds its shapes, which stays.
That was seen for one set; DiaCraft turns each of several sets about its own middle.

* A set pushed clear of a shape is the exception: the middle of its box moves with the push (seen).
* **With shapes selected**, each selected shape turns about the shape before it, the one its connector begins at. The first shape
  of a chain, which no connector leads into, stays (seen).
* A shape that is not selected and comes after a turned one goes as far as it, without turning (seen).
* **One shape selected** is a selection like any other. When a connector leads into it, it turns about the shape before it, and what
  comes after it goes along without turning (seen).
* When no connector leads into it, it keeps its place and so does what comes after it, and the call is still one undo step. The
  flips mirror one shape about the shape before it in the same way (DiaCraft's own).
* DiaCraft's own: a shape that two connectors lead into goes with the one reached first from the first shapes. A ring starts at its
  first shape in the drawing.

### Clear of other shapes

Seen, with shapes selected and with nothing selected. When a turned part would cover a shape
that stays, the whole part moves on, the way its first turned pair runs after the turn, until their edges are 0.125 inch clear.

* A part is the shapes selected with what goes along with them, or, with nothing selected, each turned joined set.
* The shapes that stay are those the call does not move: loose shapes and shapes on a locked layer.

DiaCraft's own, where nothing was read:

* A set is not pushed off another set that turns in the same call.
* A shape the part already lay on (a frame, a background) does not count.
* A set's first turned pair is the first pair of the walk from its first shape. A chain's first shape is the first one in the
  drawing that no connector leads into.

### What stays, what follows

DiaCraft's own. The shapes are read as a layout reads them. A group is one shape, the
members of a container and the callouts go with the shape they follow, and a guide stays.

* A shape on a locked layer stays, and is listed under `locked`. A connector on one keeps its glue, its cells and its route, and
  `locked_connectors` counts them.
* A call that names no shape, on a page whose every joined shape is on a locked layer, fails. A call that names a shape on one is
  refused, as by every command.
* A move lock is not read, as the other layouts read none.
* The glued connectors stay glued, to the same points, and are routed again.
* No `Angle`, `FlipX`, `FlipY`, `Width` or `Height` of a shape is written (seen).

Undo; seen. Every call is one undo step, even when nothing moves: **Rotate Diagram** for the
two turns and **Flip Diagram** for the two flips. A place past the coordinate limit refuses the whole call.

### The connectors

**No turn and no flip glues an end again**, with or without a selection. Rotate Right and Rotate
Left with nothing selected were seen to keep every glued end. The flips and a selection's turn do the same, DiaCraft's own until
the reference application's case is read.

* An end glued to a connection point stays on the same point of the same shape: the same `Connect` row and the same connection
  point, at the shape's place after the turn. That holds even when the shape faces the other way.
* An end glued to the whole of a shape stays glued to the whole of it. It is placed on the side that faces the other shape, as
  after any move (seen).
* A connector whose two shapes turned about each other, so that the direction from one to the other changed, is routed again from
  where its ends are. A route edited by hand is routed again.
* A connector whose shapes did not turn about each other follows its shapes, as it does after any move.
* Re-Layout Page does the same: it glues no end again. The answer has no `not_reglued`.

**The window.** `arrange.rotate_diagram {how}` sends `shape.rotate_diagram` for the shapes selected, or for the page when none is.
The four rows are live whenever the drawing has shapes, with a selection or without, and the selection stays.

## The Organization Chart

The Organization Chart template, the Organization Chart Shapes, dropping a position on its manager, the layouts of a whole chart,
Arrange Subordinates, Re-Layout and the picture on a position.

* **The specifications give this feature in sentences and not in cells.** They name the controls of the Org Chart tab and say in a
  line what each does. So the stencil, the cells, the layouts and the arrangement choices below are DiaCraft's own.
* Every command is one undo step but `orgchart.change_family` with `layout`, which makes two: "Apply Style", then "Layout". One
  that is refused changes nothing.
* Lengths are paper inches.

### Importing an employee table

`orgchart.import` reads a CSV, TSV or XLSX employee table, and makes positions, Shape Data and glued reporting connectors in one
undo step. Give the same input to the Organization Chart Wizard through `file.new`:

```json
{"template":"organization_chart_wizard","units":"metric","wizard":{"input":{"path":"people.csv","mapping":{"identifier":0,"reports_to":1,"name":2,"title":3,"properties":[0,2,3,4]}}}}
```

* **A file with the headings of an export needs no `mapping`.** The headings `Unique_ID`, `Reports_To` and `Name`, in any
  letter case, are enough. `Unique_ID` is the identifier and `Reports_To` the manager's identifier. `Name` and `Title` are the
  words of the card, and `Master_Shape` is its kind. Every other column is Shape Data, at most 32 ([Exporting the
  people](#exporting-the-people)). The setup of `File > New` proposes the same columns.
* `Master_Shape` makes the card of its number ([Exporting the people](#exporting-the-people) lists them). Any other value, or
  none, leaves the kind to the place in the chart: an Executive with no manager, a Manager with reports and a Position with
  none. `mapping` names the column in `master_shape`.
* The column and table indices start at zero. `choice` selects a worksheet or a named range, the first table by default.
  `headers` defaults to true.
* A .txt file uses commas by default. Give `format` as `tsv` for tab-separated text.
* **The table is read as DiaCraft reads every table.** A text file that has no byte order mark and is not UTF-8 is read as
  Windows-1252. Blank lines are skipped. A short record is filled with blank fields, and a long one is refused with its line
  number.
* In a CSV or TSV file, a cell or heading that is a single quote and then a text a spreadsheet would run loses the quote, which
  `orgchart.export` put there ([Exporting the people](#exporting-the-people)).
* Each position keeps the identifier of its row in `User.DiaCraftOrgIdentifier`, which `orgchart.export` writes again.
* An empty heading is `F<n>`, and a repeated one gets `1`, `2` after it (`Cost1`, `Cost2`).
* In a workbook, a number whose cell style shows a date is a date (1900 or 1904 system), and a formula with no saved result is
  blank.

The reporting lines:

* A single compound column cannot supply the two relationship keys.
* A blank supervisor starts an executive page. A duplicate or empty employee key is an error.
* Missing supervisors and cycles need a decision, and the default rejects the import. With `disconnected` set to `yes`, each missing
  supervisor starts a branch at the employee, and employees in cycles and their descendants are left out.
* On the disconnected prompt, `no` and `cancel` keep the drawing as it is.
* The limits are 64 KiB of mapping parameters, 512 records, 32 selected properties and 64 executive pages, within the budgets
  every table intake shares.
* A value longer than 32,768 characters is cut, and `notes` says how many were: "1 value was longer than 32,768 characters and was
  cut." The window says it in the status bar.
* The answer maps every placed zero-based data row to its page and shape ID.
* When Stop ended the import in the setup of `File > New`, the answer also has `stopped: true` and `left_out`, the employees not
  placed because of Stop. A call from a program cannot be stopped.

The words of a position that is a group:

* A position that is a group takes the Shape Data on the group. Its fields show it, on the group and on a nested
  `name` member alike.
* A card that comes with no Shape Data, as Compact's, gets a row for each column.
* **A word's home that is a member and holds no field of that data row**, as Compact's `name` and `title` members, gets the word as
  its text as well. That is at most 512 characters each, and a longer one is refused in words.
* No plain text is ever written into a home that shows its word by a field.
* With one column for the name and the title, the title's field, found by its formula in the title's home, reads the name.
* **A title typed on a card that shows a second field under it** (Spacious's department) is the Title data too, where the text is two
  lines and one is that other field alone. The characters of the other line are the title, and the title's field takes their place.
  A title of two lines stays as typed, and so does a text whose title and department were both typed over.
* **A change of family or kind keeps the format of the words on a `name` or `title` member.** The `Character`, `Paragraph` and
  `Tabs` rows the member holds of its own that its marks name go with the words, numbered after the rows of the member they go to.
  A cell that says the same as the old card's look does not go with them, so the ink and the size of the words follow the look of
  the card they go to.

### Exporting the people

`orgchart.export {path, page?, scope?, hidden?}` writes the people of an org chart to a workbook or a CSV file that
`orgchart.import` reads back with no mapping. It changes nothing in the drawing, is no undo step and is refused inside a batch.

* `path` ends in `.xlsx` or `.csv`, in any letter case. The drawing's own file, a link to it, a folder and a device are
  refused. The file is written whole or not at all, and a program's write is held to the folders granted for writing.
* `scope` is `all` (the default) or `page`, and `page` alone means `scope` `page`. `page` names a page and goes only with scope
  `page`. With scope `page` and no `page`, it is the first page that holds a position. `all` reads every page that is not a
  background, in the drawing's order.
* Where no position is found, no file is written, a file that is there stays as it was, and the answer says so in `message`.

The records:

* One record for each position, page by page. In a page, a position nobody manages comes first, then each of its reports with
  everything under it, before the next report. The reports of one manager come in the order a layout takes them.
* Several positions with no manager follow the page's order. Positions in a loop of reporting lines come last.

The columns, in this order: `Unique_ID`, `Calendar`, `Department`, `E-Mail`, `Name`, `Telephone`, `Title`, `Reports_To`,
`Master_Shape`.

* The six in the middle are the fields of a card. A field is a column's by its row name (`Calendar`, `Department`, `Email`,
  `Name`, `Telephone`, `Title`), else by its label. A column that no card has a field for is there and empty.
* One column follows for each other Shape Data field that a written position shows, in the order in which the fields first
  appear, headed by the field's label (its row's name when it has none).
* A field is written as the card holds it, a word that nobody replaced too (`Department` is written as the word `Department`),
  and a position that lacks it has an empty cell.
* Two fields of one position with the same label take two columns, the second headed by the label and ` 2`. A field of
  another column's label, such as a second `Name`, is headed the same way.
* A hidden field is not written, and a note counts them. With `hidden` true they are written too, in columns after the shown
  ones. The name and the title are written even where their rows are hidden.

The identifiers:

* A position that `orgchart.import` made is written with the identifier of its row in the file it came from. The import keeps
  it in `User.DiaCraftOrgIdentifier`. Where the identifier's column is one of the fields (the name included), the cell reads
  the Shape Data field, so an edit of the field is an edit of the identifier. Else it holds the text.
* Any other position, such as one dropped by hand, gets `ID` and a number, `ID1`, `ID2` and so on in the order of the
  records, taking the next number that nobody has.
* An identifier that an earlier record has is not used again: a copy of a position gets a made one.
* `Reports_To` holds the identifier written for the position's manager, and is empty for a position with none.
* `Master_Shape` is the number of the kind of card: 0 Executive, 1 Manager, 2 Position, 3 Consultant, 4 Vacancy,
  5 Assistant and 6 Staff. It is empty for a position of any other kind.

The file and reading it back:

* A workbook has one sheet, `Organization Data`, with the headings in its first row. Every cell is a text but `Master_Shape`,
  which is a number, so no text of it runs as a formula.
* A CSV file is written as the reference application writes its own, in **UTF-16 little-endian**: its first two bytes are
  `FF FE`, then every character takes two bytes, or four outside the basic plane. It never starts with the UTF-8 mark,
  which the reference's organization chart wizard refuses. Commas, CR LF, quotes where needed and a single quote before a
  field that a spreadsheet would run as a formula are those of a [shape report](file.md#shape-reports).
* **A tab or a line break inside a field is guarded too.** A spreadsheet may split a UTF-16 file at tabs, so a formula
  that follows a tab or a line break gets a single quote before it. A formula behind quotes of the value's own gets one more.
* `orgchart.import`, `data.import` and the preview of a data file read it. They also read a CSV file in UTF-8 with its mark.
* In both, a field of more than 32,767 characters is cut.
* `orgchart.import` takes a CSV file's quotes off again, so a telephone number that begins with `+` comes back as it was.
  From a UTF-16 file every value comes back whole, one with a quote of its own too. From a UTF-8 file, a value that itself
  begins with a single quote and such a text comes back without its quote. `data.import` keeps the quotes.
* The answer's `mapping` is what `orgchart.import` takes as it is: `{identifier: 0, reports_to: 7, name: 4, title: 6,
  properties: [...], master_shape: 8}`. The properties are the six fields of a card and the columns after `Master_Shape`, at
  most 32.
* A file has no place for some things. These are a field's type and format, and another label of the name's or the title's
  field. They are also the kind of a card other than a Position, its picture, its place and a second manager.

Limits and notes:

* At most 20,000 positions on a page, 100,000 records, 256 columns (247 of them other fields) and 64 MiB. A workbook holds at
  most 4,000,000 cells, so with many columns it holds fewer records. Past the columns, the later fields are left out and
  named. Past the records, cells or bytes, the file holds the first ones and `cut` is true.
* `notes` also says when the import would refuse the file: more than 512 people, more than 64 people with no manager, or
  people in a loop. It says when fields past the 32nd are not in `mapping`, when a second manager or hidden fields were left
  out, and when fields were guarded or cut. A note holds no name of a person.

### Positions are groups

The position masters of the eleven families are **groups of 2 to 4 members**, as in the reference application, not single shapes
with several Geometry sections. Compact holds its words on two of its members.

* The chart commands, the style families, the Organization Chart Wizard and an `.odg` save work on a group, and an
  `.odg` save of a group does not break.
* The rules below describe positions that are single shapes, which keep working unchanged and are never converted unasked.
  Each gives its group form beside them: on a group, and the
  wizard.

### The Organization Chart Shapes

**The Organization Chart Shapes** (`orgchart`, category `Business`) are six masters: **Executive**
(`orgchart.executive`), **Manager**, **Position**, **Assistant**, **Consultant** and **Vacancy**.

* They are plain rectangles told apart by size, tint and the weight of the line. Every line is solid: a dashed outline can leave a
  gap where a connector meets the shape.
* Each has the four middles of its sides as connection points.
* Each has **five Shape Data fields**: Name, Title, Department, Telephone and E-mail, in that order, each a string. The row of
  E-mail is `E_mail`.
* **The text is two lines, the name over the title**, each a field that shows its Shape Data field (`Prop.Name`, `Prop.Title`). A
  name typed in the Shape Data window or by `shapedata.set` shows in the text.
* Each holds the marker below. Name and Title start as placeholders: `Name`, and the kind as the title (`Vacant` for a vacancy).
* A shape dropped from a master has a text of its own to keep what the fields show, and a copy of the marker.

### What a position is

A **position** is a shape at the top of a page that holds the user cell `User.DiaCraftOrgPosition`, of its own
or through its master. The cell's value is the kind of position.

* The shape dropped from the stencil holds it on the shape as well as on the master. So a format that keeps no masters (`.odg`)
  still knows the shape.
* A position inside a group is not one.

**The group form and the reference application's rows**. A shape at the top of
a page that holds no marker is a position too, in two cases.

* It holds, of its own or through its master, **the reference application's own pair**: `User.msvReplaceClass` whose value is
  `visOrgChart`, and `User.ShapeType` a whole number.
* The kind is read from that code: 0 Executive, 1 Manager, 2 Position, 3 Consultant, 4 Vacancy, 5 Assistant, 6 Staff, and any
  other whole number Position.
* Or it is a group that holds **Compact's category**, `User.msvShapeCategories` whose value is `OrgChart` (kind Position).
* The marker comes first, then the pair, then the category. Each value is read with the blanks around it and the case of its
  letters aside.
* Both are read only: DiaCraft never writes the marker onto such a shape, so a drawing from the reference application saves back
  as it was opened.
* A group is a position when the group holds them. A member never is one, whatever it holds.

**The group form.** A position is of the **group form** when it is a group with at least one member, and of the **single form**
otherwise. It is read from the shape each time, with no stamp and no conversion.

* Each member of a position group names its part in `User.DiaCraftOrgPart`: `frame`, `name`, `title` or `look`.
* The parts are read on the position's tree to 4 levels in pre-order, at most 64 shapes and 16 direct members. The reference
  application's Belt family nests its name three levels down.
* The `frame` is a direct member only, and a deeper `frame` row is a `look`.
* A member with no part row is a `look`, but the first one holding a picture is the frame of a group that names none.
* An unknown value, or a second `frame`, `name` or `title`, is a `look`.

**A position's two words have a home each**.

* The name is on the `name` member if the tree has one, else on the position. The title is on the `title` member if it has one,
  else on the position.
* Belt's title is the group's own text, the field `Prop.Title`, and its name is on the nested `name` member, the field
  `Sheet.<group>!Prop.Name`.
* Compact's are both on members, as plain words. A single shape's are both on it.
* Each home is read with whether it holds its word as a field, found by the formula of its `Field` row.
* **The two words never cross**. The title's block stands on the name's line and grows upward. The name's block keeps
  its top and grows down to its text's height at its width, as far as the card's foot less the family's bars and strips. A rule under
  the name moves with it, and longer words run over the foot. The one line of a Staff card and the words of a Compact card have no
  such end: their blocks grow as far as the words need, a Compact title upward. A Round card's words take the width of the circle at
  the foot of the name's line, and its name's block stays on that line, for the circle is narrower below.
* **Both words show in one typeface**: the body face of the page's theme, and the drawing's own face where no theme reaches the
  card. The position and its `name` member each ask the theme for it (`Font` `THEMEVAL()`), so the two agree however the card came
  to the page. A face a person gives one of them stays.

**A theme colours the band and the edge of a card**, in seven of the eleven families.

* **Outline, Spacious and Underline**: the rule under the name. **Side Bar**: the bar. **Split**: the band at the left. **Tab**: the
  tab and the rule at the foot. **Stack**: the band, with the words that stand on it, and the rule. The edge of the card goes with
  them, but Underline has none.
* The white body stays, and so do the words on it and the frame of a picture.
* **The kind says which colour**: its Quick Style numbers are 100 for a Position, 101 for an Executive and a Staff, 102 for a
  Manager, and 103 for an Assistant, a Consultant and a Vacancy. So a manager's band differs from a position's.
* Shaded, Round, Raised and Compact colour the whole card, and stay as they are under a theme. So does a card with a style of
  [the twelve](#org-chart-style-families), which has inks of its own.
* With no theme every family has the inks of its ranks.

**An edit that writes a position group's Shape Data brings the shown form of every field of its tree up to date**, in the same edit
and undo step.

* A Shape Data edit of the name shows on the nested `name` member at once. Refreshes a shape's own fields only.
* At most 1,024 shapes are refreshed for one edit, and the rest at `text.update_fields`.
* A shape, or any member of it at any depth, finds the position at the top of the page that holds it. A shape whose top is no
  position is refused in words.

### Links and drops

**The hierarchy is the glue.** A connector whose begin is glued to one position and whose end is glued to another makes
the first the *manager* of the second.

* `orgchart.link` keeps a position to one manager (the old connector goes), and refuses a loop in words. An old connector on a
  locked layer stays: the link is refused in words, with nothing changed.
* A drawing from a file may hold more than one manager or a loop. The layout takes each position once, by the first connector that
  reaches it, and `orgchart.info` says how many positions are in a loop.
* **A dotted line is no reporting line.** It is a connector of the Dotted-line report of any family. In a drawing from elsewhere, it
  is also a connector whose master has that universal name and that DiaCraft does not know.
* The hierarchy, every layout, Rotate Diagram, `orgchart.info`, `orgchart.link`, a comparison, the export's Reports To and a card
  style leave it out. It stays glued and is routed, and a layout does not move its glue.

**A position dropped inside the box of another position becomes its report.**

* The shape, the connector and the layout are one undo step, and the drop's answer adds `reports_to` and `connector`.
* A position master of the ten families is dropped as the master of its kind in the chart's family. The answer adds
  `family` when that is not the master asked for.
* The report dropped goes **last** among its manager's reports: it is set past the others in the layout's frame before the layout
  reads the order.
* A drop on bare paper, a drop of another master and a drop inside a shape that is no position link nothing.
* Dragging a position that is on the page onto another is not a gesture of the window: `orgchart.link` does it.

### The layout of a chart

The reference application publishes no placement algorithm. DiaCraft's layout library lays the chart out as a
tree of **blocks**. Each position owns a rectangle that holds its own box and, along the flow below it, the blocks of its reports.
So **no two boxes overlap by construction**.

A manager's **spread** says how its reports sit:

* **Across**: side by side under it, the manager over the middle of the row. The shapes of a row are on one line, and the row after
  them starts below the thickest.
* **Hanging**: in a column under it, one under the other. Their left edges, or their right edges, are a space from the manager's
  middle line.

How the chart is walked:

* Reports keep the order they have on the page: across the flow for a row, along it for a column.
* Roots stand in a row, and separate charts are laid out apart.
* A reporting loop and a second manager are harmless: each position is taken once.
* Each root position's centre stays where it was, with the chart set about it.
* The walks are loops over lists, so a chain of a hundred thousand uses no stack. Each pass is charged to a work counter before it
  runs.

**The choices are cells**, so Re-Layout keeps "layout options already applied, such as a vertical layout", and they ride in VSDX
and `.diacraft`.

* The page's `PlaceStyle` holds the layout of the whole chart. 17, 20, 23 and 26 are the four directions, a hierarchy with the
  parent over the middle of its children. 7 and 14 are the two hanging layouts, the compact trees down and to the right or to the
  left.
* A manager's own `ShapePlaceStyle` holds its arrangement. 0 or 15 is the page's, 1 to 6 and 16 to 27 across, and 7 to 14
  hanging: to the right for levels that go right or down, else to the left.

**The six layouts** of the menu are DiaCraft's own, as the set is not listed on a page that was read:

* top to bottom, bottom to top, left to right and right to left, each manager's reports side by side;
* hanging, to the right and to the left, each manager's reports in a column.

**The four arrangements** of Arrange Subordinates are horizontal, vertical to the right, vertical to the left and the page's own.
For a chart that flows across the page, right is below the manager's line and left above it. A layout for the whole chart clears
every manager's own arrangement.

What a chart layout takes:

* The scope is the positions of the page and the connectors glued to them.
* A position on a locked layer is left, and listed in `locked`. The callouts and the members of a container go with their shape,
  and a group is one shape.
* The connectors are glued again at the sides of the flow and routed again once. A page that
  grows (Auto Size, `ResizePage`) does.

### Where a layout leaves the chart

Seen in the reference application. An org chart laid out again keeps **each root position's centre** where it
was, and sets the rest about it. That holds for Change Style's `layout` step, Re-Layout (`orgchart.relayout`) and a layout choice
(`orgchart.layout`) alike.

* A root is a position no link makes a report.
* The chart is handled in its parts: the positions joined by a link, either way. A part moves whole by the one place that keeps the
  middle of its roots where the page had them.
* A part with one root moves by that root's centre exactly, and a part with several roots by the middle of those roots.
* A chart that is a ring has no root, and keeps the corner, as a diagram that is no org chart does.
* In the reference application, three Belt positions at (3.25, 5.375), (3.8125, 4.15) and (3.8125, 3.05) were changed to Coin with
  Apply Automatic Layouts to Shape Styles checked. The top stayed at (3.25, 5.375), and its two reports went side by side under it
  at (2.4519, 3.65) and (4.0481, 3.65).
* DiaCraft keeps the top's centre, and puts the reports in one row centred about it, the page's own spaces between them.

### Where a chart's connectors are glued

DiaCraft's own: the specifications say nothing of it. After a layout of a chart, **each connector is glued out of
the manager along the flow, and into the report from the side it is set off**.

* For a flow down the page, a manager's bottom goes to a report's top. Up the page it is top to bottom, to the right right side to
  left side, and to the left left side to right side.
* A manager that hangs its reports goes from its bottom (for a flow across the page, its bottom or top). It goes to the left side
  of each report in a column to its right, and to the right side of one to its left.
* **A point is chosen by its place on the box**, never by its row's number. It is the point that stands at the middle
  of that side, the side whose outward normal points that way however the shape is turned.
* Of two points at one place, as an org chart family's `Top` and `Float`, which have no direction, the first in the list is taken.
* A shape with no point at that place is glued by the point that faces that way, and one with neither at the nearest pair of
  connection points, one on each shape, the two with the least distance between them.
* A point that another connector holds is given up for the free point on the same side of the shape that is nearest the other end,
  when there is one.
* A connector whose shape has no connection point, whose layers allow no glue, or whose points are past the rows a call reads is
  left as it is. It is **counted in the answer's `not_reglued`**.
* The connection points of each shape are read once for the call, within 65,536 rows for all of them, as the routing reads them. A
  shape with ten thousand points and ten thousand connectors glued to it is a few reads of its ten thousand rows.
* The other layouts glue no end again. The reglue takes the two sides as part of its plan.

### The picture on a position

The tab's commands insert, change, delete or hide a picture in the selected position. This rule is the one for a
position that is one shape; the next is for a group.

* **The picture is the position's own.** The shape takes the picture as its `ForeignData`, and becomes a shape of `Type`
  `Foreign`: a VSDX reader takes `ForeignData` of that type only.
* It keeps its geometry, its text, its data and its glue. So it moves, resizes, copies and is laid out as one shape.
* The picture goes in **a square at the left** of the shape, a twelfth of the height in from the edges and 84 hundredths of the
  height across. **Its proportions are kept** inside it: the longer side fills the square.
* The square is the cells `ImgOffsetX`, `ImgOffsetY`, `ImgWidth` and `ImgHeight`. The text block moves to the right of the square:
  `TxtWidth` is `Width-Height`, never less than a quarter of the width, and `TxtPinX` its middle.
* All are formulas of `Width` and `Height`, so they follow a resize.
* **Hide** is the user cell `User.DiaCraftOrgPictureHidden` (1 hides), which the box's size and the text block read. The picture is
  kept, its box is 0 and the text has the whole shape.
* **Delete** takes the `ForeignData`, those cells and the user cell away, and the shape is a shape again.
* The same bytes are one picture however many positions show them. The budgets are `insert.picture`'s.

**On a group**. On a position that is a group, **Insert and Change Picture put the picture on
the group's `frame` member** (`User.DiaCraftOrgPart`).

* The member takes the `ForeignData` and `Type` `Foreign`. It is a picture shape that **draws no frame of its own**: its master's
  outline is `NoShow` 1 in every state, so an empty position shows no frame.
* **The picture fills the shorter side of the member's box and is cropped.** For a picture `a` wide to 1 high, `ImgWidth` is
  `MAX(Width,Height*a)` and `ImgHeight` `MAX(Height,Width/a)`.
* It is centred: `ImgOffsetX` is `(Width-ImgWidth)*0.5`, and `ImgOffsetY` `(Height-ImgHeight)*0.5`.
* **A portrait picture** (taller than wide) **is cut one to three**: a quarter of what passes the member above it and three quarters
  below. Its `ImgOffsetY` is `(Height-ImgHeight)*0.75`.
* On Belt's 0.5417 in member, a picture 1 wide to 2 high gives −0.4063 in, and one 2 wide to 1 high an `ImgOffsetX` of −0.2708 in.
* The two sizes are `IF(Sheet.<group>!User.DiaCraftOrgPictureHidden=1,0,...)`. The renderer cuts a picture to its shape's frame.
* Insert writes the group's flag 0 first. So a member the masters shrink to nothing while the flag is 1 takes its shown size before
  its box is worked out.

Hiding and deleting on a group:

* The group holds `User.DiaCraftOrgPictureHidden`. **The text block is not written**: the words stay where the master puts them.
* **Hide** writes the group's flag. The picture is kept and not drawn, and **the words widen to the whole card by the master's own
  formulas**.
* The group's `TxtPinX`, `TxtWidth` and `TxtLocPinX` are `IF(User.DiaCraftOrgPictureHidden=1,...)` over the family's own text block.
  On Belt's 1.625 by 0.875 in card they are 0.7448, 0.8802 and 0 in shown, and `Width*0.5`, `Width` and `TxtWidth*0.5` hidden.
* The command writes the flag only. So a reference drawing's group, whose cells do not read the flag, does not widen.
* **On Hide the picture member shrinks to nothing** by its master's formulas on the group's flag: `Width` and `Height` 0, at the
  card's left edge half way up. Show gives back its size and place.
* **Delete looks like Hide.** It takes the member's `ForeignData` and its own picture box away (the master's is inherited again),
  and the member goes back to `Type` `Shape`.
* Delete **writes the group's flag 1**, so the member is 0 × 0 and the words stay widened. `orgchart.info` reports `hidden` only for
  a position that holds a picture.

Frames that cannot show a picture:

* A frame of **zero size in its master** (the Vacancy's), with the flag at 0, keeps a picture and draws nothing of it. The answer's
  `note` says so.
* A frame whose size is no number is refused.
* **A group with no frame** (Compact's) refuses Insert Picture in words that name the position. Change, Delete and Hide work on a
  member that holds a picture: a reference drawing's, the first member with a picture of a group that names no frame.
* `orgchart.info`'s `picture` reads the frame and the group's flag.

**Every `orgchart.*` command takes the `ID` of a position or of any of its members**, at any depth, and acts on the position.

* A shape in a group that is no position is refused in words that name the group.
* `orgchart.info`'s `selected` entry for a member is its position's account, with `position_id`.
* **Change Position Type and Change Family** carry the picture through the change of master. It goes from the old frame, or from a
  single shape (whose square and text block cells go), to the frame of the master it changes to.
* Onto a zero-size frame the picture is held undrawn, and a master with no frame keeps none.
* **A change that makes a position again is refused whole** when the position has `LockDelete`, or holds a member a person locked
  against deletion. That is a member whose `LockDelete` is on while the master shape it stands for has it off, or that stands for
  none. A lock the master gives (the band of a card) refuses nothing. The words name the member and its position.

### Pictures from a folder

**Org Chart > Picture > Multiple Pictures** (`orgchart.pictures_from_folder {folder, page?}`) puts a picture on each position of a
page from one folder of files named after the people, in one undo step named Insert Picture. The rules are to
That the files are named after the people is documented for the reference application, that the letter case
does not count is how it behaves, and the rest is ours.

**Which files**:

* The entries of the folder itself. No sub-folder is entered.
* Only a regular file counts. A link, a folder, a device or a pipe with a picture's name is passed over and never opened.
* The types are those of `orgchart.picture_set`, by the extension in any letter case: `png`, `jpg`, `jpeg`, `bmp`, `gif`, `tif`,
  `tiff`, `emf`, `wmf`, `emz` and `wmz`. What a file is, is told from its bytes. A compressed metafile is inflated, and the
  inflated bytes are what count against the bytes that one call reads.
* **A file that matches no position is not opened.**

**The match**. The file's name without its last extension is the position's `Name` data, **in any letter case**:
`Ana Silva.png` is the picture of `ana silva`.

* Blanks at both ends of either are taken off.
* Both are in Unicode's composed form (NFC), because some systems store an accented letter as two characters.
* The letter case is ignored by Unicode's simple case folding, one letter for one: `ß` is not `ss`. The Turkish `İ` and `ı` match
  themselves alone, whatever language the window is in.
* No other spelling is tried. A name that holds a character no file name can hold finds no file.
* Two positions of one name both take the picture, held once. A position with no name takes none.

**Two files for one name**. A file spelled exactly like the name, after NFC and the blanks, goes first. Then comes
the first type in the list above, and last the bytes of the file's name. A file that cannot be read leaves the name to the next.
So of `Ann Lee.png` and `ann lee.jpg`, the position `Ann Lee` takes the first and `ann lee` takes the second. `ANN LEE` takes the
first, by its type. The files not used are counted in `notes`.

**Limits and untrusted files**:

* A folder of more than 10,000 entries is refused before any file is opened.
* One call reads at most 1,024 files, each of at most 64 MiB, and at most 512 MiB in all. The pictures of a drawing stay within
  their own 512 MiB.
* A file that cannot be read, is no picture, is too large or would pass a limit is passed over with its reason, and the rest go on.
* **The bytes are held as they came**, with whatever a camera wrote into them, such as the place a photo was taken. Nothing is
  sent anywhere, and the folder's path is kept nowhere in the drawing.
* A program names a folder inside those granted for reading. A browser cannot open a folder.

**A position that cannot take one** stays as it is, with its reason, and the rest go on: a card with no picture
frame, a position on a locked layer, and one with a guarded cell. A picture that is there is replaced, and one that was hidden is
shown. A frame of no size (the Vacancy's) keeps the picture undrawn.

**The answer** is `{page, positions, given, held, files, without_picture, without_position, passed_over, notes}`:

* `positions` counts the positions of the page, `given` those that got a picture, `held` those of them that keep it undrawn, and
  `files` the files used.
* `without_picture` (names of people), `without_position` (file names) and `passed_over` (`{file, why}` or `{id, why}`) are each
  `{count, first}`, with at most 50 entries in `first`. `passed_over` also counts its `files` and its `positions` apart. Each
  name is cut and cleaned as in any answer.
* With no picture put on, nothing changes and there is no undo step.
* `page` left out is the first page that holds a position.

### The template

**The Organization Chart template** (`organization_chart`, category `Business`) is Letter, landscape, no theme,
with the Organization Chart Shapes and then the Basic Shapes open.

* **An Executive stands at the top of the page** in the middle, a `Seed` of the template. The drawing has a chart, so the tab shows,
  and a manager to drop positions on.
* A template may seed its page. The position is dropped by the same function `shape.drop` uses.

### Limits of a chart

Hostile drawings. A page is read once.

* **At most 60000 shapes at its top** and **100000 glued ends** are read, and a page past either is refused in words before any is
  read.
* A chart of **more than 20000 positions** or **10000 connectors to route** is refused in words by the layout's scope.
  Every lookup is by a map.
* A chart of 100,000 positions, a manager with 3,000 reports, a chain 9,000 deep and a ring of positions each managing the next are
  each laid out or refused in words.
* The manager with 3,000 reports is counted: the page is walked a handful of times and no shape is found by a search from its top.
  The chain takes no recursion.
* The layout library alone lays out a chain of 100,000 and a manager with 10,000 reports.
* **The window asks `orgchart.info` once for each revision of the drawing, page and selection.**

### The Org Chart tab

* The **Org Chart tab** shows after View (and Developer) and before Help while the drawing holds a position. It goes, with the
  ribbon back on its first tab, when the drawing does not.
* **Layout** is a menu of the six layouts, the one the page holds marked. **Re-Layout** lays the chart out again.
* **Arrange Subordinates** is a menu of the four arrangements for the position selected, its own marked.
* **Insert Picture, Picture...** shows the file chooser Insert, Pictures uses, and puts the file on the position selected.
  **Change Picture** does the same.
* **Delete Picture** and **Hide Picture** (a check box that shows the state) work on the picture.
* They send `window.orgChartDo {op, value?, path?}`, which adds the page on view and the position selected, and sends the engine's
  command. With none selected it says `select a position of the org chart first`, and with several `select one position`.
* A position dropped from the Shapes window onto its manager is `shape.drop` at the pointer, and the chart reflows in the drop's
  step.

**A position that is a group**:

* The first click on any of its members selects the group, and a second click the direct member under the pointer.
* One more click reaches each level below, as the `name` member inside the band (`SelectMode` 1).
* A click where the frame of a hidden picture is meets the card under it: its outline's `NoShow` reads the flag.
* The tab reads the position from the selection by `orgchart.info`'s `position_id`. So its controls work on the position with the
  group or a member of it selected, and the group and a member selected together are one position.
* A right click on the position gives the position's own menu.
* A picture put on a frame of no size (the Vacancy's) is kept and not shown. The status bar says "The picture is kept and not shown:
  this position's picture frame has no size."

### Charts in files

The positions, the data, the marker, the links (the glue), the page's `PlaceStyle` and a manager's `ShapePlaceStyle` are cells and
rows, and the picture is `ForeignData` of the shape.

* **`.diacraft`** and **VSDX** hold them and read them back, from the model writer and from a save into the file. The check after a
  save names no class.
* A save into an opened VSDX file writes a picture put in the place of another (Change Picture, Delete Picture and Insert Picture, a
  second run from a folder). The shape keeps what the file holds of it, and a picture that no shape shows any more leaves the file.
  Another picture for an embedded object, or for a picture that the file names by a link, is refused in words that name the picture.
* **An `.odg`** holds the positions, their data (in DiaCraft's own data), their text, the layout cells and the links. It holds the
  picture of a position that is a group, as the picture is on the group's `frame` member, which has no text. That
  is from the model writer, and by Save As from a `.diacraft` file.
* A save **into** an opened `.odg` holds a chart laid out again, with its connectors glued anew, and a picture hidden or shown.
* The two fields are written as the text they show, and DiaCraft's data in the file keeps the fields. A save into a file says so
  in a warning.
* The check after a save names no class for an `.odg` either, but one for a picture hidden in an opened `.odg`: the formatting of
  the position's text.

A position that is **one shape with a picture** is a picture in the `.odg`, with the words in its image.

* A save **into** an opened `.odg` holds a position's picture that was added, changed or deleted. The shape is written again where
  it stood, and a picture that is shown no more leaves the file.
* A picture in whose image another program wrote words is not taken off or changed: the save is refused in words.
* A chart drawn in a flat `.fodg` is refused by Save when a position has a picture. Save As to an `.odg` holds it.

### Org chart style families

The Org Chart tab's **Card Styles** gallery (control `OrgChartCardStyles`) puts one of **twelve families of DiaCraft's own** on the
chart. They are Tide Ledger, Shell Locket, Reed Post, Folio Stack, Harbor Caps, Pebble Ledge, Kelp Clip, Ink Lantern, Estuary Pair,
Weathered Sail, Quay Badge and Salt Pillar.

* The gallery's label and id are DiaCraft's own. The reference application's Change Style is the families' gallery,
  and "a Shapes gallery on the tab restyles all position shapes together".
* The families' recipes are in [the design manifest](../design/decorative-sets/0.2.6/MANIFEST.md), and their record in
  [the implementation record](../design/decorative-sets/0.2.6/implementation.md#org-chart-style-families).
* **The specifications give the gallery one sentence and no cells**, so everything below is DiaCraft's own, and whether it
  matches the reference application is unknown.
* **On a group**. The rules are those of a position that is one
  shape, and a group gets the same cells.

The commands are `orgchart.styles` and `orgchart.change_style`. The first is a query of the families, each id the name in lower
case with a dash, such as `tide-ledger`. The second takes `style`, an id or `default`, and `page`. It is one undo step,
`Change Org Chart Style`, and none when nothing changes. The window's `window.orgChartDo {op: "style", value}` sends it for the
page on view.

### What a family writes

A family is **cells of each position's own**, over its master's.

* The shape keeps its `ID`, text, Shape Data, picture, connection points, glue and the layout cells (`PlaceStyle`,
  `ShapePlaceStyle`), and a position keeps its pin.
* A card is its `Geometry` sections: the silhouette, the portrait slot and the tick.
* Its fill is one ink, or a `FillGradient` whose stops meet to make hard-edged bands.
* It has **one line**, as a shape has one line colour and weight: the outline, the slot and the tick use it. `NoLine` takes the
  card's own outline away.
* It has a shadow for the sheet behind Folio Stack, and a text block with zero margins.
* It sets the colour of each `Character` row, the alignment of each `Paragraph` row, and the size of the name and the title.
* Every length of the drawing is a formula of the card's `Width` and `Height` through the user cell `User.DiaCraftOrgUnit`, and
  `User.DiaCraftOrgRound` for a capsule. So a resize keeps the proportions.
* Lines and the shadow are paper lengths (`ThePage!PageScale/ThePage!DrawingScale`).
* The family is named in `User.DiaCraftOrgStyle`.

**What the connectors take.** The connectors that link two positions of the page take the ink bus.

* That is `LineColor` ink, and `LineWeight` 1.5 units of the 1.8 by 0.8 inch Position card (about 2.3 pt).
* It is `LinePattern` 1, square corners (`Rounding` 0) and no arrowheads.
* A dotted line links no positions, so it keeps its own look.
* The `IDs` and the glue are not touched.
* A connector that links two positions after the change is plain until the family is chosen again.

**The default.** Before a family first writes over a cell of the shape's own, the cell is kept in a user row
`User.DiaCraftOrgKept_<cell>`.

* `default` gives the kept cells back, and lets an inherited cell be inherited again.
* It takes the family's own rows away: `Geometry`, `FillGradient` and user rows. So a chart given a family and then the default is
  as it was.
* A `FillGradient` section the shape held of its own is kept the same way, and comes back.
* A formatting change a person made **after** a family was chosen is replaced by the next family or the default. A text size of
  their own is the exception.
* Some positions are made a plain rectangle: one that held an outline of its own, and one with no master (a drawing read from a
  file that keeps none). So is one of an `.odg` drawing, as a save into it must find an outline.

**The picture.** A position's picture is its own, and stays (`ForeignData`).

* A family with a slot draws the picture inside the slot, its proportions kept. Shell Locket and Salt Pillar have a disk, Pebble
  Ledge a square, Quay Badge a diamond, and Estuary Pair a filled disk.
* A family without a slot holds the picture and shows nothing of it (`ImgWidth` 0), and the window says so in the status bar.
* Insert, Change, Hide and Delete Picture keep the family: the box is drawn again, and Hide shows the empty slot.
* Estuary Pair's disk is not drawn while a picture is shown in it.

**Reed Post is tall.** A card as wide as it is high or wider becomes four wide to five high: its height times 1.25,
its width the old height, the pin kept. The chart is not laid out again.

* `User.DiaCraftOrgTallWidth` and `...TallHeight` remember the size given.
* The next family, or the default, gives the old size back **only if the card still has that size**, so a person's resize is
  kept.
* A card already taller than wide keeps its size, and drawing a card again for its picture never changes its size.
* An `.odg` drawing is given the old size back as values.

### When a family is refused

The change is refused whole, with the drawing as it was, in words that name the shape, for:

* a position or connector on a **locked layer**, with **`LockFormat`**, or holding a **`GUARD`** formula in a cell the change
  writes: the geometry's cells, those of its sections such as `NoShow`, and the `FillGradient` stops among them;
* a tall family, also on `LockWidth`, `LockHeight` or `LockAspect`;
* a page with no position, and more than **5,000 positions**;
* a position whose outline holds more than **256 `Geometry` sections** or **4,096 `Geometry` rows**, its master's counted, as a
  style reads them all;
* a change that would write over a `FillGradient` section of more than **256 rows**, its master's counted. A style reads and keeps
  no more, so the rows past them would be lost.

**The page.** The change is for the chart of **one page**: the page named, else the first page that holds a
position. A position dropped on a styled chart keeps its master's look, and the page then reads `mixed` until a family is chosen
again.

### The name and the title

The recipes' live name and role text is 11 px on the nominal 84 by 34 card, which is **8.25 pt on paper** at 96 px
to the inch. A family makes each `Character.Size` it sets **8.25 pt at the most**, whatever the card's size. Page zoom and screen
scale apply as to any text.

* Where the card's text does not stand in the family's text block with every word whole at that size, the family takes the largest
  size at which it does, in quarter points **down to 5 pt**.
* The text is laid out as the renderer draws it, and in the faces the engine measures text in.
* Both runs a family sets on a card take that one size.
* Where no size does, they take 5 pt, or 8.25 pt on a card that holds a size of a person's own, whose other words are not made
  small for it.
* Nothing is cut, hidden or changed. A word longer than a line is broken within itself, and text longer than its card at 5 pt is
  drawn past the card.
* A text of more than 512 characters or 1,024 parts is not measured. One change lays out a million characters at the most, and the
  cards left take 8.25 pt.

**The size is written as a number, not a formula.** It is worked out when the family is chosen: after a rename or a resize, choose the
family again. No pin, size or link of the chart changes for the words. Reed Post's own resize is.

**A size is a family's to set** in three cases:

* when the shape inherits it;
* when it is the number a family wrote, kept in `User.DiaCraftOrgText`;
* or, on a card with no family, when it is the size a position drops that run with: **its master's**.

The master's size is the master's row of that `IX`, else the master's row for the same line (the name's or the title's), else the
master's row 0. That is 8 pt for both lines on the families' masters, and 8 pt for a shape with no master size at all, as an
`.odg` that keeps no masters.

* **Any other size is a person's own.** No family and no default changes it, and a `GUARD` on it stops nothing. A `GUARD` on a size
  a family would write refuses the change.
* A size a person set that equals the dropped size of its line, or the size the family wrote, cannot be told from those, and is
  the family's.
* The default gives back the sizes of before. A run split off after a family, or a row its master holds none of, takes the
  master's size for its line, and never no size at all.
* The text, the fields, the fonts, the weights and the other formatting of a run are not changed by this rule.

### A family on a position that is a group

`orgchart.change_style` keeps its parameters, its answer, its one undo step and to.

* The **group** gets what a single shape gets: the family's `Geometry`, the master's group outline hidden, its fill, line, shadow,
  text block, `Character` colours and fitted sizes, `Paragraph` alignment and user rows.
* Measures the group's own text in the group's text block.
* Each **`look` shape of the tree, at every depth,** is hidden while the family is on: every `Geometry` section's `NoShow` 1,
  `HideText` 1 and `ShdwPattern` 0.

**The `frame` member** is posed in the family's slot.

* Its `PinX`, `PinY`, `Width`, `Height`, `LocPinX` and `LocPinY` are formulas of the group's size through
  `Sheet.<group>!User.DiaCraftOrgUnit`: the slot's middle and its picture's side.
* Its own outline is hidden, and the picture fills it.
* A family with no slot gives the frame no size, so the picture is held and not shown.

**The `name` and `title` members** (Belt's nested name, Compact's two) are posed in the family's words block.

* The name is in its upper half. The title, the group's own text or a `title` member, is in its lower half. Both are formulas of
  the group's size.
* A member nested in another subtracts each ancestor's place: `Sheet.<a>!PinX-Sheet.<a>!LocPinX`, and the same in Y. A turned or
  flipped shape in that chain refuses the change in words.
* They take a text block of their own size and zero margins, the family's ink and alignment, and **one fitted size**.
* Measures both homes' words as one card's: the group's own text in its half of the block, and a member's, each in its
  own text block.

What a group keeps:

* Every cell a member held of its own is kept in its own `User.DiaCraftOrgKept_<cell>` rows, a `Geometry` section's cell named
  with its `IX`.
* The member carries `User.DiaCraftOrgStyle`, and **the default gives every member back as it was**. A section left empty goes.
* The name and the title are found **by the formulas of their fields** (`Prop.Name`, `Prop.Title`), never by the `Character` row's
  number. The left and right connection points are found by their place on the box.

Refusals on a group:

* The refusals of a change cover the members' cells. A member with `LockFormat`, on a locked layer, or holding a `GUARD` formula
  in a cell the change writes refuses it whole, in words that name the position.
* A position of **more than 16 direct members, more than 64 shapes in its tree, or a tree deeper than 4 levels** is refused in
  words.
* The cells of members a change writes are budgeted. One position takes **at most 4,096**: 64 for each of the 64 shapes its tree
  is read to. A change takes **at most 320,000 in all**: 64 for each of the 5,000 positions a style takes.
* Past either budget, the change is refused in words before anything is written.
* Reed Post's resize resizes the group, and its members follow by their ties.

**In an `.odg`** a styled position's posed members keep the formulas of their place and size, the
`frame` and the `name` member's `PinX` and `PinY` among them. The check after the save names no class.

### The gallery

* The default comes first, then the twelve in board order, four across. Each tile's picture is a chart of three cards put through
  the command and drawn by the renderer.
* The tile of the family the page wears has the accent's ring and a tint. The tile the keyboard is on has a second ring, in the
  text colour, outside it.
* The arrow keys walk the tiles, and Enter and Space apply one. The menu scrolls and follows the focus in a short window.

**Files.** The cells are the model. `.diacraft` and VSDX keep them: formulas, stops, shadow and the user rows. An `.odg` keeps a
position's look as OpenDocument can say it: see [file-format-parity.md](../file-format-parity.md#org-chart-style-families).

## Sub-process pages

A step of a process can lead to a page of its own. It does so by a `Hyperlink` row alone, so a drawing of another program works as one made here.

### Which shape leads where

The **sub-process link** of a shape is the first of its `Hyperlink` rows, in the order the shape's right-click menu lists them, that:

* is not `Invisible`;
* has no address, and a sub-address that names a page of the drawing and no shape of it;
* names another page than the shape's own;
* is not a way back: a row is one when the page it names stands before the shape's page in the order of the tabs and holds a shape whose link leads to the shape's page.

The page it names is the shape's sub-process page. A row marked `Default` has no advantage: a shape can lead to a web page on a click and still have a sub-process page.

Only a two-dimensional shape that stands on the page itself has one. A connector, a line, a guide and a shape inside a group have none, whatever links they hold.

A shape with no sub-process link **leads to another document** when a visible row has an address that is not a web, FTP or mail address. It **has a missing page** when a row has no address and names no page of the drawing.

A drawing from anywhere can hold any links. A shape whose `Hyperlink` section is larger than what is read has no sub-process link, and nothing follows a link more than one step.

### `Create New`

`process.create_subprocess` works on one shape. A shape inside a group stands for its outermost group.

* The page made stands after the last page that is not a background, and is empty. It has the size, orientation, drawing scale, units, Auto Size, ruler, grid and background page of the shape's page, and none of its layers.
* Its name is the whole text of the shape, its fields worked out, on one line: each paragraph end, line break, tab and run of blanks is one blank, control characters and invisible marks are dropped, and each `/` is `_`. The shape's own text keeps its lines and its slashes. At most 4,096 characters are read. A long name stays whole up to 255 characters, the longest the model holds, and is cut there at a boundary between characters a person sees. The 31 characters of a page name hold for a name that a person or a program gives, not for one taken from a text. A name that is left empty, or is "page" and digits, is the name of an added page (`Page-N`). A name another page has, in any letter case, takes `-2`, `-3` and so on.
* A `name` a program gives is used as it is, or refused by the rules of page names.
* A shape that shows no text is given the page's name as plain text, unless it holds a field or its text is locked.
* A page is made each time. A shape that has a sub-process page already gets another, and its link leads to that page, written anew as [Link to Existing](#link-to-existing) writes it. The page it led to before stays, with what is on it. The answer's `replaced` is then true.

All of it is one undo step, `New Sub-Process`.

### Link to Existing

`process.link_subprocess` works on one or more shapes of one page. Connectors, lines and shapes on a locked layer are passed over and listed in `skipped`.

* A shape with no sub-process link gains a row, unless a visible row of it names the page already.
* A shape with a sub-process link to another page has that row written anew where it stands: the address and the description are empty and the sub-address names the page. The row keeps its name, its place among the rows and its `Default`, and every other row stays, a web address too.
* A shape whose sub-process link names the page already is left as it is, so the same choice again changes nothing and makes no undo step.
* The shape's own page may be chosen. A replaced link then leaves the shape with no sub-process page. A background page may not be chosen.
* A call that can link no shape, such as one of connectors alone, is refused in words.

`added` counts the rows made and `replaced` the rows written anew, and `ids` holds the shapes of both. The rows are one undo step, `Link to Sub-Process`.

### Create from Selection

`process.move_to_subprocess` moves the selected shapes to a page of their own and leaves one shape in their place, which shows the page's name and leads to it. It works on two or more shapes, connectors counted, of which at least one is no connector, or on one container. A shape inside a group stands for its outermost group.

**What moves.** The shapes go with what a cut takes: the members of a container, callouts, data graphics, and the BPMN events attached to an activity. Text, formatting, data, links, comments and layers go along, as `shape.transfer_page` carries them.

**Which connectors move.** Their ends tell:

* A connector with both ends on shapes that move goes with them, selected or not.
* A connector with one end on a shape that moves stays, and that end is glued to the whole of the shape left in their place. Its other end keeps its glue. When it was selected, a copy of it goes along, glued to the moved shape as before and free at the other end.
* Any other connector stays. One that is glued to nothing goes when it was selected, or when a container that moves holds it.
* An end on another connector counts by where that connector goes. A ring of connectors glued to each other stays.

**The page.** It stands after the last page that is not a background, with the setup and the background page of the shapes' page and the layers of what comes to it. Its name is `Page-N`, or the `name` given.

**The swimlanes.** Where a shape that moves stands in a lane of a cross-functional flowchart, the page gets a copy of that flowchart: its frame and all its lanes and phases, those that hold no moved shape too.

* The copy has the text, formatting, sizes, orientation, direction and margins of the flowchart. It lies behind the shapes that move, and nothing is laid out again. What stands in the lanes, a comment on a lane and a callout tied to one stay behind.
* Each shape is a member of the copies of the lane and the phase that held it, by its ties and not by its place. A shape in no lane is in none there. One in a container that stays goes into the copy of the lane that the container stands in.
* Shapes out of several flowcharts bring each of them, at most 16 of 512 lanes and 512 phases each. More are refused in words. `lanes` lists the frames made, in drawing order.
* A flowchart that moves itself is not copied. The flowchart on the shapes' page stays whole.
* A flowchart from another program is copied when its parts are known. When they are not, the shapes move without lanes and `notes` says so.
* A BPMN pool is not copied, for a sub-process page holds none. The shapes arrive in no lane, and `notes` says that the pool stays.

**Where the shapes stand there.** All that moves goes by one shift, so sizes and distances stay.

* Where a flowchart is copied, the box round the frames starts 0.25 in of paper from the page's left and top edge, 10 mm on a metric page. Each shape keeps its place in its flowchart.
* Else the block, the smallest upright box round the selected shapes, starts near the page's upper left corner: 1 in of paper and 0.25 in of the drawing from the left and the top edge. Each shape's box counts with half the thickness of its line. Connectors, and callouts and data graphics that go with a shape, do not count.

**The shape left.** Its middle is, by the first of these that fits:

1. A flow comes in from a shape that stays: the middle of the shape it ends at.
2. Flows only go out: the middle of the shape that one begins at.
3. No flow crosses: the middle of the block.

Where 1 or 2 gives several shapes, the one selected first counts, whatever the order in which the connectors were drawn. A shape that a selected container holds counts as selected with it. Otherwise the order of the selection does not count.

A connector to a free end or to another connector does not count for the place. An end inside a group gives the group's place, and one on an event attached to an activity the activity's. By 1 and 2 the shape joins the lane, the phase and the innermost container that held the shape whose place it takes. By 3 it joins the container under it. Nothing moves to make room for it.

**Its master** is the first of these that there is:

1. The `master` given: a built-in master, or the drawing's own.
2. The drawing's own master that `User.msvSubprocessMaster` of the document's sheet names.
3. BPMN's collapsed Sub-Process, when a shape that moves is BPMN's.
4. **Subprocess** (`predefined_process`).

A name in the document's sheet that fits no master that makes one shape is passed over, and `notes` says so.

**What is refused.** The command moves all of the shapes or none. It is refused in words for:

* a lock on a shape that would move or on an end that would be glued again: Protection's locks, a locked layer, or Lock Container;
* a lane, a phase or a list of them without its whole flowchart;
* a BPMN pool, also one inside a container that would move;
* a shape that `shape.transfer_page` cannot carry.

All of it is one undo step, `Move to Sub-Process`. Both pages fit themselves in it when Auto Size is on.

### Tasks

A BPMN Task that `Create New` or Link to Existing gives a page, by a link added or replaced, becomes a collapsed sub-process in the same undo step, for a Task has no parts in BPMN. Its `BpmnActivityType` is then `Sub-Process` and `BpmnIsCollapsed` true, as Activity Type > Collapsed Sub-Process writes them. A Task whose Shape Data is locked, or whose rows are guarded, gets its link and stays a Task. A link added another way, by the Hyperlinks dialog, `hyperlink.add` or a file, turns nothing.

### The query

`process.subprocesses` answers for one page (by default the first page that is not a background):

* `shapes`: `{id, state, target, name, link, kind}` for each shape that leads to a page (`state` is `page`), names a page that is not there (`missing`) or another document (`document`). `name` is the page's name, or what the row names. `link` is the row's name. `kind` is `embedded`, `reusable` (a Call Activity) or null.
* `led_from`, only when `led_from` is true: the shapes of other pages whose sub-process page this is. It reads every page.
* `can`, only with `ids`: for `create`, `link` and `move`, null when the command would take the shapes, else why not. A lock, a lane, a pool and a drawing that holds 1,000 pages leave it null, and the command says so when it runs.

At most 1,000 shapes and 1,000 of `led_from` are listed, and `more` says when there are more.

### In the window

**The buttons.** The Process tab's Subprocess group runs `Create New`, `Link to Existing` and `Create from Selection` on the shapes selected, in the order they were selected. Each is greyed with the reason `can` gives. The window reads `process.subprocesses` once for each revision, page and selection. After `Create from Selection` the shape left is selected. After `Create New` the page on view stays, with the shape selected.

**Link to Existing** lists the pages that are not backgrounds, but not the page on view. A page that every selected shape has a visible link to is ticked. `Browse to Other Document...` adds the chosen file as a link's address (`hyperlink.add`), and `Edit Link...` opens the Hyperlinks dialog of the one selected shape.

**The marker.** A shape with a sub-process page shows a square of 14 points at every zoom, with an arrow. It stands 10 points inside the lower right corner of the shape's box on the screen, or right of the box when it is less than 48 points wide or 28 high. A box under 8 points on both sides has none. It is painted over the page and is in no file, print or picture.

* A click in a square of 24 points round its middle opens the page, with the Pointer Tool or in Presentation Mode, and a finger's tap does the same. A selection handle under the pointer wins. A drag from it moves the shape.
* It is a link to a screen reader, named `Open page "<name>"` and described by the shape's text. The markers of the selected shapes take the keyboard, and Enter or Space opens the page.
* The window draws at most 500 in a frame, the front shapes first, and none for a shape on a hidden layer.

**Deleting a page** from a page tab says how many shapes still link to it.

## The description, version and author of a process

Each page can say what its process is, in which version and by whom. The three are rows of the page's own Shape Data, so a text
field reads them ([Fields](clipboard.md#fields)) and every file type keeps them.

| Row | Label | Most characters | Lines |
|---|---|---|---|
| `Prop.BpmnDocumentation` | Description | 32,768 | several |
| `Prop.BpmnVersion` | Version | 255 | one |
| `Prop.BpmnAuthor` | Author | 255 | one |

* `bpmn.process {page?}` reads them. `held` is false when the page has none of the rows, and a row that is not there, or holds no
  value, is an empty text. A hidden row is read too. `bpmn` is true for a BPMN page: the drawing has the rule set `BPMN 2.0`, or
  the page holds a BPMN element.
* `bpmn.process_set {page?, description?, version?, author?}` changes those named, in one step **Process Properties**. The first
  change makes all three rows. An empty value clears one and keeps the row. A call that changes nothing makes no step.
* A value past its limit, and a line end in Version or Author, are refused in words, and nothing is written. Every line end of a
  description is held as one line feed.
* Nothing is filled in for you: no name from the system, no date and no count. The page's name is changed by `page.rename`.
* In the window, **Process Properties** shows and changes these values and the page's name, and the Shape Data window lists the
  three rows with nothing selected ([Window](window.md#containers-and-diagrams)).

## The documentation of a BPMN page

A documentation is stored as the text typed. An output that formats it reads it as Markdown, and all of them by one function, so they cannot differ. `bpmn.documentation` tells a program how a text is read. It is a query: it changes nothing and makes no undo step.

**Which text.** The row depends on what the call names. A hidden row is read too.

| Named | Row |
|---|---|
| a BPMN element (`Prop.BpmnElementType` and a BPMN category) or a flow | `Prop.BpmnDocumentation` of the shape |
| a lane of a pool | `Prop.BpmnPoolDocumentation` of the lane |
| no `id` | `Prop.BpmnDocumentation` of the page |

A row of that name on another shape is a text like any other. Such a shape, and one without the row, answer an empty `text` and no `blocks`. A shape or a page that is not there is refused. So is a text of more than 8 MiB.

### What is read

The text is CommonMark with the tables and the strikethrough of GitHub: headings, paragraphs, bold and italic text, code, quotes, lists, tables, links and lines across the page.

* A line end inside a paragraph is a line break, so a text typed as plain lines keeps its lines.
* A numbered list counts from its first number, whatever numbers follow.
* A list item is one text. A heading in it is bold, and a quote or a code block in it goes on the item's lines.
* Two fenced blocks of code stay two, with a blank line between them or none.
* A backslash before a mark shows the mark: `2\*3` is 2*3.

### The answer

`{id, page, text, blocks, plain, links_dropped, pictures}`. `text` is the stored text, and `id` is null for a page.

| `kind` | Other keys |
|---|---|
| `paragraph` | `runs`; `level` for a further paragraph of the list item above |
| `heading` | `level` from 1 to 6, `runs` |
| `quote`, `code` | `runs` |
| `list_item` | `level` from 0 to 8, `number` in a numbered list, `runs` |
| `rule` | `runs`, which is empty |
| `table` | `align` with `left`, `center` or `right` for each column, `header` with the runs of each cell, `rows` with such a list for each row |

A run is `{text, bold, italic, strike, code, link}`. A mark that is not set is left out. A line feed in `text` is a line break.

### What is held back

| In the text | Shown | Counted in |
|---|---|---|
| a link to an address that is not `http`, `https`, `ftp`, `ftps` or `mailto`, or that holds a blank or a control character. Also one that a click does not follow (a user part before the host, an invisible mark, also as percent sequences, no host) | its words, with no link | `links_dropped` |
| a picture | its alternative text; no picture is fetched, and none held in the text is decoded | `pictures` |
| an HTML tag | the characters typed; only `<br>` is a line break, and an empty `<a id="x"></a>` shows nothing | |
| an HTML comment | nothing | |

### Limits of a documentation

Past one of these the whole text is shown as typed, in paragraphs with their line breaks, and `plain` is true:

* 65,536 characters, a line end being one;
* 2,000 blocks, a code block being one;
* 32 quotes and lists inside each other;
* 4,096 table cells, or 63 columns in one table.

A text that would keep the reader busy with nothing to show is plain too: one that opens thousands of comments and closes none.

## Who does what in a BPMN drawing

A drawing has one list of resources, and an activity names resources of it in four roles: who does the work, who answers for it, who is asked before it and who is told after it. An activity is a Task, a Collapsed Sub-Process or an Expanded Sub-Process.

### The list of resources

A resource is a role, such as Clerk, or an entity, such as Finance. The list is kept in User-defined Cells of the document's sheet, which VSDX drawings, OpenDocument drawings and `.diacraft` files hold.

| Row | Holds |
|---|---|
| `User.BpmnResources` | the names in the order of the list, joined by `;` |
| `User.BpmnResource_<n>` | the name of the resource with the number *n* |
| `User.BpmnResource_<n>_Kind` | `Role` or `Entity`; another word is a role |
| `User.BpmnResourceNext` | the number of the next resource |

* A resource keeps its number when its name changes, and the number of a deleted resource is not given again. When the counter is missing, above 1,000,000 or not above every number in use, the next number is one more than the highest in use.
* A name has 1 to 100 characters after the blanks at both ends are taken off. It holds no `;` and no control character. Two resources cannot have one name in different letter case. The list holds at most 256.
* The numbered rows are the truth. A name in `User.BpmnResources` alone is a role, a name in a numbered row alone stands last, and the next edit of the list writes both alike.
* A row that is no resource stays in the drawing and is left out of the list: a name with a `;` in it, a name that another row has, a resource past 256 or a number above 1,000,000. An open counts such rows in one of its `warnings`.

### The roles of an activity

| Row | Label | Key of the answer |
|---|---|---|
| `Prop.BpmnResponsible` | Responsible | `responsible` |
| `Prop.BpmnAccountable` | Accountable | `accountable` |
| `Prop.BpmnConsulted` | Consulted | `consulted` |
| `Prop.BpmnInformed` | Informed | `informed` |

* The four rows are made together when a role is first given a name, after the other rows of the shape. A role set to nothing on an activity without the rows makes none. A row that is emptied stays.
* Each is a variable list whose `Format` is `GUARD(TheDoc!User.BpmnResources)`, so it offers the drawing's list. A row of a file that offers a list of its own is read all the same, and the first `bpmn.raci_set` on the activity gives it the drawing's list.
* A value is one name or several, at most 32, joined by `;`.
* A file of another program may write a value as a place in the row's list: `INDEX(n,Prop.<row>.Format)`. A place that the list does not have names nobody. No name and no error is shown, a save keeps the value, and `simulation.check` names the step in its `notes` when that leaves Responsible with no name.

### Edits of the list

`bpmn.resources` answers `{resources, unlisted}`. Each resource is `{resource, name, kind, used}`: its number, its name, `role` or `entity`, and how many activities name it. `unlisted` has `{name, used}` for each name that activities hold and the list lacks. The other three commands of the list answer the same beside what they did.

* **Another name** is written in each of the four rows that holds the old one, on every page, background pages and members of groups included. A name that activities hold and the list lacks can be given. An activity with both names then has it once. `changed` counts the activities rewritten.
* **A delete** of a resource that activities name is refused, with their number, unless `clear` is true. The answer's `entries` counts what went from the drawing's simulation with it.
* An activity on a locked layer, or one with `LockCustProp` on, refuses the whole edit when it would change. The refusal names the shape.
* An edit of the list keeps the names of every activity. A value that the edit would change, one that picks its name by a place in the list, is written back as a text, locked or not.
* Only the four rows are read and written. The same word in another text stays.

### Edits of the roles

`bpmn.raci_set` takes a role in one of three forms: the role itself with all of its names, `add` with names put at its end, or `remove` with names taken out. A role in two forms is refused. `add` and `remove` leave the other names of each activity, so activities that differ stay different.

A name is found in any letter case and written as the list spells it. A name that the list lacks is refused, except in `remove`. One shape that is no activity, one role past 32 names or one locked activity refuses the whole call.

`shapedata.set` follows the same rules on the four rows: it takes names of the list, parted by `;`, and does not add a name to it.

An activity pasted from another drawing keeps its names, and the paste adds none of them to the list. `unlisted` tells them.

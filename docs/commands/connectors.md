# Connector commands

<!-- generated: commands connectors -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `autoconnect.set` | AutoConnect | View > Visual Aids |  | on: boolean, true or false, the AutoConnect box of the drawing (View, Visual Aids, AutoConnect): on shows the arrows on a shape the pointer is over | edit |
| `autoconnect.settings` | AutoConnect Settings | View > Visual Aids |  | none | query |
| `connector.add` | Add Connector | Home > Tools |  | from: object, the begin: {id, point} for a shape, {id, x, y} for a place on a connector or a line, or {x, y} for a free place in inches. In {id, point}, point is the connection point's number from 0, optional. A shape with no point: the whole shape, whose sides the end takes as the shapes move. A shape that takes glue at its connection points only, such as a container or a lane, is refused with no point, and a Raised Bed is refused always. A connector or a line with no point is glued at the nearest of its connection points, or at the point of its path nearest the other end where it has none. {id, x, y} is glued at the point of its path nearest that place in inches, to the connection point it has there or to one added for the end. It is refused on any other shape, on the connector itself and where it would make a loop; to: object, the end, the same way; page: whole number, optional. The id of the page (default: the first page with the shapes named, else the first page that is not a background); stencil: text, optional, with master. The stencil of the connector master to draw, as shape.drop takes it; master: text or whole number, optional, with stencil. The id or the name of a connector master, as shape.drop takes it. The connector is an instance of it, made as its drop makes it, with its line, ends, texts, layers and data, and its two ends are then put as from and to say, in one undo step. Give stencil and master together or neither. A master that is no connector is refused, context adds nothing to it, and what a stencil checks of a connector's ends is checked as for a dropped one; snap: true or {zoom, scaling, view}, optional. Snap an end given as {x, y} by the document's Snap & Glue settings: onto a connection point it is glued to (snap.settings); context: text, optional, tool or flowchart. It is the Dynamic connector of the flowchart notation, with 8 pt centred text on the layer Connector (made if the page lacks it). The value tool is what the Connector tool sends: on a BPMN page it draws a BPMN flow. The value flowchart also takes from given as {x, y} with no to, the end 1 inch to the right of it and 1 inch below; bpmn_check: boolean, optional. Whether the flow that context tool draws is refused where BPMN allows none between the two shapes (default: true). With false it is made as a sequence flow, and notes holds the words of what it breaks | edit |
| `connector.autoconnect` | AutoConnect |  |  | from: whole number, the shape whose arrow is taken; direction: text, right, left, up or down, the side of the shape the added one goes; master: text or whole number, optional. The id or the name of a master to drop beside the shape, as shape.drop takes it. A copy of the shape, without its text, is made when this is left out; stencil: text, optional, the stencil of the master, as shape.drop takes it; existing: true or false, optional. A click on the arrow: join the nearest neighbour of the shape in that direction (see connector.neighbour) and make no shape, or make a copy when there is none (not with master or to); to: whole number, optional. A drag from the arrow onto a shape: join that shape wherever it is and make no shape (not with master or existing); to_point: whole number, optional. The connection point of the shape to to glue to. A shape with no point: the whole shape, as the shape from always is; at: array of two numbers [x, y], optional, paper inches. Where the drag was let go on the shape to: a drawn line is joined by a loose end at the place of its path nearest it (default: nearest the arrow, and not with to_point); page: whole number, optional. The id of the page (default: the first page with the shape); bpmn_check: boolean, optional. Whether a flow that BPMN forbids is refused, and no shape made (default: true). With false it is made as a sequence flow, and notes holds the words of what it breaks | edit |
| `connector.neighbour` | AutoConnect Neighbour |  |  | from: whole number, the shape whose arrow is taken; direction: text, right, left, up or down, the side of the shape; page: whole number, optional, the id of the page (default: the first page with the shape) | query |
| `connector.reconnect` | Reconnect Connector | Home > Tools |  | id: whole number, the connector; end: text, begin or end; target: object, where that end goes: {id, point}, {id, x, y} or {x, y}, as connector.add's from. A shape with no point: the whole shape. A connector or a line with no connection point named by {id} alone is glued at the point of its path nearest where this end is. An end whose LockBegin or LockEnd is set, and either end of a line whose LockWidth is set, is not moved: refused in words (glue still moves it with its shape); page: whole number, optional. The id of the page (default: the first page with the connector); snap: true or {zoom, scaling, view, hovered}, optional. Snap a target given as {x, y}, as connector.add's does. Its hovered is at most 3 places of shapes the pointer came near, [{shape, x, y}] with the last one first, along whose extension lines the target is pulled while the options for them are on; bpmn_check: boolean, optional. Whether the end of a BPMN flow is refused at a shape that BPMN does not let the flow join (default: true). With false it goes there, and notes holds the words of what it breaks | edit |
| `connector.reverse_ends` | Reverse Ends | Home > Tools | `Cmd+Alt+R` | id: whole number, optional, the connector or line to reverse (give id or ids, not both); ids: array of whole numbers, optional, the connectors and lines to reverse in one undo step, at most 5000. A shape that is no connector or line is left alone and listed in the result's skipped. One whose begin or end is protected (LockBegin or LockEnd) is left alone and listed in the result's locked; page: whole number, optional. The id of the page (default: the first page holding all the shapes named); bpmn_check: boolean, optional. Whether a BPMN flow that BPMN does not allow the other way round is left alone and listed in the result's forbidden (default: true). With false it is turned, and notes holds the words of what it breaks | edit |
| `page.routing` | Layout and Routing | Design > Layout |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.set_routing` | Page Routing | Design > Layout |  | style: text, optional, the page's routing style: right_angle, straight, org_chart, flowchart, tree, network, centre_to_centre or simple (RouteStyle). A style change routes again the connectors that follow the page and are set to reroute freely; direction: text, optional. For an org_chart, a flowchart, a tree or a simple style it is top_to_bottom (the default), left_to_right, bottom_to_top or right_to_left, and for a simple style level_first or upright_first too. With no style it turns the page's own style, and a style that takes none refuses it; separate: text, optional, which connectors running over each other are pushed apart: unrelated, all, none or by_style (LineAdjustFrom, written and kept, and not acted on); overlap: text, optional. Which nearby connectors may be laid over each other: by_style, all, none or related (LineAdjustTo, written and kept, and not acted on); appearance: text, optional, straight or curved, the look of connectors drawn after it (LineRouteExt). Connectors already there take it at their next route; plow: true or false, optional. Move other shapes away on drop (PlowCode: written and kept, and not acted on); split: true or false, optional. Enable connector splitting (PageShapeSplit: a shape dropped or moved onto a connector of the page splits it, see shape.drop); between_shapes: object, optional. The space between shapes as {x, y} in paper inches, each more than 0 and either alone (AvenueSizeX and AvenueSizeY, which the next route of a connector reads); shape_size: object, optional, the average shape size as {x, y} (BlockSizeX and BlockSizeY); connector_to_connector: object, optional. The least space between connectors as {x, y} (LineToLineX and LineToLineY, which no route reads, though the size of a line jump is worked from them); connector_to_shape: object, optional, the least space between connectors and shapes as {x, y} (LineToNodeX and LineToNodeY, which the next route reads); page: whole number, optional. The id of the page (default: the first page that is not a background). The cells the call names are written in one undo step, in the page's drawing units, and nothing else is: routes already made stay as they are, but for a change of style. Give the lengths of a page with a drawing scale in paper inches | edit |
<!-- end generated -->

## Results

| Command | Result |
|---|---|
| `autoconnect.set` | What `autoconnect.settings` answers. The drawing is changed (unsaved), and **no undo step is made** and no revision moves. Nothing changes when the box is as asked. A drawing whose extension data is of a version this build does not change is refused, with nothing changed |
| `autoconnect.settings` | `{on, held}`: whether AutoConnect is on for the drawing, as it is for one that holds nothing, and what the drawing holds, `false` or `null` for nothing |
| `connector.add` | `{page, id, begin, end, flow}`, each of `begin` and `end` `{id, point}` or `null`. `point` is `null` for the whole of a shape. `flow` is the kind of a BPMN flow, or `null`. With `snap` the answer has `snap`, `{from, to}`. With a `context`, `notes` names a locked layer `Connector` and tells a flow's kind, or what it breaks. With a `master` the answer has `master`, the master's name, and `notes` holds the drop's own words |
| `connector.autoconnect` | `{page, from, direction, created, id, connector, begin, end, flow, name, width, height, x, y}`. `flow` and `notes` are as for `connector.add`, with the drop's own words. `drop_on_page_scale` and `brought_with` are as [`shape.drop`](shapes.md#what-a-drop-takes-and-answers) gives them. With a shape made, `created` is true. With `existing` or `to` the shape was there: `created` is false and `name` null. One step, `Drop On Page` with a `master` or a drawn line as `to`, else `AutoConnect` |
| `connector.neighbour` | `{page, from, direction, neighbour}`: the shape a click on that arrow would join, `null` when it would make a copy. It writes nothing |
| `connector.reconnect` | As `connector.add` without `flow`, but its `snap` is that of the one end. An end of a BPMN flow is asked about. A drain pipe takes the size of the end it is glued to, or `notes` says why not |
| `connector.reverse_ends` | `{page, reversed, ids, says, locked?, skipped?, forbidden?, geometry_kept?, notes?}`, and for one shape reversed `id`, `begin` and `end` as `connector.reconnect` answers. A shape with no begin and end is listed in `skipped`, one with `LockBegin` or `LockEnd` on in `locked`, and one whose path it cannot read in `geometry_kept`. `forbidden` lists each flow that BPMN does not allow the other way round, as `{id, reason}`. A call that reverses none is refused in words |
| `page.routing` | `{page, style, direction, style_code, separate, overlap, appearance, line_jumps, plow, split, between_shapes, shape_size, connector_to_connector, connector_to_shape, held}`: the Layout and Routing tab's values, lengths in paper inches, and for each setting whether the page holds it |
| `page.set_routing` | What `page.routing` answers, and `routed`. One step; a call that changes nothing is none |

The connector commands of [the drawing commands' page](draw.md), `connector.style`, `connector.edit_path`, `connector.reset`,
`connector.line_jumps`, `connector.path` and `connector.reroute`, answer there and route as this page says.

## Connectors

* **`connector.add`** takes `from` and `to`, each a shape and a point `{id, point?}`, a place on a connector or a line `{id, x, y}`,
  or a place on the page `{x, y}`. It takes `page`, `snap` and `context`, `tool` or `flowchart`.
  Both ends at one connection point of one shape are refused in words, for the connector would have no length.
* **A connector of a stencil.** With `stencil` and `master`, both or neither, named as `shape.drop` names them, the connector is an instance of that master, made as its drop
  makes it: its line, ends, texts, layers and data. Its two ends are then put as `from` and `to` say and glued, with the same snap, in one step named Add Connector. A master that is
  not drawn along a line is refused in words. `context` adds nothing to it. What a stencil checks of a connector's ends is checked as for a dropped one. For example
  `connector.add {from: {id: 1}, to: {id: 2}, stencil: "uml-class", master: "uml-class.association"}` joins two classes with an Association.
* **`connector.reconnect`** takes `id`, `end` (`begin` or `end`) and `target`, of the same forms. An end with `LockBegin` or
  `LockEnd`, and either end of a line with `LockWidth`, is refused in words. So is an end moved onto the
  connection point the other end is at already.
* **`connector.reverse_ends`** takes `id` or `ids`, at most 5,000.

## AutoConnect

`connector.autoconnect {from, direction, master?, stencil?}` makes a shape beside `from` and joins the two.
`direction` is `right`, `left`, `up` or `down`.

* The shape is made by the functions the window's drop and duplicate use: a drop of `master`, from a built-in stencil or an opened
  file as `shape.drop` takes them, or else a copy of `from`.
* The copy has the look and the size of the shape and **not its text**, for a shape made by an arrow is made to be written in. A
  group is copied whole.
* It is moved beside the shape **in the direction of the arrow, its centre in line with the shape's, with a gap between the two
  boxes**. A shape's box is its box on the page, and a turned shape's is the box that holds it. A page-sized master's shape is not
  moved: it stays on the page's middle.
* The gap is the page's `AvenueSizeX` (right and left) or `AvenueSizeY` (up and down), which a published account has AutoConnect
  use, and three quarters of an inch where the page holds none.
* A connector is glued **from the whole of `from` to the whole of the shape made**, a copy or a
  master's, whether they have connection points or not. Side by side, it runs straight between the sides that face each other. It
  takes the page's style, and is routed. On a BPMN page it can be a flow.
* A shape glued to at its points only is refused, as `from` and as the shape a `master` would make.

A place that another shape of the page holds already is slid along to the next free one on the perpendicular. The
first 5,000 shapes of the page are looked at.

* **The containers that `from` stands in hold no place**, for the shape that is made may stand in them too. Such a container has the
  middle of `from` in its box. Of a cross-functional flowchart or a pool it is the frame, the lanes and the phases. So beside a Task
  of a lane the shape made is in line with it, in the same lane. Any other container is a shape like the rest.
* **The shape made joins the containers it then stands in**, as a shape dropped there does,
  and the connector goes by the two shapes. A classifier takes it by
  its box alone, as for a paste, so a shape made below a class is no item of it.
* Each slide is a shape's size and a gap, alternately to one side and the other, up to 8 times. So a second arrow on the same side
  makes a second shape beside the first, not on top of it. If all are taken, the shape goes to the first place.
* One undo step holds the shape, its move, the connector and, with Auto Size on, the growth of the page. It is **named Drop On
  Page when a `master` is named**, as the reference application names every click on a tile, and `AutoConnect` for a copy.
* The ids are above every id the session has given.
* `draw::autoconnect_centre` answers where the first place is for a shape of a size, for a window's preview. The window's flyout
  offers masters, and which ones is the window's (Quick Shapes).

**A click on an arrow.** `existing: true` is a click on an arrow. The shape joined is the **nearest neighbour** of
`from` in the arrow's direction, which `connector.neighbour` answers.

* It is a top-level shape of the page, not a connector, a guide or `from`, that lies **beyond that side of `from`'s box**: its near
  side is no nearer than the side.
* It **shares some of its extent across it**: the two boxes' ranges along the other axis overlap by more than nothing. A shape that
  is only diagonal is not "to the right".
* The nearest comes first. A tie goes to the one whose centre is nearer the line through `from`'s middle, then to the lower `ID`.
* It is a shape **whose whole a connector can be glued to**. A shape with no connection point, a group among them, is one. A shape
  whose layers allow no glue, one glued to at its points only, or one whose `Connection` section holds more than
  256 rows, is not.
* From a BPMN element, a BPMN element that no flow from it may join is passed over too, and the next nearest is the
  neighbour. A shape that is no BPMN element is never passed over for this.
* **When the nearest such shape is joined to `from` already** by a connector, either way round, **there is no neighbour**. The
  `Connect` rows of the page are read, the first 200,000. The click makes a copy. So a second click on the same arrow makes the next
  shape beside the first, never a second connector between the same two shapes. The shapes beyond are not looked at.
* With a neighbour, nothing moves and no shape is made. The connector is glued from the whole of `from` to the whole of the
  neighbour, by the page's style, and routed.
* **`to`** is a drag from an arrow let go on a shape: that shape, wherever it is, is joined the same way, at its `to_point` when one
  is named. The begin is glued to the whole of `from` in both cases. `to_point` needs `to`.
* A connector, `from` itself, a shape that is not there, and a point it has not (any point on a shape with none) are refused in
  words. The parameters `to` and `existing` do not go together, nor does either with `master` or `stencil`: they join a shape that
  is there.
* **A drawn line**, a one-dimensional shape of no master that is no connector, is no connector here. A drag
  let go on it joins it by **a loose end**.
  * `EndX` and `EndY` are numbers at the place of its path nearest where the drag was let go: `at`, in paper inches, or nearest the
    arrow when `at` is left out.
  * No connection point is made on the line, and the connector holds one `Connect` row, the begin's. So a move of the line leaves
    the end where it is.
  * `to_point` with `to` a drawn line still glues to that point. `at` goes with `to` and not with `to_point`.
  * A drawn line has no arrows of its own, and a click on an arrow never picks one. `created` is false for both.
* A part that no connector joins is refused in words as `from` or `to`, and is never a neighbour. These are a
  Raised Bed, and a pipe or a fitting of Drain, Waste and Vent Fittings.

**The drawing's AutoConnect box.** The View tab's AutoConnect box is the **drawing's**.

* **A drawing that holds nothing has it on.** `autoconnect.set {on: false}` writes `<autoconnect on="0"/>` into the drawing's
  extension data, the namespaced data every format carries: VSDX's solution part, `.odg`'s DiaCraft document file, the model of a
  `.diacraft` file.
* On takes it out again. So a drawing whose box is on holds nothing of it, and a file that never had it is the file it would have
  been.
* **The box is no undo step**: it is a setting of View, Visual Aids. So "unsaved, not undo"
  holds for it as for Dynamic Grid and the other Snap & Glue options. `autoconnect.set` makes the
  drawing unsaved, and undo and redo carry the setting across, so a box turned off stays off through an undo of an edit.
* The Snap and Glue switches keep their own part of the data.
* The command works whatever the box says: the box governs the window's arrows only.
* The **program-wide** setting over it, File, Options, Advanced, Enable AutoConnect, is the window's own, on at first and kept with
  your settings.

### AutoConnect in the window

* **The arrows.** With the box and the program's setting on, the Pointer Tool in use and nothing being dragged, **the pointer resting
  on a shape for 250 ms shows four arrows round it**. They show on a shape whose layers allow glue, **with or without a connection
  point**, but not on a group or a connector. **A BPMN element is a group and has them**, as any shape has.
* Each arrow is a small pale sky-blue triangle at the middle of each side of the box that holds the shape, and a deeper blue on the
  one the pointer is on. They are the theme tokens `auto_arrow` and `auto_arrow_hot`, each 3:1 or more on the page and on the
  canvas in both themes.
* A shape that is selected has them a little farther off, clear of its handles and its rotation handle. They stay while the pointer
  crosses from the shape to one of them.
* **A click on an arrow**, a press and a release within 4 points, is one `connector.autoconnect` with `existing: true`. The shape
  made is selected, or the connector when a neighbour was joined.
* **A drag from an arrow** shows the rubber line from the middle of the side to the pointer. It is green over what it would join,
  with the connection points marked as the Connector tool marks them.
* On release it is `connector.autoconnect` with `to`, and `to_point` when it was let go on a connection point. **Let go over bare
  page, or on the shape it began on, it makes nothing.** The Glue switch does not matter, for this is a command of its own.
* **The drag shows no words and no circle.** The desktop joins an arrow to a shape on the page by this drag from the arrow itself.
* **The flyout.** The pointer resting on an arrow for 400 ms opens it: up to four masters, as a strip across the arrow's direction.
  That is a column beside a left or right arrow and a row beyond an up or down one, which leaves the preview in view.
* The masters are **the Quick Shapes of the stencil the Shapes window shows** that are no connector and no part of a structure,
  the first four of them. Where the stencil has none, they are its first four such masters.
* Where the stencil feeds the strip nothing, as Arrow Shapes and the Cross-Functional Flowchart Shapes do, they are those of the
  first stencil of the window's list that feeds it.
* Each tile is drawn as the Shapes window draws it. The tile the pointer is on shows **a preview on the page** of the shape where
  `draw::autoconnect_centre` puts it, the master's outline fitted to its size, with the line that would join it.
* A click on a tile is `connector.autoconnect` with its `master`, and `stencil` for a stencil file, and the shape made is selected.
* The flyout stays 250 ms after the pointer leaves the arrow and the flyout. It goes with Escape and when a master is chosen, and is
  kept inside the drawing area.
* **A master dragged from the Shapes window onto an arrow**, which shows while the pointer is over the shape, is dropped the same
  way. **A part of a structure**, such as a Swimlane, a Separator, or a stencil file's container or list, **is dropped as a drop of
  it is and joined to nothing**. **So is a page-sized master.**

A master the page sizes (Zones - 4, Zones - 8, Frame, and a stencil file's
master that holds the same formulas) is known by the engine's drop of it on a copy of the drawing, never by its id.

* **Let go on an arrow, it is a `shape.drop`.** It stands on the page's middle at the page's size, no connector is made, it is
  selected, and the step is Drop On Page.
* **Pointed at in the flyout, its preview is that shape**, the page's size on the page's middle, with the figure read off a drop on a
  copy of the drawing, asked once for each tile and drawing.
* **A click on its tile** is `connector.autoconnect` with the master, as for any other: made there, joined, selected, and named Drop
  On Page. The connector's ends are.

**The keys.** With one shape selected:

* **Alt with an arrow key is a click on that arrow.**
* **Alt+Shift with an arrow key opens its flyout**, with the first master current. The arrow keys move between the masters: right
  and down go on, left and up go back, and the ends stay. Enter drops the current one, and Escape closes the flyout.
* A flyout opened by the keyboard is not taken over by the pointer.

**The View box.** Visual Aids, AutoConnect (window command `view.autoConnect {on?}`) shows the drawing's box, and each press is one
`autoconnect.set`. That is no undo step: the drawing is unsaved, and Ctrl+Z leaves the box as it was turned.

* It is greyed out, with the reason as its tip, **while the program-wide setting is off**. That setting is
  `window.enableAutoConnect {on?}`, on at first, the window's own and kept with your settings. The box Enable AutoConnect of
  File, Options, Advanced shows it.
* `ui.inspect` tells `autoConnect`: `program`, `drawing`, `arrows` (the shape whose arrows show) and `flyout` (its shape, side,
  masters and the one current).
* `ui.elements` names `autoconnect.arrow.<side>`, `autoconnect.flyout` and `autoconnect.flyout.<n>`.
* The delays, 250 and 400 ms, and the exact blues are DiaCraft's own, and so are the strip and the keys.
* **Not built:** reordering stencils, which reorders their Quick Shapes, and the arrows on a touch tap.

## A flow that BPMN forbids

A flow that [BPMN does not allow](diagrams.md#whether-bpmn-allows-a-flow) is refused when a command would draw it,
move an end of it or turn it round. The refusal is in the words of the tables there. It changes nothing, makes no undo step and
leaves the drawing's unsaved mark as it is.

| What is done | What is asked | What a refusal leaves |
|---|---|---|
| `connector.add` with the `context` `tool` | Whether a flow of any kind may join the two ends | No connector |
| `connector.autoconnect`, in each of its forms | The same | No connector and no shape |
| `connector.reconnect` of a flow | Whether the flow, of the kind it has, may go to that shape | The end where it was |
| `connector.reverse_ends` | Each flow, the other way round | That flow as it was, in `forbidden`. The others are turned. A call that turns none is refused in the words for the first flow |
| Sequence Flow and Message Flow in a flow's right-click menu | Whether the flow may be of that kind where it is | The kind it has. The item can be chosen all the same |
| A shape dropped or moved onto a flow | Whether both parts may be flows of its kind | The shape where it was put and the flow whole. `notes` says why |

* **A loose end is asked nothing.** The rules about the other end hold, and those that compare the two wait. An end let go on the
  paper is never refused, nor is one put back on its own shape.
* **An event or a task that the command itself makes or drops has no kind:** its trigger, its result or its task type is None. A
  rule that asks for one of these does not hold against it. So the arrow of an event-based gateway makes an intermediate event, and
  no end event.
* **These are never refused:**
  * a connector that is no flow: one with an end at a shape that is no BPMN element, and one drawn without a `context` or with
    `flowchart`;
  * an association;
  * the kind of a flow written as a value, with `shapedata.set`, `sheet.set_cell` or the Shape Data window, and a change of a shape
    at its end;
  * a move of a shape to another pool or sub-process, a layout, an open, an import, a paste, a duplicate, an undo and a redo.
* A flow that BPMN forbids and that is on the page stays as it is, and is saved.
* **`bpmn_check`** is for a program. It is a parameter of the four connector commands and `true` when it is left out. With `false`
  they do what they are asked: a pair that no flow may join gets a sequence flow, and `notes` holds the words of what is broken.
  The window never sends it.
* **A page past the limits of [`bpmn.graph`](diagrams.md#the-process-of-a-bpmn-page)** is not asked about. A flow drawn there is
  a sequence flow, and `notes` says `This page is too large for the BPMN check of flows.` A split is made there without a word.
* **The error has four fields for a program**, beside its words:

  | Field | What it is |
  |---|---|
  | `reason` | The fixed word of the rule, as `out_of_end` |
  | `kind` | `sequence` or `message`: the flow that the rule is about |
  | `from` | The `ID` of the shape at its begin, or `null` |
  | `to` | The `ID` of the shape at its end, or `null` for a loose end and for a shape that the command was to make |

  They stand in the answer of [the control channel](../control-protocol.md#requests-and-answers), in a tool's result over
  [MCP](../mcp.md#tool-errors-are-results) and on a line of standard error of [the command line](../cli.md#when-a-step-fails). A step
  of `command.batch` gives them too.

## What a connector holds

**The Dynamic connector.** `connector.add` takes `context`: `tool`, which the window's Connector tool sends on every
drag, whatever stencils are open or on view, and `flowchart`, for a program.

* Both give the connector 8 pt centred text and put it on the layer **Connector**, made if the page lacks it, and on no active layer.
  A locked layer is passed over and said in `notes`, and the connector then joins the active layers.
* Its ends, route, line and marks are as without a context: the page's route, a solid line, no mark at the begin, and a solid head at
  the end.
* With `flowchart`, a `from` given as `{x, y}` and no `to` takes the end 1 inch right and 1 inch below, as the reference application's
  drop of its Dynamic connector does (35.92 mm).
* Without a context a connector takes neither the text size nor the layer: it joins the active layers.
* The connector `connector.autoconnect` makes holds the same text and layer as the tool's, whether the command makes the shape it
  goes to or joins one that is there. A theme sets no text size over it. The connectors of an import and of a layout take neither.

**A flow on a BPMN page.** On a [BPMN page](diagrams.md#the-description-version-and-author-of-a-process), `connector.add` with the
`context` `tool` and `connector.autoconnect` draw a BPMN flow when each end is at a BPMN element or loose.

* An end at any other shape, a drawn line and a connector among them, gives the plain connector of other drawings. So does
  `connector.add` without a `context`, or with `flowchart`, on every page.
* **The kind** is the first of sequence flow, message flow and association that
  [BPMN allows between the two ends](diagrams.md#whether-bpmn-allows-a-flow).
* Two shapes that BPMN joins by no flow get none: the command is refused.
* **A BPMN shape that AutoConnect makes from a BPMN shape** joins the pool, the lane or the sub-process that it stands in, as any
  shape it makes does. For the question whether BPMN allows the flow, it counts as in the pool and the sub-process
  of `from`, unless it stands in others. A sequence flow to a shape that so hangs over the edge of the pool
  is drawn, and `notes` says `The new shape lies outside the pool.`
* The flow has the category, the Shape Data, the right-click menu and the look of the Sequence Flow master, set to its kind.
  It holds no master. Its text, its layer and its theme are those of any connector of the tool.
* All of it is in the command's own undo step.
* `flow` in the answer is `sequence`, `message` or `association`, and `null` for a plain connector. `notes` says
  `Drawn as a message flow, since the two shapes are in different pools.` or `Drawn as an association.`, and the window's status bar
  shows the same words. A sequence flow is drawn without a word.
* A flow with no description of its own gets its kind as one, in the alt text's description row: `Sequence flow`, `Message flow` or
  `Association`. A formula follows `BpmnConnectingObjectType`, and a screen reader is told the word. A flow that is dropped from a
  stencil has no such word.

**The window asks before it sends.** While an end is dragged, and as the strip of shapes opens, the window asks the engine whether
[BPMN allows](diagrams.md#whether-bpmn-allows-a-flow) the flow. Where it does not, the window says why and sends no command.

* **A dragged end**, of the Connector tool, an AutoConnect arrow or a flow's handle: the engine is asked once as the end comes onto a
  shape. Over a shape it may not join, a red outline goes round the shape and a barred circle stands by the pointer, with no mark of glue.
  The status bar says the reason while the pointer is there. Letting go there makes nothing, and a flow's end goes back.
* **The strip of AutoConnect** dims a shape that BPMN would not let join. Its tip and its accessible description give the reason,
  and a click or Enter says it in the status bar.
* A click on an arrow, or its key, is sent as ever, and the status bar says the command's refusal.
* A screen reader is told the words of a refusal as well.

**A connector** is a shape with no master, one-dimensional.

* `Width`, `Angle`, `PinX`, `PinY` and `LocPinX` hold the creation formulas, `Height` is 0, and the begin is at (0, `LocPinY`) of its
  own frame. `EndArrow` is 4.
* `ObjType` 2 and `GlueType` 2 make it a connector the reference application routes again.
* A `User` row `DiaCraftRoute` marks a connector as one DiaCraft made. A connector read from a VSDX file has none, and is routed again
  only as [the rule for routing again](#when-a-connector-is-routed-again) says.
* The `.odg` reader gives every connector it reads the marker, as one DiaCraft may route again.
* Its label (`TxtPinX`, `TxtPinY`, `TxtAngle`, `TextBkgnd`) follows [the rule for labels](#the-label).

**How an end holds its glue.** An end glued to connection point `IX` `n - 1` of shape `S` holds
`PAR(PNT(Sheet.S!Connections.Xn, Sheet.S!Connections.Yn))` in both its cells.

* It has a `Connect` row: `FromPart` 9 for the begin and 12 for the end, `ToPart` 100 plus `IX`. A recalculation moves the end with
  the shape.
* An end glued to the whole of a shape (`ToPart` 3) holds `_WALKGLUE(...)`, in a file and in a connector made here.
  The calculator cannot work it out.
* The engine puts such an end where [the rule for a whole shape](#where-an-end-on-a-whole-shape-goes) says, as the cached value of its cells, and the
  formula stays as the file had it.

### A wide arrow

A connector of a draw.io file with `shape=flexArrow`, `arrowConnector`, `arrow` or `link` is drawn as draw.io draws it:
a wide arrow, or two lines side by side. It stays a connector, with its glue, its route and its label.

* The first `Geometry` section is the route, with `NoFill` 1 and `NoLine` 1. The second is the outline, whose places are formulas of
  the route's rows, of the line's weight and of these `User` rows.

| `User` row | What it holds |
|---|---|
| `DiaCraftBlock` | `arrow`, `link`, or `straight` for draw.io's plain `arrow`, which goes from end to end past every bend |
| `DiaCraftBlockRounded` | 1 when the outer side of each bend is round |
| `DiaCraftBlockWidth` | How wide the body is, or how far apart the two lines are |
| `DiaCraftBlockBeginSize`, `DiaCraftBlockEndSize` | The size of each head: the head is three times as long, and the line's weight longer |
| `DiaCraftBlockBeginWidth`, `DiaCraftBlockEndWidth` | How much wider than the body each head is, less the line's weight |

* A head shows at each end that has an arrow (`BeginArrow` and `EndArrow` above 0). It is a triangle whatever the arrow is.
* The body grows by what the line's weight passes 0.01 inch by, and the outline keeps half that weight clear of the route's ends.
* The `Scratch` section holds the lengths of the heads, the direction of each leg and the corner at each bend.
* **The outline is made again with every route.** Whatever writes the rows of the route (a shape that moves, a leg moved by hand,
  Reverse Ends, Reset Connector) gives the outline as many rows as the bends need.
* A curved connector's outline runs along short lines that follow the curve, each about 0.08 inch and about 192 at the most. The
  curve is cut where a head begins, so that the base of the head stands on it, as draw.io cuts it.
* A route of more than 512 points has no outline and is drawn as a plain connector.
* `ConLineJumpCode` is 1: a wide arrow takes no line jump.
* **The width** has a control handle, `Controls.DiaCraftBlockWidth`, a quarter of the way along the first leg. A drag of it sets the
  width to twice its distance from the leg. The Size & Position window sets it too.

### The route

Is the right-angle rule.

* Z for ends that face each other, its middle leg half way between them, except as [the rule for where a Z turns](#where-a-z-turns) says.
* L for a corner ahead of both, C for ends that leave the same way, and a detour by a standoff otherwise.
* **The lengths of a route are lengths on paper**, so that a drawing looks the same at any drawing scale. The standoff is a quarter
  inch, and no less than the page's Connector to shape (`LineToNodeX` for a leg along x, `LineToNodeY` along y). A way
  goes a quarter inch past what it goes round, and a bend costs half an inch.
* **Rule 6:** a route that would double back is replaced by a bridge between the two standoff points, with the shortest standoffs that
  keep it clear of itself. Which side a detour goes round is the first of equal cost, and fixed. Ends at the same point are a
  connector of no length.
* **Rule 7:** a way round the boxes of the shapes the ends are glued to, in place of any of those that goes through one
  ([below](#round-the-glued-shapes)).
* A connector's style may make the route one straight leg, or a curve drawn through this one.
* The route is written as `Geometry` rows of constants, `MoveTo` then `LineTo`, in the connector's own frame. It is written **by the
  command**, after the page is recalculated, and not by a recalculation hook.
* A route has no repeated vertex and no zero-length leg. It has no leg that goes out along a line and comes straight back along it,
  which a viewer draws as one line with a second arrowhead on it.
* The one exception is a connector whose two ends are the same point, which is two equal points, for no leg is left to point an
  arrowhead along.
* The first row is the begin, at (0, `LocPinY`) of the connector's own frame, and the last is the end, at (`Width`, `LocPinY`).
  `EndArrow` is 4 and there is no `BeginArrow`.

#### Round the glued shapes

**Rule 7. A route leaves each end the way out of its connection point, and goes round the shapes it is glued to.**

* The way out of the point is read from its `DirX` and `DirY` ([below](#the-way-an-end-leaves)), carried through the shape's turns,
  flips and groups to the page and snapped to an axis. A flip or a turn of the shape changes it with the point. A point with none leaves
  the way rule 1 gives.
* Rules 1 to 6 know the ends and not the shapes under them. Alone, they could lay a leg across a shape that a flip carried a point
  behind, or hook over its top by a standoff, which is across it.
* A connector or a line has no box here: see [An end on a line](#an-end-on-a-line).
* So the two boxes the ends stand on are known: those of [the drawn outline](#the-outline-of-a-shape-with-no-point), carried through the
  shape's turns, a quadrilateral and not its holding box.
* A route of rules 1 to 6 that no leg of enters a box is kept.
* Otherwise the route is **the shortest way round**: out of each end by a standoff, then three middle legs, across, along, across, or
  the reverse.
* Their lines are chosen from the middle between the two standoff points, each standoff point's own line, a standoff past each box's
  edges and past both standoff points.
* The middle legs keep an eighth of an inch from the boxes (`LineToNode`), and the first and the last leg stand on their boxes.
* The price is the length and half an inch for each bend, the same as rule 6, and the first of equal prices wins, in a fixed order.
* A way round with a flaw, a leg doubling back or two legs over each other, is not a candidate.
* An end inside its own box (a point at the middle of a shape), or leaving it inwards, has no box to leave, and that box is no
  obstacle. When no way round is clear, as when the shapes overlap, the route of rules 1 to 6 stands.
* A point inside the box near a side is routed from that side, with the box as an obstacle. The piece from the
  point to the side lies along the first leg, so it adds no bend. The second pass searches from the side too.
* This first route considers only the two glued shapes. The curve of a curved connector is drawn through that route.
* For a top-level right-angle connector with DiaCraft's route marker, a second pass can go round other placeable shapes during an edit:
  see [Routes past other shapes](#routes-past-other-shapes).

#### The way an end leaves

An ordinary connection point (`Type` 0) faces **into** its shape: the point on the right side of a box has `DirX`
-1 and `DirY` 0. An end glued to it leaves the opposite way, turned with the shape, on the nearest axis.

* The points of a drawing made with DiaCraft 0.3.0 or before face out of their shape. Such a drawing keeps its cells, and its lines go
  as they did. The box of the shape says which way is out: of the direction and its opposite, the one that leaves the box by
  the shorter way. That holds for a point on the box, inside it or outside it. A point on the box so leaves it at once.
* The direction is taken as written where both ways are as long, and where it runs along the side the point stands on.
* A point in the exact middle of the box has no way of its own, whatever its direction: its end is a free end of rule 1.
* Every point DiaCraft makes faces into its shape: of a doubled edge, a text box, an opened `.odg`, `.drawio`, DOT, GraphML or Mermaid file.
  A saved `.odg` says the way out again, as the format has it.
* A point that faces no way (both 0) leaves its shape's box outward through the side it stands on. The four points of a UML Class,
  Interface or Enumeration are such points, and so are the points of an ellipse or a diamond.
* At a corner, it leaves by the side that faces the connector's other end. No route starts or arrives along its own shape's edge.
* A point inside the box that faces no way, within a quarter of the box's width or height of a side, leaves by that side. Within a
  quarter of two sides, it leaves by the nearer one, and at one distance by the side that faces the connector's other end more. The
  side points of a Semi-circle and a Semi-ellipse are such points.
* A symbol drawn as open lines, such as an AC source or a battery, has a box like any other shape. So has a drawn open path of more than
  one segment. Their points leave by its sides.
* A point farther inside that faces no way has no way of its own, and its end is a free end of rule 1.
* An end glued to the whole of a shape that stands on such a point leaves the same way.
* A point of a connector or another line with two ends has [ways of its own](#an-end-on-a-line). So has a point well inside the box of an
  open path.

#### An end on a line

An end glued to a point of a connector or a line comes in from the side of the line that gives the shorter route
with fewer corners. It ends exactly on the point, and the route does not run along the line.

* The end may come in by each of the four ways that does not run along the line where the point is. A way runs along the line when it
  goes less than 1 across for every 4 along it.
  * On a leg, the end comes in from either side of it.
  * At a corner, it comes in from the two outer sides, and at an open end of the line from the three that the line leaves free.
  * On a slanted line it may come in by any way, and on a curve by the direction the curve has there.
* A point that faces a way keeps that way.
* **The line keeps no distance to itself.** The box of its frame is no obstacle to an end on it, and rule 7 goes round the shape at the
  other end only.
* Rules 1 to 7 make a route for each way, and for each pair of ways where both ends are on lines. The price is the one of rule 6. An
  end that is free, at the other end, may set out by any way too.
* A route that runs along the line is taken only where every other does too. A connector from a shape in line with the line turns off
  before the line starts, and goes beside it.
* Of two routes at one price, the one that crosses the line less often wins, and then the one on the side of the other end.
* The [second pass](#routes-past-other-shapes) searches from the same ways.
* A one-dimensional shape with a closed outline, such as a wall or a block arrow, is gone round as a box is.

#### Where a Z turns

A Z whose two ends are both glued to connection points that face no way and stand on their shapes' boxes turns near
one of the two shapes, not half way between them. The points of a UML Class, an ellipse or a diamond are such points.

* Its middle leg lies half the page's space between shapes out of one end, along that end's way out: `AvenueSizeY` / 2 for a level
  leg and `AvenueSizeX` / 2 for an upright one.
* That is 0.1875 in at the US value of 0.375 in, and 3.75 mm at the metric 7.5 mm. A UML Class drawing that the File view makes holds 1
  in between shapes, so its lines turn 0.5 in out.
* The two cells are read as `page.routing` answers them, and one over one inch of paper reads as one inch. The distance to the shapes
  (`LineToNodeX`, `LineToNodeY`) plays no part.
* The leg stays near the begin, unless the two shapes' boxes, seen along the middle leg, stand at most 0.25 in apart or overlap by
  less than 0.25 in. Then it stays near the end.
* Where half the distance between the two ends is less than the turn distance, the leg is half way.
* A Z between the wholes of two shapes that joins turns the same distance out of the
  begin, whichever shape that is and however the boxes stand. It is a right-angle connector's, and no `.odg` drawing's.
* Every other Z is half way too. That is one with an end on a point that faces a way (a Basic Flowchart Process), one with a free end,
  and one with an end glued to the whole of a shape by any other rule.
* Two differences from the reference application are known and left as they are. It turns a UML Class's line about 0.06 in farther
  from the shape, and it turns a line between two Process shapes near the upper one.

#### What reads a route

**The routes an edit writes are read in the same edit.** A command routes the connectors it moved again and writes
their rows, and the label cells with them, after the recalculation of the edit.

* A cell may read a route: a shape tied to a connector by `PNTX(PAR(POINTALONGPATH(Sheet.N!Geometry1.Path, ...)))`, or a text that
  shows its length. After it writes the routes, the edit works out the cells that read any cell of each connector's first `Geometry`
  section.
* A reader may take the whole path, as `POINTALONGPATH` does, or one cell of it: `Sheet.N!Geometry1.X2`, the `Y` of the last row, a
  cell of the connector that reads its own `Geometry1.X3`. Readers of the label cells written with the route count too, and so does
  what reads those.
* That is worked out within the steps left of the edit's routing, and nowhere else.
* The cells written are taken as holding the values written to them, and are not worked out. The commit counts only when something
  reads them, so an edit on a page where nothing reads a route makes no more commits.
* A route is written whole, so the commit names the section and not its cells. A reader of one cell is listed under the section as
  well as under the cell, for a reference to a `Geometry` cell only.
* So it is found whatever row it names, a row the route gained as much as one it lost. A reader of a row the route does not have holds
  what a full evaluation gives: the error of a row that is not there.
* A tied shape follows its connector in the edit that moved it, and one undo takes both back.
* **The same holds for the other places a route is written after the recalculation**, each worked out as one commit in the budget a
  commit has when no edit shares one:
  * a leg moved by hand: `connector.edit_path`, with the label cells and `ConFixedCode` it writes;
  * the hops the jump pass gives a connector or takes from it: the connectors a move crosses, `connector.line_jumps`, a delete.
* Past the steps it has, an edit that is not a refit of a group is no refusal: what reads a route holds what it held. A refit of a
  group, which refuses past its steps, refuses here too.

### The label

A connector DiaCraft made starts with an upright label. On a straight or right-angle connector it is halfway along
the total path length. On a curved one it is at the middle of the middle leg of the route its curve is drawn through,
and with an even count of legs on the longer central one.

* A Text Block drag by hand sets a fraction of that length and a signed offset, positive to the left from source to target.
* A turn of the label by its handle keeps the directed heading when the connector reroutes.
* An angle written in `TxtAngle`, in the ShapeSheet or with `sheet.set_cell`, is kept in the connector's frame too, and `0` or an emptied
  cell puts the label upright again.
* On a curved connector a resize of the label sets the fraction and the offset too. Both are measured along the route the curve is
  drawn through, and a reroute puts the label there again.
* A change of the style keeps a moved label at the same share and offset. Swap Ends turns both over. A route past other shapes does
  not move a label a person put on a curve.
* A save as `.diacraft`, VSDX or `.odg` and a reopen keep a moved label. A connector read from `.odg` is one DiaCraft made where it
  holds the rows of the label's place, `User.DiaCraftTextFraction` and `User.DiaCraftTextLeft`.
* When alignment for a while flattens a hand-edited three-leg bend, the drawing keeps the middle leg's position along the aligned
  segment. Separating the ends restores the bend, also after a save as `.diacraft` and a reopen while aligned.
* `TxtPinX` and `TxtPinY` locate the pin in the connector frame. Imported anchors keep their format's own placement.
* The label stays centred on the pin when its words change. Where its width follows the words (a formula in `TxtWidth`), a route
  writes `TxtLocPinX` as `TxtWidth*0.5` and not as a number.
* **A draw.io file's label always holds an imported anchor**, half along the route and on the line where the file says nothing else.
  So a later route keeps it where the file had it, and does not move it to the middle leg.
* A Text Block drag of such a label writes the anchor again, at the share of the route, the distance to the left and the offset it was
  dragged to.
* `TxtPinX` or `TxtPinY` written as a number, in the ShapeSheet or with `sheet.set_cell`, moves the label as a drag to that place
  does. The share, the distance to the left and, for an imported anchor, the offset are recorded, and later routes keep them.
* A connector that holds an imported anchor, the four `User.DiaCraftLabel*` rows, keeps the angle its text has, a formula or a nonzero
  value, when it is routed again. So a label a draw.io file laid along its line keeps following the line by its
  formula, and a turn a person gives it afterwards stays.
* A connector of a file with no anchor uses the middle leg, or the longer central leg for an even count.
* **A pin that a formula drives keeps the formula.** The number goes to the cell a `SETATREF` names, or to the control cell a plain
  reference reads. A connector master drives its pin from the `TextPosition` control, so the yellow handle goes with the text.
* Only a pin with no formula, or with the formula it is created with (`Width*0.5`, `Height*0.5`), is written over. Any other formula,
  `BOUND` too, is kept and places the text.
* **A cell that drives a pin is the handle a person drags.** So places it only when the route takes another shape in the
  connector's frame, and never when the same edit wrote it.
* A drag of the handle stays, and a change of the words or a move of the whole connector leaves it.
* A handle off the automatic places (the middle of the middle leg, halfway along the path) keeps its share of the route's length and
  its offset to the left of the way. Both are measured on the route as the command found it. One on an automatic place goes to the
  place the route gives.
* **The label has a text background that hides the line under it**: `TextBkgnd` `#FFFFFF`, painted as a rectangle hugging the text.
  It is given once, to a connector with no `TextBkgnd` of its own: a cell a person or a file gave it stays, 0 (no background) too, and so
  does a background it inherits.
* It is written for a connector DiaCraft made whenever it is routed. For a connector of a file, it is written only when
  routes it again and it has text. The text cells of any other connector of a file are not touched.
* A cell that already holds the value is not written, and a guarded cell stays.

## Glue

How an end of a connector is glued: to a connection point, to the whole of a shape, or to a place on a connector or a line.
A connector glued to two shapes is a member of each container that holds both.

### What an end is glued to

**An end that names a shape and no `point` is glued to the whole of the shape**, whether the shape has connection points or
not. An end that names a `point` is glued to that point.

* It holds for `connector.add`, `connector.reconnect` and `connector.autoconnect`, so for the window, a program and MCP alike.
* An end on a point stays on it. An end on the whole of a shape takes the side that faces the other end, and takes another when the
  shapes move.
* A connector or a line has no whole to glue to. With no `point`, an end takes the nearest of the connection points it has, or a
  place on its path when it has none.
* DiaCraft names the points itself for the lines of an org chart and of a brainstorming topic, so they
  stand at points that face each other.
* **In the window**, a connector end dragged (the Connector tool, an AutoConnect arrow or an end handle) shows what a release
  would glue. Over a shape, away from its points, a green outline goes round the whole shape. Within 10 screen points of a
  connection point, that point is marked. The release glues what is shown.

**A shape glued to at its points only.** A shape whose `GlueType` holds 8 takes no glue to its whole. A BPMN pool or
expanded sub-process, a lane, the frame of a cross-functional flowchart and a container that Insert › Container makes hold it.

* An end with no `point` is refused in words ("shape 4 takes glue at its connection points only: name one, or give a place"), and
  nothing changes. With a `point` it is glued. A lane has no point, and its frame has.
* AutoConnect glues to the whole of a shape. So it refuses such a shape as `from`, as `to` with no `to_point` and as the shape a
  `master` would make, and `connector.neighbour` passes over it. The window shows no arrows on it.
* In the window, an end let go on such a shape away from its points stays where it is let go, with no glue and no message.
* Such a shape dropped on a connector does not split it, and `notes` says why.
* Glue that a drawing or an import holds already is kept.
* **A row of a UML class stands for its class.** A Member and a Separator (`User.msvShapeCategories`) hold `GlueType` 8 and have no
  connection point. An end let go on one is glued to the whole of the class that holds it, and the answer names the class.
  * This holds for a drag in the window and for the shape numbers of `connector.add`, `connector.reconnect`, `connector.autoconnect`
    and `connector.neighbour`. The class is the neighbour of a click on an arrow, never a row of it.
  * The arrows round a row belong to its class: the connector begins at the class, and the shape an arrow makes stands beside it.
  * A row on no class takes the end itself. Glue that a drawing holds on a row stays there.

**A shape that takes no glue.** No connector joins a Raised Bed. `connector.add` and `connector.reconnect` refuse it in words,
with or without a `point`. A place over the bed is a free place, and a plant that stands on the bed takes glue. A bed may hold a
connection point of its own: an end let go there with `snap` is not pulled to it and stays free. The window shows no outline and no
mark on a bed. A connector of an older drawing that is glued to a bed stays glued and follows it.

### The whole of a shape

**What glue to the whole of a shape is.** A target `{id}` with no `point` gives the end `ToPart` 3 and
`ToCell` `PinX`, the glue a file's dynamic (whole-shape) end has.

* The end's two cells hold the `_WALKGLUE` formulas with its place as their result, and its trigger cell names the shape.
  Why.
* The engine places the end as it places the end of a connector a file holds.
* **The end is put by the rule that puts every whole-shape end, once when the connector is made and again each time either shape
  changes.** So the connector made and the connector moved agree.
* A connector DiaCraft makes carries `User.DiaCraftRoute`, which is also what keys on. Is for connectors of
  `.odg` drawings only.
* For a right-angle connector between two boxes on a slant or side by side, the end is where puts it on
  the side of the shape's box.
* Otherwise it is at the connection point nearest the other end, or, on a shape with none, at the point of the outline the shape draws
  nearest it.
* The way the route leaves is the normal of the side of the box the end is nearest.
* **Known limit:** the reference application's rule for such an end is not measured. Its end may stay where DiaCraft's slides along a
  side.
* A `point` named on a shape with none is refused ("shape 7 has no connection point 0"), and nothing is made.
* **A connector or a line named as a target is glued at the point of its path nearest the end, by a connection point added there**.
* A line whose `User.GlueToLine` is true holds the end on its own line instead. A shape whose layers allow no glue is
  refused.
* The answer's `begin` and `end` are `{id, point: null}` for such an end. The shape becomes placeable as for any glue.
* `connector.reconnect` moves only the end it is asked to move. An other end glued to a point, or free, stays where it is
  ([ROTATE-1D-1](shapes.md)).
* An other end glued to the whole of a shape is put again once the moved end is glued to a shape. So it is when the
  moved end was glued and is let go at a free place, because its place depends on that end. An end that was free and stays free leaves
  it as it was.
* A shape dropped on such a connector splits it. The first part's end glued to the whole of a shape is put again against the dropped
  shape, where a connector made in one step begins.
* A connector glued begin then end, or end then begin, has the ends that `connector.add` gives it and that a move of either shape
  leaves.
* It is one undo step with the connector. A `.diacraft` file, a VSDX file and an `.odg` file keep the glue. A VSDX save holds the end
  as a `Connect` row with the `_WALKGLUE` end cells and the trigger.
* **The Connector tool, the drag of an end and AutoConnect glue to the whole of a shape with no point too**: a group, or a plain box of
  a file. The arrows show on a plain box, and a click joins its nearest neighbour.
* **A connector from a shape to itself goes round a corner of it.** An end glued to the whole of the shape goes to the middle of a
  side: the right side for the begin and the top for the end, or the next side where the other end already is.
* At the place nearest the other end, both would be on one point, and the connector would have no length.

**An end glued to the whole of a shape is saved as the reference application writes it.** That application rebuilds glue
from the formulas of the end cells when it loads a file. It drops, without a word, a `Connect` row whose end cell holds no glue
formula.

* An end with the `_WALKGLUE` formulas, and a trigger cell holding an `_XFTRIGGER` that names the target, stays glued there and moves
  with the target. With the end formulas and no trigger, nothing stays glued.
* **So the end holds:**
  * in both its cells, `_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)` for the begin and
    `_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)` for the end, its own trigger first;
  * as their result, the place the engine put the end at, a length with no unit;
  * in its trigger cell (`BegTrigger` or `EndTrigger`), `_XFTRIGGER(Sheet.<target>!EventXFMod)` holding 2;
  * beside them, the `Connect` row.
* DiaCraft cannot work out `_WALKGLUE`, so it keeps the formula and writes the end's value by its own rule. A connector
  made here is, to the engine, the connector of a file that holds such an end: it moves, copies, groups and deletes by the same rules.
* **The cells are the model's.** These write them with the glue:
  * `connector.add`, and `connector.reconnect`, where an end glued to the whole of another shape names that shape in its trigger;
  * AutoConnect, the Connector tool and the drag of an end;
  * Change Shape when it glues an end to the whole of a shape;
  * a halving of connection points that leaves an end none to take.
* A save into the VSDX file a drawing was opened from, and a save from the model, write what the model holds.
* **A connector of DiaCraft's that holds the glue as plain places is given the formulas and the triggers when it is saved to a VSDX
  type**, on every page. The `.odg` and draw.io readers give such connectors, and both hold `User.DiaCraftRoute`. (An `.odg` of
  DiaCraft's holds the formulas and the triggers its drawing had, for an end that no other program moved.) So a connector
  pasted or copied from such a drawing into a VSDX drawing holds plain places too.
* **Saved across**, from an `.odg`, a `.diacraft` file or a drawing not saved before, the copy the writer is given has them. The
  drawing becomes the model its file reads as.
* **Saved into the VSDX file it was opened from, or from that file to another VSDX file**, a Save after any change gives them, and so
  does a Save As with or without one.
* The drawing holds the cells from then on. That is no undo step, and an undo to an earlier version followed by a save gives them
  again.
* These are left as they are: an end that holds a formula already (a file's own `_WALKGLUE` among them), a trigger that holds one,
  point glue and a free end. A trigger cell with no formula keeps what DiaCraft does not know in it.
* **A VSDX file opened and saved with no edit is written as it was read.**
* **Only DiaCraft's ends are given them.** **A file's own connector, one with no route marker, keeps the end cells and the triggers the
  other program wrote, on every save route**, a Save As through `.diacraft` among them.
* A person's edit that glues an end of such a connector to the whole of a shape (`connector.reconnect`, say) writes the formulas of
  that end, as it does for any end. The end they did not touch stays as the file had it.
* A move of the shape an end is glued to places the end as it always did, and leaves its cell a plain place.
* **A connector in a group goes the whole way round the four formats.** An `.odg` carries the glue formula of an end in DiaCraft's
  data, because the markup cannot say it.
* The model holds a member's ends in its group's frame, where the file holds them in the page's, for a `draw:g` has no frame of its
  own. The writer carries a member's ends in the page's frame, which the reader takes the group's corner off like the markup's.
* So the file is written and reads back with the formulas, the triggers and the places the model had: in a group, in a group in a
  group, and outside one.
* An end let go of, or glued to a point, leaves its trigger as it is.
* **Point glue is as it always was:** `PAR` and `PNT` formulas, and no trigger.
* **Not settled:** a connector whose other end is free or glued to a point holds no trigger for that end, though `_WALKGLUE` names
  both triggers. A connector a file holds usually has one for each end. Whether that matters is not measured.

### Where an end on a whole shape goes

An end glued to the whole of a shape is put by the engine. That covers `ToPart` 3, or a connection point whose
cells the calculator cannot work out, and the glue to the whole of a shape that `connector.add` makes.

* It is put when a command changes its shape, the connector's other shape, or the glue of the connector's other end. It goes to the
  connection point of the shape nearest the connector's other end. A connector carried whole with its shapes
  is not placed anew: its ends stay where they stood on them.
* A shape with no connection point has the outline it draws for the place, and the end goes to the point of it nearest the other end.
  On an ellipse, a triangle or a rounded shape, the end is on the curve and
  not at a corner of its box.
* When both ends are glued to the whole of a shape, the pair of places, one on each, with the least distance between them is taken.
  The outline point is the one nearest the middle of the other shape's box.
* A right-angle connector between two boxes on a slant or side by side takes [rules of its own](#on-a-slant-or-side-by-side)
  instead.
* **A file's centre-to-centre straight line** has its whole ends where a line leaves the outline,
  as files hold them. That is the line between the centres of the two shapes, or the one from a shape's centre to the other end.
* The way the route leaves it is the connection point's, or the outward normal of the side of the box it is on. At a corner, it is the
  side that faces the other end.
* An end whose cells the calculator can work out, such as `PAR(PNT(Sheet.n!PinX,Sheet.n!PinY))`, is the calculator's, and the engine
  does nothing to it.
* The place is written as the cached value of both end cells under the `Evaluation` origin. The formula, `BegTrigger` and `EndTrigger`
  are as the file had them, and what reads the ends is worked out after.
* An end of a connector read from an `.odg` glued to the whole of a shape holds plain values. A save across to a VSDX type gives it the
  `_WALKGLUE` formulas.
* It is placed although the connector carries `User.DiaCraftRoute`, by a rule of its own and not by this one.
* Ends are placed even while the page's `DynamicsOff` is 1, which only stops reroutes.
* The connection points of the shapes the ends are glued to are read once for the edit, within 65,536 rows for all of them. A shape
  past them is placed on as a shape with no connection point is.
* The places are on the page, and the end cells are in the frame of the connector's parent. So a connector in a group has the place
  carried into the group's frame.
* A connector is placed when a shape it is glued to is changed, or when it is **strictly inside** a shape the command changed. It is
  not placed when the command names the connector itself.

**An `.odg` end glued to a whole shape.** It covers an end of a connector of an `.odg` drawing glued to the whole of a
shape: one the `.odg` reader read, or any connector of a drawing that came from an `.odg` file, which carries `User.DiaCraftRoute`.

* The end goes where LibreOffice puts it, for LibreOffice places such an end itself whenever it loads the file.
* It goes to one of the shape's four standard points, rows 0 to 3 as the reader made them, never to a point the shape lists of its
  own. Where those do not stand at the middles of four sides, as a BPMN task's do not, or are fewer than four, the middles of the
  sides of the shape's frame are taken.
* A `standard` or `curve` connector takes the pair of points whose right-angled route is best:
  * not across a gap narrower than 1.02 cm;
  * then keeping 0.5 cm from both shapes;
  * then the shortest, a route of one bend counted 1.5 cm longer, and one that leaves a shape by less than 0.51 cm 1.5 cm longer
    again.
* A `line` connector takes the pair with the least of two distances along the axes: from the start's point to the middle of the end
  shape, and from the end's point to the start's. A `lines` connector takes the same from the points 0.51 cm out.
* With the other end glued to a point, the whole end takes the point the same rules pick beside it. With it free, a standard connector
  takes the nearest point that the free end lies 0.51 cm beyond, and a straight one the nearest.
* Where the reference application's dynamic glue and LibreOffice differ, the `.odg` follows LibreOffice's, for LibreOffice draws the
  file.
* Stays the rule for every other connector, DiaCraft's own included, which carry the same `User.DiaCraftRoute`.
* It is also the rule where the two rules here do not hold: a whole end of a connector from a point or a free place, one between two
  boxes that overlap, and the ends a split makes.
* A connector of an `.odg` drawing that was saved as another file and opened again is not one of these. Nor is a connector of a
  VSDX drawing saved as an `.odg`: it has no `User.DiaCraftRoute`, and its ends go where they went before the save.

### On a slant or side by side

**A right-angle connector glued to the whole of two boxes takes one bend on a slant. Side by side, it
takes one straight leg between shapes with no connection point, and goes from side middle to side middle between others.** Both rules
hold when both ends of a right-angle connector are glued to the whole of two shapes whose boxes stand square to the page. A straight,
curved or centre-to-centre connector takes neither.

* **A line nobody routes takes them by the page, not by its own style.** That is a line with no `User.DiaCraftRoute` whose `ObjType`
  does not say routable: a wave, a zigzag, a curve or another figure drawn along a line, a drawn line, a line a
  file holds as no connector. Its `ShapeRouteStyle`, such as the 16 that keeps a reroute off a figure, says nothing about where its
  ends go. So on a right-angle page a wavy connector ends where the Connector tool's connector does.
  * A dimension keeps its own style, and so the places nearest each other: it measures between the places it is glued to.
  * On a page whose routing style is straight, curved or centre to centre, these lines take the places of that style.
  * Opening a drawing moves no end. The ends move when a shape they are glued to moves.

* **On a slant**: the boxes are apart on both axes, or apart on one and touching on the other.
  * The begin leaves its box from the middle of the top or bottom side that faces the other box, where the boxes are more than 0.375
    in apart up and down.
  * Where they are 0.375 in or less apart up and down, or touch, it leaves from the left or right side that faces the other box,
    however near they are across.
  * The end is at the middle of the side of its box that meets the begin's leg in one bend.
  * 0.375 in is the page's default `AvenueSize`. Whether the edge follows that cell is not read.
  * On a shape that has connection points, the place is the point that stands at that middle: a text box's four points, the
    Basic Rectangle's. A shape whose points stand elsewhere keeps. On a shape that has none, it is on its box.
* **Side by side**: the boxes share a stretch of one axis and are apart on the other, one above the other or one beside
  the other. What the shapes hold decides the line, not how long the stretch is.
  * **Neither shape has a connection point**, as two boxes drawn with the Rectangle tool: one straight leg through the middle of the
    shared stretch, between the sides that face each other. A shape that fills its box only in places has its end moved along the leg
    onto the outline it draws.
  * **At least one has.** The ends are at the middles of sides. Of two boxes one above the other, call the one whose middle lies
    farther right R, and the other L:
    1. R's middle is not over L: one bend, out of L's right side and into the top or the bottom of R, whichever faces L.
    2. Else, L's middle is not over R: one bend, out of R's left side and into the top or the bottom of L.
    3. Else, each middle is over the other box, a side's line included: from the top of the lower box to the bottom of the upper one.
       That is one straight leg where the middles line up, and a Z where they do not. Its middle leg is near the begin.
  * Of two boxes one beside the other, R is the one whose middle lies higher. A top stands for a right side and a bottom for a left one.
  * Which end is the begin, and which shape was made first, changes no side. It changes only the end the Z turns near.
  * Middles a millionth of a drawing unit apart or less line up, and a middle that near a side's line is on it.
  * An end is on the point that stands at the middle of its side. A shape with points but none there leaves both ends to the facing
    points. For a connector a file holds that the VSDX application routes, it leaves them.
  * A shape with no point is glued to at the middle of its side, where it draws its outline there. A triangle draws nothing at the
    middles of two of its box's sides. Beside a shape with points, it keeps the straight leg.
* **On the outline**. Each end of the side-by-side leg goes along it, from its box side, to the first place where
  the leg's line meets the outline the shape draws.
  * The outline is the shape's `Geometry` paths, as selection and glue to a line read them. So a leg to a diamond, a circle or a
    triangle ends at its edge, and not in the air beside it.
  * A group's outline is its members', less a member that paints nothing, such as a name box with no line and no fill. So the leg
    meets the diamond of a BPMN gateway.
  * A shape whose outline fills its box keeps the place on its box to the last digit.
  * These keep their box: a shape whose `ShapeFixedCode` holds 128 (glue to its alignment box), a shape that draws no path, a group of
    more than 256 shapes, and an outline of more than 512 pieces.
  * An end is near its side within a quarter of its box's extent along the leg. The line through the middle of the stretch is kept
    when both ends are near.
  * Otherwise the leg takes, of the lines through the corners of the outlines inside the stretch (at most 32), the one whose deeper end
    is least deep, when both its ends are near.
  * With none, a connector DiaCraft draws, or a line nobody routes, goes to the facing points, and a connector a file
    holds that the VSDX application routes takes the rules of boxes that overlap.
  * A drawn box 1 in high beside a diamond with no point, raised 0.2 in, meets the diamond 0.2 in inside its box.
  * The end leaves along the leg, toward the other end, so the route stays one straight leg.
* **Facing points**. They hold for a connector DiaCraft draws and for a line nobody routes, in two cases. A shape has points but none at the middle of the
  side names. Or no line of the shared stretch meets both outlines near their sides. Each end then goes to a
  connection point on the side of its box that faces the other shape.
  * Of all such pairs, the two nearest each other are taken, the first of equals. The route then goes round the shapes from those
    points, and no end leaves by the side that faces away.
  * A shape with points but none on its facing side offers those not on the side that faces away. A shape with no point offers the
    place of its facing side nearest the middle of the other box.
  * A shape whose points all stand on the side that faces away leaves the ends to the rules of boxes that overlap.
  * An end glued to a named connection point keeps that point.
* Boxes that overlap, or touch at a corner, keep.
* A connector of an `.odg` file, and every connector of a drawing that came from one, keeps where it carries
  `User.DiaCraftRoute`, for LibreOffice places those ends whenever it opens the file.

### The outline of a shape with no point

The outline of a shape with no connection point, is the outline it draws. That is what its
`Geometry` sections and its members' draw, read it, with members that paint nothing left out.

* So an end glued to the whole of an ellipse, a triangle, a diamond or a rounded shape is on the curve, at the point of it nearest the
  other end. It is not at a corner of its box, where nothing is drawn. For two whole ends, it is the point of the pair.
* A shape that draws its box where the end is nearest has the box's place, with a corner's choice of the side that faces the other end.
* The box is `Width` by `Height` in its own frame, carried to the page through its poses and its groups'. It is kept, as for,
  for:
  * a shape whose `ShapeFixedCode` holds 128, documented as a flag that makes a connector glue to a shape's alignment box in place of
    its perimeter;
  * one that draws no path, a group of more than 256 shapes, and an outline of more than 512 pieces.
* The way the route leaves the place is the outward normal of the side of the box it is nearest. A connection point stands on the box
  of its shape.

### Glue to a connector or a line

**A connector's end glues to another connector or to a line, at a place on it.** `connector.add` and `connector.reconnect`
take a further form of an end, `{id, x, y}`, in paper inches on the page.

* The end is glued to the connector or line `id` at **the point of its drawn path nearest** (`x`, `y`).
* A connector DiaCraft routed is read as the route it wrote, and a line jump is no part of it. Any other path is read as it is drawn,
  and a curve is flattened, so the nearest point of a curved connector is on the curve.
* A place within 1E-6 inch of a connection point the shape has already, an added one or its master's, is glued to that point and adds
  none. So a second end let go at the place of an added point takes it.
* On a shape that is not one-dimensional the form is refused in words ("a place is glued to on a connector or a line only"), and
  nothing is made.
* **`{id}` with no `point` on a connector or a line that has no connection point** is glued at the point of its path nearest a place:
  the end's place for `connector.reconnect`, and the connector's other end for `connector.add`.
* A line whose `User.GlueToLine` is true keeps the own rule.
* The answer's `begin` or `end` is `{id, point}` with the row's number, as for any point glue. The two commands make one undo step with
  the row.
* **In the window**, a connector or a line is a target for an end that is dragged or made: the Connector tool's end and a dragged end.
  * The connection point within reach wins, as for any shape.
  * Else the point of its path within reach of a line (5 points) is marked as a connection point is, and a release glues there.
  * The connector that is dragged is never its own target, and nothing glues with Glue to Connection points off.
* **Not built:** the Connector tool started on a connector, AutoConnect, and the Connection Point tool on a connector.

**The row.** The place adds a row to the target's **own** `Connection` section, made when it has none, never its master's.
It is numbered one past the largest number the section holds, a row that marks an inherited point as deleted among them. A shape
whose section the sheet deleted takes the row, and the points it was given stay deleted.

* `X` and `Y` are **plain values in the target's own frame**. A connector's frame is a line's: `Width` its length, `Angle` the
  direction from its begin to its end, and its begin the frame's origin.
* `DirX`, `DirY`, `Type` and `AutoGen` are 0, and no other cell of the target changes.
* **Its `ObjType` is not written**: the placeable flag is for two-dimensional shapes.
* The end is glued to the row by point glue, exactly as to any connection point. Its two cells hold
  `PAR(PNT(Sheet.T!Connections.X<n>,Sheet.T!Connections.Y<n>))`.
* The page's `Connect` row has `ToPart` 100 plus the row's number and `ToCell` `Connections.X<n>`, and the end has no trigger cell.

**What is refused**, in words and with nothing changed:

* the target is the connector itself;
* the target's own ends are glued, directly or through other connectors, to the connector: a loop, for each would read the other's
  cells;
* the target holds 4,096 connection points already;
* the target's layers allow no glue;
* the connector's end is locked;
* the path of the target cannot be read: a path of more than 65,536 pieces, or of more than 400 rows of a shape that is not a
  connector DiaCraft made.

**A connector glued to a connector follows it.** These rules stand until the reference application's behaviour is
measured.

* An edit may change the target's route or frame: it is moved, routed again, stretched, turned, flipped or reversed.
* Then **each row of the target that holds plain values and that an end is glued to is placed again**, in the same edit, before the
  connectors glued to the target are routed.
* The row keeps the share of the target's path length that it had on the target's path as the edit found it. When the edit swapped
  the target's ends, it takes 1 minus that share, so a Reverse Ends leaves the glued end where it is on the page.
* The values are written in the target's frame as the edit leaves it.
* A row that holds a formula is left as it is, and no marker cell is written. A draw.io file's rows hold formulas of the target's
  width and height, and so do a master's points.
* **The connectors glued to the target are then routed, in rounds**, as the chains of a draw.io page are placed.
  * Each round routes the connectors whose targets are done.
  * The rows of those that have followers are placed again on the routes just made.
  * The ends of the followers are worked out from them **before any line jump is made**, and the next round routes the followers.
  * A loop a file holds is routed together, and a chain is cut at 64 rounds.
* Every try counts against the 10,000 routes an edit may make. A connector past
  it keeps its route and is listed, as a connector left by the limit is.
* A connector with a fixed route follows its end square.
* The one undo step of the edit takes the rows, the ends and the routes back.

**The own point of a flow.** A Sequence Flow, a Message Flow and an Association of the BPMN stencil have a connection
point of their own, in the middle. Their masters have it beside the line, facing one way.

* **What stands on that point is on the line.** That is a connector with an end glued there, or a shape whose pin is glued there, such
  as the envelope of a message flow. The flow then holds the point half way along its path, by a formula of the path, facing no way.
  So an end comes in [from either side](#an-end-on-a-line), and an envelope goes where the line goes.
* The formula is written in the flow's own `Connection` row, in the undo step of the edit that glues the end or the pin.
* **The point is on the line before anything stands on it.** A command that picks a connection point finds it half way along the line,
  and so do the snapping and the mark of the window. The flow's cells do not change until something is glued there.
* A drawing may hold an end or a pin at the point its flow's master has. The next edit puts it on the line, when the edit moves the
  flow, a shape that the flow is glued to, or what stands on the point.
* **An export of such a drawing to BPMN** writes each association as that edit would draw it. It changes nothing in the drawing.
* These flows keep the point they have:
  * one whose point a person moved;
  * one on a locked layer;
  * one that DiaCraft does not route, such as a flow of another application's file.

### Routed again elsewhere

**A connector DiaCraft makes is one the reference application routes.**

* A one-dimensional shape that is no connector never reroutes there, and its glued ends follow their targets by their formulas. Its
  legs tilt when a shape moves, and its arrowhead stops short of the shape.
* **A connector is a one-dimensional shape whose effective `ObjType` holds the routable flag 2 and not 4.** A connector with no master
  and no `ObjType` of its own reads the root style's 0.
* **So a connector holds `ObjType` 2 and `GlueType` 2**, plain values of its own.
* `GlueType` 2 allows dynamic glue, glue to the whole of a shape. A 0 gives that only to the reference application's own dynamic
  connector. The routable one-dimensional shapes of the sample files hold it on 17,268 of 17,359.
* `connector.add`, the Connector tool, AutoConnect, a dropped connector master and the connectors a layout makes have them.
* Both VSDX writers, a save into the file and a save from the model, write what the model holds. An `.odg` carries them in DiaCraft's
  data (`diacraft:cells`), as it carries every cell it cannot say.
* **A connector of DiaCraft's that lacks them**, one the `.odg` reader read, which holds `User.DiaCraftRoute`, **is not given them
  when DiaCraft routes it again.**
* **It is given them when the drawing is saved across to a VSDX type**, from a `.diacraft` file, an `.odg` or a drawing not saved
  before. They go in the copy the writer is given, after which the drawing is the model its file reads as.
* **A Save As of a drawing from a VSDX file to a VSDX type gives them too**, over its own file or another, with or without a change.
  * Every connector of DiaCraft's that lacks them, on every page, is given them in the drawing itself. The drawing holds them from then
    on, so a Save into the file written keeps them.
  * The Save As adds no undo step. An undo goes back to an earlier drawing, which lacks them, a Save then writes what that drawing
    holds, and the next Save As gives them again.
* **Left as they are:**
  * a shape with no route marker: a file's own connector, routable by its master already, and a file's plain line, which the reference
    application does not route;
  * a fixed one-dimensional figure, which is never routed and so holds neither cell;
  * a connector whose `ObjType` holds flag 1, 2 or 4 (a placement chosen already) or a formula of its own;
  * a `GlueType` that reads anything but 0 or holds a formula of its own.
* **A VSDX file opened and saved with no edit is written as it was read.** A Save into the file does not give the cells to a connector
  that lacks them, even where it gives that connector its whole-shape glue formulas. The one exception is a connector
  whose `ID` the page of the file does not hold, such as one pasted from an `.odg` drawing. That Save gives it the cells. The drawing
  holds them from then on, and no undo step is added, as after a Save As.
* **DiaCraft reads neither cell.** Its routing takes a connector by its route marker and its glue, so a
  file read back routes as the drawing did.
* **Not settled:** whether the cells alone are enough, or the reference application asks for the master its own connector is an
  instance of.

### Connections a file's formulas make

A shape glued to another by its own formulas is connected to it, even when the page holds no
`Connect` element for the pair.

- One kind is a 1-D end whose two cells are `PAR(PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk))`: one connection for
  each end.
- The other is a 2-D shape whose `PinX` and `PinY` are `LOCTOPAR(PNT(...), Sheet.T!..., ...)`, bare or picked by `PNTX` and
  `PNTY` with an offset. That is one connection, `FromCell` `PinX`. Its `Angle` adds a second (`FromCell` `Angle`) when it is
  an `ANGLETOPAR` in `T`'s frame.
- Opening a VSDX, `.diacraft` or `.odg` file adds a **derived** connection for each such glue that no `Connect` row of the page
  records for the same end, pin or angle. It does so on a shape of the page, to a Connection row the target has, its own or
  its master's.
- Opening a [BPMN model](file.md#bpmn-models) glues the envelope of a message flow so, by its pin to the flow's own point.
- An event is glued so to the task or the collapsed sub-process it is attached to.
- **Group and ungroup, a paste and a duplicate keep the glue of a pin** whose target goes along. A copy made without its target
  stands by itself, with plain numbers in its pin.
- Every command and query reads it as it reads the file's. That covers a move of the shape glued to and its undo,
  `connector.reconnect` (which replaces it with a connection of its own), the glue `connector.add` and the others answer
  with, routing and layout.
- **A save to a VSDX type or to `.diacraft` writes no derived connection**, as the reference application's own saves leave
  pin glue out. The formulas are written, and the next open works it out again.
- An `.odg` save writes a connector end's glue as the file's glue, which its reopen reads as the file's. It keeps a pin's and
  an angle's glue formulas (an angle of 0 too) and a line's connection points in DiaCraft's data, so its reopen works their
  connections out again.

### An end that could not be worked out

**An edit is refused for an end that it broke, and never for an end that was broken before it** (ours).

* A drawing of another program can glue a connector to a connection point that the shape does not have. DiaCraft opens it. Once the
  end is worked out, its two cells hold an error beside the numbers that the file gave.
* An end was broken before the edit when its cells held that error, or its glue named a point, or a shape, that the drawing did not
  have. Each end of a connector is judged by itself.
* A connector of DiaCraft's (`User.DiaCraftRoute`, which the `.odg` reader gives every connector) with such an end keeps its cells and
  its route. The other connectors of the page are routed, and the edit is made. A theme, a move, a connector style, Reset Connector,
  Re-Layout Page and Change Shape are edits of this kind. The end that is whole still follows its shape by its formulas.
* An edit that breaks an end is refused in words, with nothing changed: "the ends of connector 3 could not be worked out". A formula
  typed on an end cell is such an edit.
* The glue is not mended. `connector.reconnect` of the broken end to a point of a shape mends the connector, and it is routed again.
  So does an edit that gives the shape the point that the end names, such as a connection point that is added.

## Connector styles

What a connector draws is read from `ShapeRouteStyle` and `ConLineRouteExt`, and from the page's `RouteStyle` and
`LineRouteExt` where the connector's is 0.

* Style 2 is **straight**: the two ends joined by one leg that is level, upright or slanted.
* Style 16 is **centre to centre**: one straight stretch from the begin to the end. A connector takes the style from its own cell,
  its master's or the page's. It is the style **Straight** writes on a connector.
  * A file's connector of that style that draws a straight line is made again when an end moved, whatever its `ConFixedCode` says,
    with line jumps where the page has them. Its rows are a `MoveTo` and a `LineTo` in numbers.
  * It draws a straight line when its first `Geometry` section, its own and no member's, is one open stroke of rows in numbers. Every
    other section follows the first by a formula naming `Geometry1`, as a handle for its words does. Its box is its ends'. In a
    stroke of two rows in a box with a fixed height or width, a plain share of the box (`Width*0.5`, `Height`) counts as a number where
    one value at least is a number. The line figures of DiaCraft's own stencils, whose rows are shares of a box that is their ends',
    keep their rows.
  * A line with members is made again like any other, and its members follow by their own formulas.
  * A line that is level or upright, or nearly so, may stand in a box of a fixed height or width, of either sign. Its path is level
    anywhere in that box, or runs in one straight stretch from the begin to the end. It takes the run of its ends once an end moves:
    `Height` becomes `GUARD(EndY-BeginY)`, or `Width` `GUARD(EndX-BeginX)`, and its path starts at 0.
  * A figure drawn along a line (one its members alone draw, one with a height of its own, one with formulas in its rows, or a closed
    outline) keeps its rows, and so does an arc.
  * A connector whose rows are not all numbers is drawn straight again too, where it was the one straight leg between its ends and its
    rows stop short of them after the move. A line whose formulas follow the ends keeps its formulas.
  * A connector that was one straight leg from its begin to its end and goes with a shape it is glued to changes the numbers of its rows
    alone. Nothing of its label is written.
  * A connector that has the style from its page, is set to reroute as needed, on crossover or never, and has corners, keeps them. Its
    route follows its ends square.
  * A connector DiaCraft made of that style, or one a command is about, is routed straight.
* Any other style is right angle: flowchart, tree, network and the simple styles, as routes them.
* Appearance 2 on a style that is not straight is **curved**.
* **`connector.style`** with `ids` writes on each `ShapeRouteStyle` and `ConLineRouteExt`: 1 and 1 (right angle), 16 and 1
  (straight), or 1 and 2 (curved). It undoes a hand edit, `ConFixedCode` 3 becoming 0, and routes them again. A leg moved by hand
  does not keep its place.
* With no `ids`, the choice is the page's. It writes `RouteStyle` and `LineRouteExt`: 1 and 1 (right angle), 16 and 1 (straight),
  or 1 and 2 (curved). No other cell of the page changes, the line jump cells among them.
  * The connectors that take their look from the page **take the chosen one at once**, in the same step. They are routed again.
  * A connector keeps its route where the look is the same, as for Right Angle on a page with no style. It keeps it where it has a
    style and an appearance of its own, and on a locked layer.
  * **A connector with corners placed by hand keeps them**, and so does one set to reroute as needed or never. A hand edit is the
    setting on crossover. A choice for the page does not throw hand work away, as another style of the page does not. The same
    choice with the connector selected undoes the hand edit.
  * Connectors drawn afterwards take the page's style.
  * The answer's `styled` counts the connectors that took the chosen look.
  * DiaCraft writes no `ConFixedCode` on them: it reads 4, 5 and 6 as 0 and keeps them.
  * A page that holds 2 is straight too, and the menu marks Straight Lines for it.
* The undo step is **Right-Angle Connector**, **Straight Connector** or **Curved Connector**, with `ids` or without, and that of Reset
  Connector is **Reroute Connector**. The other connector styles make the step "Connector style".
* A connector that has the style already and no hand edit is left alone, and a call that changes nothing is no undo step. A shape
  that is not a connector is refused in words.

A curved connector is saved as a `MoveTo` and one `NURBSTo` row of degree 3, drawn from the vertices of its
right-angle route. Repeated points, and points between their neighbours, are dropped first.

* A route of one leg has the begin, a quarter and three quarters along the leg, and the end as control points.
* A route of one bend has the begin, a quarter along the first leg, the corner, three quarters along the last leg, and the end.
* A longer route has the begin, every corner and the end, and the midpoint of each leg more than five times as long as the shorter
  of its neighbouring legs.
* The knots are four 0s, then one for each control point past the fourth, each the one before plus a third of the distance between
  two control points three places apart. The weights are 1. `E` is `NURBS(...)` in lengths (types 1, 1), with `U` `NURBS`.
* A route of no length is a `LineTo`.
* The curve cuts the corners of the route inside it. It does not avoid shapes, and the route it is drawn through goes round the glued
  shapes (rule 7). What reads a route reads a curve of one straight leg as that leg.
* **A curved connector of a draw.io file** (`curved=1`) **opens as the same cubic** of its route, so it looks the same before and
  after something routes it again.
* **A curved connector set never to reroute** keeps its points as a right-angle one does. When a shape it is glued to moves, its ends
  and the legs that touch them move, and it is drawn as the cubic of those points.

## A path edited by hand

A right-angle route's legs are its level and upright pieces, counted from the begin. `connector.edit_path {id, leg,
to}` moves one to the line `to`, in inches on the page: a height for a level leg, a place along x for an upright one.

* A leg that is not at an end takes its two corners with it, so the legs before and after stretch.
* **A leg at an end cannot leave its connection point, so the route gets a jog.** It goes on out along the leg for the standoff of,
  or a third of the leg where it is shorter, then across to the line, and on along it. A route of one leg moved across
  is a Z of five legs.
* **The glued ends do not move.** Points that repeat or lie between their neighbours are dropped.
* A place that would fold the path back on itself, a leg doubling back or two legs over each other, or make it longer than 64
  points, is refused in words (`fold back`) and changes nothing. A leg on the line already is no edit.
* The edit writes the route as constants in the connector's own frame, with the **last row's `X` as `Width*1`**, as the last row of
  a file's fixed route has it. So the end of the route stays on the end of the connector when its shapes move.
* It **writes `ConFixedCode` 3 locally**, places the label and rebuilds the jumps, as one undo step.
* A route with `ConFixedCode` 1, 2 or 3 is not routed again when its shapes move, or when a command moves the connector itself, but
  for the crossing says. The ends follow, and the route follows them square: its interior corners
  stay where they were on the page, and its end legs stretch along their own direction.
* **When both ends of a connector move by one vector, its path is carried as it is, whatever the command names**, and
  `ConFixedCode` keeps its value.
* A straight or curved connector, a connector inside a group, and a route with a slanted leg have no legs to move, and are refused in
  words.
* **Reset Connector** (`connector.reset {ids}`) writes `ConFixedCode` 0 locally, so a master's 3 is overridden, and routes the
  connector by its style, whether or not it had been edited. A connector that comes out as it was is no change and no undo step.
* `connector.reconnect` of a connector whose code is 3 writes 0 with the glue it is given, for ends moved so have a
  route of their own.
* `draw::connector_path` gives a window the corners, the style, whether the path was edited by hand, and whether it can be
  (`editable`).

**Snapping a path edited by hand.** `connector.edit_path` takes `snap`: `true`, or `{zoom, scaling, view}`, the words of
a place. Other values are refused in words.

* **The place the snap pulls is the middle of the leg**, the middle of its two corners, on the line `to` asks for. **It moves along
  the one axis the leg can move on**: y for a level leg and x for an upright one. A place on the line the
  leg travels along pulls it too.
* So the grid, the ruler's ticks, the guides and the places of other shapes (connection points, vertices) pull the leg's line as
  they pull a point put down. The alignment lines of other shapes pull nothing, so a leg is not lined up with the edge of another
  shape.
* **The line the snap gives is the line the leg goes to.** `to` and `snap` are in the answer, `snap` as the other commands tell it.
  A snap that gives the line the leg lies on already is no edit and no undo step.
* The Snap switch off, or the window's Alt held, makes it do nothing. `draw::leg_subject` makes the place and the axis, so the
  window's preview and the command land alike.

## Reroute

`connector.reroute {ids, mode}` writes the Reroute list into `ConFixedCode`, locally, so a master's value is
overridden. It is one undo step with nothing else: `freely` 0, `as_needed` 1, `never` 2, `on_crossover` 3.

* A connector that has the setting already is not written. A 4, 5 or 6 reads as freely and is left as it is.
* A file's centre-to-centre straight line follows its ends whatever the setting.
* The command **routes nothing**. The path a connector has stays until a change of the shapes it is glued to asks for another, for
  the list is a property and not a command. Reset Connector is the reroute that acts at once.
* **What the settings do when a shape the connector is glued to moves:**
  * 0 routes it again.
  * 2 never does, even when a leg passes through the shape: the ends follow, and the route follows them square.
  * **1 and 3 keep the route unless a leg of it would pass through a shape the connector is glued to, and then make a route** by the
    connector's style (rules 1 to 7). They keep their setting: a route made so is not a hand edit undone, so the 3
    stays.
* *A leg passes through a shape* when it enters the box of the shape at an end. The route's end legs, which stand on the boxes, are
  held to the boxes themselves. A box an end is inside, or leaves inwards, is no obstacle: that is the test the router's own route
  is held to.
* `DynamicsOff` on the page keeps every row from rerouting.
* A straight or curved connector has the setting too. It keeps the route it has under 2, and is made again by its style under 1 and
  3 when the route crosses a shape.
* **What the test costs.** Each test is a **try**, as a routing is. So a refit of a group tests and routes 500 connectors at the most,
  and says the others in `groups_left` ("it was not routed again").
* The glue of the ends of the connectors to test is read in one pass over the page's `Connect` rows, and the shapes it names are
  found with the rest of the edit's, so no test searches the page.
* A test reads at most 1,024 rows of the route, sixteen times the points of a hand path, which is room for line jumps on every leg.
  **A route of more rows is held not to cross, and keeps its path unread.**
* The connection points of a shape an end is glued to are read once for the edit, by the test and the routing alike. A shape past
  65,536 rows for the edit gives its ends no direction of their own, as a point that faces no way does.
* The second cause of 1 is a placeable shape that comes to cross a leg:
  see [A shape that lands on a route, or leaves it](#a-shape-that-lands-on-a-route-or-leaves-it).
* A connector in a group has the setting, written and read like any other. It takes [the first route](#routes-past-other-shapes), which goes
  round no other shape.

## Reverse Ends

`connector.reverse_ends {id | ids, page?}` swaps the begin and the end of connectors and of any one-dimensional
shape, and **keeps the drawing**: the connector is the same line between the same shapes, walked the other way. For each shape:

* **The ends.** `BeginX` and `EndX`, and `BeginY` and `EndY`, change cells, each with its formula, cached value and unit. So the glue
  formulas (`PAR(PNT(Sheet.4!Connections.X1,...))`) travel with the ends they place.
* A reference in a swapped formula to the shape's own `BeginX`, `BeginY`, `EndX`, `EndY`, `BegTrigger` or `EndTrigger`, with no sheet
  before it, names the other cell afterwards.
* **`BegTrigger` and `EndTrigger` swap** when the shape has both. So a whole-shape glue keeps its formulas' text, and each trigger
  names the shape its end is glued to.
* A formula inherited from a master stays there: that cell moves as the number it has.
* **The glue.** The page's `Connect` rows of the shape swap `FromCell` (`BeginX` with `EndX`, `BeginY` with `EndY`) and `FromPart`
  (7 with 10, 8 with 11, 9 with 12), and keep every other column. So both ends stay glued to the same shapes and the same connection
  points, or to the whole shape (`ToPart` 3).
* A connector glued twice to one shape, at both ends, is reversed like any other, and so is one whose two ends are one place.
* **The frame.** `Width`, `Angle`, `PinX` and `PinY` follow by their formulas, `Angle` turning by a half turn, through **one
  recalculation** of the cells the swap wrote and what reads them. **No end is placed by the engine's rule and no route is made
  again**, so nothing about the glue or the route is guessed.
* A connector glued to a connection point of a one-dimensional shape that was reversed has its end where that point is, and is
  routed again if it moved.
* **The path.** The rows of every `Geometry` section are carried from the frame the shape had to the one it has, and **walked the
  other way**. The first row is the point the path ended at, and each row goes back to the point the one before it came from. The
  runs of a path with gaps go in the other order.
  * A line stays a line, and an arc keeps the side it bows to on the page (`A` changes sign). An elliptical arc keeps its middle
    point, axis and ratio.
  * A polyline's points, and a clamped spline's control points, weights and knots, go in the other order, the knots mirrored on
    their span. A spline not clamped at its start has no mirror a file holds, and is kept.
  * The relative rows (`RelMoveTo`, `RelLineTo`, `RelEllipticalArcTo`) are carried as their absolute twins.
  * **A fixed route and a hand-edited leg are the same line.** `ConFixedCode` stays, the rows are constants in the frame
    it has, and the
    last row's `X` is `Width*1` where it was a formula and the path ends at the width.
  * A path that its own rows draw the other way already, such as a straight line, is left as it is, formulas and all.
* **The arrows are not touched.** `BeginArrow`, `EndArrow`, their sizes and every other format cell stay on their own cells. The
  renderer puts a line end on the first and the last vertex of each open path, so **the arrow ends up at the other end**. The
  pieces a line jump's gap leaves are one path.
* **The label.** A shape that has text, or holds `TxtAngle`, `TxtPinX` or `TxtPinY` of its own, keeps the text block where it is on the
  page, and the way it lies there, so that text typed later lies upright too. `TxtPinX` and `TxtPinY` are carried through the frame,
  and `TxtAngle` is worked out so that the block's angle on the page is the same. So a label the connector keeps upright
  stays upright. A cell that is right is not written.
  * A pin that a formula drives keeps the formula, as on a reroute. The number goes to the cell a `SETATREF` names, or to the control
    a plain reference reads, so the yellow handle stays with the text. Any other formula places the text in the frame it has.
  * The place a dragged label keeps for the next reroute, a fraction `f` of the route's length from the begin and an offset to the
    left, is turned over with the ends: `1 - f` and the other sign. So a later reroute puts the label where it was along the route.
  * An imported label's anchor (`User.DiaCraftLabelFraction`, `DiaCraftLabelLeft`) is turned over the same way, and its move on the
    page stays.
  * A label laid along its line keeps following it: its `ANGLEALONGPATH` formula takes the share `1 - f` and the
    other half turn, so it looks as it did.
  * The station a collapsed bend keeps (`User.DiaCraftCollapsedBendFraction`) is measured from the begin too, and becomes `1 - f`, so
    the bend comes back where it was.
  * A label that is a shape of its own, tied to the path by `POINTALONGPATH`, follows its formula, and so goes to the mirrored place
    on the path, the offset on the other side. That is what the reference application does.
* **A BPMN flow that may not run the other way** is left as it is and listed in `forbidden`. `says` names the first one and gives
  its reason.
* The step is named **Swap Ends**, as in the reference application.
* **Many shapes, locks, refusals.** The shapes are found in one walk of the page and reversed in one undo step. A shape named twice is
  reversed once.
* A shape that has no `BeginX`, `BeginY`, `EndX` and `EndY` is left alone and listed in `skipped`, in words. A call whose shapes are
  all so is refused: `shape 5 is not a connector or a line: it has no begin and end to swap`.
* **A shape whose `LockBegin` or `LockEnd` is on is left alone and listed in `locked`, and so is one with a cell of its begin or end
  that `GUARD` protects.** The call is refused when all are locked.
* A shape on a locked layer is refused before the command runs, in words that name the layer.
* **A path this command cannot read is kept**, and the shape is listed in `geometry_kept` with the words "could not be reversed". Its
  ends and glue swap all the same, and it is drawn from the begin it has as its own rows say. That is a path with:
  * a row of a kind it does not carry over: `Ellipse`, `InfiniteLine`, `SplineStart`, `SplineKnot`, `RelCubBezTo`,
    `RelQuadBezTo`, or a constructor that does not read;
  * more than 4,096 rows in a section, or more than 16 sections;
  * the call's 200,000 rows spent.
* **What it costs:** one walk of the page, one batch of cell writes for the ends, one pass over the `Connect` rows, one commit, and a
  write of the rows of each shape whose path changes.
* `ids` takes at most 5,000 shapes, as the other commands do, which is as many as Select All takes: a selection goes in one
  call. `draw::reverse_ends` takes any number.
* **Not built:** the `Connection` and `Controls` rows of a one-dimensional shape itself are not carried. A connection point of a
  connector that is not at its middle moves with the frame, and a connector glued to it follows. The connectors that route round
  shapes make a route from the begin it has when a shape moves.

**Reverse Ends in the window.** `arrange.reverseEnds` sends `connector.reverse_ends` for the
connectors and lines among the shapes selected on the page in view. The others of a mixed selection are not sent.

* It is greyed with nothing selected, and with no connector or line among the shapes selected. Its tooltip then says "select a
  connector or a line: Reverse Ends swaps its begin and end".
* What the engine left alone, a protected end or a path it cannot reverse, is said in the status bar in the engine's words.
* **The rows** are DiaCraft's own additions, for the reference application keeps the command off its ribbon:
  * **Reverse Ends** after Curved Connector in a connector's right-click menu (`ConnectorReverseEnds`);
  * after Flip Horizontal in Rotate Shapes under Position, on Home, Arrange (`ShapesReverseEnds`);
  * in the menu of the **Connector button of Home, Tools**, a split button (`ConnectorToolRightAngle`, `ConnectorToolStraight`,
    `ConnectorToolCurved`, `ConnectorToolReverseEnds`). The button itself still picks the Connector tool, and the three style rows
    are the connector menu's.
* **The key is Ctrl+Alt+R**, Command+Option+R on a Mac. It is a window key that stands aside while a text box is open, and is shown in
  the row, right-aligned, and in the tooltip.
* No published key of the reference application, no key of DiaCraft, no reserved Mac key and no key a browser keeps in a tab is
  Ctrl+Alt+R. **It carries two risks:**
  * Firefox's Reader View is Ctrl+Alt+R on Linux and Command+Option+R on a Mac. The web version's page takes the press, as it takes
    every chord of the command key.
  * **On Windows Ctrl+Alt is AltGr.** On a layout where AltGr+R types a character, such as the United States-International layout's
    registered sign, the character goes into the connector's text and Reverse Ends does not run
    ([a press that typed a character](window.md#keys)). A press that types nothing runs Reverse Ends. A Windows machine and a browser
    on Windows were not tried.

## The window's connector path handles

* **A selected right-angle connector shows a blue disc at the middle of each leg.** That is the one shape selected, the Pointer Tool
  in use, and a path of level and upright legs that is not in a group (`ConnectorPath::editable`).
* The disc is the theme token `bend_handle`, 9 points across with a white halo, the same at every zoom. **A leg shorter than 24 points
  on the screen has none**, so that the handle does not touch the marks at the ends. A quarter-inch leg has one from 100% on.
* **A straight or a curved connector has none**, for a handle that did nothing would only mislead.
* **A leg's handle takes the press before the connector's text marker (a yellow control handle) that lies on it**, and the pointer is
  the leg's there. **Over an end, the text marker still wins.** With no marker, an end wins over a leg's handle where both are within
  reach.
* **A press on a handle and a drag moves the leg across**, in the one direction across it, from the line it lies on by as far as the
  pointer goes. The cursor is the arrow that way.
* **The drag lands where the engine's snap puts it**: the window asks the snap with the same place and lock, so the
  release is what the preview showed. Alt turns the snap off for the drag.
* **It is drawn at once**: the route the engine will write, dashed in the edit colour over the picture, the handle where the leg goes,
  and what the snap pulled it to.
* **Where the engine would refuse the place**, for the path would fold back or be too long, **the route as it is is dashed in the
  snap's orange**. The release sends the command anyway, so that the engine's words reach the status bar.
* **The release is one `connector.edit_path`**, with `snap` unless Alt was held or the page was not ready: one undo step,
  `ConFixedCode` 3, the glued ends where they were. The connector stays selected, with handles on the legs it has.
* Escape in the middle sends nothing, and a drag that comes back to where it began sends nothing and does not mark the path edited.
* `ui.inspect` tells `legs`: `{connector, handles: [{leg, level, at}], reroute, dragging: {leg, to, raw, snap}}`, or `null` with none.
  The names `connector.leg.<n>` are the handles' press areas, and `DiacraftApp::connector_leg_point` is where a client takes hold.
* DiaCraft's own. Take one connector selected whose ends are both glued, so that a nudge of the shape would
  move nothing, and that has handles. **Shift with an arrow key moves the leg that key moves across by one screen point**:
  Left and Right an upright leg, Up and Down a level one.
* The nudge has no snap, and is one `connector.edit_path` and one undo step.
* **Assumed**, as the published sources do not say which leg: of the legs with a handle that the key moves, the one nearest
  the middle of the route, and the first of two the same distance away.
* A connector with a free end is nudged as a shape, and a plain arrow key leaves a connector with both ends glued alone.
* **Not built:** a handle on a straight or curved connector, and a handle on a leg shorter than 24 points.

**The connector's right-click menu.** When every shape selected is a connector, the menu is (`CONNECTOR_MENU`):

* Cut, Copy, Paste (at the click), and Delete, which takes the connectors glued to the selection along, as the key does;
* **Edit Text**: `window.editText` on the connector right-clicked, between Delete and Bring
  to Front;
* Bring to Front and Send to Back, their two rows each;
* **Right-Angle Connector**, **Straight Connector** and **Curved Connector**: each is `connector.style` of the connectors selected,
  which routes them again, one undo step;
* **Reverse Ends**: `arrange.reverseEnds`, with its key Ctrl+Alt+R at the right of the row;
* **Reset Connector**: `connector.reset` of the connectors selected;
* **Reroute**, a menu of four check boxes: Reroute Freely, Reroute As Needed, Never Reroute and Reroute on Crossover. The one the
  connectors selected agree on is ticked, and each is `connector.reroute` of the connectors selected, one undo step. The reroute
  setting is an ordinary edit, not a View setting.

A selection that holds a connector and another shape shows the shape menu, and ends it with the same four routing rows, the three
styles acting on the connectors selected. That menu's Edit Text opens the shape right-clicked, a connector too.

## Line jumps

A jump is rows of the connector that carries it. They are written when connectors are routed, **never at open**, and
never drawn by the renderer.

* **Who takes part:** connectors made by DiaCraft or glued at an end, with `MoveTo`, `LineTo`, `ArcTo` and `PolylineTo` rows only
  and at most 256 legs.
* A connector inside a group takes part too, at any depth. Its route is read on the page, through the turns and flips of its groups,
  and its rows are written in its own frame.
* A curved connector takes none and gets none, and a line that is not a connector takes no part.
* **The cap counts the connectors a rebuild reaches:** those whose boxes meet a changed route, as it was or as it is, at most
  2,000 of them with 100,000 points between them. The other connectors of the page are no bar to the jumps of these.
* **What a rebuild reads:** the routes the changed connectors have and had, those of the connectors near them, and those near a
  connector that is written with its jumps. It reads within 400,000 rows, counted before any is merged. A route of more than 4,096
  rows takes no part and is not read.
  * A connector is away from a route when a box its own route is within does not meet it. The box comes from the pin, the turn and the
    row numbers its shape holds, not from its ends, so a route that goes far out counts there.
  * A connector is read wherever it is when a row or a number of its route is its master's, or a formula with no saved value. So is
    one with more than 256 rows.
  * `connector.line_jumps` and a change of the drawing order read every connector. So does a change on a page whose code is 0 while a
    connector has a code of its own. With no such connector nothing is read there.
* **Past what jumps are made for** (the cap, the rows, the pairs of legs below, or more than 2,000 connectors routed by one
  command), none is made. A jump does not stay where no line crosses any more. The connectors the rebuild reaches lose their
  jumps, and where it cannot tell which those are, every connector of the page does. The answer of the command says so in
  `follow_notes` ([FOLLOW-NOTES](README.md)).
* **When:** after a command routes connectors, the routed ones are rebuilt. So is every connector whose legs cross their old or their
  routed path **that has a hop to make or take away**.
* A connector that has no hop and needs none, whose rows and path are a `MoveTo` and `LineTo` rows only, keeps the rows it has,
  however they are written. That holds for the rows the router has just written, and for a rebuild of every
  connector.
* The same holds after a delete, for the connectors a deleted one crossed. No other connector is touched.
* `connector.line_jumps` rebuilds every connector.
* A change of the drawing order (`shape.order`) rebuilds them at once on a page whose code goes by the order,
  4 or 5: those of each connector whose place against one it crosses changed. It is one undo step with the change of order.
  Corners stay as they are, a path set by hand among them. A connector that only moved in the list keeps its rows. On another code
  nothing changes.
* Each is rebuilt from the route it has with its jumps taken out: the rows' ends, with the points on a leg dropped. A connector whose
  rows come out as they are is not written.
* **A rebuild takes nothing but jumps out of a route.** A jump is an arc, a gap or a polyline that goes on along the leg before it and
  stands no farther off that leg than it is long. A connector with another arc or polyline, such as a rounded corner, keeps its rows.
* **A gap is part of its line.** `BeginArrow` and `EndArrow` stand at the begin and the end of the line, and nowhere at a gap. This
  holds on a connector whose jumps are gaps, for each piece that goes on straight across a gap from the one before it.
* The rows are the same when each cell is, a number being the same number however it is spelled. `-0` is `0`, so a route a file
  holds with a `-0` keeps the file's own text.
* The text of the numbers the editing commands write has nine places and no `-0`: a zero is `0` whichever way it came. That covers
  the rows of routes, labels, glue and shape operations, and the cells of the others.
* **Connectors that arrive or change groups have their jumps rebuilt in the same step**, though nothing is routed.
  So do the connectors that cross them.
  * They arrive by a paste, a duplicate, an array, a move or copy to another page, and the drop of a master that holds connectors.
  * They change groups by a group, an ungroup, Add to Group and Remove from Group.
  * A copy loses a jump over a line that was not copied. A master made of shapes holds the jumps the shapes had.
  * Past what jumps are made for, only the copies lose their jumps. Every other connector keeps its rows, because no line on the
    page moved. The answer says so in `follow_notes`.
* **Which connector carries it:** the page's `LineJumpCode`, read as 1 where nothing sets it, as the root of every file holds it.
  * 0: none. 1: the flatter leg of the two crossing. 2: the steeper.
  * 3 and 4: the connector higher in the page's drawing order. 3, the last routed, stands in the order.
  * 5: the lower. 6 and the rest: none.
  * Equally steep goes to the higher.
  * **The border of a group plays no part:** a connector inside a group goes by the code as one outside it does. The members of a
    group stand in the drawing order where the group does.
* **A flow that holds its own point half way along its path** carries no jump where the page's code
  gives it one: the line it crosses carries it instead, and none does when both hold such a point. A jump would make the path longer
  and move what stands on it. A `ConLineJumpCode` of 2 on the flow is stronger.
* A connector's own `ConLineJumpCode` overrides: 1 never carries, 2 carries where the page gives the crossing to nobody, 3 never
  carries and the connector it crosses does instead, and 4 neither carries. The page's choice wins a conflict.
* **Size:** a chord of `LineToLineX` times `LineJumpFactorX` on a level or slanted leg, and `LineToLineY` times `LineJumpFactorY` on
  an upright one, in drawing units. They are 0.125 and 2/3 where nothing sets them. A size of 0 makes none.
* **Room:** at least half a chord from both ends of the leg. A second jump closer than a chord to the first is not made.
* **Look**, `LineJumpStyle`, or `ConLineJumpStyle` when it is not 0:
  * an arc: 0, 1, and 5 to 9;
  * a gap: 2, a `MoveTo` to the far end of the chord;
  * a square: 3, a `PolylineTo` with a control point half a chord off each end of the chord;
  * two sides: 4, a `PolylineTo` with one control point half a chord off the crossing.
* **Side:** up on a level or slanted leg, and left on an upright one, by default. `PageLineJumpDirX` or `ConLineJumpDirX` 2 puts it
  down, and `PageLineJumpDirY` or `ConLineJumpDirY` 2 puts it to the right.
* An arc's `A` is the half chord, **negative to the left of the way the leg runs**, carried into the connector's own frame: a mirrored
  connector has the other sign. A level leg running toward +x bulges up with `-0.0416...`, and toward -x with `+`. The cells are
  plain numbers, with `U` `DL` on `A`.
* **`connector.line_jumps`** takes `show`, the Connectors menu's Show Line Jumps. Off makes the page's code 0. On gives a page whose
  code is 0 **the drawing's own code**, the one its root style holds when that is 1 to 5, else 1, and leaves another code alone.
* It also takes `code` 0 to 5, `style` 0 to 9, `dir_x` and `dir_y` 0 to 2, and `factor_x` and `factor_y` 0 to 10, the last for the
  page only. With `ids` it sets the own code, style and sides of those connectors, where 0 gives the page's back.
* **The work is bounded:** one rebuild tests at most 4,000,000 pairs of legs, and is past what jumps are made for when that is
  not enough.

## What a route goes round

Which shapes a route will go round, the cells that say it, and the commands that set them. How a route goes round them is [Routes
past other shapes](#routes-past-other-shapes).

For a connector at the top level of a page, an **obstacle** is a shape of the page's top level that is:

1. **two-dimensional**: not a guide, not deleted from its master, with a box of finite numbers inside `MAX_COORD` that has an area;
2. **placeable**: its effective `ObjType`, read by mask, has flag 1 and not 4. The flags are 1 placeable, 2 routable, 4 neither
   (which outranks both) and 8 a group of members, and values add up. Or it holds none of 1, 2 and 4, and a connector has an end
   glued to it: with *Let the application decide*, a shape is placeable once a connector is glued to it;
3. **not hidden**: on no layer, or on at least one layer that is shown, read from the shape's own
   `LayerMember`.

* **A group that holds 8 and not 1 is no obstacle itself, glued or not, and its members are taken by the same rule**, down to eight
  levels. A group of 9 is one obstacle, and its members are not looked at.
* **An obstacle is its box on the page**, level and upright: the box round the four corners of its frame. So a turned shape is the
  box that holds it, and an ellipse is its box.
* A shape whose `ShapePermeableX` reads 1 lets level legs through, and one whose `ShapePermeableY` reads 1 upright legs. They are
  read through masters and styles; a guide reads 1 and is no obstacle anyway.
* A shape whose box holds an end of the connector is no obstacle for that connector; that exemption is the router's.
* `shape.behavior` says for each shape whether it is an obstacle, and when it is not, why. It may be a connector or a line, a guide,
  deleted from its master, a box that is empty or beyond `MAX_COORD`, or placement behavior *Do not lay out and route around*. Or it
  is a group of members (8 without 1), marked routable and not placeable (2), *Let the application decide* with no connector glued to
  it, or with every layer hidden.

**Gluing makes a shape placeable.** A connector glued to a two-dimensional shape that reads none of the flags 1, 2 and 4
writes a **local `ObjType` of the flags it holds and 1**: a group's 8 becomes 9.

* It is written **in the same undo step as the glue**: by `connector.add`, `connector.reconnect`, AutoConnect, Change Shape's glue
  again, and an org chart layout that glues its connectors again. It is one batch of writes, each shape once.
* A shape that reads 1, 2 or 4, a connector or a line, a guide, a deleted shape, and a shape whose `ObjType` a `GUARD` protects are
  not written, and the glue is made all the same. A free end writes nothing.
* No connector is routed again because of the write, for the write is no cause. Undo takes the cell back with the
  glue.

**The masters people join hold `ObjType` 1, and the cross-functional parts hold 4.**

* Every two-dimensional master of the Basic Flowchart, the Gane-Sarson shapes and the Organization Chart Shapes holds 1. So a shape
  dropped on a route is placeable at once.
* **The Basic Shapes masters hold none**: the setting is the application's, as the reference application's masters leave it. So a
  basic shape is no obstacle until it is made placeable, or a connector is glued to it and writes 1.
* **The Swimlane and the Separator of the Cross-Functional Flowchart stencil hold `ObjType` 4**, neither placeable nor routable.
  **So do the lane, the phase, the list of lanes and the list of phases** that `swimlane.create`, `swimlane.insert`,
  `swimlane.insert_phase` and the Swimlane and Separator drops make with no master.
* **The frame of the cross-functional flowchart holds 1.**
* As 4 outranks 1 and 2, no route goes round a lane or a phase, and a glue to one writes nothing on it. `shape.set_behavior` can still
  give one another placement.
* **The decorative shapes, the arrows, and what the window makes with no master outside the cross-functional parts (a container, a
  callout, a text box) hold none.** They become placeable when a connector is glued to them, or when told to be.
* A drawing saved with older masters holds them, and a drop finds them again by their GUID. They hold none,
  so a shape dropped from them reads 0 until a connector is glued to it.
* **A file keeps its own values.** Lanes, phases, lists and frames an earlier build made hold none, and a save changes none of them,
  in any format. Only the shapes DiaCraft makes hold the cells. A group made by `shape.group` holds none either.

`shape.set_behavior` sets the Placement tab's boxes, and `shape.behavior` reads them.

* *Placement* is `ObjType`: `auto` 0, `route_around` 1, `none` 4, **the flags outside 1, 2 and 4 kept**. For a group's 8,
  `route_around` on a shape that holds 28 writes 25, and `auto` 24.
* `do_not_move` is flag 1 of `ShapeFixedCode`, **the other flags kept**: 2, 4, 32, 64 and 128 are not this box's. The tab's box *Do
  not allow other shapes to move this shape away on drop*, which `ShapeFixedCode` also holds, has no key, and the cell is read and
  kept as it is.
* `allow_on_top` is `ShapePermeablePlace`, and `plow` is `ShapePlowCode`: `as_page` 0, `never` 1, `always` 2, another number reading
  as the page's. `route_through_x` and `route_through_y` are `ShapePermeableX` and `ShapePermeableY`.
* Only what is given is written, **each cell locally and only where the shape reads something else**. `auto` on a shape whose master
  holds 1 writes a local 0, and `route_through_y: false` on a shape that reads 0 writes nothing.
* It is one undo step, `Shape behavior`, and **no step when nothing is written**.
* **All or nothing:** a shape that is not on the page, a connector or a line, or a guide refuses the call in words.
  `connector.reroute` and `connector.style` set how connectors are routed. A shape on a locked layer is refused first, as every edit
  is.
* **It routes nothing**, for it is a setting, as `connector.reroute` is. A route that goes round a shape that stops being an obstacle,
  or through one that starts to be, stays until an edit would route the connector again. Reset Connector asks for a route.
* **Files.** Every cell above is an ordinary cell, written by the VSDX writer, kept by the splice as the shape's own, and in the model
  of a `.diacraft` file.
* In an `.odg` none has an attribute of ODF. A shape's cells ride in the `diacraft:cells` attribute of its own automatic style, and a
  master's in the document file. They come back as the same cells, in a drawing made in DiaCraft and in the splice of a file that was
  opened.
* **A connector no edit reached keeps its rows byte for byte.** The VSDX element of a connector, the `draw:connector` markup of an
  `.odg` and the shape of a `.diacraft` are as the file had them when a second connector is glued to other shapes and the file is
  saved in place.
* **What it costs.** A call is **one walk of the page** for all the shapes it names, the same whether it names one or 5,000, then a
  read of a fixed number of cells for each.
* A walk of a group's members is charged one for each shape looked at to a budget the caller gives, and stops when it is spent and
  says so. The layers are read once for a call.
* The shapes a connector is glued to are found by one pass over the page's `Connect` rows, and the shapes an org chart layout glues are made
  placeable in **one batch**, with no search for each.

## Routes past other shapes

A route an edit makes is first made as [the right-angle rule](#the-route) makes it, from its two ends, and **it stays when it is clear**.

* **The second try.** It is made for a connector of DiaCraft's, one with the `User.DiaCraftRoute` mark, at the top level of the page,
  right-angle or curved.
* Its route comes from a command about it (`connector.add`, `connector.reset`, `connector.style`, a re-layout), or from the move of a
  shape it is glued to.
* When a leg of the first route, or of the curve drawn through it, goes into an [obstacle](#what-a-route-goes-round) that holds
  neither of its ends, **the router finds a way round the page's obstacles**. It starts from the same two ends, each leaving as its
  point faces. A way that crosses a shape the connector is glued to is no way, and the first route stays.
* **A route keeps half of the page's Space between shapes from a shape it goes round**: `AvenueSizeX` beside upright legs and
  `AvenueSizeY` beside level ones. That holds **whatever the Connector to shape distance** (`LineToNodeX`, `LineToNodeY`), which sets
  only the stub.
* That is 0.1875 in on a Basic page (0.375 in between shapes) and 0.25 in on a flowchart page (0.5 in). The stub out of an end is
  Connector to shape alone.
* **A shape that stands nearer to an end than Connector to shape is gone round too**: the stub out of that end is shortened to the
  free length, which is never less than the distance of the search.
* A search that finds no way is made again at half the distance, then at a quarter, then at none. The smaller distance holds for the
  whole route.
* **The line leaves an end only where it can run the distance of the search before it comes that near to the next shape.** So a room of
  0.1268 in beside a glued end is passed at 0.0469 in: at 0.1875 in the line has no room, and at 0.09375 in it would have 0.033 in.
* **The line turns late**. It runs straight on and turns at the distance before the shape it goes round, passes that
  shape, and turns back at the distance before the shape it comes to, however far off that is. Connector to shape does not move these turns.
* Every other inner leg stands in the middle of its room: the middle leg of a Z, and the steps of a staircase. So does a leg of a route
  that keeps no distance at all.
* Where a shape leaves no room at all, as one that touches the glued shape across the way the end leaves, the first route stays.
* A changed value of either cell routes nothing: a route already saved stays as it is until something moves it.
* A route made because a shape the connector is glued to moved goes round every obstacle in its way.
* **An end glued to the whole of a shape may leave from the middle of any side of the shape's box.** The search starts from where the
  glue put the end and from the middle of each other side, its stub outward.
* **A route that keeps a larger distance wins over one that keeps a smaller one**, however long it is: the distance is halved only
  where no side gives a way.
* Of routes at one distance the cheapest wins: its length and the page's cost of a bend for each corner. Of two as cheap, the one of
  fewer bends wins, and of two alike the first found.
* **A right-angle route round a shape prefers to set out with the flow of its style**. Under a style with a
  [direction](#the-pages-routing-settings), a first leg the opposite way costs half a paper inch more where the other end lies along the
  flow. So a way against the flow is taken only where it is shorter than the others by more than that.
* The end then moves there, with the connector's frame: its end cells, pin, width and angle, cached under their formulas. A first try
  that enters no obstacle keeps the place the glue gave it.
* **A straight connector goes round nothing** but in a layout ([below](#the-lanes-of-a-layout)).
* A centre-to-centre connector, a connector of a file and one inside a group take the first route. So do the routes of an import and a
  fixed route that follows its shapes.
* **A curve keeps off the shapes.** A curved connector is the cubic of [the curve rule](#connector-styles) along its way, which cuts a
  corner, the more the longer its legs.
* Where the curve through the corners meets an obstacle, control points are added on the legs. They sit at 7, 4, 2, 1 or half a
  clearance from each corner, the first of those that keeps the curve clear, and the `NURBSTo` row holds them.
* **A label keeps off the shapes**. A connector's own label, which no person and no file placed, is measured
  (`TEXTWIDTH`, `TEXTHEIGHT`).
* It stands where the route puts it when that is clear of the obstacles. Else it stands at the room a layout kept for it, at the
  middle of an inner leg, or at the nearest of 40 places along the drawn path on both sides of its middle.
* With none clear it stays where the route puts it. Its place is not recorded as one a person gave it.

### The routing work of an edit

* Every put right of a page's routing scene and every search of the edit, in its nested calls too, draw on **50,000,000 steps**.
  One search also has the router's own cap, and the measure of a label is charged 2,000.
* A connector whose search ran out of work, or whose way the router refused (too many corners), takes the first route.
* The answer lists such a connector in `groups_left`, kind `connector`: "it was routed without going round other
  shapes: the edit's routing work ran out". A page past what a scene reads is said another way.
* **The status bar says what an edit gave up.** Each command whose answer lists connectors or groups in `groups_left` shows their
  number: "1 connector was not laid again: this page needs more work than one edit may do." (or "12 connectors were not laid
  again: ...", or "More than 100 ..." where the list is full). A connector laid without going round other shapes has words of its own,
  and so has a group not fitted to its members. The words of a page read in part come first, on the same line. Undo
  and Redo say nothing.
* **A drag on a page of thousands of shapes and connectors reads the page once**, and each move after it walks the
  page's pointers and reads what changed.
  - The session keeps a routing scene for each page it routed on: the obstacles, the connectors and the page's routing settings.
  - A top-level shape is read again when the edit wrote it or a cell it reads. A change of the page's or the document's sheet, a
    style or a master reads the page whole.
  - A scene reads at most 10,000 two-dimensional shapes and group members as obstacles, 100,000 one-dimensional shapes, 400,000
    route rows and 400,000 `Connect` rows, in page order. A shape past the first cap is no obstacle. A connector of more than 4,096
    rows has no wire.
  - **The answer says once what was not read.** The first edit of a session that meets the cut says it. It is at the end of `notes`
    where the answer has it. Else it is in `groups_left` with the kind `page`, and the page's `ID` is its `page` and `id`.
  - The words start with "the page was read in part for routing", and the window shows them in the status bar.
  - It is said again only when the page is back within the caps and then passes one, or for another drawing. Undo and Redo say nothing.

### The lanes of a layout

* A flowchart layout gives each connector that passes a layer a **lane**. That covers Re-Layout Page, and a DOT, GraphML or BPMN
  drawing laid out as it opens.
* A lane is the places of the connector's stand-in points, on one line for each layer it passes. It keeps at least half the space
  between shapes from the shapes, and changes its line in the middle of the space between two layers.
* **A lane takes no room**, with a label or without. The shapes are placed first, and the lane runs
  between two shapes of a layer where it fits, else beside them.
* The stand-in in the middle of the run is as wide as the connector's label: its width in a flow down or up the page, its height in
  one across. At most 2,000 labels are measured, and the lane keeps the label's place there.
* A connector of the layout whose first route meets a shape takes its lane. A right-angle or curved one joins it as its ends face,
  with as few of its lines as stay clear.
* **A straight connector stays one straight piece**, through a shape in its way too. That holds in Re-Layout Page, in GraphML and
  BPMN drawings, and with DOT's `splines=line` and `splines=false`.
* **DOT's `splines=polyline` bends it** where it comes to its lane and where it leaves it, where one straight piece would meet a shape.
  It sets the connector to reroute as needed (`ConFixedCode` 1), so that it keeps its bends.
* A lane that is not clear leaves a right-angle or curved connector to the router.

### A shape that lands on a route, or leaves it

The drop or the move [splits the connector it lands on](#a-shape-dropped-on-a-connector) first, where to
Allow.

* Then, at the end of the edit, what the edit moved is read from the page's routing scene. The scene is put right first with the
  drawing the edit began with, so that it is told only the edit's changes.
* A connector of DiaCraft's goes round the shape in the step of the edit when it:
  * reroutes freely or as needed, right-angle or curved;
  * is not glued to the shape and has neither end in its box;
  * has a leg the box of an obstacle meets after the edit and did not meet before it.
* These stay as they are: a connector at never or on crossover, one on a locked layer, any on a page with `DynamicsOff` 1, one whose leg
  the shape met already, and one the edit routed or split itself.
* So does a connector that a shape that is no obstacle lands on. **A Basic Shapes master holds no `ObjType`**,
  so a basic shape is none until it is made placeable or a connector is glued to
  it.
* **A shape that leaves.** A shape that moves away or is deleted routes again, in the step of the edit, each connector that went round
  it: one with a leg within the clearance of its box before the edit and none inside the box.
* Each connector routed again for a shape that came or went starts from where the glue of its ends puts them.
* **A route a person or a file made stays** until an edit routes its connector. A drawing opened from a `.diacraft`, `.vsdx` or `.odg`,
  edited elsewhere and saved keeps every route.
* A route edited by hand may have up to 64 points, more than the router makes, so that every route can be edited by hand.

## When a connector is routed again

A command that moves a connector's end routes it again by [the right-angle rule](#the-route) when the connector has a glued
end (a `Connect` row on an end cell) and its route is not fixed. It does so whether DiaCraft made the connector or a file did.

* **A connector carried with its shapes is not routed again.** When every shape it is glued to moved by one vector, with no change of
  size, turn or flip, and a free end moved by the same, the whole connector goes along by that vector. This is DiaCraft's own choice
  (a project rule), not a reading of the reference application.
  * It holds for a connector of every kind of file and for DiaCraft's own, whatever its `ConFixedCode` and style.
  * Its ends move by the vector, and so does its path: no row is written. An end glued to the whole of a shape is not placed anew.
  * A shape resized, turned or flipped, or moved by another vector than the rest, routes its connectors as below.
  * A connector glued to a connector that is routed again is routed with it. One glued to a line that went along is routed again
    where it did not go along with it, and left as it is where it did.
  * Line jumps are made again only when another line of the page did not move the same way.
* A connector DiaCraft made is otherwise routed again whatever moved, when the command is about it (`connector.add`,
  `connector.reconnect`) or it follows a shape the command changed.
* A connector of a file is routed again only if an end cell differs from what the command found. So a file's connector with no glued
  end, or whose glued ends did not move, keeps its rows.
* A shape inside a group that is moved counts as moved.
* The rows replace those of `Geometry` section 0. The section's own cells are kept, and rows the connector inherits from its master
  that the route does not use are marked `Del`.
* Every other cell of the connector stays, but for its label. For a connector DiaCraft made whose path was edited by hand,
  `ConFixedCode` 3 goes back to 0.
* The route, the label and the ends it follows are one undo step with the move.
* A drawn line is no connector and is not routed.
* A move and a command on the page route a connector (DiaCraft's route marker, or an `ObjType` that routes) and one other kind
  of line. That line is a 1-D shape that draws one stroke of straight pieces, as a file's plain line does, or a centre-to-centre
  straight line. The hop and the gap of a [line jump](#line-jumps) on a leg count as parts of the
  stroke. A drawing of several strokes and a closed, filled outline are figures, and keep their rows.
* A figure of a stencil that is no connector and a line with a curve follow their glued ends by their own
  formulas, and keep their rows and cells. Re-Layout Page and Rotate Diagram still count such a line as a link for the placing. The connector commands
  are for connectors only. `connector.style`, `connector.reset` and `connector.edit_path` refuse such a line in words,
  as they do every other line that is no connector. A call that names a connector and another line is refused whole. In the
  window such a line has no connector rows in its right-click menu, and Design's Connectors items are greyed.
* A connector of a file whose end cells hold an error is left as it is, and does not stop its shape moving.
* **An end that no `Connect` row holds is glued to nothing, and its error does not count.** A drawing saved after the point of an end was
  deleted holds such an end. The connector stands where its saved values put it, and is edited as any other.
* **A connector inside a shape the command changed**, a group that is moved, turned or flipped, is a follower too, whatever it is
  glued to. Its frame changed, and an end glued to a shape outside the group is somewhere else in it. That holds for the ends
  Places as well.
* **A connector the command names itself is not inside a shape it changed.** Take a file's connector with one end glued to the whole
  of a shape (`_WALKGLUE`) and the other free, sent to `shape.rotate`, `shape.move`, `shape.align` or `connector.reconnect`.
* It keeps its glued end where the file put it ([ROTATE-1D-1](shapes.md)), and `angle` is reached exactly. Only a command that changes
  the shape it is glued to, or a group it is inside, places the end.
* A `shape.flip` of it lets go of its glue, unless the shape it is glued to is flipped with it.

**When a route is fixed.**

1. The page's `DynamicsOff` is not 0, for a connector that follows a shape. One the command is about is still routed, and clearing the
   cell reroutes nothing.
2. The connector's `ConFixedCode` is 1, 2 or 3. 0 reroutes freely, and so do 4, 5 and 6, which files hold
   for whole-shape glue, and any other number.
   * A route fixed by 1 or 3 is made again when a leg of it would pass through a shape the connector is glued to, and keeps its
     setting. A path edited by hand writes 3.
* A file's centre-to-centre straight line is not fixed by its code: it has no route to keep, and is made again between its ends.
  A figure of that style drawn along a line keeps its rows.
* A straight connector (`RouteStyle` 2) and a curved one (`LineRouteExt` 2) are routed again, straight and curved, as
  [the style rule](#connector-styles) says. A connector DiaCraft made follows its style like any other.
* A command *about* a connector can still route it when it is fixed: `connector.style` and `connector.reset` route whatever else holds.

**A fixed route follows its ends square.** The connector's ends move by their formulas. The route is not left in the
connector's frame, which would turn and stretch its legs with the line between the ends.

* Its **interior corners stay where they are on the page.** Each end's neighbouring corner moves across the end's leg, so that the leg
  stays level or upright.
* A begin that moves up an inch on a level first leg takes the first corner up with it, and the leg after it stretches.
* The rows are written in the connector's frame as constants, the last row's `X` as `Width*1`, as writes them. They are in
  the same undo step as the move, and the setting is kept: a route followed is no hand edit undone.
* **The label** of a connector DiaCraft made follows its position along and beside the route, as for any route
  it writes. The label cells of a connector of a file are not touched, for a route followed is not a route made again.
* Where the specifications stop:
  * a route of two legs has one corner, which goes where the two end legs meet;
  * a route of one leg stays one leg and slants where it has to. Saved right-angle connectors with one slanted leg are found in files.
* **Nothing is written when the rows the connector holds already give the followed route.** A file's one-leg route, whose last row is
  `Width*1`, runs from the begin to the end however they move, and its formulas stay.
* An end leg that was slanted keeps its corner, and only the end moves.
* **Both ends moved by one vector**, as when two shapes move together or the connector is dragged, nudged or aligned itself, carry
  the route along as it is, whatever the command names. Its rows are not written and `ConFixedCode` keeps its value. A connector
  whose shapes all moved so keeps its ends where they stood on them too.
  * A connector whose two ends stand at one place has a frame with no direction of its own, and a move may turn it. Its rows are
    then written for the frame it has, so that the loop it draws stays as it is.
* A leg that shrinks to nothing is dropped.
* **A route is a fold when its end moved past its corner, so that an end leg runs the other way, or when it runs over itself.** Under 1
  and 3 it is made again by the connector's style and keeps its setting, for a leg would pass through the shape. Under 2 the fold is
  kept: never means never.
* Under 1 and 3, the test for a leg through a glued shape is made on the route as it is followed.
* The follow is a **try**, as the crossing test is. It counts against the edit's 10,000, and a connector past them keeps the route it
  had and is said in the answer.
* **Only a connector whose ends moved is one**: a fixed route whose ends stayed costs nothing and is not written.
* It reads at most 1,024 rows of the route as it was, in the document as the command found it, and as it is, to see whether the rows
  already give it. The routes of one edit have at most 65,536 points together past the 64th of each.
* A route of more than 64 points is a fold when an end leg runs the other way, and is not tested for running over itself.
* **These are not followed, and their rows stay in the connector's frame.** They are a route of more points than are followed, one
  that is not a path of lines (a curve), and one the command did not find in the document before.
* Nor are these, whose rows are unchanged. One is a connector with no glued end that the command does not name. Others are a
  figure of a file drawn along a line in the centre-to-centre style and a connector on a locked layer. Another is one that follows a
  shape on a page with `DynamicsOff` 1.

**A size or a place that a recalculation changes routes the connectors glued to the shape again, as a command that
changes it does.**

* A command names the shapes it moves, resizes or turns, and the connectors glued to them are routed again. A
  recalculation names none.
* A shape may be sized by a formula. A theme may give the text another face, or a format change the size of the characters. A line
  typed into a compartment may make it taller. A cell its formula reads on another shape, a master's cell or a style's cell may size it.
* **An edit that recalculates compares the drawing before and after the recalculation.** Shapes that are not connectors join the
  shapes the command changed, in the same undo step, when their pose, size or outline cells hold another value than before.
* Those cells are `PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY`, `Angle`, `FlipX`, `FlipY`, and the rows of `Geometry` and
  `Connection`.
* The edits that compare are:
  * every command that writes cells and recalculates: a move, a resize, a ShapeSheet write to a shape, a master, a style or the
    document;
  * `theme.apply` and `theme.variant`, once every page is worked out, on the pages they changed, within the steps of the call's
    budget. A preview has a tenth of an application's;
  * a format, a text replaced or typed (`shape.set_text`, `text.insert`), a field inserted or updated, a find and replace and the other
    writes of values;
  * the page setup commands.
* **An edit of a master, a style, a theme or the document** moves the shapes that read it by what they inherit, which no cell of the
  shape records. An instance of a master whose width was written has no cell of its own to hold it. There, the shapes that a
  connector's moved end is glued to are listed as well.
* **A cell counts only when its value is not the one it held**, numbers within a billionth. A shape that a theme links to a style, or a
  formula that works out to the number it had, has not moved. So the connector glued to it is not routed again, and keeps the label a
  person moved.
* **A pass over the whole page leaves an end where the drawing held it** (a theme, a variant, a master or a style edited), where
  nothing that the end stands on changed. That is so where the shape it is glued to, and each group around that shape, keep the frame
  they held, and its connection point keeps its numbers. A file's end that is a hair beside its point therefore stays, and no route is
  made again. Where a size that the file held is stale, or a theme makes a shape wider, the end follows its glue and the connector is
  routed.
* A connector is left out of the shapes. It follows the shapes it is glued to, and is a follower of one that moved. As a shape the
  command changed it would be one the command is about, which a route held by `DynamicsOff` or `ConFixedCode` does not stop.
* **The rest is as say.** A route that is fixed follows its ends square, a connector of a file is routed
  only when an end moved, a connector on a locked layer is left, and the tries are the edit's.
* **What it costs.** A page that holds no glue is not compared. The comparison costs what the recalculation wrote, for the pages are
  compared by pointer. One pass over the page's `Connect` rows finds the glue of every connector tried.
* **The pages of one call share one budget of the evaluator's steps**, the default steps or the steps of a theme preview. A refresh of
  fields, a replacement and a theme over many pages route all the pages they changed within it.
* A call that has spent it is refused in the words of a recalculation that passes its budget, with nothing changed.
* **Not changed by this rule:** group, ungroup, paste and Fit Page to Drawing, which move shapes and their connectors together and
  keep the routes, and the field texts of a page another page's edit reached.

**An edit routes at most 10,000 connectors again**, in all, however many times it routes and on whatever pages. The
500 that a refit of a group routes are besides.

* A try counts whatever comes of it: a route that comes back as none, and the test of a fixed route for a crossing.
* The connectors past it are the last in the order of their `ID`s. Their ends follow the shapes they are glued to, by their formulas,
  and their routes stay as they were.
* **The command's answer lists them** in `groups_left`, `kind` `connector`: "it was not routed again (an edit routes 10,000 connectors
  again at the most): its ends follow the shapes they are glued to, its route is the one it had".
* The first 100 are listed, with `groups_left_unlisted` counting the others.
* A library call that no session makes has the 10,000 for each call and says nothing.
* The specifications say nothing of what the reference application does with very many connectors, so the number is DiaCraft's own.
  10,000 routings cost about what the recalculation of their ends costs.
* **What a routing reads:**
  * the glue of the ends of every connector an edit routes, in one pass over the page's `Connect` rows;
  * the connectors and the shapes their ends are glued to, found with the edit's other shapes, with no search of the page;
  * the connection points of each glued shape, once for the edit, within 65,536 rows for all of them. A shape past it gives its ends
    no direction of their own.
* The routes and labels of all of them are worked out on one reading of the page, then written. A route reads its connector, the
  page's cells and the shapes its ends are glued to, which no other route or label writes.
* **The evaluator's steps.** What each commit of a routing takes comes off the budget its call holds, **whether or not the commit
  finishes**.
* So a routing made again under the same budget has only what is left: the next page of a draw.io import, of a commit that reaches
  pages, or of a theme. The routes the jumps write are worked out in the routing's one commit with the routes it wrote.
* A commit that passes the budget while it works out what reads the routes is no refusal of its own: what it did not reach keeps the
  value it had. A refit of a group instead keeps the routes it had and lists the connectors.
* A later commit of the call that needs steps that are not left is refused, as any commit past its budget is.
* A budget is handed out only for a commit or a recalculation that reaches a page.

## A shape dropped on a connector

`shape.drop` and `shape.move` split a connector that a two-dimensional shape lands on.

A 2-D shape C that lands on connector X, from A to B, splits it when the page, C and X each allow it.

* **X keeps its begin and its glue there and ends at C.** **A second connector Y begins at C and ends where X ended, glued there just
  as X was**: the same connection point, or the whole of the same shape. No connector from A to B is left.
* Y is a copy of X, with its master, its cells, its layers and its Shape Data, **without X's own text**, which stays on X.
* Both ends at C, X's end and Y's begin, are glued to the whole of C, whatever connection points C has (`_WALKGLUE` cells, `ToPart`
  3). X keeps its other cells.
* **Before the cut, C is put on the line**, and the split moves and turns no other shape.
* **A BPMN flow is split only where BPMN allows both parts**, X into C and Y out of it, each of X's kind. A text
  annotation dropped on a sequence flow splits nothing, and a gateway makes two sequence flows of it.
* The split is in the edit of the drop or the move, so the two are **one undo step**. The document is changed only when the whole
  split works. A split that fails leaves the drop or the move done and says why in the answer's `notes`, which the window's status
  bar shows.
* The answer adds `split: {cut, added}`, the ids of X and Y.

**Where the split puts C.** Before X is cut, C is moved in the same undo step as the drop or the move, and the
two parts are made from where C then stands. The distances are on paper, so a drawing scale does not change them.

* **Across the leg**, C's middle goes onto the leg it landed on: a level leg gives C's `PinY` the leg's y, and an upright leg gives
  its `PinX` the leg's x.
* **A turn comes first.** When C's middle is less than 1.0625 in from a turn of the path, measured along the leg, it goes onto the
  turn. Of two such turns the nearer one counts, at one distance the one nearer where X begins.
* **Else an end shape**, when the gap along the leg between C's box and the box of a shape that X is glued to is less than 1.55 in.
  C moves until that gap is the page's `AvenueSizeX` for a level leg, or `AvenueSizeY` for an upright one. Both are 0.375 in on a US
  drawing the File view makes.
* Only a shape at an end that the leg touches is looked at, so a middle leg of a bent path has none. With both shapes near, the
  nearer one counts, at one distance the one X begins at.
* **Else** C stays where it was let go along the leg.
* A move along the leg is not made when it would carry C to the other end shape's box, past the leg's end or over an end of X.
* C moves by `PinX` and `PinY` only: its size and angle do not change, and a shape glued to it follows its glue.
* A move lock holds its axis (`LockMoveX`, `LockMoveY`).
* **A curve or a slanted leg** is not placed: C stays where it was let go.
* A shape whose cells a `GUARD` protects, or any move that fails, leaves C where it was let go, and the split goes on from there.
* A drop and a drag of one shape take the same rule.

**The switches.** The page's `PageShapeSplit`, C's `ShapeSplit` and X's `ShapeSplittable` each read 1.

* **What an unheld cell reads** is provisional:
  * `PageShapeSplit`: a page that holds none reads the root's, else 0. A page DiaCraft makes holds 1.
  * A `ShapeSplit` that no sheet on the way holds (the shape, its master, the root style) reads 1 for a 2-D shape.
  * A `ShapeSplittable` held nowhere reads 1 for a connector and 0 for any other 1-D shape. A connector is a 1-D shape whose
    `ObjType` holds the routable flag and not "neither", or that carries DiaCraft's route marker.
* **A cell held anywhere, 0 or 1, decides.** So a drawing from a file whose root holds 0 splits only where its masters say 1.
* **DiaCraft has no application setting for splitting**: the page, the shape and the connector are all it reads.
* **What DiaCraft writes**, as the reference application's masters hold them:
  * every built-in 2-D master holds `ShapeSplit` 1, and every built-in connector master `ShapeSplittable` 1;
  * a figure drawn along a line, such as a wall or a dimension, holds neither;
  * a connector made with no master (`connector.add`, the Connector tool, AutoConnect, a layout) holds its own `ShapeSplittable` 1;
  * an instance of a 1-D master holds none and reads its master's.
* So a drawing DiaCraft saves splits wherever it is opened. The rule for an unheld cell stays for drawings an earlier build or another
  program wrote.
* `sheet.set_cell` writes either cell, and the cell catalogue lists both.

**Where it lands.** X's path on the page passes **within a quarter of the shorter side of C's box of the middle of
that box**. The path is every point its route draws, the vertices of a `PolylineTo` included, or the line from its begin to its end when the
route is no path of lines.

* Both of X's ends are outside C's box and off its sides. An end on a side, within a millionth of a drawing unit, would leave a part
  with no length: a shape that fills the gap between two shapes splits nothing.
* **C is not held by X.** X is not glued to C, C's ends are not glued to X, and C's formulas, in cells of its own, of its sections and
  of their rows, do not name X. A door that sits in a wall never splits it.
* C and X are shapes of the page, not members of a group, and a one-dimensional C splits nothing.
* Of several such connectors, the one whose path is nearest the middle is split, the topmost on a tie. One on a locked layer is passed
  over.
* **The search is bounded.** It reads only the chunks of the page's list that the session's page index says may hold a 1-D shape, a
  shape with a `BeginX` of its own. So a drop on a page of 20,000 boxes reads about 330 list elements.
* It looks at the first 20,000 shapes of the page's list; a line past them is not split.
* A line whose route cannot pass near C, by the values its own cells hold, is left without working out any cell of it. The rows of a
  route that lines share are read once.
* Of the lines there, it reads the routes of the nearest by their ends first, 16,384 rows in all. A line past that is passed over.

**When.** A drop of one shape splits: `shape.drop`, from a built-in stencil or a stencil opened from a file. So does a
move of one shape: `shape.move` with one id, an arrow key's press included.

* **A move of several shapes together splits nothing.**
* The drop's other hooks run first, in this order: the snap, Auto Size, the guide hold, a fixture in a wall, a container, a duct
  join and a drain part's. Then come an org chart report, a schedule's build, a wireframe list's fill and a valve on
  a pipeline.
* The connector split comes last, so that it reads the shape where those left it and as they built it.
* **A valve that split a pipeline and a position that became another's report split nothing more**: each made its own connector, and
  the general split would cut it again. A drain part that joined another splits nothing either.

## The page's routing settings

`page.routing` and `page.set_routing`, the routing styles with a direction in `connector.style`, and `connector.path` are the engine's
side of three parts of the window. They are the Page Setup dialog's Layout and Routing tab, its Spacing dialog, and the Connector tab
of the Behavior dialog.

**No cell here changes a route by itself** but the style. A route is still the [right-angle route](#the-route), or
the straight and curved ones. The next route of a connector reads two spacings: Space between shapes (`AvenueSizeX` and
`AvenueSizeY`) and Connector to shape (`LineToNodeX` and `LineToNodeY`). Connector to connector (`LineToLineX` and `LineToLineY`,
from which the size of a line jump is worked out), Separate and Overlap are written and kept, and the router does not act on them.

**The styles and their directions.** A page's `RouteStyle` and a connector's `ShapeRouteStyle` hold one of 22 codes,
or a 0 that is the default, right angle. It extends [the style rule](#connector-styles).

* The codes are:
  * right angle 1, straight 2, network 9 and centre to centre 16;
  * **organization chart** 3, 4, 10 and 11, **flowchart** 5, 6, 12 and 13, and **tree** 7, 8, 14 and 15, each top to bottom, left to
    right, bottom to top and right to left, in that order;
  * **simple** 17 to 20 in the same four directions, then 21 (level, then upright) and 22 (upright, then level).
* A cell is read as the code nearest the number. **A 0, a number between two codes, one outside 0 to 22 and one that is no number read
  as right angle.** Right angle is written as 1.
* The words of a style are `right_angle`, `straight`, `org_chart`, `flowchart`, `tree`, `network`, `centre_to_centre` and `simple`.
* The words of a direction are `top_to_bottom`, `left_to_right`, `bottom_to_top` and `right_to_left`, with `level_first` and
  `upright_first` for the simple style, and `null` for a style with none.
* **What a connector follows** is its own `ShapeRouteStyle`, or the page's `RouteStyle` where that is 0.
* **What it draws is.** A directional style, the network and the simple styles draw right-angle routes. 2 is
  straight and 16 centre to centre, and a connector whose appearance is 2 is curved.
* A directional style leans: top to bottom is down the page, left to right is right, and so on, for the codes 3 to 8, 10 to 15 and 17
  to 20. Any other code has no lean. The lean counts only where a right-angle route has to go round a shape
  ([Routes past other shapes](#routes-past-other-shapes)): a path that meets none is the same under every direction. A curved connector
  leans with the right-angle route its curve runs along.

`page.set_routing` writes the cells the call names, **each once, in one write and one undo step**, and only
those that read differently. A call that finds them as they are is no undo step.

* `style` and `direction` write the page's `RouteStyle`.
  * A style that takes a direction and is given none flows `top_to_bottom`. A `direction` alone turns the style the page has.
  * The words are read in any case, with `-` or a space for `_`, and `Organization Chart` and `Center to Center` are taken.
* `separate` writes `LineAdjustFrom`: `unrelated` 0, `all` 1, `none` 2, `by_style` 3.
* `overlap` writes `LineAdjustTo`: `by_style` 0, `all` 1, `none` 2, `related` 3.
* `appearance` writes `LineRouteExt`: `straight` 1, `curved` 2.
* `plow` writes `PlowCode`, 0 or 1. It is **written and kept, not acted on**: no shape is moved away.
* `split` writes `PageShapeSplit`, 0 or 1: the page's switch for a shape dropped or moved onto a connector to split it,
  as [the switches of a split](#a-shape-dropped-on-a-connector) say.
* The four spacing groups are each `{x, y}`, either alone, in **paper inches, written in drawing units**: a paper length times the
  page's drawing scale, `units_per_inch`. A cell of 1.1 on a page of a scale of 10 is 0.11 inch on paper.
  * `between_shapes`: `AvenueSizeX` and `AvenueSizeY`;
  * `shape_size`: `BlockSizeX` and `BlockSizeY`;
  * `connector_to_connector`: `LineToLineX` and `LineToLineY`;
  * `connector_to_shape`: `LineToNodeX` and `LineToNodeY`.
* A length must be a number of inches more than 0 and within a million drawing units.
* These are **refused in words** and change nothing:
  * a direction the style does not take: `right_angle`, `straight`, `network` and `centre_to_centre` take none;
  * `level_first` and `upright_first` given to a style other than `simple`;
  * a word that is none of the words there are, and a call that names nothing.
* The answer is what `page.routing` says, and `routed`.

**`page.routing`** (`page`?) answers `{page, style, direction, style_code, separate, overlap, appearance, line_jumps, plow, split,
between_shapes, shape_size, connector_to_connector, connector_to_shape, held}`.

* `style` and `direction` are the words of `page.set_routing`, with `null` for a style with none. `style_code` is the code, and right
  angle is 1 whether the cell reads 0 or 1.
* `line_jumps` is `{code, style, factor_x, factor_y, dir_x, dir_y}`, as [`connector.line_jumps`](#line-jumps) sets them. Each spacing
  group is `{x, y}` in paper inches.
* `held` has a flag for each setting: `style`, `separate`, `overlap`, `appearance`, `line_jumps`, `plow`, `split` and the four groups.
  It says whether **the page holds it itself**, a cell of its own sheet, **or the root style or the default gives it**.
* **What a page reads where it holds nothing.** The root holds every one in a file.
  * `LineAdjustFrom`, `LineAdjustTo`, `LineRouteExt`, `PlowCode` and `PageShapeSplit` read 0, so a page with no cell does not split.
    A number outside a list's range reads 0.
  * A spacing cell found nowhere, no number or below 0 reads the root's US value in the page's drawing units, as the jump size takes
    its own. That is 1/8 inch for the two connector gaps, 3/8 for the space between shapes and 1/4 for the shape size.
  * A connector gap of 0 is 0, and the other two must be more than 0, as the layout reads them.

A `page.set_routing` that gives the page **another routing style** asks a route of some connectors, as a command
about the connector does. The same style again, or a 0 made a 1, is the same right angle and asks nothing.

* The connectors asked are those of the page that:
  * **follow the page**: their own `ShapeRouteStyle` is 0;
  * **are set to reroute freely**: `ConFixedCode` reads as freely, 0, or the 4, 5 and 6 of whole-shape glue;
  * are not on a locked layer.
* They are asked within the edit's limit of routes, and the others are said in `groups_left`.
* **A connector with a style of its own, one set to 1, 2 or 3 (a 3 is also the mark of a hand edit) and one on a locked layer are
  left as they are.**
* The route is the style's: a straight page makes the followers one leg, and any right-angle style the right-angle route.
* **Nothing else asks a route.** The appearance concerns connectors drawn later, and a connector takes it at its next route. The
  spacing cells keep the gap for the next route, and paths already saved stay as they are. Separate and Overlap ask none.
* **The Connectors menu with nothing selected** has its own rule: the connectors that follow
  the page take the choice at once. `connector.style` without `ids` for a style the menu does not have asks none.
* The `routed` of the answer is how many connectors were asked.

**`connector.style`** takes the other six words too: `org_chart`, `flowchart`, `tree`, `network`, `centre_to_centre` and `simple`,
with `direction`.

* With `ids` it writes on each connector `ShapeRouteStyle` the style's code and `ConLineRouteExt` 1, straight legs, as `right_angle`
  and `straight` write 1. It undoes a hand edit and routes the connector again, as for the three of the menu.
* With none it writes the page's `RouteStyle` and `LineRouteExt` 1, and routes nothing: the connectors there take it at their next
  route.
* The answer has `direction` for a style that has one. `right_angle`, `straight` and `curved` take no direction and refuse one in
  words.
* **A directional style on a connector DiaCraft made is saved as `.odg` with the default connector type, and the cells that say the
  style ride in DiaCraft's data.** The format has a `draw:type` for a standard, a straight and a curved connector, and no place for a
  flowchart's direction.
* The style comes back from the file. `.diacraft` and VSDX keep it whole too, and all three keep the page's own style: the page's cells
  ride in the `.odg`'s own document file.

**`connector.path`** (`id`, `page`?) answers `{page, id, points, style, route_style, reroute, hand_edited, editable}`.

* `points` are the corners of the route on the page, the begin first, **in paper inches**, `[x, y]` each. They are what the window
  draws, divided by the page's drawing scale. A connector whose rows are no path of lines, a curve, has `null`.
* `style` is what it draws: `right_angle`, `straight`, `curved` or `centre_to_centre`. A connector of style 16 that is one straight
  leg is `straight`, and one with a path of its own `centre_to_centre`.
* `route_style` is `{style, direction, code, own}`: the routing style it follows, and whether it is the connector's own.
* `reroute` is its setting: `freely`, `as_needed`, `never` or `on_crossover`.
* `hand_edited` is whether its `ConFixedCode` is 3, and `editable` whether `connector.edit_path` can move its legs.
* A shape that is not a connector, one that is not there and a page that is not there are refused in words. It reads and changes
  nothing, and is no undo step.

**In the files.** Every cell is a cell of the page or of the connector. So `.diacraft`, the VSDX writer, a save into a VSDX file, the
`.odg` writer and a save into an `.odg` file keep it whole. In an `.odg`, the page's cells that the markup cannot say ride in DiaCraft's
own document file.

### The Layout and Routing tab

The Page Setup dialog's sixth tab. The Design tab's Layout launcher opens it, and so does
`window.pageSetup {tab: "Layout and Routing"}`. It **reads `page.routing`** when the dialog opens, and works on the dialog's draft like
the other tabs.

* **Routing: Style.** The list holds Right Angle, Straight, Center to Center, Flowchart, Tree, Organization Chart, Simple, Simple
  Horizontal-Vertical and Simple Vertical-Horizontal.
  * **Network is no entry of the list.** A page whose `RouteStyle` is 9 opens with the Style field blank and nothing marked, and
    Direction blank and greyed.
  * The stored 9 is kept unless another style is chosen, and reading, writing and routing are unchanged.
  * The two Simple variants are the `simple` style with `level_first` and `upright_first`, the codes 21 and 22, shown as styles of
    their own. A page that holds one opens on it, and the list writes the same code the direction wrote.
* **Direction** holds Top to Bottom, Bottom to Top, Left to Right and Right to Left, for the Organization Chart, Flowchart, Tree and
  Simple styles. A style that takes one starts from the top.
  * It is **greyed for Right Angle, Straight, Center to Center and a page whose `RouteStyle` is 9**, which take none. It is greyed for
    the two Simple variants too, which are styles of their own.
* Separate holds Unrelated lines, All lines, No lines and Using routing style. Overlap holds Related lines, All lines, No lines and
  Using routing style. Appearance holds Straight and Curved.
* **Line jumps:** Add line jumps to holds None, Horizontal Lines, Vertical Lines, Last Routed Line, Last Displayed Line and First
  Displayed Line, the codes 0 to 5. Line jump style holds Arc, Gap, Square, and 2 to 7 Sides.
* **Vertical size and Horizontal size** are each a slider and a number box that hold one number from 0 to 10: `LineJumpFactorY` and
  `LineJumpFactorX`. A box that is no number from 0 to 10 is refused in words.
* **Other:** Move other shapes away on drop (`PlowCode`) and Enable connector splitting (`PageShapeSplit`) write their cells.
  * **DiaCraft does not act on the first**, and the group says so in a line under the boxes and in its tip.
  * The second is the page's switch, and its tip says what it does.
* **OK sends one `command.batch` labelled Page setup**, **always a batch**, even for one command: one undo step.
  * It holds what the other tabs changed, then a `page.set_routing` and a `connector.line_jumps`, **each with only what the person
    changed**.
  * A list set to the value it has, a box that still says what it said, and a tab nobody touched send nothing. So no cell nobody
    touched is written.
  * `connector.line_jumps` is left out unless a jump list or size changed, as it writes the page's jump cells even for the values
    they hold.
* Cancel and Escape send nothing, and an Escape that closes an open list closes only the list.
* A refusal is told in the dialog, which stays: a size that is no number from 0 to 10, a page taken away, a length the engine
  refuses.
* A changed Style routes again the connectors that follow the page and are set to reroute freely. Appearance,
  Separate, Overlap and the spacing route nothing.

**Spacing... opens the Layout and Routing Spacing dialog**, a modal over the Page Setup dialog, which leaves it Escape and Enter.

* It has four groups: Space between shapes, Connector to connector, Average shape size and Connector to shape. Each is a Horizontal
  and a Vertical box: `AvenueSizeX` and `Y`, `LineToLineX` and `Y`, `BlockSizeX` and `Y`, `LineToNodeX` and `Y`.
* A box takes a number in the unit shown, or a length with a unit (`1 cm`).
* **OK puts the four groups in the tab's draft.** The Page Setup dialog's OK sends them as `page.set_routing`'s groups, each axis that
  changed, in paper inches. Cancel drops what was typed.
* **A box the person changed that is no length more than 0 is told in words, and the dialog stays. A box that still says what it said
  is not looked at**, for a file may hold a gap of 0.
* **Defaults** fills both boxes of each group with **the root style's values**: 3/8, 1/8, 1/4 and 1/8 inch, or 7.5, 2.5, 5 and 2.5
  mm, in the order of the groups.
* **Lengths are lengths on paper**, the unit `page.set_routing` takes. They are **shown in millimetres where the page's scale is given
  in a metric unit on paper** (a drawing in millimetres, centimetres or metres), and in inches otherwise.
* **On a scaled page the window shows two things that differ**, and says nothing about it.
  * A cell the page does not hold is read by the engine as 0.125 drawing inch, as the jump size takes its own. So on a page of 1 inch
    to 10 inches, the tab shows an absent `LineToNodeX` as 0.0125 inch, the paper length that is.
  * **Defaults** fills 0.125, the root's paper value, and OK writes 1.25 drawing inches.

**The preview** is two boxes with a third between them, joined by a connector that the engine's router routes, in paper inches. It
uses the style, direction and appearance of the draft, with its Space between shapes and Connector to shape.

* A right-angle, network or directional style goes round the third box at half of Space between shapes, and turns that far before the
  third box and before the last. Connector to shape is the least length of the first leg.
* A straight connector and a centre-to-centre one are one leg through it. A directional style turns the picture to its flow, and a
  curved connector is drawn through the route's corners.
* **A second line crosses the connector once, and the jump the page would make is drawn on it.** Add line jumps to chooses which of
  the two carries it, and the style gives its look.
* Its chord is the spacing between connectors times the size of its direction, and a curved connector has none. It is **drawn four
  times as large as it is**, so that one look can be told from another.
* It is drawn again only when something it shows changes, and drawn last in a frame, so that it shows what the controls of the frame
  chose.

**`ui.inspect`** reports the tab as `pageSetup` ("Layout and Routing"). It reports the draft, the Spacing dialog and the preview as
`pageSetupRouting`, `null` while the dialog is closed:

* `style`, `null` for a page whose `RouteStyle` is 9, which the list does not offer;
* `direction`, `directionEnabled`, `separate`, `overlap`, `appearance`, `jumps {to, style, vertical, horizontal}`, `other {plow,
  split}`, `unit`;
* `spacing` and `spacingDialog`, each group as its two texts;
* `preview {computed, outcome, boxes, route, curved, wire, crossing, jump}`.

The tab's names in `ui.elements` are `pagesetup.routing.{style, direction, separate, overlap, appearance, jump_to, jump_style,
vertical_size, vertical_size.box, horizontal_size, horizontal_size.box, plow, split, spacing, preview}`.

* The rows of an open list are `<list>.<word>`.
* The Spacing dialog's are `routingspacing.{between_shapes, connector_to_connector, shape_size, connector_to_shape}.{x, y}`,
  `routingspacing.defaults`, `.ok` and `.cancel`.
* **Not built:** the Behavior dialog's Connector tab, and moving shapes away on drop.

# Shape commands

<!-- generated: commands shapes -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `document.properties` | Document Properties | File |  | none | query |
| `document.set_properties` | Set Document Properties | File |  | title: optional text; subject: optional text; author: optional text; manager: optional text; company: optional text; category: optional text; keywords: optional text; comments: optional text; custom: optional array of up to 512 operations, add {name,type,value}, change {index,name,type,value}, or remove {index,remove:true}. The index is zero-based in the original document.properties response. Types are text, number, date or yes_no | edit |
| `select.by_region` | Select in a Region | Home > Editing > Select |  | polygon: array of [x, y] pairs, inches from the page's left and bottom edges, at most 2048 of them. It is the region, the last point joining the first; rect: array of four numbers [x0, y0, x1, y1], inches. The corners of a rectangle in any order, instead of polygon (give polygon or rect, not both); partial: true or false, optional (default false). A shape is taken only when it lies wholly inside the region, and with partial also when the region touches, crosses or lies inside it; page: whole number, optional, the id of the page (default: the first page). The answer is {page, ids, count, partial, looked_at, work, unread?, locked?, protected?, coarse?}: the ids of the page's top-level shapes in its order (back to front), and nothing is changed. A shape on a locked layer is never taken, nor is one whose LockSelect is set while the drawing's Protect Document protects shapes (protected counts them). Its coarse counts the shapes taken by their box because their paths could not be paid for | query |
| `select.by_type` | Select by Type | Home > Editing > Select |  | mode: text, optional, type, role or layer: one list alone is read, the one of the mode, and an empty one takes nothing. The lists of the other modes are refused; types: array of words, optional, any of shape, group, guide, ole, metafile, bitmap and ink: the shapes of any of these types (a connector or a container is a shape too); roles: array of words, optional, connector, container and callout. It takes the shapes that are any of these (a list is a container too); layers: array of layer names or numbers, optional, the numbers being the IX of the page's layers. It takes the shapes on any of them; no_layer: true or false, optional (default false). It takes the shapes on none of the page's layers too, as a layer of the list; page: whole number, optional, the id of the page (default: the first page). Without a mode the types, the roles and the layers are put together by and, an empty one asks nothing, and at least one must be given. The answer is {page, ids, count, looked_at, unread?, locked?, protected?}: the ids of the page's top-level shapes in its order (back to front) that the query takes, and nothing is changed. A shape on a locked layer is never taken, and locked says how many that left out, nor is a shape whose LockSelect is set while the drawing's Protect Document protects shapes, and protected says how many that left out | query |
| `select.choices` | Select by Type Choices | Home > Editing > Select |  | page: whole number, optional, the id of the page (default: the first page). The answer is {page, types, roles, layers, no_layer, looked_at, unread?}: what the Select by Type dialog offers. Each type and role is {word, label, count}, and each layer of the page {ix, name, locked, count}, count being how many of the page's shapes it holds. no_layer counts the shapes on none of the layers | query |
| `shape.actions` | Shape Actions |  |  | id: whole number, optional, the shape; page: whole number, optional, the id of the page (default: the first page with the shape); all: true or false, optional. True lists in items every row, those of the action tags too, which is the menu a window shows with action tags off (default false). Without an id, page is needed: the items are then the rows of the page's sheet that have no TagName, which stand on the menu of an empty part of the page, and the tags are the rows of the page's Action Tag section, each with x and y in inches from the lower left of the page (at the drawing's scale), and shows false for display_mode 1, which no page can meet. Answers {page, id, items, tags}: the items of the shortcut menu in the order it shows them, those of its own Actions rows and its master's that have no TagName. A row with a TagName is on the menu of the tags of that name, and on none where no tag has it. The tags of a shape are the rows of its Action Tag section: each is {row, tag_name, description, x, y, x_justify, y_justify, display_mode, disabled, shows, items}: x and y the cells of the point its button is seated at, in inches of the shape, the justify cells 0, 1 or 2 (x_justify puts the button left of the point, across it or right of it, y_justify above it, across it or below it), display_mode 0 while the pointer is over the shape, 1 while it is selected and 2 always, shows false for a disabled tag and for a shape on a hidden or locked layer, and items the rows of its menu as items holds them. Each item is {row, label, menu, access_key, access_at, enabled, checked, begins_group, at_bottom, effect, why, children}. Its row is the name of the row (what shape.run_action takes), label the text the menu shows and menu the cell's text with its marks, which the label lacks. A leading % puts an item at the bottom, a _ first or after it puts a separator above, and an & before a letter makes it the access key. Its access_key is that letter and access_at its place in the label from 0 (null for none). Its children are the items of the item's submenu, each as an item of the menu is and with none of its own: an item that has some opens them, runs nothing itself and has the effect null. Its checked and begins_group (a separator goes above) are as the row says. Its effect is what the item does when DiaCraft can run it: set_cells for a formula whose SETF calls write cells, follow_link for one that calls HYPERLINK or GOTOPAGE and sets no cell, flip_horizontal, flip_vertical, bring_forward, bring_to_front, send_backward, send_to_back, insert_before, or the word of what it opens (shape_data, document_properties, field, format_line, format_text, page_setup, text_tool, page_width, hyperlinks or group_window). It may also be an effect the built-in master of the shape declares for the row (restore_default_size, choose, toggle, step, ask_shape_data, line_ends or a stencil's own word), else null. Its why is the words that say why it cannot be chosen (null when it can). It is a disabled or read-only row, a call of an add-on, a macro or a function DiaCraft does not run, a formula that sets nothing, or an item with no formula, whose effect is unknown. No formula is worked out to list the items. Invisible rows and rows with no text are left out, and a shape with more than 256 Actions rows is refused in words | query |
| `shape.add_to_group` | Add to Group | Home > Arrange |  | group: whole number, the id of the group that takes the shapes; ids: array of whole numbers, the shapes to add. They are all in the same list as the group (the page's drawing, or the members of the group that holds both). They become its front members in their drawing order and draw where they did, and the group keeps its place and its frame is fitted to its members. An instance among them is given a local copy of its master's geometry and holds its width, height and pin as formulas of the group. A container or a list takes what it holds along, at every depth. It refuses in words a group with LockGroup or inside one, a container of a design, and a member of a locked container that stays on the page. It also refuses a shape or a member of the group on a locked layer; page: whole number, optional. The id of the page (default: the first page holding the group and the shapes) | edit |
| `shape.align` | Align Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to align. The first one named stays and the others move to it. When the move locks hold all that is left to move, it fails in the words that say why. A shape that goes into or out of a container joins or leaves it, in the same undo step, and a container on a locked layer is passed over and named in the answer's notes; how: text, left, center, right, top, middle or bottom; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.align_shapes` | Align Shapes in Both Directions | Home > Arrange |  | ids: array of whole numbers, two or more shapes. The first one named stays and the others move to it, across the page and down it at once. A guide named is left out; horizontal: text, optional, left, center, right or none (the default); vertical: text, optional, top, middle, bottom or none (the default); guide: true or false, optional. With true a guide is made at the place of the shape that stays, a guide point for two directions and a line guide for one, and every shape is held to it, the one that stays too. The answer then has guides (the guide's `ID`), held (the shapes glued to it) and loose (those no guide can hold: a line, a member of a group, a turned shape whose outline is off the guide or a shape a move lock kept off its guide). With none twice nothing changes and no step is made. When the move locks hold all that is left to move, it fails in the words that say why. A shape that goes into or out of a container joins or leaves it, in the same undo step, and a container on a locked layer is passed over and named in the answer's notes; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.array` | Array Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to repeat in a grid, each with everything inside it, the first one named being the primary shape; rows: whole number, 1 or more. It is how many rows the array holds, the shapes named being in the first; row_spacing: number, inches, from row to row. Above 0 is up and below 0 down (the size of the number is the distance); columns: whole number, 1 or more, how many columns (rows and columns are not both 1); column_spacing: number, inches, from column to column. Above 0 is right and below 0 left; between: text, centers or edges, what a spacing measures. It is from one centre to the next, or from an edge to the nearest edge of the next (the upright box of everything named is then added to the spacing); match_rotation: true or false. With true, rows run along the primary shape's own x axis and columns along its y axis, the box measured in those axes (the copies keep their angle either way); page: whole number, optional. The id of the page (default: the first page holding all the shapes). The shapes named stay, a copy of them all is made at every other place as shape.duplicate makes one, and the answer's ids are the copies, and selected names the copies alone | edit |
| `shape.autoalign` | Auto Align | Home > Arrange > Align |  | ids: array of whole numbers, optional, the shapes selected (default: every shape of the page that a connector joins to another shape). Each one that a connector joins to another shape is lined up with the shape its connector begins on. A shape before it in the chain stays, a shape after it that is not named goes along as it is, and the loose shapes named are left; page: whole number, optional, the id of the page. A shape beside its parent is moved up or down, and one over or under its parent left or right, when their boxes overlap across the link. It moves until the middles of the two shapes are in line, whatever the connector is glued to. A shape on a slant from its parent keeps its offset, and so does one more than four times the page's space from its parent when nothing is selected. The children of one parent that stand in a column or a row take the line of the one on a straight link. A shape that a lock or a locked layer holds stays, one that would come to lie on another keeps its offset, and with the page's AvoidPageBreaks on none is left across a page break. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails | edit |
| `shape.autoalign_space` | Auto Align & Space | Home > Arrange > Position |  | ids: array of whole numbers, optional, the shapes selected, as `shape.autoalign` and `shape.autospace` take them. A selection that no connector joins is left (default: every shape of the page that a connector joins to another shape); horizontal: number, optional, paper inches. The space between a shape and the one before it across the page (default: the page's AvenueSizeX); vertical: number, optional. The space between a shape and the one before it up and down (default: AvenueSizeY); page: whole number, optional, the id of the page. The shapes are lined up as `shape.autoalign` does it and each is put one space from the shape its connector comes from, along the connector, in one undo step. A shape on a slant is put one space along both axes. With nothing selected a gap of more than four spaces is kept, and with a selection each shape selected is put one space from its parent however long the link. The answer is that of `shape.autospace`, with no columns and no rows. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails | edit |
| `shape.behavior` | Show Shape Behavior | Developer > Shape Design |  | ids: array of whole numbers, the shapes to describe; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `shape.change` | Change Shape | Home > Editing |  | ids: array of whole numbers, the shapes to change, at most 10000. Each changed shape takes another ID, the next free on the page, in the order ids lists them. What named it by its old ID (the connectors glued to it, the formulas of its page, containers, lists, callouts and comments) names the changed one, and a formula of another page becomes its value. It keeps its place in the drawing order, its pin, its turn and its size, except that a shape at its old master's size takes the size of the master it is changed to. It keeps its text, its own formatting, its shape data and its data graphic, and takes the master's outline and connection points. A one-dimensional shape is changed only to a one-dimensional master and a two-dimensional shape only to a two-dimensional one. A shape that cannot be changed is listed with its reason in `skipped` while the others are changed. A selection with nothing to change is refused; master: text, the id or the name of a master of a built-in stencil, or of the stencil named by `stencil`. For a stencil opened from a file it is the master's id, a whole number or its text, or its name (see stencil.list); stencil: text, optional. The id of a stencil in stencil.list, a closed bundled one too, as shape.drop takes it (the built-in stencils are searched when it is left out); page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.convert_to_group` | Convert to Group | Home > Arrange |  | ids: array of whole numbers, the shapes to convert, one at least. Each SVG, EMF, WMF and StarView picture among them is replaced by one group of the shapes it draws, where the picture showed them. The group takes the picture's place, layers, Shape Data, user and hyperlink rows, tooltip, text and locks, and what reached the picture (glue, formulas, containers, callouts, comments) reaches it. An object is converted by the picture of such a kind it shows, and goes with it, and notes says so. With no such picture among them, each plain shape becomes a group with no members of its own in place, keeping its id, name, place, cells, geometry, text and style. A plain shape is no picture and no group, and a line drawn with a drawing tool among them stays one-dimensional. A connector is one too: it keeps its ends and its glue, and is still routed. A plain member of a group is converted where it stands in it. A part of a shape of a stencil is converted where it stands and keeps its link, as the whole shape keeps its master. A member that is part of a table, a data graphic or a container, or of a group locked against changes to its parts, is left as it is. It is listed in converted with its own id as picture and group and 0 shapes. A whole shape made from a master is such a shape only with break_master, as converting it breaks its link to the master (it keeps what the master gave it). Any other shape that is no such picture, one locked against deletion and one in a group locked against changes to its parts are left as they are, and a picture on a locked layer is passed over. Each is listed in skipped, and with nothing converted the call is refused in the words of the first. An SVG with content that has no editable form, a file its reader does not read and a picture that draws nothing refuse the whole call, and nothing changes. What a metafile holds that shapes cannot show is counted in notes; break_master: true or false, optional (default false). True converts a whole shape made from a master and breaks its link to it. A part of such a shape needs it not; page: whole number, optional. The id of the page (default: the first page holding all the shapes). One undo step, Convert to Group. Answers {page, converted: [{picture, group, shapes}], skipped: [{id, says}], notes} | edit |
| `shape.delete` | Delete Shapes | Home > Shape | `Delete` | ids: array of whole numbers, the shapes to delete. A shape with LockDelete, and a member of a group with LockGroup, are not deleted and are listed in the answer's locked, with says, the words of why, and every other shape named goes. A delete of only such shapes is refused in words and changes nothing. One locked shape never keeps the rest: a group goes whole, its members with it. A container, a flowchart's frame or a BPMN pool's goes with what it holds, but for a locked member and all that it holds. A container or a list kept by its own lock gives up its free items. A list selected itself that holds a locked shape stays and loses its free items, and one under Lock Container or on a locked layer, or with every item locked, stays whole. A flowchart's list of lanes with no locked shape takes the flowchart's frame, its list of phases and its phases with it, unless a lock, a layer or something else the frame holds keeps the frame. A container that is no flowchart's or pool's frame, deleted alone round a list and each of its items with one locked item, answers selected, the item to select after. Where every shape in locked stayed for LockDelete, the answer says quiet and the window says nothing; connectors: true or false, optional (default true). True takes along the connectors glued to the shapes (and to the shapes inside them), as Delete does in the window, and says them in connectors_deleted. Only connectors and pipelines go: every other line, as a dimension line or a drawn line, stays with that end free. A connector with words of its own stays. A connector on a locked layer or on hidden layers only stays, and at most 4096 connectors are taken, more is refused. False leaves each connector with the end that was glued a plain point where it was. When one shape goes between two others, with one connector in and one out, one leads on, the one with words of its own, else the first, and the other goes (joined: its pairs as kept and gone). With words on both, both stay; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.distribute` | Distribute Shapes | Home > Arrange |  | ids: array of whole numbers, three or more shapes. The first and the last along the way stay and the others move between them. When the move locks hold all that is left to move, it fails in the words that say why. A shape that goes into or out of a container joins or leaves it, in the same undo step, and a container on a locked layer is passed over and named in the answer's notes. A group counts as one shape, and a shape named with its group is left to it. A guide, and a connector or a line glued at both ends, are not counted and not moved; how: text, what is made even. Across the page it is space_across (the gaps between the shapes), left, center or right (the edges or the middles), and down it space_down, top, middle or bottom; guides: true or false, optional. With true a guide is made for each shape and the shape glued to it, so that moving the first or the last guide spaces the others again. The answer's guides are the guides in the order of the shapes, held the shapes glued to them and loose those that could not be. Those are a line, a member of a group, a turned shape whose outline is off the guide or a shape a move lock kept off its guide, and they stay where they are; label: text, optional. The name of the one undo step (default Distribute Shapes, and the window's Distribute Horizontally and Distribute Vertically give Distribute Horizontal Spacing and Distribute Vertical Spacing); page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.drop` | Drop Shape | Home > Shape |  | master: text, the id or the name of a master of a built-in stencil, or of the stencil named by `stencil`. For a stencil opened from a file it is the master's id, a whole number or its text, or its name (see stencil.list); stencil: text, optional. The id of a stencil in stencil.list: basic, flowchart, an opened file's such as file-1, or a bundled stencil's such as crops-flowers. A bundled one may be open or closed, and its file is then read and the stencil not opened. It may also be `document` for a master the drawing holds, hidden or not, none brought in (the built-in stencils are searched when it is left out); page: whole number. The id of the page, whose drawing scale is compared with the master's (its page sheet's PageScale over DrawingScale). A sheet has a scale when its DrawingScaleType is not 0, or when it holds none and those two cells differ. When both have a scale, or the two are at most 8 times apart, the shape keeps the master's size in drawing units and nothing is written. Otherwise it keeps its size on paper: Width and Height are the master's times the ratio (the length of a one-dimensional master too), DropOnPageScale is what the master holds times it, and the result adds drop_on_page_scale. A ratio that cannot be used drops the master unscaled, and the result's notes say why; x: number. Where the shape's centre goes, in inches from the page's left edge; y: number, in inches from the page's bottom edge; snap: true or {zoom, scaling, view}, optional. Snap the dropped shape by the document's Snap & Glue settings (snap.settings). Its zoom is the screen points to an inch, default 96, and scaling the screen's device pixels to a point, default 1 (1.25 at 125% display scaling), which the grid's lines depend on. Its view [x0, y0, x1, y1] is the visible part of the page in inches, which a drop has no use for and the window sends with every snapping command. A shape pulled to a guide with glue to guides on is glued to it and follows it (the result's snap.held). A position of the orgchart stencil dropped with its centre inside another position becomes that position's report: a connector is made, the chart is laid out again in the same step, and the result adds reports_to and connector. A position master of the ten org chart families (not Compact's) is dropped as the master of the same kind in the page's chart family. That is orgchart.info's family: the page's choice made by orgchart.change_family, else the family its positions share, else outline. Where that family has none of that kind it is the family's Staff card, in the same step. The result adds family when the master dropped is not the one asked for. The Pool of the bpmn stencil makes a structure of swimlanes, a frame with its name in a strip on the left and one lane, centred on the point, and answers the frame's id with master null. Its Lane is put into the pool under the point, before or after the lane it is dropped on (the lane's id with master null), and anywhere else is the shape the Lane master draws. A master that stands for a group a rule builds (the Planting Key) places that group, answering master null and built with the group's word. A report master (Door schedule, Equipment list and the other report masters) places no shape of its own. It runs its report on the page as report.run does and places the table centred at the point as one undo step, answering the run with the table's id and master null. A run that matches nothing places nothing, records no undo step and answers matched 0 and message. A valve of the Valves and Fittings stencil dropped with its centre on a pipeline splits it in the same step. The valve turns to the line, the pipeline ends at the valve's inlet and a second pipeline of the same master runs from its outlet to where the first ended. The result adds split with cut and added, the two pipelines' ids. Any other two-dimensional shape dropped with its middle on a connector splits it in the same step when the page's PageShapeSplit, the shape's ShapeSplit and the connector's ShapeSplittable allow it. A ShapeSplit that nothing holds allows it, and so does the ShapeSplittable of a connector. The connector ends at the shape, a copy of it without its text runs from the shape to where it ended, glued there as it was, and the shape stays where it fell. The result adds split with cut and added, the two connectors' ids; into_group: whole number, optional, the id of the group the shape was let go over (the window sends it). The shape becomes its member as Add to Group adds it when the group's IsDropTarget and the shape's IsDropSource both read 1. A shape that cannot join only lands, with the words of why in notes, the answer adding group and joined; attach: {to, edge, along}, optional. Attaches the shape as container.attach_edge does with to as its container, in the same step. The answer adds attached_to; zoom: number, optional. The screen's points to a paper inch (96 is 100%), for what is measured on the screen, such as how deep the band below a classifier list is. Left out, it is the zoom of snap, and else 96 | edit |
| `shape.flip` | Flip Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to flip; axis: text, horizontal (left to right) or vertical (top to bottom): the picture is mirrored, several shapes as one about the middle of their joint box. A line or connector that is glued to a shape the flip does not take is mirrored with both ends and loses its glue, which the answer's notes say. One glued only to shapes that are flipped with it stays glued and follows them. A shape with LockRotate, or a line with LockWidth, LockBegin, LockEnd, or with LockMoveX (horizontal) or LockMoveY (vertical), is not flipped (its box still counts in the joint box) and is listed in the answer's locked, with says, the words of why. A flip of only such shapes is refused in words; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.group` | Group Shapes | Home > Arrange | `Cmd+Shift+G` | ids: array of whole numbers, the shapes to group, one at least, all in the page's drawing or all members of one group (not of a group with LockGroup, which is refused in words). A container or a list takes what it holds along, at every depth, and a member of a locked container that stays on the page is refused in words. The group is an added shape whose frame is the box that holds them, in the place of the topmost. An instance among them is given a local copy of its master's geometry and holds its width, height and pin as formulas of the group, as a file's nested instance does. One shape alone makes a group that holds it, and is refused in words when it is a group or a guide (a shape named with the group it is in counts once). One member of a group named alone is taken out of its group as shape.remove_from_group takes it, with the same refusals. A group that holds it alone is then made one level up, in front of everything there (a group left with no member goes with it, but not a shape made from a master), in one undo step named Group. One part of a shape made from a master leaves it with no question, as the shape keeps its master and the part takes its own cells; break_master: true or false, optional (default false), taken and not needed; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.in_group` | Run in a Group |  |  | group: whole number, the id of the group; command: text, the id of the command to run inside it. A command that works on the shapes of a page runs there: those of the families shape, connector and select, and callout.insert, container.add, data.create_shapes, edit.paste, edit.paste_external, insert.picture, snap.at and text.box. So does command.batch when each of its steps does. Every other command is refused in words, as are shape.link_off_page, shape.move_off_page_breaks, shape.rotate_diagram, shape.in_group itself and a shape.transfer_page that is no copy to the page of the group. A shape that the command puts on the page becomes the group's front member in the same undo step, which has the command's own name, and draws where it was put. What the command looks for on the page (what a snap lines up with, what a selection takes, the neighbour of AutoConnect) it looks for among the members alone. A group that cannot take the shape (one with LockGroup or inside one, one on a locked layer, a container of a design, a flipped one for a connector or a line) refuses the whole command in words, and nothing is changed; params: object, optional, the parameters of the command. A page they name must be the group's, and is the group's when they name none; page: whole number, optional, the id of the page (default: the first page holding the group). The answer is the command's own | edit |
| `shape.link_off_page` | Link Off-Page Reference |  |  | id: whole number, the shape, an off-page reference; page: whole number, optional, the id of its page (default: the first page that holds the shape); to: whole number, optional, the id of the page to link to, and give to or new_page but not both; new_page: text, optional, the name of a page to make right after the shape's page, set up like it; partner: true or false, optional (default true). Put a second off-page reference on that page; links: true or false, optional (default true). Put hyperlinks on the shapes; same_text: true or false, optional (default: what partner is). Keep the text of the two shapes the same | edit |
| `shape.members` | List Group Members |  |  | id: whole number, the group shape; page: whole number, optional, the id of the page (default: the first page with the shape). The answer is {page, id, members, count, unread?}: members is the shapes directly inside the group in its order (back to front), each {id, group}. In each, group says the member is itself a group, whose members another call with its id lists. A cell of a table is {id, group, row, column, rows_spanned, columns_spanned}, its row and column counted from 1. The other members of a table draw its lines and have no words. At most 50,000 members are read, and unread says how many were left. A shape that is not a group is refused in words, and nothing is changed | query |
| `shape.move` | Move Shapes | Home > Shape |  | ids: array of whole numbers, the shapes to move. A move that the move locks hold to nothing fails in the words that say why; dx: number, inches to the right; dy: number, inches up; page: whole number, optional. The id of the page (default: the first page holding all the shapes); keys: true or false, optional, true for a press of an arrow key (the window sends it). It names the undo step Move Objects and not Move Object (several shapes take Move Objects too), unless a classifier's list changes; snap: true or {zoom, scaling, view, lock, nudge}, optional. Snap the box of the shapes by the document's Snap & Glue settings (at most 512 shapes, see shape.drop), to a guide first, then to other shapes' handles and outlines, then to the other lines. One shape turned by other than whole quarter turns also lines up its own sides with the like sides of shapes turned alike. With lock, "x" or "y" keeps the move to that page axis, so the other axis moves not at all and the free axis snaps. With nudge, {tick} makes the move one press of an arrow key, dx and dy giving the direction (one of them is 0 and the other's sign is the way). The shapes then move until a side of their box comes to a ruler tick or a grid line, as snapped to, or to a guide before that. With none ahead they move by tick inches (the ruler's tick at the zoom when it is left out). Its view [x0, y0, x1, y1] is the visible part of the page in inches, which a move has no use for. One two-dimensional shape moved with its middle onto a connector splits it in the same step, as shape.drop does. The result adds split with cut and added, while a move of several shapes splits nothing; into_group: whole number, optional, the id of the group the shapes were let go over (the window sends it). The shapes with IsDropSource 1 become its members in their drawing order, as Add to Group adds them, when the group's IsDropTarget reads 1, in the same undo step as the move. The others only move, with the words of why in notes, the answer adding group and joined. A move with no into_group joins nothing; zoom: number, optional. The screen's points to a paper inch (96 is 100%), for what is measured on the screen, such as how deep the band below a classifier list is. Left out, it is the zoom of snap, and else 96 | edit |
| `shape.move_by` | Move Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to move; dx: number, optional, inches to the right (give dx and dy, or distance and angle); dy: number, optional, inches up, see dx; distance: number, optional. Inches along angle (a negative one goes the other way), see dx; angle: number, optional, degrees counterclockwise from the right, see dx; duplicate: true or false, optional (default false). True moves a copy of the shapes as shape.duplicate makes it and leaves the originals; page: whole number, optional. The id of the page (default: the first page holding all the shapes). Without duplicate it moves as shape.move does, with its locks, glued connectors and containers, and a move of nothing is no undo step | edit |
| `shape.order` | Change Drawing Order | Home > Arrange |  | ids: array of whole numbers, the shapes to move in the drawing order; to: text. It is front or back (the end of the shape's band, as Bring to Front and Send to Back), or forward or backward (one place). To the front or forward, a container, a list or a UML class takes what it holds along; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.pin` | Set Pin Position | Home > Arrange |  | ids: array of whole numbers, the shapes whose pin moves; at: text or object, where the pin goes in the shape's own frame, before its turn and flips. It is one of top-left, top-center, top-right, middle-left, center, middle-right, bottom-left, bottom-center or bottom-right (held as a formula of the size, so the pin keeps its place on the box when the shape is resized). Or it is {x, y} in inches from the corner at (0, 0) of the shape's own frame (held as a value). With a place PinX and PinY stay and the shape moves, and with a point the shape stays where it is and PinX and PinY follow. A shape whose move locks hold the way is left as it is, and a call that moves nothing for the locks fails in their words; shape_stays: true or false, optional, keeps the shape where it is for a place too, as a point does; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.place` | Set Position | Home > Arrange |  | ids: array of whole numbers, the shapes whose pin goes to the place (a member of a group is placed on the page, not in its group's frame); x: number, optional. Inches from the page's left edge to the pin; y: number, optional, inches from the page's bottom edge to the pin (give x, y or both, and an axis left out does not move); unit: text, optional, the unit of length that x and y are to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cells keep theirs; page: whole number, optional. The id of the page (default: the first page holding all the shapes); snap: true or {zoom, scaling, view}, optional. Snap the box of the shapes where they land by the document's Snap & Glue settings (at most 512 shapes, see shape.drop), and the pull is added to the place of every shape. A place that the move locks hold to nothing fails in the words that say why. A shape that goes into or out of a container joins or leaves it, in the same undo step, and a container on a locked layer is passed over and named in the answer's notes | edit |
| `shape.placement` | Show Size and Position | Home > Arrange |  | ids: array of whole numbers, the shapes to describe; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `shape.protect` | Protection | Developer > Shape Design |  | ids: array of whole numbers, the shapes to set; locks: object, each key a lock and each value true (locked) or false (free), at least one. The keys are width, height, aspect, move_x, move_y, rotate, begin, end, text_edit, format, select, delete, from_group_format, replace, theme_colors, theme_effects, theme_fonts, theme_connectors, theme_index (the Protection dialog's boxes), calc_wh, crop, cust_prop, group, variation and vtx_edit. A key may also be the name of the lock's cell (LockWidth). A lock a shape reads already is not written, and a guarded one is kept and named in the answer; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.protection` | Show Protection | Developer > Shape Design |  | ids: array of whole numbers, the shapes to describe; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `shape.remove_from_group` | Remove from Group | Home > Arrange |  | ids: array of whole numbers, the members to take out of their groups: each goes one level up, just above the group it left, and draws where it did, and the group's frame is fitted to the members left. A container or a list takes what it holds along, at every depth. A group that loses every member it has is deleted in the same undo step, as shape.ungroup takes it away. Its own text, geometry and cells go, and a connector glued to it keeps a plain point where its end was. Its members stand in its place in their order, and the answer's deleted lists it. A member of a group with LockGroup, or of a group inside one, is not taken out and is listed in the answer's locked, with says, the words of why. A call of only such members is refused in words. It refuses in words a shape in no group and a member of a container of a design. It also refuses a group holding a shape on a locked layer; break_master: true or false, optional (default false). True takes a part out of a shape made from a master too, which breaks the link of the whole shape to it: neither the part nor the group left names a master. The call is otherwise refused in words; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.rename` | Shape Name | Developer > Shape Design |  | id: whole number, the shape to rename; page: whole number, optional, the id of the page (default: the first page that holds the shape); name: text, the name it takes, trimmed, 1 to 255 characters with no control character. No other shape of the same level (the page's top level or one group's members) holds it in any case, and it reads Sheet.&lt;number> only with the shape's own id. Name and NameU are written and marked as given by a person, and ID and text stay. A formula or link that read the shape by its old name reads it by Sheet.&lt;ID>, so no value changes. One undo step named Special Properties | edit |
| `shape.resize` | Resize Shape | Home > Shape |  | id: whole number, the shape (give id or ids, not both); ids: array of whole numbers, instead of id: several shapes resized as one. Then x, y, width and height are the box on the page that the joint box of the shapes (the box that holds their boxes, a connector counting by its two ends) is made, x and y its lower-left corner. Every shape is carried by the stretch that takes the old box to the one asked for: its place by the stretch, its width and height by the lengths the stretch gives its own axes, and its turn kept. A connector's free ends go by the stretch, and a group is one shape whose members follow it. A shape with LockHeight set keeps its height and is sized along its width, and one with LockWidth the reverse. A shape with both locks or with one of them and LockAspect is left alone and listed in the result's locked, with says, the words of why, and so is a connector with either lock. The resize is refused when every shape is left alone or nothing at all changes for it, and a shape with LockAspect alone is stretched by the same factor on both axes. With id the locks are read too. A shape with LockWidth or LockHeight keeps that length and takes the other. One with LockAspect alone is sized by one factor (the factor of the axis that changes, else the mean of the two), the side or corner pulled moving. Both size locks or either with LockAspect refuse a size that differs, and a lock that leaves nothing to change refuses it. The answer lists under locked the shape a lock held, with says, the words of why; x: number, with id. It is inches from the page's left edge to the corner of the box that is at (0, 0) of the shape's own frame. That is the box's lower-left corner for a shape that is not turned or flipped, but its lower-right corner for one flipped left to right (FlipX) and its upper-left corner for one flipped top to bottom (FlipY). It is a corner that turns with the shape (after a quarter turn counterclockwise it is the lower-right corner on the page); y: number, with id. Inches from the page's bottom edge to that same corner; width: number, more than 0. The box's size along the shape's own x axis (with ids, the width of the joint box asked for); height: number, more than 0, along its own y axis (with ids, its height); angle: number, optional, with ids. The box is turned by this many degrees, counterclockwise: x and y are then the page point of its lower-left corner, and width and height lie along its sides. A box turned by other than whole turns takes no snap; page: whole number, optional. The id of the page (default: the first page with the shape); snap: true or {zoom, scaling, view, keep}, optional. Snap the edges the resize moves by the document's Snap & Glue settings (with ids, the edges of the joint box, which is square to the page, at most 512 shapes). Its view [x0, y0, x1, y1] is the visible part of the page in inches, and a width or height stops at that of a shape in it (all shapes when it is left out). With keep, "proportions" keeps the shape's own proportions: from a corner the opposite corner stays, and from a side the opposite side stays and the other axis grows about its middle. A shape that is turned or flipped is snapped along its own axes, its sides meeting the like sides of shapes turned alike and its corners and side middles meeting lines of the page. One whose corners on the page are no rectangle is not snapped. A shape too thin or too flat for its proportions to fit the page is refused with keep | edit |
| `shape.restore_default_size` | Set to Default Size |  |  | id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). Sets Width and Height back to the User.DefaultWidth and User.DefaultHeight of the shape (a constant times its DropOnPageScale), the pin kept, for a shape whose built-in master declares this effect, whether or not its menu shows the row. It is refused in words, with nothing changed, where the row is disabled, read only or holds a formula of its own. So is a call on a locked layer, against a size lock, and for a default size that is missing or not more than 0. A size that GUARD holds stays and is listed under guarded. Answers {page, id, effect, changed} (notes: in words, the containers on locked layers that were not fitted). A shape at its default size is no undo step. Opens nothing | edit |
| `shape.rotate` | Rotate Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to turn; angle: number, optional, degrees counterclockwise, the angle each shape is turned to about its own pin (give angle or by, not both); by: number, optional, degrees counterclockwise added to the angle. For a member of a group, angle is its own Angle, in its group's frame, and by turns it that far as it is seen on the page. One shape turns about its pin, and several turn as one about the middle of their joint box; about: {x, y}, optional, with by. It is the point of the page in inches that each shape's pin turns about, instead of the pin or the middle of the joint box. A set (a selection, or a group's box) then turns about the point the caller names. A shape with LockRotate set, or a line with LockWidth, LockBegin or LockEnd, is left alone and listed in the result's locked, and the turn is refused when every shape named is locked; snap: {zoom, radius, view}, optional, with angle and one shape. The angle is the pointer's, and radius is how far the pointer is from the pin in inches (it is needed). The angle comes to the angle of another shape within a pull of 6 points at the pointer. Else it comes to the step of the rotation handle for radius times zoom points (15, 5, 1 and 0.1 degrees, finer the farther out). The result's snap.angle is where it came to, and view [x0, y0, x1, y1] is the visible part of the page in inches, which a turn has no use for; page: whole number, optional. The id of the page (default: the first page holding all the shapes); label: text, optional. The name of the undo step (default Rotate Shape, and Size & Position gives its own) | edit |
| `shape.run_action` | Run Shape Action |  |  | id: whole number, optional, the shape; row: text, the name of a row shape.actions lists, in any letter case; page: whole number, optional, the id of the page (default: the first page with the shape). Without an id, page is needed, and the row is one of the page's own. Chooses the item. A behaviour the shape's built-in master declares for the row runs while the row holds no formula or the master's own. It writes cells of this shape alone, all or nothing and one undo step, and answers changed (false for a choice already made, which is no step). Or it writes nothing and answers opens with the dialog's word (ask_shape_data with rows, line_ends, or a stencil's own), which a window opens and a program does not. Otherwise a formula that calls SETF runs (effect set_cells). It is worked out once on the shape, and each SETF call writes its cell the moment it is reached, whatever GUARD or a Protection lock says, so a later call reads what an earlier one wrote. What reads them is worked out, all in one undo step named Shape Action. A cell that is not there and a shape on a locked layer are left as they are and counted in notes, and the item is refused when nothing it asks for can be done. At most 64 writes are made, the others counted in setf_dropped. A formula that is the one call DOCMD(n) of an application command DiaCraft has a command for runs too: 1045 to 1048 the order of the shapes, 1057 and 1058 the flips, and 2270 a new lane before a lane or a new phase before a phase (on any other shape the item is greyed). Each is one undo step, as that command is. These write nothing and answer opens with a word, which a window opens and a program does not: 1009 document_properties (the Info page of the File view), 1032 field, 1065 format_line, 1067 format_text, 1076 page_setup, 1227 text_tool, 1312 shape_data, 1496 page_width and 1585 and 1619 hyperlinks. So does the one call OPENGROUPWIN() on a group, which answers opens group_window. Beside SETF calls a DOCMD runs after their writes in the same step, and where several open something the last one does. A formula that calls HYPERLINK or GOTOPAGE runs too, its writes first. Where the last of them says to go is answered under follow as hyperlink.follow answers for a link: page, id, link, new_window, extra_info, kind and its target_page, target_shape or url. Nothing is opened and no page is turned by a command: a window goes there. A link a click refuses, and a page name no page has, are refused in those words, or noted beside what the item did. No code of a file is run: an item that calls an add-on or a macro anywhere in its formula is refused. Answers {page, id, row, effect} (with opens, changed, notes in words, or the command's own answer under result). An item that cannot be chosen, and one that opens a submenu, is refused in words and changes nothing | edit |
| `shape.screen_tip` | Read ScreenTip | Insert > Text |  | id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). Answers the effective Comment text, cut to at most 4096 bytes with truncated true when cut | query |
| `shape.set_behavior` | Behavior | Developer > Shape Design |  | ids: array of whole numbers, the two-dimensional shapes to set (a connector, a line or a guide is refused); placement: text, optional. It is auto (let the application decide: placeable once a connector is glued to the shape), route_around (always placeable) or none (neither: a route does not go round it); route_through_x: true or false, optional. A level leg of a route may go through the shape; route_through_y: true or false, optional, an upright leg of a route may go through the shape; do_not_move: true or false, optional. A layout leaves the shape where it is; no_move_on_drop: true or false, optional. A drop that shoves does not move the shape away and may not land on it; allow_on_top: true or false, optional, a layout may put placeable shapes on top of the shape; plow: text, optional, as_page, never or always. It says whether dropping the shape moves other shapes away; show_handles: true or false, optional, NoObjHandles. The sizing, turning and end handles of the selected shape are shown (any shape but a guide); show_control_handles: true or false, optional, NoCtlHandles: the control handles are shown (any shape but a guide); show_box: true or false, optional, NoAlignBox. The thin line round the selected shape is drawn (any shape but a guide); in_group: text, optional, ResizeMode, for a two-dimensional shape. It is group (use the group's setting), reposition (reposition only) or scale (scale with the group); can_be_split: true or false, optional, ShapeSplittable. Shapes dropped on the connector may cut it, for a connector or a line; splits: true or false, optional, ShapeSplit. The shape may cut a connector it is dropped on, for a two-dimensional shape; non_printing: true or false, optional, NonPrinting: the shape is left out of a printout, a PDF and a picture of pixels (any shape but a guide); joins_groups: true or false, optional, IsDropSource. The shape becomes a member of a group that accepts drops when it is dropped on it (any shape but a guide); select: text, optional, SelectMode, for a group. It is group_only, group_first or members_first: what a click on a group picks; own_content: text, optional, DisplayMode, for a group. It is hide, behind or front: where the group's own drawing stands among its members; edit_group_text: true or false, optional, IsTextEditTarget. Typing on the group goes to its own text and not to a member, for a group; snap_to_members: true or false, optional, IsSnapTarget. The members of the group are snap and glue targets, for a group; takes_drops: true or false, optional, IsDropTarget: the group accepts shapes dropped on it, for a group; double_click: text, optional. It is default, nothing, text (edit the shape's text), group_window (a group only), sheet (open its ShapeSheet), help or page: what a double click on the shape does, any shape but a guide. A formula DiaCraft does not write stays until a choice is set; help_text: text, optional, with double_click help, the words of the help call; goto_page: text, optional, with double_click page, the name of a page of the drawing; new_window: true or false, optional, with double_click page, the page opens in a new window; route_style: text, optional, for a connector, ShapeRouteStyle. It is page_default, right_angle, straight, org_chart, flowchart, tree, network, centre_to_centre, simple, simple_horizontal_vertical or simple_vertical_horizontal; direction: text, optional, for a connector whose style takes one, top_to_bottom, bottom_to_top, left_to_right or right_to_left; appearance: text, optional, ConLineRouteExt, for a connector. It is page_default, straight or curved; reroute: text, optional, ConFixedCode, for a connector. It is freely, as_needed, never or on_crossover; jump_add: text, optional, ConLineJumpCode, for a connector. It is as_page, never, always, other or neither; jump_style: text, optional, ConLineJumpStyle, for a connector. It is page_default, arc, gap, square or sides2 to sides7; interaction: text, optional. It is line or box: the shape is made a line with two ends, or a box, and is drawn where it stood. A connector and a guide keep the way they are handled, and a box that a GUARD formula holds stays a box. A box that does not fit a shape named is refused in words and nothing changes; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.set_end` | Set Line End | Home > Arrange |  | id: whole number, the line or connector, or ids in its place; ids: array of whole numbers, several lines whose same end goes to the place, each keeping its other coordinate, in one step Size & Position 1-D: a line that is glued or locked there is passed over and named under says, and a call that moves none fails in its words; end: text, begin or end; x: number, optional. Inches from the page's left edge to the place the end goes; y: number, optional, inches from the page's bottom edge (give x, y or both: a coordinate left out keeps its place). An end whose LockBegin or LockEnd is set, and either end of a line whose LockWidth is set, is not moved: refused in words; unit: text, optional, the unit of length that x and y are to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cells keep theirs; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `shape.set_length` | Set Line Length | Home > Arrange |  | id: whole number, the line or connector, or ids in its place; ids: array of whole numbers, several lines, each given the length about its own begin, in one step Size & Position 1-D: a line that cannot take it is passed over and named under says, and a call that changes none fails in its words; length: number, more than 0, inches between its ends, which keep their direction. The end that is not glued moves, and is not moved when its LockBegin or LockEnd, or the line's LockWidth, is set (refused in words); unit: text, optional, the unit of length that the length is to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cell keeps its own; page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.set_screen_tip` | Set ScreenTip | Insert > Text |  | id: whole number, the shape; text: text, at most 4096 bytes, an empty text clears the tip; page: whole number, optional, the id of the page (default: the first page with the shape). Changes only the Comment cell as one undo step | edit |
| `shape.set_text` | Set Shape Text | Home > Shape |  | id: whole number, the shape. A group that sends typing to a member takes the words on that member, and a member that is named takes them itself; text: text, needed without edits, the text the shape takes (empty takes the text away); start: whole number, optional, and with end. It replaces only the characters from start up to end of the shape's text, counted in characters from 0 and not counting its fields, and keeps its runs and fields. The text is then what goes in their place, and a start equal to end inserts it. The shape's text is the text it shows, its master's when it holds none of its own, which the shape then holds as its own with the change made; end: whole number, optional, see start; edits: array, optional, not with text, start or end. Entries of {start, end, text}, at most 256, each replacing the characters from start up to end of the text as it is before the call. They stand in order and do not overlap, two may touch, but not two points at one place; formats: array, optional, with edits or with text. Entries of {start, end} and the letter keys of text.format (font, size, bold, italic, underline, double_underline, strike, double_strike, color, case, position, transparency, scale, spacing), at most 256, each formatting the characters from start up to end of the text as it is after the change. A shape with LockFormat takes none. A shape whose LockTextEdit is on keeps its characters: a call with text or edits is refused; paragraph_formats: array, optional, as formats with the paragraph keys of text.format; page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.size` | Set Size | Home > Arrange |  | ids: array of whole numbers, the shapes that are given the size, each keeping its pin; width: number, optional, more than 0. Inches along each shape's own x axis; height: number, optional, more than 0, inches along each shape's own y axis (give width, height or both). A line and a connector are refused, but a wide arrow and a pair of lines take a height, without a width, as how wide they are. A shape with LockWidth or LockHeight keeps that length, and one with LockAspect alone takes the factor of the length given on both axes. A shape the locks leave nothing to change is passed over, and the answer lists under locked the shapes a lock held, with says, the words of why. A call that sizes nothing for the locks fails in those words. Shapes with two ends alone, a block arrow, a wall or a pipe, take a height, without a width, each about its own ends. A connector, a straight line, a height held by GUARD and one held by LockHeight are passed over with the words under says, and a call that sizes none of them fails in those words; unit: text, optional, the unit of length that the width and the height given are to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cells keep theirs; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.ungroup` | Ungroup Shapes | Home > Arrange | `Cmd+Shift+U` | ids: array of whole numbers, the shapes to ungroup. Each one that holds members is taken apart, one level, and its members take its place and draw where they did. One that has words or a figure of its own stays as a plain shape with them, whose box fits the figure, and is listed in ids. A group with no members is made a plain shape again, with the same id and nothing else changed, counts as a group taken apart, is listed in ids and makes the undo step Ungroup. One with no members, no words and no figure of its own is deleted, and not listed in ids. Each SVG, EMF, WMF and StarView picture among them, and each object of another program that shows one, is taken apart too, in the same undo step named Ungroup: the shapes Convert to Group makes of it stand where the picture showed them, and are listed in ids. A picture that does not convert is listed in skipped, in the words of shape.convert_to_group, and with nothing taken apart the call is refused in the words of the first. What a metafile holds that shapes cannot show is counted in notes. Any other shape with no members is left alone. A shape whose only members are its data graphic's is left as it is, with nothing taken apart, and makes one undo step named Ungroup. One that holds members of its own besides the graphic's is taken apart with them. The members of its graphic stay shapes of the page, each an instance of its style's master that shows what it showed and is on the Data Graphic layer. The shape's Shape Data and its graphic go with it, and the step is named Ungroup. A group with LockGroup, and a group inside one, is not taken apart and is listed in the answer's locked, with says, the words of why. So are a list, a frame, a lane and a phase of a flowchart, a pool, and a callout of the Insert tab. An ungroup of only such shapes is refused in words. A container that is a group leaves the shapes that drew it, and what it held is in it no more, as after container.disband, which refuses the same ones; break_master: true or false, optional (default false). True takes apart a shape or a picture made from a master too and breaks its link to it: what the master gave is written on the shapes, and none names a master. A call that names such a shape is otherwise refused in words, and a picture that comes from a master is listed in skipped; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `stencil.list` | List Stencils |  |  | page: whole number, optional, the id of a page of the open drawing (default: its first page that is not a background, and US with no drawing). A master with a US and a metric size (its units and variants) is listed in the size of the units that page's drawing scale shows; document: true or false, optional. With true the Document Stencil is listed too, first: the drawing's own masters that are not hidden, in the drawing's order (its id is `document`, and with no drawing it is not listed) | query |
| `style.rename` | Rename Style | Developer > Show/Hide |  | id: whole number, the id of the style sheet to rename; name: text, the name it takes, trimmed, 1 to 255 characters with no control character, which no other style holds in any case. A built-in style (No Style, Text Only, None, Normal, Guide, Theme, Connector) keeps its name. Name is written and NameU too where the two were equal and no formula reads the style by NameU. Shapes hold a style by its ID, so none changes. One undo step named Rename Style | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `document.properties` | `{title, subject, author, manager, company, category, keywords, comments, custom, custom_total, readonly}`: the summary fields, and the first 256 custom properties a person gave the drawing, as `{index, name, type, value, editable}`. `custom_total` counts all of those, and `readonly` names a field too long to edit ([Drawing properties](#drawing-properties)) |
| `document.set_properties` | What `document.properties` answers, after the summary text and the custom operations given. Each accepted edit is one undo step, and a property the command cannot safely edit stays unchanged |
| `select.by_region` | What `select.by_type` answers, with `partial`, `work` (the tests made), `steps` (the pieces a curve was cut into) and `coarse?`. A shape with `LockSelect` is left out while the drawing protects shapes, and counted in `protected` |
| `select.by_type` | `{page, ids, count, looked_at, unread?, locked?, protected?, read?, overlong?}`: the page's top-level shapes of the types, roles and layers given, in its order, back to front. `protected` counts the shapes a `LockSelect` left out while the drawing protects shapes |
| `select.choices` | `{page, types, roles, layers, no_layer, looked_at, read, lookups, unread?, overlong?}`: each type and role as `{word, label, count}`, and each layer of the page as `{ix, name, locked, count}`. `no_layer` counts the shapes on none of the layers |
| `shape.actions` | `{page, id, items, tags}`: the shape's shortcut menu, or with no `id` that of the page's own rows and tags, each item as `{row, label, menu, access_key, access_at, enabled, checked, begins_group, at_bottom, effect, why, children}`. `tags` holds each action tag with its rows |
| `shape.add_to_group` | `{page, group, added, ids}`: the shapes, in the same list as the group, become its front members in their drawing order, and draw where they did. One undo step, **Add to Group** |
| `shape.align` | `{page, moved, locked?, says?, notes?, kept?, guarded?}`: the shapes move to the first one named. A move lock holds a shape, and an align whose only shapes left to move are locked fails |
| `shape.align_shapes` | What `shape.align` answers, and with a guide `guides`, `held` and `loose` |
| `shape.array` | `{page, ids, created, selected, notes?}`: Array Shapes, one undo step. `ids` are the copies, and `selected` names the copies alone. Rows and columns both 1, a spacing of 0 between centres, a place past what a page may hold, more shapes than one paste may make, and a locked layer fail in words |
| `shape.autoalign` | `{page, shapes, moved, locked, inside_groups}`: lines up the shapes. One undo step, **Auto Align** |
| `shape.autoalign_space` | What `shape.autospace` answers, with no columns and no rows: lines up the shapes, and puts each one space from the shape before it. One undo step, **Auto Align and Space** |
| `shape.behavior` | `{page, shapes}`: the cells of placement and of the Behavior dialog for each shape named, once, in the order named. The Behavior tab's boxes and `fits` are, `placement_fits` says whether the Placement tab is the shape's, and `double_click` with `help_text`, `goto_page` and `new_window` is. `obstacle` and `why_not` say whether a route goes round the shape |
| `shape.change` | `{page, master, name, changed, renumbered, unchanged, skipped, glue}`: the shapes are replaced by the master, each taking an `ID` of its own that what named the old one follows. They keep their place, pin, size, text, own format, data and glue. One undo step, none when nothing changed |
| `shape.convert_to_group` | `{page, converted, skipped, notes}`: each SVG, EMF, WMF and StarView picture named, and each object by such a picture, becomes a group of its shapes. With no such picture, each plain shape becomes a group with no members, in place. One undo step, **Convert to Group** |
| `shape.delete` | `{page, deleted, connectors_deleted, locked?, says?, quiet?, selected?}`: the shapes go with the connectors glued to them, or leave those with a free end with `connectors: false`. The locks keep shapes as say, and a delete they leave nothing to remove fails |
| `shape.distribute` | `{page, moved, locked?, says?, notes?, kept?, guarded?}`, and with `guides` also `guides`, `held` and `loose`. A move lock holds a shape. Fewer than three shapes that count fail in words, and shapes already in place are no undo step |
| `shape.drop` | `{id, master, name, page, width, height}`, and more for a stencil file, an org chart position, a drop scale, or a master a rule builds ([What a drop takes and answers](#what-a-drop-takes-and-answers)). The master is copied into the drawing when it is not there, under a free name. With `into_group` it joins that group. Its fields show their values. `attach` can add `attached_to`. Drain parts can add `fitted` and `split` |
| `shape.flip` | `{page, flipped, locked?, says?, notes?, guarded?}`. A shape with `LockRotate`, or a line a lock holds, is left alone and listed, and a flip of only such shapes is refused. `notes` names the lines and connectors that lost their glue |
| `shape.group` | `{page, id, members}`: a group whose frame is the box that holds the shapes, which keep drawing where they did. One shape alone makes a group that holds it. Instances get a copy of their master's geometry, and every member but a line holds its size and place as shares of the group's size. `LockGroup` refuses members |
| `shape.in_group` | What the command run answers. What it makes on the page is a member of the group, in one undo step with the command's own name ([A command inside a group](#a-command-inside-a-group)) |
| `shape.link_off_page` | `{id, page, to, name, made, partner, same_text}`: links an off-page reference to page `to`, named `name`. `made` says whether the call made that page, and `partner` is the `ID` of the second reference there, or `null`. One undo step, Link Off-Page Reference |
| `shape.members` | `{page, id, members, count, unread?}`: the shapes directly inside the group, back to front, each `{id, group}` ([The shapes inside a group](#the-shapes-inside-a-group)) |
| `shape.move` | `{page, moved, locked?, says?, guarded?}`: how many of the shapes named moved (MOVE-1D). A move that moves nothing counts none, and is no undo step. `keys` names the step Move Objects. A lock holds a shape on its axis, and a move the locks hold to nothing fails. `into_group` joins a group. Drain parts that joined others add `fitted`. A member moved out of a locked container adds `kept` and a note |
| `shape.move_by` | What `shape.move` answers, or with `duplicate` what `shape.duplicate` answers: Moving Selection, one undo step |
| `shape.order` | `{page, moved}`: how many shapes changed place, what a container took along among them |
| `shape.pin` | `{page, pinned, locked?, says?, notes?, kept?, guarded?}`: how many shapes changed. A named place moves the shape and keeps `PinX` and `PinY`; a point, and `shape_stays`, keep the shape where it is. A move lock holds a shape, and a call the locks leave nothing to do fails |
| `shape.place` | `{page, moved, unplaced, locked?, says?, notes?, kept?, guarded?}`: each shape gets its pin at the place, as `shape.move` would move it there. A line moves only its ends that are not glued. A lock holds a shape on its axis, and a place the locks hold to nothing fails |
| `shape.placement` | `{page, units_per_inch, shapes}`: each shape's `{id, name, one_d, group, x, y, width, height, angle, pin, pin_at, flip_x, flip_y, begin?, end?, length?, across?, takes_height?}`, what the Size & Position window shows |
| `shape.protect` | `{page, changed, guarded}`: how many shapes had a lock written, and the locks kept because their formulas are guarded. One undo step, `Protection Properties`, and none when nothing is written |
| `shape.protection` | `{page, shapes}`: the 25 locks of the `Protection` section of each shape named, once, in the order named, each `true` when its value works out to anything but 0 |
| `shape.remove_from_group` | `{page, removed, ids, deleted?, locked?, says?}`: each member goes one level up, just above the group it left, and draws where it did. `deleted` lists the groups that lost their last members and went. One undo step, **Remove from Group**. A part of a shape made from a master is taken out with `break_master` alone |
| `shape.rename` | `{id, page, name, was}`: the shape's `Name` and `NameU`, given by a person. Its `ID` and text stay, and a formula or link that read it by name reads it by `Sheet.<ID>`. One undo step, **Special Properties** ([Names](#names-and-the-drawing-explorer)) |
| `shape.resize` | `{page, id, locked?, says?, guarded?}`, or with `ids` `{page, resized, locked?, says?, snap?, guarded?}`. The size locks keep an axis or the proportions, or refuse the size, and a resize they refuse whole fails. A group is sized as a shape, and its members follow |
| `shape.restore_default_size` | `{page, id, effect: "restore_default_size", changed, notes?, guarded?}`: the width and height back to the default size of the shape's stencil, about the pin. One undo step, none at the default size, and it opens nothing |
| `shape.rotate` | `{page, rotated, locked?, guarded?}`: how many were turned (ROTATE-1D-1), and the shapes a lock left alone. An angle a shape has already, and a connector with both ends glued, are not counted. When none is, the command is no undo step |
| `shape.run_action` | `{page, id, row, effect}`, with `opens` and a word for an item that opens something, or `result`, the answer of the command that ran. An item that sets cells answers `set_cells` with `changed` and `notes`, and one that calls `HYPERLINK` or `GOTOPAGE` adds `follow`. A master's own effect answers `changed`, or `opens`. An item that cannot be chosen is refused |
| `shape.screen_tip` | `{page, id, text, truncated}`: the effective `Comment` text, read through the master and the styles, at most 4,096 bytes, and cut at a character boundary ([ScreenTips](#screentips)) |
| `shape.set_behavior` | `{page, changed}`: how many shapes were written. Each box is a cell written locally, and only where the shape reads something else. One undo step, `Behavior Properties`, and none when nothing is written. It routes nothing |
| `shape.set_end` | `{page, id, changed, guarded?}`: an end of a line or connector put at a place. An end that is glued is refused, and so is an end its `LockBegin`, `LockEnd` or the line's `LockWidth` holds. With `ids`, `{page, ids, changed, says?}` |
| `shape.set_length` | `{page, id, changed, guarded?}`: the end that is not glued moves along the line. It is refused when its `LockBegin` or `LockEnd`, or the line's `LockWidth`, is set. With `ids`, `{page, ids, changed, says?}` |
| `shape.set_screen_tip` | `{page, id, changed}`: writes or clears the `Comment` cell, as one undo step, when the text differs from what the shape shows. An empty text keeps an empty value of the shape's own over a tip of its master ([ScreenTips](#screentips)) |
| `shape.set_text` | `{page, id}`, the shape asked for. The text goes where typing goes. An empty text takes it away, so a shape that shows its master's text then shows none. With `start` and `end` only those characters are replaced, counted in the text the shape shows, its master's when it holds none. A locked text refuses the change. A run with Chinese characters or kana that no one gave a language gets one ([text](text.md#the-text-of-a-shape)) |
| `shape.size` | `{page, sized, locked?, says?, guarded?}`: how many changed. Each shape keeps its pin, and a group is sized as one shape. The size locks keep an axis or the proportions, and a call that sizes nothing for the locks fails. Shapes with two ends take a height |
| `shape.ungroup` | `{page, ungrouped, ids}`: each shape named that holds members is taken apart, one level, and `ids` are the members. A picture that holds shapes comes apart into them. A group with no members becomes a plain shape, and goes when it shows nothing. A grouped shape made from a master needs `break_master`. The step is **Ungroup**. A data graphic's members follow [the graphic rules](data.md). `LockGroup` passes a group over |
| `stencil.list` | `{stencils, available}`: the stencils open, with their masters, sizes and categories, and the shipped built-in stencils that are not open ([What the list holds](#what-the-list-holds)) |
| `style.rename` | `{id, name, was}`: the style sheet's name. A built-in style keeps its name, and a style takes no name another holds. One undo step, **Rename Style** ([Names](#names-and-the-drawing-explorer)) |

## Selecting by type and by region

Selection stays in the window. Three queries answer **which shapes a selection would hold**: they change nothing, are no undo step
and are not journaled, and the window selects what they answer. The reference application was never taken apart, so what its
pages leave open is DiaCraft's own.

### What a shape is

A shape's *type* is what the file says: `Type` Shape, Group (a shape with members is one) or Guide.

* For `Foreign`, the type is the `ForeignType` of its `ForeignData`: Bitmap, Metafile or EnhMetaFile, Object is OLE, and Ink.
  With none, the picture's content type decides: EMF and WMF are metafiles, the rest bitmaps.
* A picture that comes from a master holds no data of its own. Its type is that of the picture it shows, its master's.
* **A connector, a container or a callout is a Shape too**: a role is a different question.
* The roles are **Connector**, **Container** and **Callout**. A connector is a one-dimensional shape: its four end cells are there,
  as the pointer's own reading of a connector has it. A container is `User.msvStructureType` Container or List, as a list is a
  container. A callout is `User.msvStructureType` Callout, or a shape tied to the shape it points at.
* **`no_layer`** takes the shapes on none of the page's layers, the dialog's `{No Layer}`. A number the page has no layer for
  counts as none. It adds to the layers asked for.
* **With a `mode`** (`type`, `role` or `layer`) the query reads the one list of that mode, and the dialog always asks this way. An
  empty list takes nothing. A list of another mode is refused in words.
* **Without a mode, the entries of one list are alternatives and the lists are put together by and.** An empty list asks nothing.
* A layer is named by its `Name` (then its `NameUniv`) or by its `IX`, and one the page does not have is refused in words.
* A shape deleted from its master is not there.

A shape on any locked layer is **never taken**, by type or by region. Lock "stops shapes on the layer from being
selected".

* The answer's `locked` counts the shapes the query would have taken but for it. The counts of `select.choices` are of what the
  page holds, locked shapes included.
* **A shape only on hidden layers is not taken either**, as a hidden shape cannot be selected. It is not counted in `locked`. This
  is the same rule as the window's pointer.
* The layer table, the names and the caps of a list of layers are the layers' own.

### A region

The region is a polygon, **the last point joining the first**. Repeated points, and a closing point equal to the
first, are dropped. Fewer than three different points are refused.

* By default a shape is taken only when it lies **wholly** inside the region, on its edge allowed. With `partial`, a shape the
  polygon **touches, crosses or lies inside** is taken too.
* A shape's place is **its box** carried through its turn (the four corners), **together with the paths it draws**. A section with
  `NoShow` 1 is not drawn. Of a group these are its own paths: a member that reaches past the group's box is not looked at.
* **A one-dimensional shape is its path alone**, or the straight line between its ends when it draws none. The box of one is that
  line, and a bend of its route is outside it.
* A net is a polygon of four points that is a rectangle, and is tried by one box test.
* The result is in the page's order, so a net lists the shapes in that order, and the primary is the backmost.
* A shape is first tried by its box, a connector aside. A box the polygon's own box does not touch is out of reach, and a path that
  sticks out of its shape's box is not looked at for it.
* For **wholly**, the box and the paths must all be inside. So a lasso that cuts a diamond's box corner off does not take the
  diamond: the frame drawn round a selected shape is its box.
* The page's scale is applied: the polygon is in paper inches.

### What a selection costs

counted.

* A selection by type or by region reads every top-level shape of the page, however many there are. The answer's `unread` says how
  many were left, which is none on a page a drawing can hold.
* A polygon has at most 2,048 points, checked before any is read.
* The paths come from the snap's reader of outlines, under **one page budget**. A shape whose paths it cannot pay for is taken by
  its box, and counted in `coarse`.
* **A curve is paid for before it is cut.** The pieces it needs are bounded from its control points (Wang's bound), and charged to
  the shape's 4,096 pieces. So a curve with control points a million inches away is refused as a curve, and its shape taken by
  its box. `steps` counts the pieces made.
* **Every test of a point or a segment against the polygon's edges is counted** (`work`), and charged before it is made. More than
  40,000,000 is refused in words ("draw a simpler loop or a smaller one").
* A point or a segment is tried against the edges level with it, so a loop's cost grows with its shapes and not with its edges. A
  loop whose edges each run the whole height pays for every one.
* **A layer list is read where it lies**. A shape's own `LayerMember` of more than 16 KiB is read as empty, and
  counted in `overlong`. A list that an instance would take from its master is not read, so a master's long list costs nothing.
* At most 1,024 pieces of a shorter list are read, every piece counted. The bytes read (`read`) are charged against 8 MiB for the
  whole selection, and past it the query is refused in words.
* `select.choices` finds a layer by one table built once (`lookups`). A page with more than 4,096 layers is refused in words.
* A list of `layers` holds at most 4,096 entries, as many as a page has layers. A list of `types` or `roles` holds at most 64.

**Saved and reopened.** The queries change no file. What they read is the model: types, `Foreign` data, `User` rows, `Layer` rows
and `LayerMember`, which every format keeps.

### Selecting in the window

| Control | Sends |
|---|---|
| Home, Editing, Select, Area Select | The window's `tool.area_select`: each drag draws a net, **even from a press on a shape that is not selected**. The tool stays on (below) |
| Home, Editing, Select, Lasso Select, and Draw, Tools, Lasso Select | The window's `tool.lasso_select`: each drag draws a loop, from the same places as Area Select's net. The pointer's places are at least 3 screen points apart, at most 2,048, simplified to 1.5 screen points on the release. The tool stays on (below) |
| A net from bare page with the Pointer Tool, Area Select's net, a loop, released | One `select.by_region` (a net as a `polygon` of four points) with the option below. The shapes it answers are selected after those Shift or Ctrl kept. **Nothing is sent that changes the drawing.** A refusal is a notice, and leaves what was kept |
| Home, Editing, Select, Select by Type | The window's `window.selectByType`: the dialog below. OK sends one `edit.selectByType`. Cancel and Esc select nothing, and Enter is OK while nothing in the dialog has the keyboard |
| `edit.selectByType {mode?, types?, roles?, layers?, no_layer?}` | Runs `select.by_type` for the page on view and selects the answer, with no dialog |
| `edit.selectRegion {polygon? or rect?, partial?, add?}` | Runs `select.by_region` for the page on view, as a net or a loop does, `add` keeping what is selected |
| File, Options, Advanced, "Select shapes partially within area" (`window.selectPartially {on?}`) | The program-wide option: **off at first, as the reference application's page states**, and kept with the person's settings. On, a net, Area Select and Lasso Select also select the shapes they touch. OK of the Options dialog sends one `window.selectPartially` when the box was changed |

**Area Select and Lasso Select stay on** until another tool is chosen, the Pointer Tool (Ctrl+1) among them. A net, a loop, a move, a click
and Esc leave them on.

* **A press on a selected shape, or on a handle or an end of what is selected, is the Pointer Tool's press.** A drag of the shape moves
  what is selected, and copies it when it is let go with Ctrl held. A press
  with Shift takes the shape out of the selection.
* **A press on any other shape, or elsewhere on the page, begins the net or the loop.** Without a drag it is a click: on a shape it selects the
  shape, and on bare page it clears the selection. With Shift or Ctrl held, the net, the loop and the click add to what is selected.
* **Esc** calls off the net, the loop or the move in progress. With none in progress it clears the selection.
* The Select menu shows the tool in use as pressed.

**The dialog** (`window.selectByType`) has three modes, one at a time, and opens on Shape type. The lists of the other two are gray.

* **Shape type** has the seven types, **Shape role** the three roles.
* **Layer** has `{No Layer}` and the page's layers (`select.choices`). A list of more than 8 layers has a box that searches it.
* **All** and **None** tick and clear the list in use, the rows that a search hides too.
* OK sends the mode with what is ticked of its list. With nothing ticked it selects nothing.

* **The look.** The net of Area Select is the Pointer Tool's net: the veil, and the crosshair from the press.
* **The loop's trail** is a thin dotted line in the net's outline grey, not closed, with no veil and no box. Nothing is marked on
  the shapes before the release. The dots are still, and no repaint is asked for their sake.
* Every selection outline is solid, but the trail is the pointer's path, not an outline of the selection, so it is dotted and
  still. Both tools show the crosshair from the moment one is chosen. Over a selected shape and its handles, and during a move, the
  pointer is the Pointer Tool's, the copy cursor of a Ctrl-drag among them.
* **State.** `window_state.selectPartially` is the option. `selectByType` is `null` or what is ticked (`types`, `roles`, `layers`),
  and `tool` is `area_select` or `lasso_select` while one of the two is on.
* The dialog's elements are `select_type.type.<word>`, `select_type.role.<word>`, `select_type.layer.<ix>`, `select_type.ok` and
  `select_type.cancel`. The Options box is `options.partial`.
* **A net, a lasso and Select All take every shape of the page** that may be selected, however many there are.
* A shape on a locked layer is not selected by a click either: the window's pointer passes over it ([layers](page.md#layers)).

### What a command takes of a selection

A selection holds every shape of the page. Each command after it takes all of them or says in words what it
does not take. No list is cut without a word.

| Commands | Most shapes in one call |
|---|---|
| Delete, move, align, distribute, rotate, flip, order, resize, place, group, ungroup, add to group and remove from it, send to another page | As many as a page holds |
| Every format (fill, line, effects, text, Quick Style, a color of the theme), protection, behavior, layers, themes allowed or not, and a command on a themed page that makes shapes | As many as a page holds, the members of groups counted for a format |
| `edit.copy`, `edit.cut`, `shape.duplicate`, a paste of this drawing's copy, Auto Align, Auto Space | As many as a page holds |
| The system clipboard's shapes format, a copy for another program, an array, a paste of another program's text | 50,000 |
| Re-Layout Page | 20,000 shapes and 10,000 connectors |
| `container.add` | 20,000: a formula names no more |
| Union, Combine and the other shape operations, Update Alignment Box | 5,000, and fewer where their geometry is more than an operation reads |
| Change Shape | 10,000 |
| A snap of the shapes a drag or an arrow key moves | 512. More move without a snap |

A row that takes less than a page says so: the command refuses the call in words, and nothing changes.

A selection of more than 1,000 shapes has one frame round all of it, with its handles, and the status bar says how
many are selected. The shapes on view get frames of their own when no more than 1,000 of them are on view. A view that holds more
gets none, so that no shape looks left out. Its buttons are not greyed by what the shapes are: a command that does not take them
says so in words. The tabs of containers, swimlanes and org
charts read no shape of such a selection: no Container Format tab shows, and their buttons for chosen shapes are grey. A press of
the swimlane tab asks for the lanes among the shapes selected, and works on their structures.

### The pointer on a large page

What a click, a hover and a drag meet is read from the cells, not from the picture. A read of one shape resolves
dozens of cells, and a page of 5,000 BPMN Tasks holds some 65,000 shapes with their members. So the window reads a shape when
something asks for it.

* **The place of every top-level shape is known at once**: its pin, and a circle round it that holds its box at any turn, with half
  an inch to spare. The pointer reaches every top-level shape of a page.
* A click or a drag reads the shapes whose circle holds the point, at most 2,000 for one question, the front-most first.
* A group's members are read when the group is under the pointer, selected or dragged. Every member is read when a command or a
  click asks for it.
* **The window also reads ahead**, for 20 milliseconds of a frame at the most: the shapes nearest the pointer first, then the members
  of the groups nearest it, up to 5,000 members. So a click also meets what lies outside every circle, such as a far bend of a
  connector or a far label.
* The window holds at most 20,000 members from one frame to the next. Past that it lets go of the groups' members, and reads a group
  again when it is met.
* After an edit, only the shapes the edit wrote are read again.

## Size and position

The Size & Position window's fields send the commands below. `shape.move`, `shape.rotate` and `connector.reconnect` stand for the
rest, and `shape.placement` is the query for what the fields show. The reference application was never taken apart, so every rule
below that no specification settles is DiaCraft's own.

| A field | Is sent as |
|---|---|
| X, Y of a 2-D shape | `shape.place {ids, x?, y?}`, the place typed, for any number of shapes at different places. The Size & Position pane sends one `shape.place` with the place typed |
| Width, Height | `shape.size`; several shapes selected are all sent, as `ids` |
| Angle | `shape.rotate {angle}`. A line takes it too (ROTATE-1D-1) |
| Pin Pos | `shape.pin` |
| Begin X, Begin Y, End X, End Y | `shape.set_end`, one field at a time |
| Length | `shape.set_length` |
| Height of a shape with two ends | `shape.size {ids, height}` |
| Height of a wide arrow or a pair of lines, which is its width | `shape.size {height}` |

### The pin

`shape.pin` puts the pin of each shape at `at`. "The pin sets the point X and Y refer to and the centre of
rotation". **A named place keeps `PinX` and `PinY` and moves the shape; a point, and `shape_stays`, keep the shape where it is.**

* `LocPinX` and `LocPinY` change. With a named place the shape goes by the change of its local pin, carried through its turn and
  flips. Its text and connection points go with it, and connectors glued to it are routed again.
* What follows a move follows here. Containers and lists take and lose the shape, its callouts go with it and a page with Auto Size
  on grows. A hold to a guide breaks as after `shape.place`.
* With a point, or with `shape_stays: true`, `PinX` and `PinY` follow by the change of the local pin, so every point of the shape
  lands where it did. The drag of the pin sends `shape_stays`.
* **Move locks**. A shape whose lock holds a part of the way is not pinned. The answer lists it under `locked` with
  `says`, and a call in which the locks leave nothing to do fails in those words.
* The undo step of a named place is `Size & Position 2-D`. With a point or `shape_stays` it is `Set pin position`.
* `at` is one of nine places: `top-left`, `top-center`, `top-right`, `middle-left`, `center`, `middle-right`, `bottom-left`,
  `bottom-center`, `bottom-right`. Any letter case, `_` or a space for the hyphen, and `centre` for `center` are taken. The names are
  DiaCraft's own.
* Or `at` is `{x, y}`, a point in inches from the corner at (0, 0) of the shape's own frame.
* **A place is written as a formula of the size** (`Width*0.5`, `Height*1`: the form the cell is made with). So the pin keeps its
  place on the box when the shape is sized, and a shape pinned at its top left keeps its top left corner under `shape.size`.
* **A point is written as a value**, which stays where it is.
* The places are those of the shape's **own frame, before its turn and its flips** (y up, so the top is at `Height`). A shape turned
  a quarter turn has its `top-left` where its own top left went, and the name that `shape.placement` reads back is the one sent.
* A pin that is at the place already (to a millionth of an inch) is left as it is, formula and all, and is not counted.
* A line or a connector is refused: its pin is where its ends put it.
* A group is pinned as a shape is. A member of a turned or flipped group moves through its own pose in the group's frame.
* A member named with its group is pinned with it, not left to the group as leaves it. The group's move carries the
  member, and the member goes on by its own. The group is its members' box again after the edit.
* A shape with a cell that `GUARD` holds and the call would write is left as it was, all of it, and listed under `guarded`.
  The other shapes are pinned.
* A shape that stays draws where it did, so no route is made again and Auto Size is not asked. The cells written and what reads
  them are worked out. One undo step, and none when no pin changes.

The pin is dragged in the window. No engine command is added for it.

* **When it shows.** The pointer, with no button down, comes onto the rotation handle of one or several shapes. A connector, a line
  and a shape with `LockRotate` set have no handle, so no pin.
* It stays while the pointer is on the handle, on the pin or inside the selection box, and for half a second after the pointer has
  left all three. The window asks for one more frame at the end of that half second and for no other, so a pin that is not shown
  costs nothing.
* **What takes it away.** Another selection, Escape, another tool, the Format Painter, a text being typed, a selected guide, and a
  drag of anything but the handle and the pin. A drag of the handle or of the pin keeps it.
* On a touch screen, a tap on the handle keeps it until the next tap elsewhere.
* **The mark.** A ring with a plus in it, 11 points across, with 1 point lines in the handles' colours, drawn over the shape, and
  filled when the pointer is on it. The Text Block tool's pin, and the pin a turn is about, are drawn the same way.
* **The drag.** With Snap on and Alt up, the pin lands on the nearest of the nine places of the shape's own box, turned with the
  shape, within the Points strength.
* Otherwise it lands as a place put down does: on guides, connection points, vertices and the grid, each by its own strength. Alt
  leaves it where the pointer is.
* Shift keeps it on the page's horizontal or vertical through its old place, whichever the pointer went further along. The status
  bar reads `Pin X` and `Y`. Escape puts it back.
* **One shape.** Letting go sends `shape.pin`. The place's name goes when the pin is on one of the nine, so the pin keeps its place
  on the box when the shape is sized, as Pin Pos has it. Otherwise `{x, y}` goes, in the shape's own frame.
* The window sends `shape_stays`, so only `LocPinX`, `LocPinY`, `PinX` and `PinY` change and the shape stays where it is. The undo
  step is `Set pin position`. A pin let go where it was sends nothing and makes no step.
* **Several shapes.** The pin shows in the middle of their joint box. Dragging it sets the centre of the next turns (`shape.rotate`
  with `about`) and nothing else: no cell holds it, and no undo step is made.
* It is in the middle again when the selection changes. Its nine places are those of the joint box, on the page's own axes, or on
  the axes of a turned box.

### The size

`shape.size` writes `Width` and `Height` of each shape
named (whichever is given) and nothing else, so **each shape keeps its pin**.

* `PinX` and `PinY` stay. `LocPinX` and `LocPinY` follow when they are formulas of the size, and stay when they are values: the pin
  stays on the page and the box grows from it.
* So with `LocPinX` 2 and `PinX` 5, a width written from 2 to 4 moves the left edge from 4 to 3.
* The sizes are along the shape's own axes, as `shape.resize`'s are. The shape keeps its `Angle`, its flips and its pin,
  and there is no corner to give.
* **A member of a turned or flipped group is sized** as any other: `Width` and `Height` are lengths, which a turn or a flip of a
  group does not change.
* A line and a connector are refused, in the words "it is sized by its ends". One of them among other shapes refuses the whole call,
  and nothing changes. A wide arrow is the exception, and so is a height for shapes with two ends alone.
* **A group is sized as one shape, its members following**.
* `width` and `height` are more than 0. A shape that has the size already is not written or counted.
* Connectors glued to a shape sized follow it and are routed again, as for `shape.resize`. Auto Size is asked for the shapes named,
  in the one undo step.
* **Only the shapes a `Connect` row names are handed to the routing**, as a shape with no connector glued to it can move none. The
  shapes are found with one walk of the page, whatever their number.

A connector drawn as [a wide arrow or a pair of lines](connectors.md#a-wide-arrow) takes a `height` with no
`width`, as how wide its body is or how far apart its two lines are.

* A connector lies along its length, so its height lies across it. The call writes the `User` row `DiaCraftBlockWidth`, and the
  outline follows by its formulas. The ends and the route stay.
* A `width` for one is refused as for any connector: it is sized by its ends.
* `LockHeight` holds the width, and the shape is listed under `locked`.

**A shape with two ends has a height of its own.** A block arrow drawn from end to end, a wall or a pipe takes a
`height` with no `width`, where every shape named has two ends. Its `Height` is written and nothing else, so the ends stay.

* A group with two ends is sized as one shape, and its members follow.
* A connector is passed over, and so is a straight line, whose height is 0, in the words "it is sized by its ends, and has no height
  of its own".
* A height that `GUARD` holds, on the shape or its master, stays and is listed under `guarded`. One that
  `LockHeight` holds is listed under `locked`. `LockAspect` does not hold it: the ends set the length.
* A call that sizes none of the shapes fails in the words of the first one passed over, and makes no step. A guard alone makes no
  such failure. A call that sizes some answers the words of the others under `says`.
* Where the height changes, the step is **Size & Position 1-D**. The window's side handles send it in a batch named
  **Size Object**.
* Wall openings follow as after any change of a wall: a door takes the wall's thickness. Dimension shapes hold `LockHeight`, so their
  height, the distance from what they measure, is kept.
* A road, a metro line and a drain, waste and vent pipe hold their height by `GUARD`. A separator of a wireframe is a straight line.

`shape.size` takes a group: `Width` and `Height` of the
group are written, and **its members follow by the stretch of its frame**.

* It is the same stretch `shape.resize` gives a group, so each member stays at the same place of the group's box.
  A member set to Reposition only goes with the stretch and keeps its size.
* The group keeps its pin: `LocPinX` and `LocPinY` follow when they are formulas of the size. The whole is one undo
  step.
* A member on a locked layer refuses it in words ("resized").
* A shape named together with a group it is in is refused too ("shape N is in group M, which is sized in the same command"), because
  the group's size would carry it a second time.
* The members one command carries are bounded at 20,000, as for a resize.
* The Size & Position pane's Width and Height size a group. Shapes with two ends alone show Height and no Width.

### The ends and the length of a line

`shape.set_end` puts the begin or the end of a one-dimensional shape at (`x`, `y`) on the page, either coordinate or
both, the other keeping its place. A place the end is at already is no change.

* It is `connector.reconnect` to a point, the same code. So the two cells of the end become plain places, and `Width` and `Angle`
  follow by their formulas. A cell of the frame that holds a number only is written (MOVE-1D).
* A route DiaCraft wrote is made again, the label is placed, and a hand-edited path is
  undone.
* The place is a point of the page, carried down through the groups the shape is in to the frame its cells are in.
* **An end that is glued is refused, in words**: "the begin of shape 7 is glued to a shape and follows it: move the shape, or take
  the glue off with `connector.reconnect` to a place first".
* A plain write replaces the end's glue formula and so breaks the glue, and a person who types into the field of a glued end has
  not asked for that.
* Auto Size is asked, in the one undo step.

**Several lines take one end.** `shape.set_end` with `ids` and no `id` puts that end of each line at the place, each
keeping the coordinate not given. The call is one step, **Size & Position 1-D**.

* A line whose end is glued, or held by a lock, is passed over and its words are under `says`. When none moves and one was passed
  over, the call fails in that one's words. A shape that is not a line fails the whole call.

`shape.set_length` sets the distance between the ends **keeping the direction**: the end that is not glued moves
along the line, and the other stays. The window shows Length for a line.

* With no end glued, the end moves and the begin stays. With the end glued and the begin free, the begin moves, as ROTATE-1D-1 turns
  the free end about the glued one.
* With both ends glued, the shapes they join set the length, and the command is refused.
* The direction is that of the ends in the parent's frame, as a group does not change a length. For a line whose ends are one
  place, it is the cell `Angle`.
* `length` is more than 0, and at most a million drawing units. The direction of a line of no length is not given by its ends.
* A length the line has already is no change.

**Several lines take one length.** `shape.set_length` with `ids` and no `id` gives each line the length, each about
its own begin, or its own free end where the other is glued. The call is one step, **Size & Position 1-D**.

* A line glued at both ends, or locked, is passed over as.

**The pane for shapes with two ends.** With shapes that all have two ends selected, one or several, Size & Position
shows **Begin X, Begin Y, End X, End Y, Length, Angle and Height**, and no Width, X, Y or Pin Pos.

* Several show the values of the primary shape, the one with the thicker frame: the one chosen first, and after Select All the one in
  front. So does every box of the pane for other shapes. A value typed goes to every one, in one step **Size & Position 1-D**: a Length
  about each begin, an Angle, a Height or an end about each shape's own ends.
* Height is quiet where no shape selected has a height of its own: a connector or a straight line, which show what their `Height`
  holds, often 0.
* Where the height is held (`GUARD`, `LockHeight`), the box takes the typing all the same. The old value comes back, and no step is
  made. For `LockHeight` the status bar says why. For a `GUARD` nothing is said.
* A wide arrow or a pair of lines shows its width under Height.
* A shape with two ends among other shapes shows Width, Height and the rest as before, with Width and Height quiet.

**Handles at the long sides.** A shape with two ends and a height a person can change shows a round handle in the
middle of each long side, besides the handles at its ends.

* A drag of one goes square to the line between the ends, and the height changes by twice as far, so that both ends stay. A drag of
  0.25 in makes a height of 0.5 in 1 in. The handle snaps as a place does, and Alt stops it.
* The release is `shape.size` in a `command.batch` named **Size Object**, one step. The preview is the box the release leaves.
* A connector, a straight line, a held height, a wide arrow and a shape with `NoObjHandles` have none. Neither has a shape whose
  ends are closer than three handles.
* The handles at the ends win where they meet.
* A drawn path of one segment has none either: its height is its bow.

**A drawn arc has a handle on its bow.** The arc of the Arc tool, a bent line or a stroke of one arc with two ends
shows a third round handle, at the control point in the middle of its arc.

* The bow follows the pointer square to the line between the ends, through that line to the other side too. Both ends stay, and the
  height is what the bow reaches.
* A bow of nothing makes a straight line, which keeps its handle. A line that was drawn straight has only the two ends.
* The release is `shape.segment_bend` in a `command.batch` named **Size Object**, one step. It writes the arc's row as before, as shares of
  the shape's box, with its axis angle and ratio.
* A connector drawn as an arc has none, and neither has a path of several segments, which is Edit Points. An arc whose height is held
  by `GUARD` or `LockHeight`, or whose points are locked, has none.

### Placing shapes

`shape.place` puts the pin of each shape named at `x` and/or `y`, **inches on the page**: the place `shape.placement`
shows (`x`, `y`) and `shape.pin` chose. X and Y are where the pin is.

It is a move of each shape by the distance from where its pin is to the place. So **it does for each shape what `shape.move` does**,
and the shapes need not share a distance:

* A shape moves by its pin.
* A line or a connector moves the ends that are not glued by the same distance, and its pin follows by its formulas. A glued end
  stays where its target holds it (MOVE-1D), and a line with both ends glued has nothing of its own to move.
* The place of a member of a group is a point of the page, carried down through the groups it is in to its parent's frame.
  So `shape.placement` reads back the place asked for.
* **A member named with its group is placed too, and ends at the place as the group does.** The group goes first (document order),
  and the member goes what is left once the group has taken it along. So every pin named is at the place, and no member is moved
  twice: the shift of each group named is carried down to the shapes in it.
* Connectors glued to a shape that moved follow it, and are routed again once for the call. Auto Size is asked, and a shape that
  goes into or out of a container joins or leaves it, in the one
  undo step.

What is written:

* **Snapping is off unless `snap` is given**, with the value `shape.move` takes (`true`, or `{zoom}`; at most 512 shapes). Then the
  box that holds the shapes where they would land is pulled, and the pull is added to the place of every shape, on the axes asked
  for.
* **At least one of `x` and `y`** is given. An axis not given does not move, and only the cell asked for is written: `x` alone writes
  `PinX`, and a `PinY` that is a formula stays one.
* The exception is a member of a turned group, where one axis of the page is both of the group's.
* **A shape at the top of the page gets the number asked for in the cell itself**, not the sum of its old pin and a distance. A pin
  of 1.0 placed at 0.3 is 0.3, not 0.30000000000000004. A member's cell is the sum, in its group's frame.
* As many `ids` as a page holds, in one undo step.

Shapes that do not move:

* **A shape that would not move is skipped**: its pin is at the place already (to a billionth of a drawing unit), or it is a line
  with both ends glued.
* The answer's `moved` counts the shapes that moved, an `ID` named twice being one shape. When none did, the document is not touched
  and there is no undo step.
* **A shape with no place to move from or to is left, and `unplaced` counts it.** Its pin, carried through its groups, is not a
  finite number: a cell holds only finite numbers, but their sum through the groups can overflow.
* Or a write would put a cell past the page's reach: a line with an end a million units out, or a member of a group that far
  away. The other shapes are placed, so one such shape does not refuse the call.
* A shape that is not on the page is `BadParams`, and nothing changes.
* `x` and `y` are numbers within a million drawing units of the page's origin, as a distance of `shape.move` is. `null`, text and
  anything past it are `BadParams`, as JSON has no NaN.

What it reads:

* The shapes are found with one walk of the page, and no search from the top for any.
* The frame the groups above a shape give it is composed from the poses of the groups, **each group's pose read once** for all the
  shapes in it.
* The glued ends are found with one pass over the `Connect` rows.
* Only a shape a connector is glued to, a connector DiaCraft routes, or a group that holds either is handed to the routing, which
  looks each up from the top of the page. `shape.move` hands it every shape named.
* **Which groups hold a shape a connector is glued to is found by one more walk of the page.** It passes "a connected shape is below"
  up from each list of members to its group, and it is skipped when no connector is on the page or no group is named.
* Of a chain of such groups, **only the outermost is handed on**, because its subtree is theirs.

### What the fields show

`shape.placement` answers for each shape named, once, in the order named, in paper inches.

* `units_per_inch` is the inches of drawing to a paper inch, `DrawingScale` over `PageScale`. A window multiplies by it to get the
  length in the inches the cells hold, and turns what is typed back the same way.
* `units` is the unit that each length shows in, by its code: `x`, `y`, `width` and `height`, and for a line `begin_x`, `begin_y`,
  `end_x` and `end_y`. The length of a line shows in the unit of its `width`.
* `name` is the shape's `Name`, else `NameU`, else `Sheet.<id>`, as `NAME()` answers, at most 256 characters. It is the window's
  title.
* `x` and `y` are the **pin on the page**, a member's through its groups. `width` and `height` follow.
* `angle` is in **degrees from 0 up to 360**, counterclockwise: the cell `Angle`. For a line it is the way the line points from its
  begin to its end, and the cell when its ends are one place. `shape.rotate` takes any angle, and keeps -180 to 180.
* `pin` is the local pin `{x, y}`, and `pin_at` the name of the place the local pin is at (to a millionth of an inch) or `"custom"`.
  It is `null` for a line, which has no pin of its own.
* `flip_x`, `flip_y`, `one_d` and `group` (it holds members) follow.
* A line adds `begin` and `end`, each `{x, y, glued}`, with the end's place on the page, and `length`. A wide arrow and a pair of
  lines add `across`, how wide they are. `takes_height` says whether it has a height or width of its own, held or
  not.
* `glued` is either `null` or `{id, point}`: the shape and its connection point counted from 0, `point` being `null` for glue to the
  whole of the shape.
* A window disables Width and Height for a line among other shapes, and the fields of a glued end. A group is sized as one shape.
* Numbers are not rounded. The shapes and their glue are found with one walk of the page and one pass over its `Connect` rows.
* It is a query: nothing is changed or journaled.

**A length shows in the unit of its cell**, the cell's `U`. The number beside it is in inches whatever the unit is.

* Size & Position shows and reads each length so. Format Shape does it for the weight and the rounding of a line, and the Text dialog
  for each box of a length but the size of the font and the tab stops. `2.54 cm` typed as the width of a shape stays `2.54 cm` after
  another selection, a drag of a handle and a save. A number with no unit is in the unit the box shows. The status bar has the unit of
  the page.
* **What is typed gives the cell its unit**, in a sum the first one: `1 cm + 2.5 in` is `7.35 cm`. `1 ft 2.5 in` is in feet and
  inches. The same length typed in another unit is a change, in one undo step.
* `shape.size`, `shape.place`, `shape.set_end`, `shape.set_length`, `shape.format`, `text.format` and `guide.move` take the unit as
  `unit`. Without it a command leaves the unit of the cell. A lock or a guard that puts a value back keeps its unit too.
* With several shapes selected the boxes have the units of the primary one. A typed unit goes to each shape.
* **The unit of the page** is shown where the cell says no unit of length, and on a page in a unit of time. The weight of a line and
  the lengths of a text that `text.format` takes in points show in points then.
* **What DiaCraft makes by itself** has the unit of its page: the place of a shape that is dropped, drawn or pasted, and the size of a
  drawn one. A shape with a master shows its size in the unit of the master, on a page of any unit.
* **An inch on a page in another unit.** `IN` is what DiaCraft wrote there before, so it shows in the unit of the page, and drawings
  made before open as they did. An inch that a person types there is written as `IN_F`, which is the same inch and shows as `in`.

**What the commands read.** Every command finds its shapes with one walk of the page, whatever the number named, and searches the top
of the page for none. Each is one commit of the calculation, which works out the cells written and what reads them.

### The Size & Position window

* The window reads `shape.placement` for the selection once for each revision of the drawing and each selection.
* One shape shows its fields. Several show a field only where the entries agree, and blank where they differ. The width and height
  agree to a millionth of an inch, and the angle as the degrees the answer gives.
* Width and Height typed with several selected are one `shape.size` with all the `ids`.
* Each field is one command, on Enter or on leaving the field, and **a value equal to the one shown is not sent**.
* The window reads units and arithmetic (`21 in.`, `1 ft. 5 in.`), a formula (`=MAX(1 in, 2 cm)`) and the decimal mark of the person's
  region ([the decimal mark](window.md#the-decimal-mark)). It refuses a comma between two values, and sends a number of paper inches.
* The title is `name` of the answer.
* X and Y send one `shape.place` with the place typed, and the answer's `unplaced` is told under the field.
* Pin Pos sends `shape.pin` with the place, so X and Y stay and the shape moves. It sends nothing where the pin of every shape
  selected is at that place.
* A selected guide or guide point shows its own fields ([Guides](page.md#guides)).
* The fields of a glued end, and the length of a line glued at both ends, are quiet. Width and Height are quiet when a line is among
  the shapes, and a group among them is sized as one shape.
* **A value typed goes to the shapes the field showed when it took the focus**: the ids and the page are kept with the field,
  whatever is selected when it lets go.
* Every shape selected is sent.
* A place or a size more than a million drawing units out is refused in words, before a command is sent.

## Handles, selection and the pointer

The Home tab's Arrange group and the keys send `arrange.rotate`, `arrange.flip`, `arrange.reverseEnds`, `arrange.order` and
`arrange.align` through the window's own commands, one undo step each. They send `shape.rotate`, `shape.flip`,
`connector.reverse_ends`, `shape.order` and `shape.align`.

* They cannot run while nothing is selected, and `arrange.align` while fewer than two shapes are: the others move to the first.
* The word of the refusal is the tooltip of the control.
* The format commands of the window are on [the format page](format.md#formatting-from-the-window).

### Handles of one shape

A shape that is turned or flipped has its eight handles on its own box, where its turn and flips carry it: the
shape's four corners.

* A handle drag is worked out in **the shape's own frame**. The pointer is carried into the frame, and the box is resized as for an
  unturned shape.
* The command is sent with the page place of the corner at (0, 0) of the resized frame, and the width and height along its axes
  (`shape.resize`). The edge opposite the handle stays where it is.
* A group's handles work as a shape's do: it is sized by its own box, and its members follow.
* The handles round several shapes stretch them as one.
* A member of a turned or flipped group has them too, on its own sides as it lies on the page, at any depth of groups. In a flipped
  group they are upright.
* The frame is carried through every group the member is in. A drag sends the same command as for any shape, and the group fits its
  members after it.

"Turns the shape about its pin, and the further the pointer from the shape, the finer the steps". One 2-D shape or
one group selected, with `LockRotate` 0, has a rotation handle, a member of turned or flipped groups too.

* The handle is 36 points above the middle of its top edge: the centre of the circular arrow, in the direction of its angle, so that
  a flip does not move it to the bottom.
* For a member of a group the direction is the angle it lies at on the page, its groups' turns and its own, whatever is flipped.
* The drag writes the member's own `Angle`. In a flipped group that number runs the other way from the pointer.
* Dragging it turns the shape about its pin, **the pointer going round the pin from where it took hold**. The angle is the one the
  shape had, plus that turn.
* It is snapped to **15 degrees while the pointer is under 110 points from the pin, 5 under 190, 1 under 300, and a tenth of a
  degree past that**.
* The one command, `shape.rotate` with `angle`, goes when the button is let go. Escape drops the turn.
* **A shape or group with `LockRotate` set has no rotation handle**, and its eight sizing handles stay. The pointer where the handle
  would be is the plain arrow.
* A press there goes to the shape under that place, or to empty paper: a net, which clears the selection with no command.
* **The box round several shapes keeps its rotation handle while one of them can turn**: the engine leaves the locked ones and lists
  them. It has none when every one is locked. A line that `LockWidth`, `LockBegin` or `LockEnd` holds counts as
  locked.

### Handles of several shapes

**The handles of the box round several shapes work.** How the shapes come out is. Where nothing else is
said, the window does what one shape's handles do, scaled to the set.

* The box that is drawn is the joint box the engine stretches from, a connector counting by its two ends, grown by 1.3 handle widths.
  So what is drawn is what is resized.
* A press on one of its eight handles starts stretching the shapes. The handles of a box small on the screen are the four corners,
  as for one shape.
* **A corner stretches the shapes about the opposite corner, in proportion to the joint box, with no key. A side stretches in one
  axis, and in proportion with Shift**, as one shape's do.
* A joint box never gets smaller than 0.1 inch on a side. The engine snaps the joint box as it does a shape's, and Alt turns the snap
  off.
* While the drag goes, the window paints the outlines of the shapes stretched as the stretch would carry every place of them, a
  group by its members as its release leaves them, and the box dashed.
* The release sends the one command, `shape.resize` with `ids` and the box, and `snap: {zoom, scaling, view, keep}` where it snaps.
  That is one undo step. Escape drops the drag.

Turning several shapes:

* **A press on the rotation handle turns the shapes as one about the middle of their joint box.** The angle is how far the pointer
  has gone round that point from where the handle was grabbed, in the steps.
* The steps are 15 degrees under 110 points from it, 5 under 190, 1 under 300, and a tenth of a degree past that. The angle is kept
  from just over -180 up to 180.
* The engine's snap of a turn is for the angle of one shape, so no `snap` is sent. The release is `shape.rotate` with `by` and
  `about` (the middle of the joint box the preview turned them about), one undo step.

The pointer and the limits:

* The pointer over a handle is the two-headed arrow along its direction, diagonal at a corner whatever the box's proportions. It is
  the grabbing hand over the rotation handle.
* While a drag is on, it is the arrow of that handle, and the hand while turning.
* **A group selected alone has the handles of one shape.** Its eight handles and its rotation handle work as a shape's.
  The preview draws its members turned, or sized as the release leaves them, each by its own `ResizeMode`.
* A set whose joint box has no width or no height has handles that start nothing. A press on one keeps the selection.
* A set with a member of a turned or flipped group has a turned box.
* The locks on the size and the turn are the engine's. A drag that every shape of the set is locked against is refused in
  words, in the status bar's notice at the release.
* With every shape locked against turning, the box has no rotation handle to drag.

**A member of a turned or flipped group and other shapes, selected together.** One box goes round them all, turned as
the shape selected first lies on the page. It has eight handles and a rotation handle.

* The other members of the group are not in the box. The group shows its own frame as a thin line.
* **A corner** grows every shape by one factor in both directions, away from the opposite corner of the box, so the picture stays
  alike. **A side** sizes in one direction where every shape lies along the box or square to it, and by one factor where one does not.
* The release is `shape.resize` with `ids`, the box and its `angle`. The group keeps its angle and fits itself round its members.
  The step is **Size Objects**.
* A box turned by other than whole turns is not snapped.
* **The rotation handle turns the whole group with the shapes outside it,** as one piece about the middle of the box, or about the pin
  where it was dragged. The members keep their cells. It is `shape.rotate` with `by` and `about`, one step, **Rotate Shape**.
* Of groups inside groups the outermost turns. A member locked against turning is left, as in any set. A selection of members of one
  group alone turns each member by itself.
* A shape named with a group it is in is left to the group.
* **More than 1,000 shapes selected** have the turned box too. It is read once for the selection and kept, as the square box is.

### What a drag of shapes shows

While shapes are dragged they stay where they are, in their colors, until the button is let go. What goes with the
pointer is a copy.

* **The copy is a picture of the shapes as the page shows them,** with their words, members and line ends, laid at 50 percent over
  what is under it. There is no outline round it. A copy-drag shows the same.
* It has all that the release moves: the shapes dragged, the members of a container and the items of a list, callouts, events and
  data graphics, and what stands on a timeline or in a Gantt chart. A drag with Ctrl shows all that will be copied.
* A connector with both ends at shapes that go the same way is in the copy too.
* **A gray line stands for a connector with one end at a dragged shape.** It goes by the route that the release gives, and is
  straight until that is worked out, or where it takes too long. The connector itself stays until the release.
* **No frame waits for the copy.** The outlines of the shapes go until it is there. They stay to the end with more than 500 shapes,
  the members of groups counted.
* The copy is drawn once. It is drawn again at another zoom, and where a shape larger than the view comes in from beside it.
* After the release the copy stays where the shapes were let go until the page's picture has them there. Escape takes it away.
* A drag that sizes or turns a shape, one of a guide with its shapes, and a master out of the Shapes window have outlines as before.

### What a selection looks like

The figures are approximate, and each is a theme token. Sizes are in screen points, which do not change with the
zoom.

**The net** of a drag from bare page is a rectangle from the press to the pointer.

* It is filled with a translucent light grey (about #BEBEBE at 40 percent), and outlined by one solid pixel of grey (about #ADADAD).
* It is painted over the picture and over every mark, the same whichever way it is dragged.
* It shows from the first movement, and goes in the frame of the release. Nothing is marked on a shape under it, and the pointer is
  a crosshair from the press to the release.
* A net takes the shapes **wholly inside** it, connectors included, in the page's order. With the Advanced option "Select shapes
  partially within area" on, it takes the shapes it touches too ([Selecting by type and by region](#selecting-in-the-window)).

**One shape or one group selected** has a box of 1 point in a grey (about #A6A6A6) on its own box.

* It has eight handles: white circles 12 points across, with a 1 point ring of that grey. The middle ones of a side show only when
  the side can hold three.
* It has the rotation handle: a circular arrow 21 points across, with its centre 36 points above the box line, on a 1 point stem
  from the top middle handle.
* **A connector selected alone** has a green disc 9 points across, with a white halo, at each glued end. It has a square 6 points
  across at each free one: white with a grey ring at its begin, grey at its end.
* **A handle that a lock holds has a thin line through it**, from its lower left to its upper right, in the grey of its ring.
  * `LockWidth` marks the four corners and the middles of the upright sides, `LockHeight` the corners and the middles of the level
    ones, and both all eight. `LockAspect` beside either marks all eight too, as nothing can be sized then. By itself it marks none,
    as every handle still sizes.
  * On a line or a connector it marks the end that `LockBegin` or `LockEnd` holds, and both ends under `LockWidth`.
  * The box round several shapes has no such marks.

**Several shapes selected** have a dark blue frame (about #0054A6, a lighter blue in the dark theme): 2 points on the box of each
shape, and 4 points on the primary.

* The primary is the first in the selection. A net lists back to front, so it is the backmost.
* Ctrl-click leaves the primary alone, and removing it hands the thick frame to the next.
* A connector among them is drawn again along its own path in that blue, 2 points wide, or 4 for the primary. A curved one is drawn
  along its curve, to a quarter of a screen point at every zoom, with at most 4,096 points for the part in view.
* A group is one shape, with one frame and no member frame.
* One box of 1 point goes round all of them, 1.3 handle widths (15.6 points) off the outermost boxes, with the same eight handles
  and the rotation handle.
* **The handles round several shapes, and a group's, work**. The box is the joint box the engine
  stretches from, a connector counting by its two ends, grown by the margin.
* While a drag is on, only the frames and the box show. The Text Block tool shows its own handles.
* Not drawn: the arrowhead of a connector in blue, the middle mark of a connector, and the rotation pin of several shapes. These are
  open questions of the specification.

### Clicking into a group

"First click takes the group and second click the member, with Behavior able to set group only, group first or
members first". A click selects a group, and **a second click on the selected group selects the member under the pointer**: the
front-most one level down.

* **The press of that second click moves the group.** A drag that begins on a member of the selected group drags the group, whole.
  The selection goes to the member only when the button comes up without a drag.
* With a member selected, a press on a sibling selects the sibling at once, and a selected member is dragged alone.
* Shift or Ctrl held adds to the selection and does not go in. The second click of a double click does not go in either.
* **`SelectMode` is read for each group**, by inheritance. **A cell that is absent reads 1**, as the root style holds 1 in every
  file.
* **0, group only, offers no members, and neither do the groups inside it, whatever their own mode**: every ancestor counts.
* 1 is group first.
* **2, members first, makes the first click on the group select the member under the pointer**, going down through the groups in it
  that are 2 too.
* The members of a group are read when the pointer or the selection meets the group, all of them and 8 levels down, at their places
  on the page carried through the poses of their groups. A member moves with `shape.move` in its group's frame.

No specification says what a right click on a group picks. **A right click picks what a left click there would
select**, and selects it.

* That is a sibling of the member selected, the member under the pointer in a group of members first, or else the top-level shape.
  A group of group first or group only is the group.
* **A shape selected under the pointer keeps the selection**, and the menu is the deepest such shape's.
* The member a second click selected stays selected, and the menu is its own. On the group selected a right click does not go in, so
  the menu is the group's. A position that is a group shows its own items ([the Org Chart tab](diagrams.md#the-org-chart-tab)).
* The menu's own items are the picked shape's `Actions`.

### Where a click meets a shape

**A click inside a shape meets it only where the page fills it.** In an empty inside, the click goes to what lies
behind, a drag draws the selection net, and a right click opens the page's menu.

* A path is filled when its section has `NoFill` 0 and the shape's `FillPattern` is not 0. A pattern, a gradient, a picture and a
  fill of any transparency are fills.
* **A filled path is met inside whether it is closed or not**, as the page fills it: an open arc takes a click between itself and
  the line from its end to its start.
* **A curve is met where the page draws it, at every zoom.** Arcs of circles and of turned ellipses, whole ellipses, cubic and
  quadratic curves, splines, `NURBS` rows and corners that `Rounding` turns into arcs are measured against the curve itself.
* A page has room for 1,000,000 curve points and as many parts of curved paths. A shape past it is met as straight pieces, an arc
  as a straight line to its end.
* **The outline of every path takes the click within the reach**, 5 points of the screen, filled or not. A connector is met along its
  path, and a shape with no path in its box.
* **A shape of one dimension that is no connector is also met inside a closed path of its own that the page fills**, such as the bar
  of a timeline or a block arrow. A connector (`ObjType` 2, or a route DiaCraft keeps) is met along its path alone, even when its
  route closes on itself or its fill has a pattern.
* The bar of a timeline is filled white, so a click anywhere on it takes the timeline, and it hides what lies behind it.
* **The built-in shapes that look solid are filled**, such as circuit and fluid power symbols, 3-D boxes, block arrows, signs and
  furniture. A click on the body takes the shape, and the body hides what lies behind it. A shape stays open when it is drawn round
  other shapes, such as a title block, a boundary or the "NO" sign.
* **Where two parts of a built-in shape lie over each other, the part in front hides the edges of the part behind it**, such as the
  cards of Multiple shapes. A symbol keeps the lines that its notation shows inside a part, such as the two
  triangles in the circle of a ball valve.
* A picture and a foreign object are met whole, and so is each cell of a table of an OpenDocument drawing, filled or not.
* **A group is met where a member is**, by these rules. A group whose members are not all read is met in its box too.
  A group of one dimension is met by its members too, and is no box.
* **A member of a group with no path is met at the words it shows**, and not in its box. One with no path, no words and no
  picture is met by no click, and what is behind it takes the click. Words that are all blanks or hidden (`HideText`) are none.
* **A click beyond the frame of a group.**
  Beyond the group's frame it is met only by what its members paint: a line or a fill that shows, or a picture. Words there
  are met as words.
  A member may stand beyond the group's frame, however far, as the swing of the classic chain-link gate does: it is met there,
  also on a group that is selected as one piece (`SelectMode` 0). Just after a change, before the window has read the page, a
  click far outside a group's frame may miss once. A page has room to look for far members in 200,000 shapes, many points counting
  as more. Past it a group is looked for as far as half its frame's longer side.
* **The line where a phase begins takes no click.** It lies across the lanes: a click on it goes to the lane behind, and in a lane
  with no fill to nothing. A phase is taken by its title, before the outline of the list of phases behind it.
* **A cross-functional flowchart's style with a fill paints the inside by the lists behind the lanes.** A lane there is met inside,
  as it looks filled, and those lists are met on their lines only.
* These take the click on their own words, though the path round them is empty: a container or a list on its title, a shape whose
  text block has a background (`TextBkgnd`), and a shape that paints nothing.
* The rule is the pointer's: a click, a double click, a right click, a drag, a finger, the cursor, AutoConnect, a presentation's
  links, the Format Painter and the Text tool.
* **Three things go by the outline, filled or not.** A connector end glues to a shape's inside and to its connection points. A row
  dropped out of the External Data window takes the shape under it. A click in a shape's open text places the cursor.
* Tab, Select All, the net and Drawing Explorer select a shape whose outline a click misses.

No specification says where a click on a shape's text is met. **A click in a shape's text block meets the shape
wherever the block lies, unless it lies inside a path that the page does not fill** (names the exceptions).

* That covers the name under a BPMN event, gateway or data object, under a network device or a computer, and a UML lifeline's or a
  use-case actor's.
* It covers a label that a person moved off a connector's path, and the text of an arrow or a right triangle that the outline does
  not cover.
* A word in the middle of a rectangle with no fill takes no click, as the empty inside round it.
* The block is the shape's own, by the engine's rule for where a block is, the one `text.block` answers by. It is read for each
  shape that shows text, its own or its master shape's.
* **A group is met at the text blocks of its members at every depth**, whether or not the members are offered to the pointer, at
  most 256 of them. A group set to group only is met at its labels.
* **Geometry first, then text blocks.** The topmost shape whose geometry is at the point is met, by geometry alone. Only where no
  shape's geometry is there is the topmost shape with a text block at the point met.
* So a text block, which for an ordinary shape is the shape's own box, never takes a click from the shape behind it. It meets the
  shape only where nothing is.
* The second click on a selected group goes to the member whose geometry is under it, else the member whose text block is.
* Every reader of the pointer's scene reads it the same way. The cursor over a shape's name is the move cursor, a press on the name
  drags the shape, a double click on it opens its text, and a right click on it opens the shape's menu.
* A connector end let go on the name glues.
* A net or a lasso is the engine's `select.by_region`, and takes a shape by its frame and outline. A name outside the frame is not
  part of what a net must enclose.
* Hidden geometry (`NoShow`) is passed over, unless the shape shows text.

Hidden geometry is absent to a hit test, and a picture is not geometry. **A shape that draws a picture is met inside
the box the picture is drawn in**, whatever its geometry says.

* The box is `ImgOffsetX`, `ImgOffsetY`, `ImgWidth` and `ImgHeight`, cut to the shape's frame, as the renderer clips it.
* An org chart position's picture member draws no frame of its own, and is reached by a second click where its picture shows. So is
  an inserted picture whose outline is hidden.
* A picture of no size (a hidden or deleted position picture, 0 by 0) is passed over, as is an empty picture member.

## Moving, sizing, turning and ordering

The rules below are DiaCraft's own where no specification settles them.

The outline that a drag draws leaves out a white fill with no line, as a tile of the Shapes window does. The box under a valve of Pipes
and Valves covers the pipe on the page, and it would hide the pipe behind the drag. A fill that shows, a line, and a white box that is
all a shape has are outlined.

### Moving a connector

**MOVE-1D.** Moving a connector moves its ends that are not glued. A glued end stays with its target, because moving it would break
the glue.

* A connector with both ends glued has nothing to move: it is not counted in `moved`.
* A command that moves nothing at all leaves the document, its history and the drawing's unsaved state as they were.
* `shape.align` moves by the same rule, and ROTATE-1D-1 turns a connector's ends by it. A flip is another matter.
* **The frame follows the ends.** A file may hold `PinX`, `PinY`, `Width` or `Angle` as a number with no formula. A command that
  moves an end writes each such cell from the ends. A formula, and a `GUARD`, stay.
* A `LocPinX` that holds a number only keeps its share of the line, whether `PinX` holds a number or a formula: a pin at the
  begin stays there, one at the middle stays at the middle.
* `Width` and `Angle` are written only where the frame's x axis runs along the line. A level or flipped frame of a stencil keeps its
  `Angle`.
* The rule covers move, align, distribute, place, rotate, flip, set end, set length, `connector.reconnect` (dragging a line's
  end), and the resize of a set or a group.

### Resizing one shape

`shape.resize` refuses a connector. It takes a group, a shape that is turned or flipped, and a
member of a turned or flipped group.

* `x` and `y` are the place on the page of **the corner of the box that is at (0, 0) of the shape's own frame**. `width` and
  `height` are along the shape's own axes.
* For a shape that is neither turned nor flipped, that is the lower-left corner and the width and height of the box.
* The shape keeps its `Angle`, `FlipX` and `FlipY`.
* The pin follows, so that the corner lands where it is asked. The local pin is worked out again for the size given: a pin at the
  middle stays at the middle.
* The pin is the corner plus the local pin, carried by the shape's turn and flips.
* Is in its place: `shape.resize` takes a turned or flipped shape in its own frame.

### Resizing several shapes

**`shape.resize` with `ids` (and no `id`) makes the joint box of the shapes the box `x`, `y`, `width`, `height`.**
Nothing says how each shape comes out of a stretch, so the set follows what one shape's handles do, scaled to the set.

* The joint box is the smallest box on the page that holds the boxes of the shapes: the four corners of each, carried through its
  turn, its flips and its groups'. For a connector it is its two ends and nothing else.
* `x` and `y` are the lower-left corner of the box given, in inches.
* With `angle`, the box is turned by that many degrees. `x` and `y` are then the page place of its own lower-left corner, and `width`
  and `height` lie along its sides. The stretch and the lengths of each shape's axes are worked out in the box's axes. A turned box takes no `snap`.
* **Every place is carried by the stretch that takes the old box to the one given**: a stretch along each page axis about the old
  box's lower-left corner, then the move to `x`, `y`. So the shapes keep their order, and their gaps in proportion.
* A shape's centre goes where the stretch puts it. Its `Width` and `Height` are scaled by the lengths the stretch gives its own two
  axes: `sx` and `sy` for a shape not turned, and `sy` and `sx` for one turned a quarter.
* For a shape turned by `a`, the lengths are the square roots of `(sx cos a)^2 + (sy sin a)^2` and `(sx sin a)^2 + (sy cos a)^2`.
  The same factor on both axes scales a shape by it at any angle.
* **A shape turned by an angle that is not a quarter keeps its angle**: a stretch that is not the same on both axes would shear it,
  which a box cannot say.
* Its flips are kept, and its pin follows from its centre as for one shape: the local pin is worked out again for the size.
* A connector carries its ends that are not glued by the stretch. A glued end stays with its shape: the connectors glued to a shape
  that moved or changed size are routed again, as for any edit.
* A shape named with a group it is in is left to the group. A member of a turned or flipped group counts with its
  angle on the page.
* The joint box must have a length along each axis. A line along x has no height to stretch, and is refused in words.
* A resize to the box the shapes have is no resize, and no undo step. As many `ids` are taken as a page holds.

Snapping a set:

* **`snap`** snaps the edges of the joint box that the resize moves, as a shape's box is. The box that is snapped is square to the
  page, whatever its shapes are.
* The shapes resized are never targets, and at most 512 shapes are snapped.
* `keep: "proportions"` keeps the proportions of the joint box. From a corner the opposite corner stays. From a side the opposite
  side stays, and the other axis grows about its middle.
* The shapes whose own edge is pulled to a guide are held to it, as a move holds them.
* Each kind of target pulls an edge of the joint box from within its own strength, as it pulls a shape's: the grid from 5 pixels at
  first.
* The result tells how many shapes changed, which were left alone, and the snap.

### Resizing a group

**A group is one shape.** `shape.resize` of a group, by `id` in its own frame or among `ids`,
writes its `Width`, `Height` and pin as it does a shape's. A member set to Reposition only keeps its size.

* **Its members follow by their own formulas**: the ties writes (`Sheet.<group>!Width*<factor>`), which the
  recalculation after the edit works out.
* A member whose size or place is a number, and not a tie, is carried by the stretch of the group's own frame, in the same edit:
  the factors the group's size went by.
* That covers its `PinX`, `PinY`, `Width` and `Height` (by the lengths the stretch gives its own axes, as above), and a `LocPinX` or
  `LocPinY` that is a number.
* It covers the ends of a line, and a group among the members, by its own factors in its turn, once its size is known.
* **A cell that holds any formula is data, and is left as it is.**
* **A connector among the members is routed again** with the rest of the edit: its route is rows of its own frame, which the
  stretch changes. A line that is no connector keeps its rows.
* The refit rule then makes the group the box of what its members came to, when it was that box before. **Where a
  member kept its size, the group keeps the size asked for instead**, and members can stand over its edge or stop
  short of it.
* At most 20,000 members are carried in one edit. More are refused in words, and nothing changes.
* Groups nest no deeper than 90 levels.
* A group's own constant `Geometry`, `Connection` and `Controls` rows are not scaled. A group `shape.group` makes holds none, and one
  of a file that does keeps its numbers.

**How a member follows a resize of its group** (`ResizeMode`, the Behavior tab's Resize behavior). It holds for
every resize of a group: `shape.resize`, `shape.size`, the handles and a resize of several shapes.

* **Reposition only** (1): the member's `PinX` and `PinY` go by the stretch of the group's frame. It keeps its `Width`, `Height`,
  local pin, angle and flips, and its own members do not change.
* **Scale with group** (2): the member is sized as above.
* **Use group's setting** (0, and every other number, which the cell keeps): the member is scaled, as with 2. The `ResizeMode` of
  the group, and of the groups round it, says nothing of its members, as in the reference application. A group among the members
  keeps its size when its own cell is 1, and then nothing inside it changes.
* **A line or a connector is carried by its ends**, whatever the cell says.
* **A size held as a formula follows the formula.** A file's member whose `Width` is tied to its group grows by the tie, whatever
  its mode. DiaCraft's own ties are numbers once a member is set to Reposition only in the Behavior tab.
* The preview of a drag draws each member by the same two rules of the engine as the release (`keeps_size`, `member_factors`).

### A table of an OpenDocument drawing

A table of an `.odg` or `.fodg` file opens as one shape: a group that holds a rectangle for each cell, then a shape for the lines of
each look. It is moved, resized, turned, flipped, copied, deleted, undone and saved as one thing, and the file keeps its own table.

**The words of a cell** are typed, found, replaced, checked for spelling and formatted as the words of any shape:

* `shape.set_text` writes the words of the cell that `id` names. `shape.members` lists the cells of a table, each with its `row`, `column`,
  `rows_spanned` and `columns_spanned`, the row and column counted from 1. `shape.set_text` on the table itself is refused and asks for a cell.
* The `text.*` commands, fields, AutoCorrect, `edit.find`, `edit.replace` and the `spelling.*` commands work on the words of a cell.
  `text.format` on the table reaches every cell in one undo step. Replace All and Change All over several cells are one undo step each.
* A table with `LockTextEdit` on locks the words of every cell.

**At opening** each row takes what its words need, and the height of the frame is shared over the rows
([Tables in an `.odg`](file.md#tables-in-an-odg)).

**A row grows** when changed words need more room than the old ones did and more than the row has. It grows by what they need above the
larger of the two, so a corrected letter moves nothing. Shorter words let the row shrink again, and never below the height it opened
with, or got when the table's size last changed.
A cell over several rows compares what it needs with the sum of its rows, and gives what it lacks to the last of them.

* The top left corner of the table stays where it is. Lower rows move down, the table gets taller, glued connectors follow and other
  shapes stay where they are.
* The words and the height are one undo step.
* A change of the table's size (a handle drag, a typed size, or a resize of a group around the table) lays it out as opening would
  lay out the file that a save writes for it. The columns are laid against the width asked for, from the widths that the file
  states. The table gets no narrower than its columns can take: where a width would leave a column below its paddings and 1 mm,
  the table gets a little wider, to a width at which no column is below them.
* A change of the page's drawing scale gives the table another size on paper. It is laid out in the same way, in the undo step of
  the change.
* Each row is then at least as high as its words need in those widths, and the rows give what they can to the ones that need it.
  When none has any to give, the table is higher than the height asked for.
* A column that states no width takes its share of the table's width, as at opening. A save after the width changes writes that share
  into the file. Where a row states no height, a save after a change of size writes the height of every row.
* The rows start from the heights that a save would have left in the file. So a table made lower and then higher again gets its
  first rows back, unless heights had to be written in between.
* What the table gets wider or higher than asked stands to the right of and below the box asked for. Each border line reaches as
  far past the table's edges as before. A turned table is laid out along its own sides. A resize to the same width and height,
  and a move, change nothing.
* The height of words is the ascent and descent of the tallest letters of each line, with the line height of the paragraph, the
  larger of the margins between paragraphs and the cell's paddings. Vertical words make no row higher.

Each of these is refused in words, and changes nothing:

* the fill, lines, size, place or data of a cell, a move or deletion of a cell, or taking it out of its table;
* the fill or lines of the table itself, its Selection mode, Display mode and behavior, words written on it and its text block;
* a shape added to the table;
* a comment, a glued line or a layer on one cell;
* a data graphic on the table;
* a change of its shape (`shape.change`), which would replace its cells, and `shape.convert_to_group`, as it is a group already.

`shape.ungroup` takes a table apart in one step: its cells and lines are ordinary shapes from then on, whose words and looks
can be changed, and the file holds them as shapes and no table. Undo brings the table back.

* A cell whose four sides one solid, opaque line covers takes that line as its own, so a cell moved later keeps its frame.
* The lines then lose what only such cells draw. A line shape with nothing left goes.
* A dashed or see-through line stays a shape of its own, and no cell takes it.

A theme passes a table by. `layer.assign` on a table gives its cells the table's layers. A master made of a table holds an ordinary group. A table of
which another program changed more than words is saved as an ordinary group, and the save says so. A table of more than 5,000
places, and one past 20,000 places in a drawing, stays the picture its file has for it.

### Turning

`shape.rotate` turns a shape by writing `Angle`, counterclockwise: positive is leftward, as the Size & Position window
has it. The cell is in radians and the command in degrees.

* `angle` sets the angle, each shape about its **own pin**.
* `by` adds to it. **One shape turns about its pin, and several turn as one about the middle of their joint box**: the box on the
  page that holds all their boxes. So their pins move, and their angles all grow by `by`. "Several shapes turn as if the page
  turned".
* **`about`, `{x, y}` in inches, with `by`, turns each pin about that point instead.** That is how the window turns a selection about
  the middle of the box it draws. It is refused beside `angle`.
* The pin and the size of a shape turned about its own pin are not written.
* The angle written is kept **from just over -180 up to 180 degrees**: -90 from 0 is written -90, and 270 is written -90 too. Files
  hold both signs, and negative `Angle` cells are far more common than ones larger than pi.
* A value within a billionth of a radian of a quarter turn is that quarter exactly. A turn of nothing on a shape whose angle it would
  have snapped writes nothing.
* The angle is written with thirteen places, as the files hold one (`1.5707963267949`), not the nine of a length.
* The cell keeps the unit it had (`DEG`, `RAD`). A formula in it (`30 deg`) is replaced by the number, as a drag replaces one.
* A `BOUND` or `SETATREF` formula is the exception: it passes the number on. A `GUARD`ed `Angle` stays: the shape does not turn,
  and a turn of several shapes about one centre still moves its pin.
* A turn to the angle a shape has, or by a whole turn, writes nothing, and the command is no undo step.
* A cell that reads the angle (`TxtAngle` as `-Angle`) is worked out again with what reads it.
* Text turns with the shape, and is never mirrored.

### Flipping

No source gives what a flip writes. `shape.flip` is a **mirror of the page picture** across a line through the middle of
the joint box of the shapes named, which for one shape is its own box.

* `horizontal` mirrors across the vertical line (left becomes right), and `vertical` across the horizontal line.
* Each shape's pin is mirrored with it, `FlipX` (`FlipY`) is toggled, and `Angle` changes sign, because `M·R(θ)·F = R(-θ)·M·F` for
  the mirror `M`. The shape is then the mirror of the picture, however it was turned.
* The box of one shape stays where it is. A pin that is not at the middle moves with the mirror, and one that is does not move.
* Flipping twice gives the shape back, and several shapes flip as one, keeping their places in the picture.
* The cells that turn the text are not touched. Glyphs are never mirrored, and the net turn of the text is `Angle` minus `TxtAngle`
  under one flip. So the text of a flipped shape is where it was, and reads the same way.
* A flip toggles the cell: it writes 0 and 1, and does not take the cell away. The `FlipY` of a one-dimensional shape of a master
  can go (FLIP-1D-1).

### Turning and flipping a line

**ROTATE-1D-1.** A one-dimensional shape (a connector) is turned by moving **its ends that are not glued**, after MOVE-1D. A flip
moves both of its ends.

* With no end glued, it turns about its pin (one shape, or `angle`), or about the joint box (several turned `by`). With `angle`,
  the way the line points, from the begin to the end, is set to the angle.
* **With one end glued, the free end turns about the glued end**, so the line turns by the angle, and `angle` is reached exactly.
  "A line takes the angle from its begin point".
* A set turned `by` turns its free ends about the joint box, glued or not.
* A glued end stays with its target. A connector with both ends glued has nothing to turn, is not counted, and is no undo step.
* It writes no pose cell that has a formula. `Angle`, `Width` and the pin follow the ends by their formulas, or are written where
  they hold a number only (MOVE-1D).
* A route DiaCraft made is made again, and its label placed.

**A flip of a connector or a line mirrors both of its ends across the line the flip mirrors across, and a
glued end lets go.**

* One connector selected is mirrored about the middle of its own two ends, so they change places: left and right for `horizontal`,
  up and down for `vertical`. Its other coordinates stay.
* Each end that was glued is written as a plain number before it is mirrored, its `Connect` row goes, and no formula of the glue is
  left. So the connector is free at both ends.
* **It stays glued when each shape it is glued to is flipped with it, or was named and is kept in place by its lock**, and then
  it follows the shapes that move. A named shape, a member of a named group and a row that goes with its list are flipped with it.
  So with one of its two shapes locked, it follows the other one, glued at both ends. Its free end, if it has one, is mirrored.
  With no free end and no shape that moves, it is not mirrored, not counted as flipped, and `notes` does not name it.
* When it is glued to a shape that was not named (and is no row of a list that was), it is mirrored about the middle of the joint
  box and loses the glue of both ends. The reference application was observed for one connector flipped alone, and the rule for
  several shapes is DiaCraft's.
* The arrowheads stay with the ends. A route DiaCraft made is made again, and its label placed. A hand edit of a route is undone,
  as gluing an end again undoes it.
* A lock that holds an end keeps the connector as it is, glue and all: `LockBegin`, `LockEnd`, `LockWidth`, `LockRotate`, and
  `LockMoveX` for `horizontal` or `LockMoveY` for `vertical`, which hold the way the flip moves the ends. It is listed in `locked`
  as any lock is.
* The answer's `notes` names the connectors and lines that lost their glue.
* `FlipX` is not written. A flip of a file's connector whose route is more than a straight line, and which has no glued end, keeps
  the rows of its route, which are in its own frame.
* A turn never lets go of glue (ROTATE-1D-1).

**FLIP-1D-1.** A flip of a one-dimensional shape mirrors its ends, and **one that is no connector and no dimension also
toggles its `FlipY`, on either axis**.

* A line, an arc, a curve or a one-segment stroke drawn with DiaCraft's Line, Arc, Pencil or Freeform tool is such a shape.
  So are a file's line and an arrow of a stencil. What stands on one side of the line (a bow, letters, a
  hook) goes to the other side. Its text turns as the line points (upside down on a line pointing left), and is never mirrored.
* A connector (a routable `ObjType`, or a route of DiaCraft's) is routed again and keeps its flags.
* A dimension keeps its flags: its `User.visObjectType` is 105, or its master's name says "dimension". So do a guide and another
  program's object (a `Foreign` shape, such as an `.odg` dimension line).
* `FlipX` is not written, a shape that stays glued at both ends keeps its flags, and a `FlipY` under `GUARD` stays.
* Two flips on one axis give the cells back. When the toggle gives what the shape's master gives, the shape's own `FlipY` is taken
  away.
* A member of a flipped group follows the group, with no toggle of its own.
* The box that a flip mirrors about takes a drawn line (one with no master) by its frame. So a drawn arc or curve is mirrored about
  the middle of what it covers, not about its chord. A shape of a master counts by its two ends.
* A drawn shape with a box flips as any shape does.

### The drawing order

`shape.order` reorders the list a shape is in: the page's part, or a group's own members. A shape named with others from
other lists moves in each list.

* **Bring to Front and Send to Back go to the end of the shape's band.** A shape is put just before the first shape after it with a
  higher `DisplayLevel`, or a lower one for the back.
* So it stays behind every higher band and in front of every lower one. With the same band throughout, that is the end or the start
  of the list.
* `forward` and `backward` move a shape one place, past the next shape that is not named and not of a higher band (a lower one, for
  backward).
* A block of shapes named moves as one, and one at the end stays.
* Shapes named together keep the order they have among themselves, whatever order they are named in.
* A change of order moves the line jumps at once, on a page whose line jump code goes by the order.
* **A container goes to the front with what it holds.** For `front` and `forward`, the contents of a container, a list or a UML
  class count as named with it, and so do those of the containers in it. A free shape that lies over them ends behind them all.
  * Only the contents in the same list as the container go along: the page's part, or the members of the same group. A shape in
    another group stays where it is.
  * A content on a locked layer refuses the order in words.
  * **The reference application differs.** There both commands move the container alone, so that a filled container covers what it
    holds, and a UML class covers the picture of its rows.
* **`back` and `backward` move the shapes named alone.** A container sent back leaves its contents in sight in front of it. A member
  sent back alone goes behind its container.
* A shape in the reserved band -32768 has none to keep: it goes to the very front or back, and it stops no other shape.
* `DisplayLevel` is read by inheritance: it may come from a master or a style.
* **No order command writes `DisplayLevel`.** The -32768 written for a command that carries a shape out of its band does not arise,
  and a guarded `DisplayLevel` is never reached. The parts of a flowchart with lanes hold one.
* `moved` counts the shapes that changed place, the contents of a container among them. An order that changes nothing is no undo
  step.
* The undo step is named Bring to Front, Send to Back, Bring Forward or Send Backward.
* The writer keeps the order of the page part, and the saved file reads back in it.

### Aligning

"The others move to the primary shape without changing spacing". `shape.align` moves every shape named after the first,
by the distance on the page that puts an edge or a middle where the first shape's is.

* The edges are left, right, top and bottom. The middles are horizontal and vertical: `center` is the middle between left and right,
  and `middle` between top and bottom.
* The first shape named, not the lowest `ID`, is the primary one, and does not move.
* A shape's edges are those of **its box on the page**: the bounding box of its box carried through its turn, flips and groups. That
  is the box of [the outline rule](connectors.md), not the drawn curve. For a connector it is the box of its ends.
* The move is a move of `shape.move`'s kind (MOVE-1D), done once for all, so a member of a turned group aligns too.
* One shape named, or shapes that are aligned, is no undo step.
* A shape that goes into or out of a container joins or leaves it.

### Aligning in both directions

F8 opens the **Align Shapes** dialog (`window.alignShapes`) for two shapes or more, and the search box finds it. The Align menu has no row for it.

OK sends one `shape.align_shapes`, in one undo step, **Align Shapes**, for both directions and the guide together.

* `horizontal` is `left`, `center`, `right` or `none`, and `vertical` is `top`, `middle`, `bottom` or `none`. The dialog calls `middle` **Center**, and both begin with **None**.
* The first shape named stays: the first one clicked, and after a box or Select All the one at the back.
* The others move as the Align menu moves them, in both directions at once. A move lock holds an axis.
* With `none` twice nothing changes and there is no step, also with the box ticked.
* A guide named by a program is left out, and fewer than two shapes are refused in words.

With `guide: true` (**Create guide and glue shapes to it**) a guide is made at the place of the shape that stays, and every shape is held to it.

* Two directions make one guide point, held on both axes by the side or the middle chosen. One direction makes a line guide, upright for the ways across and level for the ways down.
* The shape that stays is held too. A connector or a line glued at both ends is not counted.
* A line, a member of a group, a turned shape whose outline is off the guide, a guarded pin and a shape a lock kept off the guide are aligned where they can be, not held. The answer lists them in `loose`, and the window says how many.
* The holds are those of [guides](page.md#guides), and a hold across the other direction stays.

### Distributing

`shape.distribute {ids, how, guides?, label?, page?}` "spaces three or more selected shapes at equal intervals; the
order of selection does not matter". Its label is Distribute Shapes, or the `label` the call gives.

* `how` is one of eight words: across the page `space_across`, `left`, `center`, `right`, and down it `space_down`, `top`,
  `middle`, `bottom`.
* It needs three shapes or more that count. A group counts as one shape, and a shape named with its group is left to the group.
* A shape that goes into or out of a container joins or leaves it.
* A guide, and a connector or a line glued at both ends, are not counted and not moved.
* With fewer than three it fails in the words "Distribute needs three shapes or more", which say how many were left.
* A shape is measured by the box measures.
* The window's rows are greyed with the same count and the same words.

The two direct rows of Home › Arrange › Position are Distribute Horizontally (`DistributeCenter`) and Distribute
Vertically (`DistributeMiddle`). The ways and the names are the reference application's.

* They are the ways `space_across` and `space_down`: equal gaps.
* Their undo steps are **Distribute Horizontal Spacing** and **Distribute Vertical Spacing**. The window names them by the `label`
  of `shape.distribute`, and the dialog's step keeps **Distribute Shapes**.
* A connector in the selection is not counted. The way each row names is one line of the ribbon's table.

For an edge or a middle, the shapes are put in order by that coordinate. The first and the last stay, and the
others take equal steps between.

* For equal gaps, the order is by the middles, and the first and the last stay. The gap is what is left between them less the sizes
  of the others, shared out.
* It may come out below zero, and the shapes then overlap by equal amounts.
* Ties keep the page's drawing order. Only the one coordinate changes.
* **Down the page the measuring runs from the top**: the first shape is the highest, and equal gaps are held by the top edge as they
  are held by the left one across the page.

A shape that `LockMoveX` or `LockMoveY` holds on the axis keeps its place, and is named in `locked`, with the
lock's words in `says`. The others are placed as if it had moved.

* When the locks held all that was left to move, the call fails.
* A shape on a locked layer refuses the whole call, as `shape.align` does.
* One undo step, **Distribute Shapes**, unless the call names it. When nothing moves there is none.

The Distribute Shapes dialog has the group **Vertical distribution** above, with Space, Top, Center and Bottom, and
**Horizontal distribution** below, with Space, Left, Center and Right.

* The eight buttons share one choice: a press releases the button pressed, in either group, and a press on the one pressed leaves
  it pressed.
* The dialog opens with Horizontal Space pressed, and OK and the guides box are live.
* OK sends one `shape.distribute`, in one undo step, **Distribute Shapes**. The window sends it (`arrange.distribute`,
  `window.distributeShapes`).

`guides: true` adds, after the shapes are placed, one guide for each shape that took part: upright across the page,
and level down it.

* Each guide stands at the line the way spread: the left, middle or right of the box across the page, the top, middle or bottom down
  it, and for equal gaps the middle both ways.
* Each shape is held to its guide by the cells of [glue to a guide](page.md). A hold it had on that axis is let go of. A hold across the axis, made by
  an earlier distribution with guides, is kept.
* **The first and the last guide have numbers for their places. Each guide between them has a formula of those two**:
  `G + (H - G) * s`. `G` is the left guide across the page, or the lowest down it, and `H` is the other outer guide. `s` is the
  guide's share of the way from `G` to `H` when the command runs, written as a number.
* With no span between the two outer guides, an inner guide holds a number.
* Each inner upright guide has `LockMoveX` 1, and each inner level one `LockMoveY` 1, so that no drag, arrow key or typed place
  takes it out of line.
* Moving an outermost guide moves its shape and, by recalculation, every guide between and the shape held to it. Each keeps its
  share of the way, so equal gaps become unequal. The connectors glued to those shapes are routed again, as for a guide moved by hand.
* **An outer guide deleted** leaves the inner ones where they are, with numbers. They keep their locks.
* A shape resized later keeps its middle (or edge) on its guide, so equal gaps are then not equal. Distributing again mends it.
* A shape that cannot be held stays where it is, is listed in `loose`, and has its guide. That is a line, a member of a group,
  a turned shape whose outline is off the guide, a guarded pin, or one a move lock kept off its guide.
* The guides and the move are one undo step. The `ID`s of the guides are above every `ID` the session has given.

### Array Shapes

`shape.array {ids, rows, row_spacing, columns, column_spacing, between, match_rotation, page?}`: label **Array Shapes**,
one undo step **Arraying Selection**. The fields are the reference application's dialog's.

* `rows` and `columns` are whole numbers of 1 or more, not both 1.
* Spacings are paper inches, as `shape.move` takes distances. The window's dialog types them in the drawing's units.

A row runs across the page, and a column up and down it.

* The shapes named are the first place of the first row, and do not move.
* A positive spacing goes right and up, and a negative one left and down, with the size of the number as the distance.

Between centres the step is the spacing. Between edges it is the size along the axis of the upright box of everything
named, and then the spacing.

* The box takes turned shapes in, without line thickness or data graphics.
* A step of 0 along an axis with more than one place is refused, because the copies would lie on each other. Between centres that
  is a spacing of 0, and between edges only a box of no size.

With `match_rotation`, rows run along the primary shape's own x axis and columns along its y axis, and the box is
measured in those axes. The copies keep their `Angle` either way. The primary shape is the first named.

Each place holds a copy of all the shapes named, as `shape.duplicate` makes one: copied once, and pasted at every place
as one paste.

* So glue between them is kept inside each copy, names and layers follow Duplicate's rules, and a connector selected with both its
  shapes is copied with them.
* The copies stand in front of the originals, row by row. They are the shapes selected afterwards, the originals not.
* A page with Auto Size on grows once, in the same step.
* At most as many shapes as one paste may make, 50,000, are added.

### Move Shapes

`shape.move_by {ids, dx?, dy?, distance?, angle?, duplicate?, page?}`: label **Move Shapes**, either `dx` with `dy` or
`distance` with `angle`.

* Right and up are positive. The angle turns counter-clockwise from the right, and a negative distance goes the other way.
* One undo step, **Moving Selection**.

Without `duplicate` it moves as `shape.move` does, with its locks, locked layers, glued connectors and containers.
Nothing snaps.

* With `duplicate` it copies as `shape.duplicate` does, at that offset, and the answer names the copies. The window keeps the shapes
  named selected, and the copy is not.
* A move of 0 is no undo step, and a duplicate at 0 is refused, because it would hide the original.

The window. Move Shapes and Array Shapes open on the size of what is selected: the width and the height of the box of,
in the page's unit, read each time the dialog opens.

* Move Shapes offers the width across and the height up, and the same offset as a distance and an angle, with Duplicate clear. For a
  shape 2 by 0.75 in that is 2.136 in at 20.55605 deg. It opens on the Direction last chosen.
* Array Shapes opens between shape centers, with 2 rows spaced by the height and 3 columns by the width, and the box clear. It keeps
  nothing for the next time.
* With nothing selected both open too. Move Shapes offers 2 in across and 3 in up, and Array Shapes rows 3 in and columns 2 in. A
  metric page shows the same lengths in millimetres.
* A width or height of 0, as of a level line, is offered as 0. A selection that changes while a dialog is open does not change its
  numbers.
* Apply runs the command with the dialog open. OK after an Apply with nothing changed only closes, and after a change runs it again.
  With nothing selected both are refused in words, and the dialog stays. Cancel closes, and takes nothing back.
* The two commands, `arrange.array_shapes` and `arrange.move_shapes`, stand at the end of Home › Arrange › Position and under View ›
  Macros › Add-Ons › Extras. They need a drawing and no selection.

### A shape and its group

A shape named together with a group it is in is left to the group, which moves, turns or flips it: a member would
be moved twice. That holds for `shape.rotate`, `shape.flip` and `shape.align`.

* A group itself turns and flips as a shape, its members with it.
* A member of a group turns, flips and aligns with the page, whatever its group's turn and flips are.
* Ungrouping carries the turn and the flips into the members' own cells, after which they turn and flip like any
  shape of the page.

## Auto Align, and Auto Align & Space

Home, Arrange, Align, **Auto Align** lines joined shapes up so that the connectors between them run straight. Home, Arrange,
Position, **Auto Align & Space** does that, and puts each shape one space from the shape before it, in one step.

* What the reference application's published post says is followed, and what was read of it.
* Where nothing was read, the limits are DiaCraft's own.

### Which shapes

Only shapes that a connector joins to another shape are aligned.

* With nothing selected, all of them on the page.
* With a selection, the joined shapes selected. A shape before one of them in the chain stays, and a shape after it goes along
  without being lined up.
* The shape a connector begins on is the parent, and the shape it ends on is moved.

### Almost aligned

The boxes of the two shapes are read where they stand before the command, each with its data graphic.

* Beside each other and overlapping up and down, the child moves up or down.
* Over each other and overlapping across, it moves left or right.
* Apart both ways, or lying on one another, it keeps its offset. Boxes that only touch are apart.

**A long link is not lined up with nothing selected.**

* A pair beside each other whose gap is more than four times `AvenueSizeX` is left as a slanted pair is: the child keeps its offset
  and goes along with its parent. So is a pair over each other whose gap is more than four times `AvenueSizeY`.
* A gap of exactly four spaces is near, as in Auto Space's [first test of which gaps close](diagrams.md#which-gaps-close).
* With a selection, no link is too long.
* With `shape.autoalign_space`, the spaces of the call stand for the page's.

### What is put in line

The middles of the two shapes are put in line, without their data graphics, whatever the connector is glued to.

* The two connection points are not looked at.
* No end is glued again.

### The order

A set of joined shapes is placed from the shapes no connector ends on.

* Pairs that can be lined up are followed first, the nearest to the start first, and then in the order drawn. A slanted pair is
  followed only when no other is left.
* Each shape is placed once, from the first link that reaches it.
* A loop that nothing outside it leads into starts at the shape its last-drawn connector begins on.

**A stack of children.** The children one parent leads on one side of it make a stack when their boxes overlap one another across the
links: a column beside the parent, or a row over or under it.

* A child on a slant counts for the side its middle is furthest along.
* The others take the middle line of the child of the stack on a straight link, even when that child is too far from the parent to
  be lined up itself.
* With none on a straight link, the child nearest the parent's middle line leads. Of equals, the first drawn leads.

### What stops a shape

A shape on a locked layer stays, and one whose `LockMoveX` or `LockMoveY` is on stays along that axis. The shapes after
it are lined up with it where it stands.

* A shape that would come to lie on another shape of the page, which it did not lie on before, keeps its offset. The shapes that go
  along with it do not count.
* With the page's `AvoidPageBreaks` on, a shape that would land across a page break goes off it, and the shapes after it follow.

### The step

A call that moves nothing is no undo step. The reference application makes one on every press, and DiaCraft keeps
none, as for Auto Space.

* Connectors are routed again.
* A group is one shape, and callouts and the members of a container go with the shape they follow.
* A call whose every shape is on a locked layer fails.

### The spacing

Along the walk, each shape goes one space from the shape it follows.

* Each joined set is done on its own, and its first shape stays.
* The spaces are the page's two or the call's: `AvenueSizeX` across, `AvenueSizeY` up and down. A gap is measured between boxes with
  their data graphics.
* A child on a straight link goes one space from its parent along the link, and keeps its line. A child on a slant goes one space
  from its parent along both axes.
* A stack of children is spaced outward from the leader, each child from the one between it and the leader, on the
  leader's line.
* With nothing selected, a gap of more than four spaces is kept, and the child goes as far as the shape before it did.
* With a selection, each shape selected goes one space from its parent however long the link, and the shapes after it keep their
  offsets.
* A shape on a locked layer stays, and so does a shape along an axis its move lock holds.
* A shape that would come to lie on another shape goes where Auto Align alone puts it, and then keeps its offset.
* Separate sets do not move against one another, and the answer's `columns` and `rows` are 0.

A selection that no connector joins is left by both commands, with no step, and the status bar says that the shapes
have no connectors between them. Auto Space does space one.

**The bounds.** The scope is Auto Space's: as many shapes as a page holds, and at most 10,000 connectors. The look for a shape in the way reads at most a
million boxes near the shapes that move. Past that, a shape is lined up without the look.

**The window.** `window.autoAlign` and `window.autoAlignAndSpace` send the two commands for the shapes selected, or for the page when
none is. Both rows are live in any drawing that has a shape, so Align opens with nothing selected, and its other six rows are greyed
there.

## Groups

### Group and Ungroup

`shape.group` makes a shape of `Type` `Group` whose `Shapes` hold the shapes named. Its `ID` is above every `ID` of the
page.

* **Its frame is the box that holds the members in the frame they were in**: their four corners, carried through their poses.
* For a connector, the box takes its two ends and **nothing else**. A route that leaves the box of its ends is no part of the frame,
  as the `.odg` reader and writer have it.
* So the group frame rule holds. `PinX` and `PinY` are the middle of the box, and `Width` and `Height` the box's size.
* `LocPinX` and `LocPinY` are `Width*0.5` and `Height*0.5`, as formulas, as a file's are. The group holds no angle.
* It is linked to the root style, so it reads `DisplayMode` and the other group properties from it. It has no name: `NAME()` of a
  shape with no name is `Sheet.<id>`.
* It stands in the list in the place of the topmost of its members, and the members keep the order they had.
* **A group with a member that routes go round holds `ObjType` 8**,
  so a line that went round a shape keeps its way when the shape is grouped. At least one direct member holds flag 1 without 4,
  holds 8, or has a connector glued to it and holds none of the flags 1, 2 and 4. It is a local cell, written in the undo step of the command: `shape.group`, Add to Group and Convert to Group. A
  glue that makes a member placeable writes it too, and goes on to the groups above. A group with no such member gets
  no cell. A group that a connector is glued to, with none of the flags 1, 2 and 4, takes 1 with the 8 and stays one obstacle. A `GUARD` on the group's own `ObjType` keeps it, and nothing takes the 8 back.

What it takes:

* The shapes named must be in one list: the page's, or one group's members.
* **A container or a list takes what it holds along**, at every depth, and Ungroup gives it back complete.
  So two classes grouped keep their rows, in sight and in their places. The checks below
  count those shapes too.
* A group made of a container's members takes their place in the container.
* A shape named with a group it is in is left to the group. One shape alone is.
* A group goes no deeper than 90 levels. A file can hold a few more ([how many](file.md#what-a-vsdx-save-writes)), and the model
  allows 200.
* Members are carried into the group's frame.
* Moving, turning, flipping and deleting a group carry its members, as they are cells of its frame.
* A glue to a member is by `ID` and survives. A connector inside the group glued to a shape outside it follows that shape: the
  formula carries its point into the group's frame.

**`shape.ungroup` takes apart each group named, as many members in all as a page holds.** One `ID` may name a group of any
number of members. So the members are counted before any is handled, and more are refused in words.

* A shape with no members is left alone. A group named with a group it is in is not taken apart in the same call.
* The members go to the list the group was in, in its place and in their order. They are carried out through the group's pose,
  which may be turned and flipped.
* A group with words or a figure of its own leaves them as a shape. Any other group goes, and its cells with it.
* **A connector glued to a group that goes is left with that end a plain point where it was** (for the group's shape). No
  `Connect` row names a group that is gone.
* **A formula of a member, or of anything inside one, that names a group that is taken apart** (`Sheet.<group>!Width*0.25`) would be
  worked out against a shape that is not there, and saved naming nothing. Such a cell is made the constant of its cached value before
  the group goes. A name of a group that stays is kept.
* A shape outside the group that names it is another matter, as after a delete: it reads a shape that is not there.
* A group that is an instance of a master (`Master` on it) is taken apart once its link to the master is broken, which the call allows
  with `break_master`. So is a part of one (`MasterShape` and no `Master`), with the whole shape's link.

**A group with something of its own leaves it as a plain shape.** The page looks the same before and after.

* *Something of its own* is a text that is not empty, or a figure that is seen: a `Geometry` section with `NoShow` off whose line or
  fill is drawn.
* The shape that stays has the group's `ID`, name, cells, sections and text. Its `Type` is `Shape`, and it has no members. Its box is
  made to fit its figure.
* It stands in front of the former members, as the group drew its own part in front of them. With `DisplayMode` 1 it stands behind
  them. With `DisplayMode` 0 nothing of it was seen, and it goes.
* What reaches the group stays with it: glue, comments, links to data, and ties to containers and callouts.
* The formulas of the former members that name it become numbers all the same. The end of a connector glued to it is the
  exception: the end keeps its formulas and its `Connect` row, so the arrow follows the shape that stays.
* `ids` lists it with the members, so the window selects it with them.
* When the last member leaves by `shape.remove_from_group`, the group goes with its words and its figure.
* A group with a data graphic leaves its words and its figure in the same way. The graphic goes from the shape that stays, with what it
  had written on it, and its members stand on the page ([data.md](data.md#data-graphics-on-shapes)).

**A grouped shape of a stencil is taken apart after its link to the master is broken.** The reference application
asks a person first, and so does DiaCraft.

* `shape.ungroup` and `shape.remove_from_group` break the link only with `break_master: true`. So does `shape.convert_to_group` of a
  whole shape made from a master. Without it the call is refused whole, in words that name the shape. Any other refusal comes first:
  `LockGroup`, a locked layer, a locked container.
* In the window, a person is asked "Break the link to the master?", with OK and Cancel, once for all the shapes selected. Cancel and
  Escape change nothing. A shape that is refused for another reason is not asked about.
* **Group and Convert to Group on a part ask nothing and break no link.** A part is a member selected inside a shape that has a
  master. The two run at once, in the steps **Group** and **Convert to Group**, and one Undo gives everything back. The whole shape
  keeps its master, so a later Ungroup of it asks its question, and an update of the master still reaches its other parts.
  * Convert to Group changes only the part's type. The part keeps its link.
  * Group takes the part out into a group of its own. The whole shape holds a deleted-member marker for it,
    so that it does not get the part back. The part takes its own cells and names no master ([gap](../gaps.md)).
  * A formula of the whole shape that reads the part names it as the page does, and works on.
  * The question comes where parts and whole shapes are selected together and the whole shapes alone would bring it.
  * Ungroup, Remove from Group on a part and Convert to Group on a whole shape from a master ask as before. A program needs no
    `break_master` for a part at Group and Convert to Group.
* **The link goes from the whole shape**: what the master gave is written on the group and on each of its parts, at every depth. That is
  the cells, sections, words, pictures and style links. A formula that names a shape by its number in the master names the shape on the
  page. A part that was deleted does not come back. A shape inside with a master of its own keeps it.
* Then the shape is a group like any other, and it is taken apart one level. A group among its parts stays a
  group. A part that is a group, named itself, goes into the group round it.
* A cell of a part that reads the group becomes its value. So does a cell of the shape that stays that reads the place of a part. A
  `GUARD` on the place, the turn or a flip of a part that leaves goes, as the cell is written.
* **The box of the shape that stays fits its figure**: the box round the paths of its seen sections, without the width of the line, in
  its own frame. A side on which the figure has no length keeps the size it had. The local pin keeps its share of the box.
  * The rows of the figure, the connection points, the handles and the text block are written for that box, so that each stands where it
    stood. A cell of the look that reads the box keeps its value.
  * A formula of the figure stays where it still gives its point once the handles are placed: so the handle of a cube goes on working
    on the front that stays. Else it is written over.
  * A shape with words and no seen figure keeps the box of the group, and so does one whose figure cannot be written again.
* What the group carried stays with that shape: its Shape Data, menu rows, handles, points, hyperlinks, `User` rows, glue and comments.
  With no such shape they go with the group.
* **A yellow handle stays only where something uses it**. A row of `Controls` of the shape that stays goes when
  nothing that a person sees or uses of the drawing depends on it. It holds for a group that a person made too.
  * A cell that shows something keeps the row it reads: of the figure, of the text block or the words, of the size, the pin or the angle,
    or any other. It may read the row through cells of `User`, `Scratch`, `Controls` or `Connections`.
  * So do a cell of another shape that reads it and an end glued to the handle. A connection point alone keeps no row.
  * A Text Annotation of BPMN loses its handle: its leader is a part of its own after the Ungroup, and a drag of the handle would not
    move it.
  * What read a row that goes takes the formula that the row's cell held, in the place of the reference. It takes its number only where
    that formula cannot stand there. So nothing moves, no cell shows an error, and a connection point goes on following the size of the
    figure. A formula that names a later row by its number follows that row.
  * Of the built-in stencils, the Inverted Cone of Basic Shapes and 27 other masters lose handles. The Can and the Cube keep theirs, and
    so does the Pyramid, whose tip reads its handle in DiaCraft's master.
  * Remove from Group, Group and Convert to Group take no handle away.
* After Remove from Group, the rest stays a group with no master. A group that draws a figure of its own keeps its frame, which the
  figure follows; the frame of any other is fitted to its members.
* **Passed over at an Ungroup** and named under `locked`, as a group with `LockGroup` is; a call of only such shapes is refused:
  * A position of an org chart, which holds `LockGroup`. With the lock taken off it is taken apart as any shape.
  * A list, and the frame, a list, a lane and a phase of a cross-functional flowchart or a pool. What they hold would be left with no
    holder and no order. One with `LockGroup` is told in the words of the lock, and any other in words that say that it keeps the shapes
    in it in order.
  * A callout of the Insert tab, in words of its own. It is one shape, also where its design draws it with several, and the row is gray
    for it alone. It comes out of a group whole. A text annotation of a stencil is no such callout.
* **Refused in words**: a shape whose file leaves out parts that only its master holds, and what Remove from Group, Group and Convert
  to Group would take from the shapes that draw a container. Their way out is Disband Container.
* **A container that is a group is taken apart too**, at once for a design of DiaCraft's own, which has no master.
  * The shapes that drew it become plain shapes where they were, with the words of the heading on the one that showed them. They take
    the container's place in the drawing order, and a container that held it holds them.
  * What it held stays where it is and is held by nobody, or by the container round it, as after `container.disband`
    ([containers.md](containers.md)). An Ungroup of both leaves it to nobody.
  * **No container is left.** The shape that stays with a figure or words of the group loses the `User` rows `msvStructureType`,
    `msvSDContainer...` and `DiaCraftContainer...`, and its ties to members. A cell of its own that read such a row keeps its value.
    It keeps the rest of what the group carried, its callouts among it.
  * A locked container, one that a locked container holds, and one that is or holds a shape on a locked layer are refused in the words
    of `container.disband`, before any question.
  * A container that is one shape has nothing to take apart, and the row is gray for it.

**One shape alone makes a group that holds it**, as the reference application does, and its step is named Group there
too.

* `shape.group` with one `ID`, or one shape named twice, makes a group framed as frames it. The group holds that shape, in
  its place in the list, in one undo step named **Group**, the name of every group's step.
* The window's `arrange.group`, the Group row of the Home tab's and the right-click menu's Group menus, Ctrl+Shift+G and Ctrl+G are
  live for one shape selected. They are greyed for a whole group.
* **One shape alone is refused in words** when it is a group, or a guide. A group named with its own member is that group alone.
* A container named alone that holds shapes makes a group of the container and its contents, whatever its style. The check looks at
  the shapes named, and an empty container of a design is a group.
* A member of a group is taken out of it. A shape on a locked layer is refused, as for any group.

**Group on one member.** DiaCraft follows what the reference application does on a member of a group.

* `shape.group` with the `ID` of one member of a group takes it out as Remove from Group does (to 3, with the
  same refusals).
* It makes a group that holds it alone, one level up and in front of everything there, as Bring to Front puts it. That is one undo
  step named **Group**.
* The group it left keeps its other members, and one left with none goes in the same step. The window selects the group made.
* A group that is itself a member is refused, as a group alone is.
* A part of a shape made from a master leaves it with no question, and the shape keeps its master. The shape is
  not taken away when no member is left in it.
* The group made for it stands beside the whole shape, out of every group inside the shape. A part that draws a container of a master is
  refused in words.
* The front was read for a group of the page. The front of the list for a group inside a group, and what happens to a group left
  with no member, are DiaCraft's own, and not checked against the reference application.

A member of a group has its pin in the group's frame, which is the page's only for a group that is not turned or
flipped.

* `shape.move` carries the distance it is given (a distance on the page) down through the groups the shape is in, the outermost
  first. Then it adds it to the member's pin, and to the ends of a connector in a group.
* `shape.resize` carries the box's corner, a point of the page, down the same way. The box of a member of a turned or flipped group
  is along the member's own axes.
* A group's children are not scaled by the group's cells alone: **a group is sized by `shape.resize` as one shape, and its members
  follow it**.
* `shape.rotate` and `shape.flip` write the member's own cells.

**A member of a turned or flipped group turns and is sized as it is seen on the page, and flips along the axes of
its group.** No cell of the group is written for it, and the group is fitted round its members afterwards.

* The turn and the flips of all the groups round the member count together, from the outermost in. They mirror where an odd number
  of them does, and two flips of one group do not.
* **A turn** by `by` degrees, counterclockwise on the page, adds them to the member's `Angle`, and takes them away where the groups
  mirror. The member turns about its own pin. Several shapes turn as one about the middle of their joint box on the page.
* An angle that is set, by `angle` or typed, is the member's own `Angle`, the number Size & Position shows.
* **A flip** is worked out in the frame of the member's own group, as if the group were not turned or flipped. It toggles `FlipX`
  or `FlipY`, and `Angle` becomes minus itself. So in a turned group the page shows the member mirrored along its own tilted sides.
* One member alone is flipped about its own middle. A pin that is not in the middle goes to its place on the other side, and the
  box stays.
* Several shapes of one group are flipped about the middle of their box in the group's frame, so a second flip gives the first
  picture back. Else they are flipped about the middle of their box on the page, each along the axes of its own group.
* A line among the members goes by the same frame.
* **`shape.resize`** takes what it takes for a turned shape of the page. `x` and `y` are where the corner at (0, 0) of
  the member's own frame goes on the page. `width` and `height` are along its own axes. In a resize of several shapes it counts
  with its angle on the page. With `snap` it is snapped along its own axes.
* The `snap` of a turn matches the angles that stand on the page, and answers the member's own `Angle`.
* A line among the members is turned and flipped by its ends, as a line of the page is.
* `groups_turn_of` in the engine gives the turn and whether the groups mirror.

A shape moved from one parent to another draws where it did. Its cells are carried by the map from the old
parent's frame to the frame of the parent it joins: a turn, perhaps a mirror, and a move.

* The pin goes through the map.
* `Angle` becomes the map's angle plus the shape's own, **minus** its own under a mirror, as a mirror turns the other way round.
* `FlipX` and `FlipY` are the shape's flips and the map's, each taken as one flip. A map that negates both is a half turn.
* Group is a move by minus the box's corner. Ungroup is the group's pose, and a member copied alone the poses of its groups.
* A one-dimensional shape has its ends that are not glued carried through the map. So is the cached value of a glued end, and the
  formula stays. So an end the calculation cannot work out is where the file had it, in the frame it goes to.
* **A line that lies along the axes of its parent keeps its `Angle` through a turn.** That is one whose `Width` or `Height` is the
  difference of its ends along one axis: a dynamic connector, a UML association, or a callout drawn from its ends. Its box follows
  the ends by its formulas.
* The rows of its path held as numbers, its connection points, its handles and its label are carried to that box, so its picture
  stays. A section whose points follow the size by formulas is left to them.
* Every kind of row is carried. A spline keeps its knots, a relative Bezier row stays one, with shares of the size it comes to, and an ellipse and an
  infinite line are carried by their points. One call carries at most 200,000 rows.
* A path that cannot be carried to a frame that turns or mirrors it is refused in words, and nothing changes. That is a list of
  points that cannot be read, more rows than one call carries, or a Bezier share in a box with no extent along its axis.
* **A map that mirrors keeps what a line draws**. The ends go through the map. A line that lies along the axes of
  its parent, a connector, and a line whose frame does not follow its ends (a callout whose box stays level) keep their flags, and
  what they hold as numbers is mirrored. Where the mirrored axis of such a box has no extent, its flag is toggled. Any other line
  turns over: its `FlipY` toggles, as a flip of a line writes it (FLIP-1D-1), and an `Angle` held as a number is the way the line
  then points.
* The words of a line that turns over stay as they read. Words are turned by every flip they are under, so where a carry changes
  the flips along both axes, `TxtAngle` is turned by half a turn.
* **Which lines go into and out of a flipped group.** A line with no master does, drawn with a tool or read so from a file, and a
  connector does, both without handles.
* **Which are refused, in words and with nothing changed.** Every other line shape of a stencil, because it draws its path, its
  words or its parts by rules of its own. A line with handles. A line whose `FlipY` is under `GUARD`, and one whose numbers would be
  mirrored and whose path cannot be carried. A Cut and a Copy of such a line out of a flipped group are refused in the same words,
  as no paste could take it. So are those of a line whose path cannot be read, out of a turned or a flipped group.
* The cells written are written as a drag writes them. Text is not mirrored, and `TxtAngle` is not touched, but for a
  line that turns over and for the label of a line that keeps its flags, which stay as they lay.
* **A cell of a member whose formula names, by `Sheet.<id>!`, the group that is taken apart is made the constant of its cached
  value** before the group goes. Its error is cleared and its guard lost, and a cell with no cached value
  is left as it is.
* That reaches the shapes inside a member as well, and not the names of a group that stays.
* The picture of the page is the same after a group, an ungroup and a paste with no offset. The tests compare it by pixels.

### A group fits its members

**After an edit of a member, a group that was the box of its members is that box again, in the step of the edit.**

* That covers every group any of whose members the edit changed: a move, a resize, a turn or a flip, a text that sizes it, a member
  taken away or added. It holds at any depth, the groups inside first.
* `Width` and `Height` become the size of the box of its members, the pin the middle of the box, and `LocPinX` and `LocPinY` half
  the size. A pin given by `Width*0.5` keeps its formula.
* An instance may leave out a member of its master. The box is that of the members it shows, also when its frame was the box of
  all the members its master has, a design with no height or width among them (a group of level lines). An edit that gives such
  an instance another size leaves it that size.
* The members stay where they are on the page. Their cells are carried into the frame by a move of minus the box's lower-left corner:
  the cached values of a glued end are carried and the formulas left, and a connector's route is not made again.
  A connector glued to a member stays as it is too, also where its end stands beside its point.
* A member's tie to the group's size, on the four cells of its frame or on a cell of its own geometry rows, is written again for the size,
  so that it keeps its own number. A factor no size can reach
  holds the number as a value. So is the tie of a refitted group to the group round it.
* A member that holds numbers keeps numbers: a refit ties nothing that was not tied.
* A turned or flipped group is refitted in its own frame: the pin is put where its pose carries the middle of the box.
* Undo and redo hold the group and its members in one step.
* **DiaCraft differs from the reference app here, by choice.** There a group keeps its box when a member is dragged out of it, and
  only Update Alignment Box fits it again. Here the box a person sees always holds the group's shapes.
* A group whose `LockCalcWH` is set is left as it is, by the cell's documented meaning.
* A margin someone gave a group (a frame wider than its members) is lost once the members fill the frame by an edit, which is
  accepted.

**Left alone, with no error:**

* a group that was **not** the box of its members before the edit: a frame a file chose, or one a person set. A frame is kept up and
  never imposed;
* a group that a resize of the same edit gave its size while a member kept its own: the size given stands;
* a group with `LockCalcWH` set;
* a group with a member that takes its `PinX`, `PinY`, `Width` or `Height` from its master by a formula that names a sheet;
* a group on a locked layer, by its own layer list: a group inside a locked group goes by its own, and a locked group around another is passed over too. A move, a
  resize or a delete of a member that is on no locked layer goes through, and the group keeps its pin and size. An edit that takes the last member out of it, so that the group
  would go, is refused in words that name the group and its layer. A delete or a cut of its last member leaves the group, empty, with its pin and size;
* a group none of whose members the edit changed, as its own cells were the edit: a move, a turn, a size;
* a group with a formula in `Width`, `Height`, `PinX` or `PinY` that is no tie to the group round it, or in `LocPinX`
  or `LocPinY` that is not half the size;
* a group inside a group that the edit gave another size by its tie. It keeps the size its group gives it, also where a member of
  it did not follow (a turned one, or one set to keep its size);
* a group with a member whose pin has a formula of its own that is no tie to the group, or a connector with an end that is not glued
  and has one. A formula is data;
* a group with no member left, and a box that is not a number or is past the largest coordinate.

A member counts as changed for its group only when a cell that gives its box differs: a pin, a size, a turn, a flip, the ends of a
line, or the rows of its geometry. A colour, or a text that leaves the size as it was, refits nothing.

**One box rule.** A one-dimensional member counts by its two ends and nothing else. That holds in `shape.group`, in the
test of "was the box" before the refit, in the refit itself, and in the `.odg` writer. So the refit never disagrees with a reopen
of the saved file. A group of two rectangles and the connector between them is the box of the two rectangles, whatever route the
connector goes.

**The group's own constant points stay where they are on the page.**

* The constant `X`, `Y` (and `A`, `B`, `C`, `D`) of its `Geometry` rows, its `TxtPinX` and `TxtPinY`, and the `X` and `Y` of its
  `Connection` and `Controls` rows are moved by the translation the members are.
* A cell with a formula (it follows `Width` and `Height`) and a cell the group inherits are left. This is not checked against the
  reference application.
* **One exception is a connection point on a side, with a 0 across it.** A `Connection` point with a formula along one side and the
  constant 0 across it stays on that side of the frame: a bottom point at `X` `Width*0.5`, `Y` 0, or a left point at `X` 0, `Y`
  `Height*0.5`.
* Its 0 is left 0 and its formula worked out on the frame. The formula may be the group's own or inherited.
* The `.odg` reader gives the standard points of a `draw:g` that way. So a save of a group another program made names no connection
  difference, and reads back with the same points, and a connector glued to such a point ends on the side the point is on.
* A point whose two coordinates are constants (the corner (0, 0) among them), a constant that is not 0, and the rows of `Geometry`
  and `Control` sections are carried as above.

**The connectors glued to a group whose frame moved are routed again.** They use what the commit left of the edit's evaluator
budget, and **at the most 500 tries for the whole edit**: a try that comes back with no route is a try. The others keep the route
they had, their ends follow the frame, and each is said.

**Left as they were, and said:** a group the rule asks to refit that cannot be.

* It has more members than what is left of the 10,000 an edit may read **in all**: the larger of the members a group had and has,
  counted for each group the edit changed. A file's group of 175,000 members is not rewritten for the edit of one of them, which
  would cost the memory of a whole write.
* Its own points are more than what is left of the 20,000 rows an edit may carry in all. A row weighs the points it holds, a group a
  `.odg` is read into has four, and they are counted before a row is read.
* Its refit failed, which is said and not swallowed.
* The one budget of the edit, shared by the pages, does not cover the commit of the page's refits. The page's groups are then kept
  whole or not at all.

The edit stands, the group keeps the frame it had, **and the answer of the command lists it**.

* `groups_left` holds each as `{page, id, kind, why}`. `kind` is `group`, or `connector` for a connector that was not routed again,
  by a refit or past an edit's tries.
* A page read in part for routing is listed too, with `kind` `page` (in [connectors](connectors.md)).
* It lists the first 100, and `groups_left_unlisted` counts the others.
* **A group the session made and the file has never held is left and listed as any other is, and the edit is made.** The `.odg`
  writer writes a group whose frame is not the box as its members, and says so in a note.
* **There is no cap on the groups an edit changes.** Every allowance above is **one for the whole edit**, summed over its groups and
  its pages, and each group read costs at least one member of the 10,000.

**The history is held to the bytes it holds as well as to its steps.**

* Each step is charged what it keeps that the next version does not. The price counts a text part at what a part is.
* It counts the bytes of the pictures and of the package's parts, each buffer once. One that the next version still holds costs
  nothing.
* It counts the sheet of a page, the sheet of the document, the styles, the masters, the themes (their bytes), the colour and font
  tables, the title and the properties, when a step replaces them.
* It counts DiaCraft's own data, which the simulation is in, when a step replaces it: every node of it, and the names, the texts and
  the attributes that the next version has let go of.
* The oldest steps are let go while the steps of a direction hold more than 192 MiB. The latest step is always kept.
* An undo past the steps that are left is **refused in words**, and `edit.undo` is disabled with them (likewise `edit.redo`):

```text
the older steps were let go to keep the history within 192 MiB, and nothing before them can be undone
```

* The figure is the 3 GB a drawing is held to, less the model, a save's second model and the render. Two times 192 MiB is 384 MiB of
  the 2.54 GiB the process holds in its worst case. That is 960 MiB of model, the 384 MiB of history, 960 MiB for a save's second
  model, and 300 MiB for the render and the snap reads.

**The work.**

* The shapes of the lists the edit changed are compared by the pointer each is behind. A group costs a pass over its members for the
  box it had, and another for the box it has.
* **The glued ends of the page are found once for the page**, in one pass over its `Connect` rows, whatever the number of groups.
* The cells that read what the refits wrote are worked out **in one commit for the page, within one budget for the whole edit**.

**The window** reads the frame. The selection box and the hit test of a group are the cells' `Width`, `Height`, pin and local pin.
So the box shown after a member's edit is the members'.

**Not changed:**

* A group made of a member turned by another angle than a quarter is refused by the `.odg` writer, with or without this rule. The
  file holds an angle to nine places and a cell thirteen, and the writer holds the box to a trillionth of an inch.
* `shape.place` of a group and of one of its members together puts both pins at the place. The group is then its members' box
  again, so its pin is the middle of that box.
* What the reference application does on a member's edit in a group is not checked: no specification says.

### Members made from a master

**A member that is an instance carries its master's `Geometry` itself, and holds its size and pin as formulas of
its group**. The two are separate, and both are written.

* An instance made by a drop holds only what differs (its pin), which is right on a page.
* **A reader that does not know the master draws an instance nested in a group from the geometry the instance holds, and with none it
  draws nothing.** LibreOffice shows none of a group of instances saved with no copy, and all of them with the copy. The same goes
  for the listed members of a dropped group master.
* DiaCraft keeps LibreOffice drawing grouped stencil shapes.
* So `shape.group` gives each shape it names that is an instance, or stands for a shape of a master by `MasterShape`, a local copy
  of its `Geometry` sections. It copies every section the shape has once its master is put together with it.
* The sections go by `IX`, the rows by `IX` with their `T`, and the cells of each.
* **The members of a dropped group master are given the same when they are listed**.
* **Equal copies are held once.** The instance a drop makes shares what equals its own in the last instance of the same master.
  The drop looks for that one among the 256 shapes before its own. An edit of an instance copies what it writes, so it changes no
  other instance, and a file says the same as if each instance held its own.
* Not written to: the instance of a master on the page, the group made, a shape that inherits no geometry (the group instance of a
  master of several shapes), and a group's members that were members already. An ungroup, a copy and a paste leave the cells as
  they are.

**Against the sample files.** Files hold a section of their own on nested instances whose `Width` or `Height` differs from the
master shape's in 14,336 of 14,506 cases. They hold one at the master shape's size in 11 of 114.

* Where a section is held it holds only `Inh` cells, in 13,918 of 14,347 instances. A resized shape's geometry formulas give other
  results, so their cells are written as `Inh` with the value, and a shape at its master's size has none to write.
* **So the copy writes sections that 103 of the 114 samples at the master's size lack.** It writes constants for the master's plain
  values, and `Inh` cells whose results equal the master's. Whether the reference application minds is not known.
* This is a choice for the readers that are not the reference application.
* **Resized** means that the instance's (or the member's) `Width` or `Height`, found by inheritance, differs from its master
  shape's. Two sizes are equal within a millionth of the larger, or within 1E-6 when both are under 1.
* **That 1E-6 is not the threshold of the cells an instance holds.** The calculation adds an `Inh` cell when a result differs from
  the master's by more than 1E-9 of the larger of 1 and the two.
* So an instance made 1E-7 wider than its master shape is "at its size", and holds the cells the calculation gave it. An instance at
  exactly its master's size holds none until it is grouped.

**A cell is held as the files hold one on an instance.**

* Where the master has a formula the cell is `F="Inh"`, with the result it has on this shape as its `V`. The formula is not copied,
  and what a formula names by `Sheet.<id>` is bound by the instance.
* Where the master holds a plain value, the cell is a local constant with that value and its unit. A cell with no value and no
  formula is not written.
* **Only what is missing is written.** A local row may hold fewer cells than the master's, and `Del` rows and sections hide the
  master's.
* A section, a row or a cell the shape holds already is left as it is. That covers an override, a row it hides, and a row of its
  own. It covers **the `Inh` cells its resize gave it**, and a copy a file or an earlier version made.
* A row or section it hides stays hidden, a row it lacks gets the master's `T`, and rows of a section the shape had stay in `IX`
  order.
* So the effective rows are unchanged, and a reader that does not know the master has all of them. **The drawing does not change.**
* That is tested by pixels. The tests take a group of instances of both built-in stencils, a group nested in a group, and a turned
  and flipped group grouped again. They take instances that hold geometry of their own, one that was resized, a resize afterwards, a
  connector glued to a member, undo, and a save that is read back.

**What a later edit of the master does.** The shape holds the rows and the plain values itself.

* So **a number the master changes in a cell with no formula does not reach it**, and a row the master drops stays.
* The formula of a cell it inherits still does: the cell finds it on the master and is worked out again on the shape.
* **A row the master gains does reach it**, as the shape's section is merged with the master's by `IX`.

**The work is bounded.** One command copies at most 1,000,000 sections, rows and cells in all, counted over the master's `Geometry`
and what the shapes hold before anything is written.

* The largest `Geometry` sections of real files, and a hundred shapes of 600 rows, are well within the bound.
* A `shape.group` that would copy more **is refused in words, and changes nothing**. A drop of a group master whose members would
  hold more lists them without the copy, and is not refused.
* Plans are made 50,000 units at a time.
* The copy is made in the group's own step, and a drop's. No `ID` is given or changed, and [the kept routes](clipboard.md) hold:
  no route is made and no end placed.
* Parts left untouched are saved byte for byte: only the shapes named are written to.

### The size and place of a member

**A member holds its `Width`, `Height`, `PinX` and `PinY` as formulas of its group**, each a share of the group's
size. That holds for an instance of a master, for a shape with no master (a rectangle the tools draw, a text box, a picture) and
for a group inside the group. So the members follow when the group is given another size.

* In the sample files, an instance in a group (`Master`) holds them as local formulas that refer to the enclosing group's own sheet
  by its `ID`, in 14,765 (`Width`), 14,596 (`Height`), 14,777 (`PinX`) and 14,728 (`PinY`) of 16,020 shapes.
* A member of an instance (`MasterShape` alone) does so in 6,022 to 6,232 of 141,440. Their `LocPinX` and `LocPinY` are mostly `Inh`
  or absent.
* The counts are of instances. That a shape with no master is tied the same way is DiaCraft's own rule: the members of a group then
  follow it whatever they were made from.
* `shape.group` writes the four cells to each shape it makes a member. Add to Group writes them to the shapes it adds and to the
  members the group had, and Convert to Group to every member it makes.
* **The groups that DiaCraft makes itself are tied too**: the parts of a calendar, of a door or window schedule and of a planting
  key, and the members of the built-in shapes. The parts of a page design follow the size of the page by formulas of their own.
* **A member is tied when a command puts it in a group, and not otherwise.** A drawing whose members hold numbers opens and saves
  with them. An edit of such a member, and the refit of its group, leave them numbers.
* A member that holds a number follows a resize by a command, which carries it. It does not follow a write to the
  group's `Width` or `Height` cell, or a resize in another program. Add a shape to the group, or ungroup and group again, to tie
  the members.
* **A member that is moved or sized by hand is tied again.** A drag, an arrow key and a handle give each cell they change
  another factor, and the cells they do not change keep the formula they had. The group's own cells stay, unless its box has to
  fit the member again, and then every factor is over the refitted size.
* **A number that is typed stands in the cell it was typed for.** A `Width` typed in Size & Position is a plain number and stays that
  long when the group gets wider, while `PinX`, `PinY` and `Height` go on following.
* The two are different commands, so none takes a parameter for it. A program that calls one gets what the window gets from it:

| Command | Sent by | The cells it changes |
|---|---|---|
| `shape.move` | a drag, the arrow keys | tied again |
| `shape.resize`, by `id` or `ids` | the handles | tied again |
| `shape.pin` | a drag of the pin, Pin Pos | tied again, where the shape stays and its `PinX` and `PinY` follow the pin |
| `shape.align`, `shape.distribute`, `shape.flip`, `shape.rotate`, `shape.move_by` | the ribbon, the rotation handle, Angle, Move Shapes | tied again |
| `shape.place` | X and Y | numbers, for `PinX` and `PinY` of the shapes named |
| `shape.size` | Width and Height | numbers, for the lengths given, of the shapes named |

* The first two rows and the last one follow the reference application. The rest is DiaCraft's own: a command that gives no number
  for a cell leaves the member following its group.
* What goes along with a typed number is tied again too: the other side of a member that keeps its proportions (`LockAspect`).
* **Only a cell whose formula read the group's size is given one** (below). A member that holds numbers keeps
  numbers. A cell with a formula that reads no size of the group takes the number, as it does on the page, and the ties beside it
  stay. A cell that no factor can reach (d, below) holds its number.
* It holds for an instance, for a group in a group, for a part of a shape from a master and for the shapes of a drawing that was
  opened.
* An item of a data graphic takes numbers in its pin, by which its graphic knows that a person moved it.
* An edit of a member's points keeps its ties too. A formula or a number written to a cell in the ShapeSheet
  stands as it was written.

**A part of a shape keeps its share of the whole.** A person moves a part of a stencil shape and then makes the whole
twice as wide. The part's width and its way from the other parts double too.

* The cells are `PinX`, `PinY`, `Width` and `Height`, and `BeginX`, `BeginY`, `EndX` and `EndY` of a line.
* A cell is one of these when its formula, the part's own or its master's, reads the `Width` or the `Height` of the group that the
  part is directly in. A margin such as `Sheet.5!Width-0.25 in` counts too, and its margin becomes a share.
* The formula written is `Sheet.<group>!Width*<factor>` or `Sheet.<group>!Height*<factor>`, over the size that the old formula read.
  So a part turned by a quarter keeps its `Width` as a share of the group's `Height`. A formula that reads both sizes gives the
  side that the cell lies along.
* Only a cell that the edit changes is written. The others go on with the formula they had. So a move writes the pin alone, and a
  size that is the group's less a margin keeps its margin.
* The edits are those that tie a member again above, and a drag of an end of a line (`connector.reconnect`). A number that is typed
  stands as a number.
* A part whose cell reads no size of the group keeps what it did: a plain number, a fixed length and a cell under `GUARD`.

**The text of the formula is DiaCraft's own**, as the specifications give kinds and never text. The form is the one given for a
formula that scales with a shape: `Sheet.<id>!Width` or `Sheet.<id>!Height` times a constant.

* `Width` and `PinX` are `Sheet.<group>!Width*<factor>`, and `Height` and `PinY` are `Sheet.<group>!Height*<factor>`.
* The factor is the cell's number over the group's `Width` or `Height`, in the shortest decimal that gives the number back. It never
  has an exponent, and a pin at the box's edge is `*0`.
* The group's frame has the box's lower-left corner for its origin, so a pin's factor is its place in the box.
* The cell keeps the number it held as its `V`, so nothing that reads it has another result, and **the picture is the same** (tested
  by pixels). It keeps its unit, `IN` when it had none.
* **A group resized moves and sizes its members by the formulas.** The tests compare the cells of three members, their inherited
  local pins, and the pixels, with those of the same shapes resized one by one.
* A group made a member follows the group round it, and its own members follow it by their ties. A group instance scales its members
  by the formulas they inherit from their master.
* A group is resized by `shape.resize` and `shape.size`, and by an edit of its cells: a write to its `Width` or
  `Height`, or a file's own.

**Where no form is given, the value is kept:**

* (a) A line or a connector: its size and pin are formulas of its ends, and the sample counts are not split by kind. A guide has no
  size, and keeps its place too.
* (b) `Width` and `Height` of a member turned by other than a half turn. Its width lies along the group's height, or between, and no
  count says which the files tie it to. Its `PinX` and `PinY` are tied.
* The samples point the other way for (b): they hold a plain value for `Width` on 1, and for `Height` on 53, of 16,020 instances in a
  group, while 997 of them hold an `Angle`. So a turned instance almost always holds a formula of its group for its size too. What is
  not known is which axis it follows, not whether it follows.
* (c) A cell that holds a formula of its own, which is data the file holds. **The exception is a formula of exactly the form written
  here that names the group the member has left.** A member grouped inside a group would go on following a group it has left. So
  it follows the group it is in.
* (d) A cell with no number anywhere, a group with no extent (under 1E-9 inch) along the cell's axis, and a factor outside 1E-9 to
  1,000,000. These are hostile numbers, and the formula stays short.
* (e) A guarded cell.
* (f) `Width` and `Height` of a member set to Reposition only, which keeps its size. Its `PinX` and `PinY` are
  tied. A size tie it holds to a group it has left becomes its number.

**A save into an `.odg` keeps another program's shapes as they are.**

* A shape of another program's file that is grouped here is tied in the session. The file holds its four numbers, and its element
  and its style stay byte for byte. So it holds numbers when the file is opened again.
* A shape DiaCraft made carries its ties in DiaCraft's data, as an instance does, and has them when the file is opened again.
* A flat `.fodg` takes no added tie. The formula names the group by its `ID`, which a flat file has no place to keep.

**Nothing else is written by this rule.** `LocPinX` and `LocPinY` are not: an inherited cell is left to the evaluation that changes its
result. The geometry is copied.

**The members of a dropped master**.

* The members of a master of one group shape inherit the formulas of their master shapes, and hold no size or pin. That is the
  inheritance rule, and the majority of the sample files: absent or `Inh` on 94% of the members of an instance.
* They hold the copy of their master shapes' geometry.
* The members of a master of several shapes, whose frame DiaCraft makes, hold the four cells as formulas of the group instance, as
  6,022 to 6,232 of the sampled members do. DiaCraft reads those as the members of masters of several shapes, whose pins cannot be
  the master shapes' own, though no count says so.
* A member that is a line keeps its end cells as numbers.

**A save as VSDX writes the local pin of a grouped instance.** A member of a group that comes from a master holds its own pin and
size and leaves `LocPinX` and `LocPinY` to the master. A program that does not work formulas out, LibreOffice Draw among them,
reads them as 0 and draws the part half its size off.

* The save writes both cells on a member that comes from a master and holds `PinX`, `PinY`, `Width` or `Height` itself.
* The value is the one the drawing reads for the member, the unit is the master's, and the cell is inherited (`F="Inh"`). So the
  master's formula still moves the pin when the part changes size.
* A shape on the page itself is left as it is.
* A save that changes nothing writes no cell. A save into a file writes them only in the page parts that it writes anyway.

**Ungroup, copy and paste.**

* An ungroup makes the formulas that name the group the constants of their cached values.
  A member's size is the number it was, to the last digit. An end glued to a group that stays as a plain shape keeps its formulas.
* **When the group taken apart was a member of a group, the members it leaves there are tied to that group**, as `shape.group`
  ties the members it makes, with the numbers they have. Remove from Group ties the member the same way when it goes up into a
  group.
* A copy of a group renames the formulas of its members to the copy.
* **A member copied, cut or duplicated alone** is a shape of the page when it is pasted. **A formula of it, or of anything in it,
  that names a group it leaves is made the constant of its cached value**, as an ungroup makes it.
* The groups above it are noted when it is copied. So taking the original group apart, or deleting it, leaves the copy with no
  `#REF!`, and no name of a shape that is not its group.
* The copy then holds numbers for the four cells and the geometry the member held, and is tied again when it is grouped.
* On another page every cell that names a shape not copied is its number.

**The work** is a fixed number of lookups for each member and each of its four cells, in one write batch, whatever the depth. The
recalculation of grouping more shapes takes steps in the ratio of the shapes, in the same number of commits.

### Convert to Group

Home, Arrange, Group, **Convert to Group** is also in Developer, Shape Design, Group, and the right-click menu's Group submenu. It
turns an SVG, EMF, WMF or StarView picture into a group of shapes that can be edited. It turns each plain shape drawn on the page into a group
with no members. The reference application was never taken apart, so the rules of a picture are DiaCraft's own.

**The command.** `shape.convert_to_group {ids, break_master?, page?}`, label "Convert to Group", ribbon place Home,
Arrange.

* `page` defaults to the first page holding all the shapes.
* The window's `arrange.convert_to_group` runs it on the selection, and selects the groups made.
* Its row is live for any selection but a group alone. What the engine does not convert, it refuses in words.

**What it makes.** Each SVG picture among `ids` is read by the reader a paste uses. That holds whatever made it:
Insert, a drop, File, Open, a paste, or a draw.io, `.odg` or VSDX file.

* It is replaced by one group holding the shapes the reader made, in the SVG's order, its groups kept as groups inside.
* The reader's viewport is laid on the picture's image box, stretched on each axis as the stand-in is, so every shape stands where
  the picture showed it.
* Line weights and text sizes are scaled by the smaller of the two scales.
* The group's frame (`Width`, `Height`, `PinX`, `PinY`, `LocPinX`, `LocPinY`, `Angle`, `FlipX`, `FlipY`) is the picture's.
* The shapes and the groups in it are tied, each to the group it is directly in. So the picture's parts follow a
  resize of the group.
* A cropped picture gives the whole of its SVG, and a note says that what the crop hid shows again.

* A picture that comes from a master is read from the master's data. It converts only with `break_master: true`, as the group that
  replaces it has no link to the master. The shape first takes what the master gave it, its text too. Without
  `break_master` it is listed as a shape made from a master.
* A picture of another type from a master is refused in the words of one with data of its own.

**What the picture carried.**

* The group takes the picture's place in the stacking order, its layers, its Shape Data, User and Hyperlink rows, its `Comment`
  cell, its text and its protection cells.
* Glue to the picture moves to the group. A formula of the same page that named it names the group, and one of another page becomes
  the value it had. The links that go to the picture go to the group.
* The ties of containers, lists and callouts, and the anchors of comments, move, by the steps.
* Its `ID` is above every `ID` of the page. The media is let go when no other shape shows it.

**One step and the answer.** One undo step, "Convert to Group".

* The answer lists `converted`, and `skipped`: each shape left as it was, with words.
* `notes` says what the reader drew differently, once for each kind, with a count.

**Refusals.** Refused whole, with nothing changed:

* no picture that converts among `ids`, in the words of the first shape;
* an SVG with content that has no editable form ("it stays a picture");
* a picture its reader refuses as broken or too large, or that draws nothing;
* over all the pictures of one call, more than **10,000 shapes** or **100,000 path segments** (the reader's caps for one read), more
  than 1,024 pictures, or more than 64 MiB of them.

Left as they are, and listed:

* a picture of another type;
* a shape that is no picture. With no picture that converts among `ids`, a plain shape is converted instead;
* a picture on a locked layer, one with `LockDelete` (with the words `shape.delete` gives), and one inside a group with `LockGroup`.

A call whose first shape left as it is was left for a Protection lock is refused whole, as every refusal by one is: it ends with how
a lock is cleared. One left for a locked layer, or for being no picture that converts, is refused as a bad call.

**A metafile.** A picture whose bytes are an EMF, an EMF+, a WMF or a StarView metafile is converted from the display list the page draws
it from, so the group shows what the picture showed.

* Its frame takes the place of the SVG's viewport. The box, what the picture carried, the one step and the skips are the rules above.
* The shapes are, below.

**An object.** A shape that stands for another program's object is converted by the picture it shows, when that is
an SVG or a metafile.

* The object goes with the picture, a note says so, and one Undo gives it back.
* A save after it holds no part of the object, unless another shape still shows it.
  A save after the Undo holds the object again.
* An object that shows another type of picture is left as it is.

**Ungroup of a picture.** `shape.ungroup` takes an SVG, EMF, WMF or StarView picture apart too: the shapes Convert to
Group makes of it stand loose where the picture showed them, in their order.

* One undo step, **Ungroup**, and one Undo gives the picture back. No question is asked, but for a picture that comes from a master
  (below).
* The conversion is, with its limits, and every picture is read before anything is written. The
  group it makes is then taken apart as any group is: a picture with words leaves them as one more shape.
* Groups and pictures named together are all taken apart, in the same step. `ids` lists the shapes left, and the window selects them.
  A picture inside a group gives its shapes to that group.
* A bitmap holds no shapes. Alone, it is refused in the words of Convert to Group; beside a shape that is taken apart, it stays and is
  listed in `skipped`. So are a picture on a locked layer, one with `LockDelete`, one in a group with `LockGroup` and a picture of a
  master without `break_master`.
* **An object of another program is taken apart too**, by the picture it shows, as the reference application does it: with no question,
  each text and each line of a part of a spreadsheet a shape of its own. The object goes with the picture, a note says so, and one Undo
  gives it back whole. One that shows a bitmap is refused as a bitmap is.
* Ink of another program is left alone and refused in words that name Convert to Group, because Ungroup would lose it with no question.
  Convert to Group takes it, with its note.
* The window's Ungroup is live for a picture that holds shapes, and for an object that shows one. A picture that comes from a master asks first, in DiaCraft's words,
  with OK and Cancel; a program passes `break_master: true` and is never asked.
* `notes` counts what a metafile holds that shapes cannot show.

**Convert to Group on plain shapes.** A plain shape is one that is no picture, group or guide. A line drawn with a
drawing tool is one, and stays one-dimensional, with its two ends. A connector is one too. A member of a group is
converted where it stands.

* `shape.convert_to_group` with no picture that converts among its `ids` turns each plain shape named into a group with no members of
  its own, in place.
* It keeps the same `ID`, name, place in the stacking order, cells, geometry, text and style, all in one undo step named **Convert to
  Group**. One Undo gives the plain shapes back.
* A group is left as it is, in words that name the case. It is listed in `skipped` beside a shape that is converted, and a call that
  converts nothing is refused in them. The words begin:

```text
Convert to Group takes plain shapes drawn on the page
```

* The reference application was not read for these cases.

**Convert to Group on a connector.** A connector becomes a group with no members in place, as a plain shape does.

* It keeps its `ID`, name, place in the stacking order, cells, text, both ends and their glue. A connector of a stencil master is
  converted only with `break_master: true`, as below, and the window asks first. A connector with no master asks nothing.
* It is still a connector, whatever its type says. A shape at its end that moves routes it again, and line jumps, Reset Connector,
  Reverse Ends and Check Diagram treat it as before.
* `shape.ungroup` makes it a plain shape again, still a connector, glued as it was.
* `.diacraft` and `.vsdx` keep it a group. A save into an `.odg` or a `.drawio` writes it as a plain connector, and the `.odg` save
  says so in a warning.
* A connector in a group is converted where it stands, as a plain shape in a group is.

**Convert to Group on a member of a group.** A plain member becomes a group with no members at its place inside the outer
group. Only its type changes.

* It keeps its `ID`, name, place in the outer group's order, cells, words, glue and its ties to the size of the group.
  The outer group keeps its place and size. The window keeps the member selected.
* Members of one group or several, and shapes of the page, are all converted in the one step **Convert to Group**.
* A member that comes from a master of its own asks the question about the master, as a shape of the page does.
* `shape.ungroup` makes it a plain member again, at its place in the outer group.
* It is refused on a locked layer, when the group it is in or one above it has `LockGroup`, and past 90 levels of groups. It is also
  refused for a part of a table, of a data graphic or of a container.
* A part of a grouped shape of a stencil is converted where it stands, with no question. It keeps its link to the part of the
  master, and the whole shape keeps its master.
* A bitmap in a group is refused, and its Convert to Group row is gray.

**A shape made from a master.** The reference application asks first, as converting such a shape breaks its link to
its master, and so does DiaCraft.

* `shape.convert_to_group` converts it only with `break_master: true`. What the master gave it is written on it: its cells, geometry
  and other sections, its formulas, its text and its style links.
* The link goes, and it becomes a group with no members as a plain shape does, in the same one step. One Undo brings back the
  instance.
* Without `break_master` the shape is left, in words that name it.
* In the window, `arrange.convert_to_group` chosen by the person shows a question, "Break the link to the master?", with OK and
  Cancel. Cancel and Escape change nothing, and the words are DiaCraft's.
* A program on the control channel is not asked: it passes `break_master`, and is refused in words without it.
* The same holds for a picture that comes from a master and converts, and the window asks the same question.

**A group with no members.**

* Such a group, with no members of its own and none of its master, is the shape it draws. Shape operations, Edit Points and the
  connection points take it, and a line stays a drawn line.
* `shape.ungroup` makes it a plain shape again: its `Type` changes and nothing else of it. It keeps its `ID`, name, place, cells,
  geometry, text, glue and links. It counts as one group taken apart, `ids` lists it, and the step is **Ungroup**. Several shapes
  named are each handled as their kind asks, in one step.
* **One with no words and no figure of its own goes with `shape.ungroup`**: it shows nothing. It counts as a group taken apart,
  `ids` does not list it, and one Undo brings it back. A line or a connector that is not drawn, and a group with
  `LockDelete`, become plain shapes all the same.
* `LockGroup` and a locked layer refuse it, as for any group.
* The Group, Ungroup and Convert to Group rows go by the shape's `Type`, a line too.
* `.diacraft` and `.vsdx` keep it a group.
* An `.odg` file holds no group without members. So the shape is written as the plain shape it draws, and the save says so in a
  warning.
* A data graphic put on it draws its items over it (`DisplayMode` 1), as on a shape that was no group. `shape.ungroup` of it then
  follows the data graphic's rule for an ungroup ([data.md](data.md#data-graphics-on-shapes)): the graphic's items are its members,
  so it is left as it is until the graphic is taken off.

**Not built.** A bitmap is not converted.

#### The shapes of a metafile

| Rule | What it says |
|---|---|
| | Each item is one shape, the back one first, with no groups inside. A fill and the line drawn round it at once, with the same path and clip, are one shape. |
| | A path is a shape with the box of the path and no turn, made by the maker the SVG reader uses. Four curves round an upright ellipse are one `Ellipse` row. Lines, dashes and letters take the smaller of the two scales of a stretched picture. |
| | A run of text is a text shape at the place, size, colour and turn the file gives. It keeps the family the file names, and its lines never break. A background is a rectangle behind it. |
| | A bitmap is a picture shape. A PNG, JPEG, BMP or GIF keeps its bytes, and raw pixels and a TIFF become a PNG. The part of the bitmap shown is held as a crop. |
| | A clip, or the edge of the frame, cuts a fill to the area both cover and hides what is wholly outside. Anything else it cuts stays whole and is counted. |
| | The answer's `notes` count what differs, once for each kind. The kinds are a clip dropped, letters moved, text with no letters, a picture that cannot be read, a fill rule, a line's gradient, a slanted picture, and what the reader of the file left out. |
| | A file with no picture to give, one that draws nothing and one past the budgets are refused. Beside the shapes and segments, one call takes 100,000 characters and 256 million pixels out of metafiles. |

An item reaches past a clip when it does so by more than one unit of the frame (a device pixel), or by half a hundredth of the
frame's larger side when that is less.

### Add to Group and Remove from Group

Home, Arrange: **Add to Group** and **Remove from Group** are in the Group menu, in Developer, Shape Design, Group, and in the
right-click menu's Group submenu. The specification says which shapes the two commands are given. The reference application was
never taken apart, so everything else below is DiaCraft's own, and may change when more is known.

**The command.** `shape.add_to_group {group, ids, page?}`, label "Add to Group".

* The shapes are in the same list as the group (the page's, or the members of the group that holds both), so a group is never put
  inside itself. A shape already in the group is refused.
* In the window, `arrange.add_to_group` takes the group selected and the shapes selected with it, and selects the group.
* **With exactly one group among the shapes selected, that group takes the rest.**
* **With several groups, the first group in the order of the selection takes every other shape selected**, the other groups among
  them, which become its members with theirs inside them. That holds even when a loose shape was selected before it. R, G1, G2 gives
  G1, and R, G2, G1 gives G2, as in the reference application.
* The row is grey for any other selection too, and when a shape selected is not beside the group in its list.

**What becomes of them.**

* They become the group's front members, after the ones it has, in their drawing order. The group keeps its place in its list.
* Each draws where it did, in a turned or flipped group too.
* An instance is given a local copy of its master's geometry. Every shape added but a line holds its width, height
  and pin as formulas of the group.
* **The members the group had are tied too**, where they held numbers, each with the number it has. A group of more than 10,000
  members keeps what they hold.
* The group's frame is fitted to its members.
* No `ID` changes, so glue stays. What is held to a guide that goes into the group is released first.
* A container takes what it holds into the group, and a member of a container leaves it.
* A save into an `.odg` writes the change, as it does after Group and Ungroup.

**Refusals.** Refused whole:

* a group with `LockGroup`, and a group inside one;
* a group that is a container of a design;
* a member of a locked container that stays on the page, or of one on a locked layer (in
  [containers.md](containers.md));
* a shape or a member of the group on a locked layer;
* into a flipped group, a connector or a line that cannot be mirrored;
* nesting past the group depth limit.

**The Behavior tab** (`shape.behavior`, `shape.set_behavior`, `window.behavior`). Each box is one cell of the
shape's own. A box that no sheet on the way holds reads the root style's value, which the tab shows.

| Box | Cell | Reads and writes | Fits |
|---|---|---|---|
| Show shape handles, Show control handles, Show alignment box | `NoObjHandles`, `NoCtlHandles`, `NoAlignBox` | ticked is 0 | every shape |
| Resize behavior | `ResizeMode` | `group` 0, `reposition` 1, `scale` 2 | a two-dimensional shape |
| Connector can be split by shapes | `ShapeSplittable` | ticked is 1 | a connector or a line |
| Shape can split connectors | `ShapeSplit` | ticked is 1 | a two-dimensional shape |
| Non-printing shape, Add shape to groups on drop | `NonPrinting`, `IsDropSource` | ticked is 1 | every shape |
| Selection | `SelectMode` | `group_only` 0, `group_first` 1 (a cell nobody holds), `members_first` 2 | a group |
| Group data | `DisplayMode` | `hide` 0, `behind` 1, `front` 2 (a cell nobody holds) | a group |
| Edit text of group, Snap to member shapes | `IsTextEditTarget`, `IsSnapTarget` | ticked is 1, a cell nobody holds reads 1 | a group |
| Accept dropped shapes | `IsDropTarget` | ticked is 1, a cell nobody holds reads 0 | a group |

* Every shape but a guide is "every shape". A box asked of a shape it does not fit is refused in words.
* **Asking for `reposition` also writes numbers over the two size ties of a member of a group** (`Sheet.<group>!Width*<factor>` on
  `Width` and `Sheet.<group>!Height*<factor>` on `Height`), in the same undo step, so that it keeps its size.
  A formula of any other form stays. It counts as a change even when the shape reads `reposition` already.
* `shape.behavior` lists the boxes that fit each shape under `fits`.
* The dialog greys a box that fits none of the shapes selected. It sends each changed box to the shapes it fits that do not hold the
  value: one `shape.set_behavior`, or one `command.batch` of them when the boxes fit different shapes, named Behavior Properties.
* The two Interaction style radios make a shape a line or a box.

**The Double-Click tab** (`shape.behavior`, `shape.set_behavior`). What a double click does is the cell
`EventDblClick` of the shape or its master. Its formula is read and never worked out.

| `double_click` | Cell | A double click |
|---|---|---|
| `default` | no cell, or `DEFAULTEVENT()` | edits the text of the shape, or follows an off-page reference's link. On a group that a person or a file made, nothing |
| `nothing` | the value 0 and no formula, or the formula `0` | does nothing |
| `text` | `OPENTEXTWIN()` | edits the text of the shape |
| `group_window` | a call of `OPENGROUPWIN()` | a group opens in [a window of its own](window.md#the-window-of-a-group); another shape does nothing |
| `sheet` | `OPENSHEETWIN()` | opens the shape's ShapeSheet |
| `help` | `HELP("<help_text>")` | opens no help file, and the status bar says so |
| `page` | `GOTOPAGE("<goto_page>")` | shows that page |
| `page`, with `new_window` | `OPENPAGE("<goto_page>")` | shows that page in another window of the drawing |
| `ole_verb`, `macro`, `custom` | `DOOLEVERB`, a macro or add-on call, or any other formula | does what `default` does |

* The command writes `default`, `nothing`, `text`, `group_window` (on a group), `sheet`, `help` and `page`. The others are read and never written.
* A `HYPERLINK` of this drawing that a file holds, with no address, a page as sub-address and its fourth argument true or false, reads as `page`.
* A choice that a shape holds already writes nothing. A cell that only a style holds counts as no cell.
* `goto_page` must name a page of the drawing, exactly. A page renamed later keeps its old name in the cell, and a double click then says that no page has it.
* A cell that `GUARD` keeps is refused.
* Every shape but a guide has a double click of its own. A guide answers `double_click` as null.

**The Connector tab** (`shape.behavior`, `shape.set_behavior`). Each list is one cell of the connector's own, and `shape.behavior` answers them under `connector`, `null` for other shapes.

| Key | Cell | Words |
|---|---|---|
| `route_style` | `ShapeRouteStyle` | `page_default` (0), `right_angle`, `straight`, `org_chart`, `flowchart`, `tree`, `network`, `centre_to_centre`, `simple`, `simple_horizontal_vertical`, `simple_vertical_horizontal` |
| `direction` | `ShapeRouteStyle` | `top_to_bottom`, `bottom_to_top`, `left_to_right`, `right_to_left` |
| `appearance` | `ConLineRouteExt` | `page_default`, `straight`, `curved` |
| `reroute` | `ConFixedCode` | `freely`, `as_needed`, `never`, `on_crossover` |
| `jump_add` | `ConLineJumpCode` | `as_page`, `never`, `always`, `other`, `neither` |
| `jump_style` | `ConLineJumpStyle` | `page_default`, `arc`, `gap`, `square`, `sides2` to `sides7` |

* A list that reads what is asked writes nothing, and a list that is not asked is left alone.
* Changing the style or appearance routes the connector again and takes back a path edited by hand, as `connector.style` does. A `reroute` in the same call is written after it.
* A `direction` alone turns the style the connector has, and a `route_style` alone starts from the top to the bottom. A style that takes no direction refuses one.

**Line or box** (`shape.set_behavior`, `interaction`: `line` or `box`; `shape.behavior` answers `interaction` and `interaction_why`). The shape is drawn as it was, turned and flipped or not.

* A line takes the four end cells, and its pin, `Width` and `Angle` follow from them by formulas. Its ends are the middles of the left and right sides, also for a shape higher than wide, because `Width` is the length of a line.
* A box holds its pin, `Width` and `Angle` as numbers. `Height` and the flips stay. The end cells and the glue of the ends go.
* A connector glued to the shape lets go and stays where it was, both ways, and the way back glues nothing again.
* A group and a member of a group work as other shapes do, each in its own frame. Several shapes are made over each about itself.
* A line can always become a box, also where a `GUARD` ties its `Width`, `Angle` and pin to its ends, as in a stencil's wall or pipe. Where the master holds an end cell, the shape says `No Formula` for it.
* A connector and a guide keep the way they are handled. A box whose `Width`, `Height`, `Angle` or pin a `GUARD` formula holds stays a box. `interaction_why` says why in words.
* A call that asks for what a shape is already writes nothing.

**A click** (`SelectMode`).

* Group only: a click selects the group, and no click reaches a member.
* Group first: the group, then a second click the member.
* Members first: the first click selects the member under the pointer, and a second click on that member selects its group. A click
  on the group's own words or its own paths, where no member is, selects the group at once. Elsewhere between the members the click
  goes to what lies behind the group.

**Members that a drag does not move** (`DontMoveChildren`).

* A drag that starts on a selected member whose nearest group has the cell on moves nothing. The member stays selected, and the status
  bar says why once.
* The arrow keys, Size & Position, Align and every command move the member as ever. A drag that starts while the group is selected
  moves the group with its members.
* A group inside a held group is a member of it, and its own cell is for its own members.
* The dialog has no box for this cell.

**A drop that joins** (`IsDropTarget`, `IsDropSource`). A shape let go with the pointer inside the box of a group joins
it when the group's `IsDropTarget` and the shape's `IsDropSource` both read 1.

* Of the groups at the page's top level that hold the pointer, the front one that takes drops is meant. A plain group in front of it
  is passed over.
* The window names it as `into_group` on `shape.move`, on `shape.duplicate` (a Ctrl drag) and on `shape.drop` (a master dragged from
  a stencil). So the move and the joining are one undo step, named as the move is.
* With several shapes dragged, those with `IsDropSource` 1 join, in their drawing order.
* A connector, a line and a guide do not join.
* The group wears a mark while the drag is over it.

**What does not join.** A paste, a duplicate with no `into_group`, an arrow key, a typed position, Align and every command
of a program place a shape and never join it, whatever the cells say. A program that wants it uses `shape.add_to_group`.

**The way out.** A member dragged out of its group stays a member, and the group is fitted. Remove from Group takes it
out.

**A container and a group at one place.** The group takes the shape when it is in front of the container at that place,
and a container in front of the group takes it. A shape that joins a group leaves the containers to the group's own membership of
them.

**What a join is.** A shape joins as Add to Group adds it: it draws where it was let go, the group's
frame is fitted, and glue stays.

* What Add to Group refuses, `LockGroup` among it, is refused here too. The shape then only moves, and the answer's
  `notes` say why.
* The answer adds `group` and `joined` when shapes joined.
* A shape in a group, and a group named that is itself in a group, do not join.

**Members as snap targets** (`IsSnapTarget`). The members of a group are snap and glue targets when every group above
them reads 1, and a cell nobody holds reads 1.

* The dynamic grid, the snap targets and the glue to connection points see them.
* A group that reads 0 is one box: its own box, paths and points.
* The members are read once with the shape index, within its cap of shapes, the shapes at the top level first. Every member looked at
  counts, and a cut is said.
* A shape that moves leaves out its members and the groups it is a member of.
* An end glued to a member stays glued.

`DisplayMode` and [where a group's text goes](text.md) (`IsTextEditTarget`). The drawing and the typing read these cells as ever. The tab only
sets them.

**The command.** `shape.remove_from_group {ids, page?}`, label "Remove from Group".

* Each shape named is a member of a group, and goes one level up, just above the group it left. It draws where it did.
* The formulas that held its size and pin to that group become values, and formulas of the next group up when it is still in one.
* A container takes what it holds out of the group with it. A shape that comes out beside a group in a container joins that
  container.
* In the window, `arrange.remove_from_group` takes the members selected, and selects them. The row is grey when no shape selected is
  a member of a group.

**What stays, and the last member.**

* A group left with one member stays a group. The group's frame is fitted to the members left.
* **A group that loses every member it has is deleted in the same undo step, still named Remove from Group**, as in the reference
  application. The last member, or all the members named in one call, go one level up and stand in the place of the group, in their
  order.
* The group goes, and its own text, geometry and cells go with it.
* A formula that names it becomes the constant of its cached value. A connector glued to it keeps a plain point where
  its end was, and no `Connect` row names it.
* The answer lists the group deleted under `deleted`. One Undo gives the group back with its members in it.
* A member that goes out of a group that stays goes just above it.

**Refusals.** Refused whole:

* a shape in no group;
* a part of a shape made from a master, at Remove from Group without `break_master`;
* a member of a container of a design;
* a group holding a shape on a locked layer;
* out of a flipped group, a connector or a line that cannot be mirrored.

A member of a group with `LockGroup` is passed over and listed under `locked`, with `says`. A call of only such members is refused.

### The shapes inside a group

`shape.members {id, page?}` lists the shapes directly inside a group. A program that opens a drawing it did not
make can then find them: `select.by_type` lists only a page's top-level shapes.

* The answer's `members` are in the group's order, back to front, each `{id, group}`. `group` says the member is a group itself,
  so a second call with its `id` lists what it holds. A member that is no group holds nothing.
* A group is a shape of `Type` Group, or one with members. A group with no members lists none.
* A shape that is not a group is refused in words, and so is a shape that is not on the page.
* One call reads at most 50,000 members. `unread` says how many are left.
* It is a query: it changes nothing, is no undo step and is not journaled.

### A command inside a group

`shape.in_group {group, command, params, page?}` runs another command inside a group. What the command puts on the
page becomes the group's front member. The [window of a group](window.md#the-window-of-a-group) runs its commands so.

* The member draws where the command put it, in a turned group and in a group inside a group too. The other members stay where they
  are, and the group fits them all.
* It is one undo step with the name the command's step has on the page. The answer is the command's own.
* What the command takes out of the group stays on the page, as after Remove from Group and Ungroup.
* A member goes in as [Add to Group](#add-to-group-and-remove-from-group) puts one in, with the same refusals.
* A group that cannot take the shape refuses the whole command, and nothing is left on the page. These are a group with `LockGroup`,
  one inside such a group, one on a locked layer, a container of a design, and a flipped group for a line that cannot be
  mirrored.

A command runs inside a group when it works on the shapes of one page.

* These are the families `shape`, `connector` and `select`, and the commands `callout.insert`, `container.add`, `data.create_shapes`,
  `edit.paste`, `edit.paste_external`, `insert.picture`, `snap.at` and `text.box`.
* `command.batch` runs there when each of its commands does.
* Of `shape.transfer_page` only a copy to the page of the group runs there.
* Every other command is refused in words. So are `shape.link_off_page`, `shape.move_off_page_breaks`, `shape.rotate_diagram` and
  `shape.in_group` itself.
* A `page` in `params`, or in a command of the batch, must be the page of the group. Where none is named it is that page.

What the command looks for on the page, it looks for among the members alone.

* The snap lines up with members, and with no guide and no other shape.
* A selection by type or by region takes members, and AutoConnect finds its neighbor among them.
* A dropped shape joins no container of the page and takes the size of no duct or pipe under it.
* A connector or a pipeline under a dropped shape is not split.
* A lane or a phase of a flowchart is refused in words, for a group holds none.

## Delete

A connector that stays when the shape it is glued to is deleted keeps that end as a plain point where it was, and its
`Connect` row goes.

* It is the rule of every delete of shapes, and so of a cut, and of an ungroup (the connector glued to
  the group itself).
* It covers the originals of a shape operation, and `shape.delete` with `connectors: false`.
* An embedded document leaves the file with its last shape, at the next save.

**A part of a master's shape that is deleted from an instance stays deleted**. An instance takes from its master whatever
it leaves out, so a part that only went from the group's list would come back.

* A marker stands in the group where the part was: a `Shape` with the `ID` 4294967295, the `MasterShape` of the part and `Del`, and
  nothing else. It is no shape: nothing draws, counts, lists or selects it. A `.vsdx`, an `.odg` and a `.diacraft`
  keep it.
* A part of a group inside the instance has its marker in that group. A group of the master that is deleted goes with what it holds,
  under one marker.
* A shape that the person put in the instance, and a member of a group that is no instance, go with no marker.
* The group stays when its last part goes, as any group does, and draws its own figure.
* A master holds no marker. Add Master, a paste into a stencil and the Update of a master window make their shapes plain first, so a
  deleted part is in neither the master nor its instances.
* A part that goes into another group of its instance (Group, Add to Group) leaves a marker in the group it was in. So does a part
  that is a picture, when Convert to Group makes it a group of shapes. Remove from Group and Ungroup of a part break the link of the
  whole shape, so its markers go. A Cut of a part leaves a marker as a delete does.
* An Update of the master keeps the marker while the master has the part. It gives no marker to a part that the master lost.
* A save as `.drawio` writes what is left of a draw.io library shape as a group, without the library name, which would draw all of it.

**`shape.delete` takes along the connectors glued to the shapes it deletes**, the command as well as the window's Delete key.
The reference application's Delete "removes the selection along with connectors attached to it".

* A *connector* here is a one-dimensional shape that can be routed (its `ObjType` holds 2 and not 4, or it has DiaCraft's route) or a
  pipeline (its `ShapeSplittable` is on), which is joined again where a valve goes. It goes when it is outside the shapes named, and
  outside what they hold, and a `Connect` row glues it to a shape that goes. It may be glued by its begin or its end, and to
  a shape inside one, a group's member among them.
* **Any other line stays**, a dimension line, a drawn line and a drawn arc among them, with one end glued to what goes or both. Such an
  end is a plain point where it was, as with `connectors: false`, and the line keeps its words and its number. Such a line
  with a glued end there that a `GUARD` holds cannot be let go, and goes.
* They are found in one walk of the page. A page with no such row costs none.
* **A connector with words of its own stays.** Words of its own are a character or a field that a person or a file put on this very
  shape, hidden by `HideText` or not. A shape that holds no more than its master's characters and fields has
  none. Its end at what goes is a plain point where it was and its other end keeps its glue. A connector whose two shapes both go goes
  with them, words or not. A label that is a shape of its own is no word of the connector. A connector that is named is deleted with words
  or without.
* A connector with words also goes where its end cannot be let go, because a `GUARD` holds it. A Delete is not refused for its words.
* It is deleted in the same step with its `Connect` rows, its callouts and its comments.
  The containers that held it are fitted again.
* `deleted` counts it, and `connectors_deleted` lists it. One that was named is not counted twice.
* One shape between two others is the exception: a connector leads on, and the other goes.
* **Labels of their own.** A label tied to the connector as draw.io ties it goes with it. Any other shape
  of its own that follows the connector by its cells stays where it is when the connector goes, and each of its cells that named the
  connector becomes the value it showed. A callout and a data graphic of the connector go with it.

**One part of a grouped shape that came from a stencil goes**, for example one side of the Cube. `deleted` counts the part, and
`shape.members` lists it no more. Its marker (above) keeps it off the page, a picture and a saved file, also when the
file is opened again. Undo gives it back, and Redo takes it out again.

**What was deleted leaves the file at the next save**, in every type of file.

* An embedded object takes its document and its picture along, and a picture its own file.
* What another shape still shows stays, and so does a picture that a fill uses.
* A file that was saved before the delete still holds it.

**Left alone:**

* a connector the pointer cannot pick, on a locked layer or on hidden layers only. The window leaves it,
  and it stays with that end a plain point;
* a connector with its own `LockDelete`, which stays the same way and is listed under `locked`. In the reference
  application, with the connector-deletion preference on, it stays when its begin shape goes by Delete or Cut. Its `BeginX` and
  `BeginY` become constants, and `EndX` and `EndY` keep their formulas;
* the end of a connector whose shape is not deleted.

**Refused, with nothing changed:**

* a connector that is a member of a locked container, as one named would be;
* **more than 4,096 connectors** glued to what goes, so that what one call takes out stays bounded. The words say to delete some
  first, or to give `connectors: false`.

**`connectors: false`** is the application's option (its Advanced check box) as a parameter of the call. Every connector stays with a
free end, and nothing is saved as a setting. The window has no check box for it.

**The window.** The Delete key sends the selection in `shape.delete`, whose takes the connectors glued to
it.

* A connector the pointer cannot pick (a locked layer, hidden layers only) stays.
* One undo step brings the shapes and their connectors back.
* **On a Mac, Backspace deletes the selection too.** The key a Mac keyboard marks delete sends Backspace, and Delete is Fn+Delete there
  (Forward Delete), which deletes as well.
* It acts only while no text is being edited. With a shape's text or any other text field open, Backspace deletes a character.
* Windows and Linux keep Delete alone, the key the shortcut list names. There Backspace does nothing to the shapes selected.

## Locks

### What a lock does

DiaCraft honours every Protection lock as the reference application does. The locks are read in one
place, as the move locks are.

* **A command a person or a program runs passes over a shape a lock bars, and acts on the rest.** Its answer lists the shapes passed
  over under `locked`, with the words that say why under `says`.
* One shape is named as in "Rectangle.1 is locked against deletion, so it was not deleted". For several, up to five are named with
  why, and a count of the rest.
* **When the locks refuse the whole command and nothing changes, it fails in those words, with no undo step** (How a refusal answers,
  below).
* A lock is on when its value is not 0: the value its formula works out to at that moment, on the shape or inherited from its master
  or the root style. An error reads 0.
* **Every route reads the locks, whoever runs it.** The window, the control channel, MCP and the command line reach one registry.
* **None bars the ShapeSheet**: `sheet.set_cell`, `sheet.set_cells`, `sheet.add_row` and their kin write whatever a lock says. Nor
  does a lock bar a layout, glue or a theme: each follows its own rules.
* The window holds no rule of its own. It sends the commands, and puts the engine's `says` in the status bar once the outermost
  command has ended. A window command such as `arrange.flip` ends with the words its engine command answered. A delete or a cut that
  kept shapes for `LockDelete` alone answers `quiet`, and the window says nothing.

**How a refusal answers.** The rule is "Error only if nothing changed".

* **A command that a lock refuses whole, so that nothing changed** (no undo step, the document as it was), **fails**. The error says
  in words which shapes were passed over, and why.
* **A command that a lock refuses in part, the rest being done, answers Ok**, with `locked` and, where it names the shapes, `says`.
* A command that changes nothing for another reason, as the shapes are already where it puts them, is no refusal, and answers Ok.
* The locks are every lock a command reads: the Protection locks, a locked layer and Lock Container.

So these fail when the locks keep everything:

* `shape.move`, `shape.place` and `shape.align`, `shape.size`, `shape.resize` of several shapes, and `shape.delete`;
* `edit.replace` whose every match left is in a shape on a locked layer;
* `page.relayout`, `shape.autospace`, `shape.autoalign`, `shape.autoalign_space`, `shape.move_off_page_breaks`, `orgchart.layout`
  and `orgchart.relayout` whose every shape is on a locked layer. A layout setting the call asks for is still written, so that call
  is no refusal of the whole;
* `theme.apply`, `theme.color_set` and `theme.variant` when a locked layer or a theme lock refused everything, and nothing at all
  changed;
* a container command that changes nothing, and passes over a container on a locked layer.

A turn, a flip, a format, an ungroup, and the refusals of the layers and of Lock Container, answered so before these did.

**A Cut whose shapes are all kept by `LockDelete` answers Ok** (`cut` 0, `copied`, `locked`, `says`). It still copies, so the
clipboard changed.

* In the window the words are in the status bar (a dialog that is open shows them), but for a delete or a cut that only `LockDelete`
  kept, which says nothing. The selection is kept, and no dialog opens.
* A `diacraft-cli run` stops at such a step with exit status 1. Through MCP and the control channel it is a failed call.

### The size locks

The cells' documented meanings are these: `LockWidth` "keeps width fixed during sizing", `LockHeight` the same for
height, and `LockAspect` "allows sizing only in proportion". No specification says what a set does with them, so the rest is
DiaCraft's own.

* In a `shape.resize` with `ids`, **a shape with `LockHeight` set keeps its own height, and is sized along its width. One with
  `LockWidth` is the reverse.**
* A shape 2 by 1 inches with `LockHeight`, whose joint box is dragged out to 3 by 4, comes to 3 by 1. With `LockWidth` it comes to 2
  by 4.
* The lock is of the shape's own axis. So a shape turned a quarter keeps the length the page's other axis would give it.
* The shape's middle goes where the stretch puts it, as every shape's does, and as a shape with `LockAspect` did before.
* The cell of the kept size is **not written**. A group whose `Height` is a formula (a class's, of its text) keeps the formula, and its
  pin and its members go by what the formula works out to once the width is written.

**One shape, by `id`** (`shape.resize` with `id`, and the window's handles on a single shape), **reads the locks.**

* A shape with `LockHeight` is sized along its width, and its `Height` is not written. A formula in it stays: a group made of
  compartments keeps the sum of theirs. `LockWidth` is the reverse.
* The pin is held where it is along a kept axis. A text that wraps differently in the width it takes moves nothing of the shape.

**A shape with both locks, or with one of them and `LockAspect`, is left alone.**

* It is neither sized nor moved, and its box still counts in the joint box the others are stretched from.
* It is listed in the result's `locked`, which lists only the shapes left alone.

**In the window the handles of the box round several shapes draw each shape as the release leaves it.**

* The middle goes where the stretch puts it, a kept axis by 1, and a shape locked in proportion by one factor. The angle is kept, and
  a shape left alone stays where it was.
* The dashed box is the box that holds them once they have gone.
* **When every shape is left alone, the handles take no press**, as the release would only be refused in words. A press there is what
  lies under it, as for a handle one shape's lock bars.

**A connector with `LockWidth` or `LockHeight` is left alone too.** It has no other axis to size, and a stretch that is not the same
on both axes would change its length or its direction. **So is a line or connector with `LockBegin` or `LockEnd`**: a
stretch would move the held end.

**A shape with `LockAspect` alone is stretched by the same factor on both axes**, the geometric mean of the two.

When every shape named is left alone, the resize is refused in words, and nothing changes:

```text
the shapes are locked against sizing (LockWidth with LockHeight, or either with LockAspect, or either on a connector): shape ...
```

Where a locked end of a line is one of the reasons, each shape is named with its lock, as for the ends below.

`shape.resize` with `id`, `shape.size` and the window's handles of one shape read the locks too.

**The size locks.** `shape.resize` with `id` (the window's handles of one shape), `shape.size` (Size & Position's Width and
Height) and Restore Default Size honour `LockWidth`, `LockHeight` and `LockAspect`, as `shape.resize` with `ids` does.

* **A locked axis keeps its length and is not written, and the other takes the length asked for.** A shape 2 by 1 inches with
  `LockWidth`, dragged by a corner to 3 by 4, comes to 2 by 4. With `LockHeight` it comes to 3 by 1, and the pin is held along the
  kept axis.
* **`LockAspect` alone sizes both axes by one factor.** That is the factor of the axis that changes when only one does: a shape 2 by
  1, dragged by its right side to 3 wide, comes to 3 by 1.5. Else it is the geometric mean of the two.
* Along each of the shape's own axes, the edge the box asked to keep stays: the side or corner pulled moves. An axis the box does not
  change grows about its middle.
* **Both size locks, or either with `LockAspect`, refuse a size that differs**: "Rectangle.1 is locked against sizing (LockWidth and
  LockHeight), so it was not sized".
* **A lock that leaves nothing to change refuses it**: a side drag along a locked width.
* `shape.size` sizes the free shapes, and lists the ones a lock changed or passed over. It fails when the locks leave it nothing to
  size. With `LockAspect` it takes the factor of the length given, on both axes.
* Restore Default Size refuses against a size lock.
* A layout's resize (a container's fit, a list, a swimlane) reads a lock only for a size that is a formula.
* A value of 11 locks as 1 does.

**In the window, a sizing handle that a lock leaves nothing to change by takes no press.**

* With `LockHeight` that is the top and bottom handles, with `LockWidth` the left and right ones, and with both a corner as well. With
  `LockAspect` and either of them it is all eight.
* The press goes on to what lies there without the handle, a move of the shape, and the pointer shows no sizing arrow over it.
* The handles are still drawn, and a handle on a locked axis has a thin line through it. So a corner has the line and
  still takes a press while its other axis is free.
* Where the handles of a small shape overlap its middle, the sizing handle takes a press there before the shape does.

**The drag shows what the release leaves**, by the rule `shape.resize` with `id` writes.

* A kept axis keeps its place and length. So a corner of a shape locked in height widens it and keeps its height.
* A shape locked in proportion alone is shown sized by one factor: the side or corner pulled moves, and the other axis grows about
  its middle.
* The status bar gives that size.
* The box asked for is still what the release sends, so the engine's words ("sized as asked") still come.

### The move locks

DiaCraft honours `LockMoveX` and `LockMoveY` everywhere, as the reference application does. A drag, the arrow keys,
Size & Position and `shape.move` do not move a locked shape on its locked axis, and they say so in words. A locked member of a
container that moves is held too, and one inside a group still moves with its group. A flip of a line reads the move lock of its way.

* **A move a person asks for does not move a shape on an axis its `LockMoveX` (left and right) or `LockMoveY` (up and down) holds. The
  other axis moves as asked.**
* The moves are those of the shapes named by `shape.move` (a drag in the window, the arrow keys, a program), `shape.place` (Size &
  Position's X and Y), `shape.align`, `shape.distribute` and `container.attach_edge`. Each goes through the one rule.
* **A move to another page's tab** (`shape.transfer_page`) takes all of what it names or nothing: a locked shape that would leave
  its page refuses it, and a copy passes the lock ([Moving shapes to another page](clipboard.md)). Create from Selection asks no
  move lock.
* **`container.attach_edge` attaches a held shape that lies at the edge**, within 0.1 inch on paper on the held axis, and writes no
  place on that axis. One that lies farther off, or past the end of the edge, cannot be put there. It is refused in words that name
  the lock, and nothing changes ([Attach to Container Edge](containers.md)).
* In the reference application a shape 0.05 inch off was attached and one 0.75 inch off was not. The number between is DiaCraft's.
* A shape at (2, 3) with `LockMoveX` 1, moved by (3, 1), comes to (2, 4). With `LockMoveY` it comes to (5, 3), and with both it stays.
* **A phase of a flowchart named without its list or its frame is held on both axes**, whatever its locks: a phase is not moved by
  itself. The words are "A phase keeps its place. Drag the line at its end to make it wider or
  narrower.", and no lock is named.
* The axes are those of the frame the shape's pin is in. That is the page's for a shape at the top of the page, and for a member of a
  group that is not turned or flipped. It is the group's for a member of one that is.
* **A cell an axis holds is not written**, so a formula in it stays.
* A lock is on when its value is not 0: the value its formula works out to at that moment, on the shape or inherited from its master
  or a style. `IF(Width>2.37 in,4,0)` holds a shape 3 inches wide, and frees one 2 inches wide.

**The answer** lists under `locked` the shapes a lock held on an axis the move asked for. An arrow up is not held by `LockMoveX`. It
says why under `says`:

* one shape by its name: "Sheet.4 is locked against moving left and right, so it moved up or down only", or "... in any direction,
  so it was left where it was";
* several by up to five names with their axes, and a count of the rest.

**A move that the locks hold to nothing changes nothing, and fails**: an error in the same words, and no undo step. A move that moves
nothing for another reason (a move by nothing, a shape already at the place) is no refusal. A move of several shapes moves those it
can.

**A member of a container that moves is held by its own locks.** This is what the reference application does with `LockMoveX`, and
DiaCraft does the same with `LockMoveY`.

* **The container carries a member only on the axes the member's own locks leave free.** A container moved by (1, 0.75) takes a member
  with `LockMoveX` along by (0, 0.75), and one with both locks stays.
* **The member stays a member**, wherever it then stands. The container keeps its size, and goes on carrying the member on the free
  axis.
* **It never goes farther than the container went.** A container that its own lock holds left and right holds its members so too.
* **A container in a container goes by its own locks**, and what it holds goes as far as it went, by its own locks again.
* A shape attached to an edge goes by the same rule. A callout goes as far as the shape it is tied to.
* The answer's `locked` and `says` name the shapes named only, not a member that was held.
* This holds for the moves above and for the commands of the Position menu: Auto Align, Auto Align & Space, Auto Space and Move off
  Page Breaks.

**What goes whole, whatever its locks:**

* the members of a group that moves, as a member's pin is in the group's frame and is not written;
* the items of a list that moves, such as the rows of a UML class, as the list lays them out;
* the lists, lanes and phases of a flowchart or a pool whose frame moves, so that it stays whole;
* what stands in a lane that is added, moved, turned or sized: the flowchart lays its lanes out, and moves what they hold with them.

**What is not a person's move reads no lock:**

* a connector's end that follows the shape it is glued to;
* a shape held to a guide that moves;
* the layouts: the org chart's layout and arrangement, Re-Layout Page, and a container's list and fit. Auto Space and Move off Page
  Breaks read none of the shapes they place, and those of the members they carry along;
* AutoConnect placing the shape it made, a drop and its snap, and a paste;
* a resize, a turn and a flip, and a write in the ShapeSheet, as a lock never bars the ShapeSheet.

Auto Align is the one layout that reads the locks of the shapes it places.

**A shape a move leaves where it is has not arrived anywhere.** In a move of several shapes it joins no container and no classifier
list, sits in no wall, and joins no duct or drain part, as a move of it alone changes nothing. It is still one of the shapes the move names, for
what the others are to it.

**The window holds no rule of its own.** A drag sends the move.

* **While the drag is on, the copy of each shape goes only along the axes its locks leave free, and not at all when both hold.** The
  engine's rule is read once for the drag, so the copy shows where the release puts the shape.
* The snap's marks along an axis that no copy moves on are not drawn. A copy-drag takes no lock.
* **`ui.inspect`'s `drag.delta` is the distance the release sends**: the pointer's, snapped. `shape.move` holds each shape by its own
  locks, and says why.
* **`drag.locked` lists the shapes a lock holds in it**, each with the distance its copy goes. A shape no lock holds goes `delta`.
* The arrow keys send `shape.move` with `snap.nudge`, and the status bar shows the answer's `says`. Size & Position shows them under
  the field.

A lock comes from a file, a master or a stencil, from the Protection dialog, or from `shape.protect`.

### Turns and flips

`LockRotate` "bars turning a flat shape by handle or quarter-turn command".

* **A shape with `LockRotate` set is left alone by `shape.rotate`.** It is neither turned nor moved by a turn of a set.
* Its box still counts in the joint box the others turn about: the middle of the box that is drawn.
* It is listed in the result's `locked`. When every shape named is locked the turn is refused in words, nothing changes, and it fails:

```text
the shape is locked against turning (LockRotate): shape ...
```

* A one-dimensional shape is held to it as any other. A turn and a flip pass it over for `LockWidth`, `LockBegin` and `LockEnd` too.

**`LockRotate` and flips.** The lock takes flips in.

* **`shape.flip` (Flip Horizontal and Flip Vertical) leaves a shape with `LockRotate` alone**, as `shape.rotate` does.
* Its box still counts in the joint box the others are flipped about, and it is listed with words.
* A flip of only such shapes is refused in words. It fails, as every command whose whole is refused does.
* `shape.rotate`'s answer says why too.
* A turn or a flip of a group carries a locked member, as a lock governs the shape that holds it.
* A line's `LockRotate` does not hold its ends: dragging its end turns it. Its `LockWidth` does.

Is, named here so that each lock has a rule. `shape.rotate` and `shape.flip` leave a line with
`LockWidth`, `LockBegin` or `LockEnd` alone as they leave one with `LockRotate`. Its box still counts in the joint box, and `locked`
names it by its own lock. A call with only such shapes is refused in words. Glue still moves its ends, and a group's turn carries
it. A flip also leaves alone a line whose `LockMoveX` (`horizontal`) or `LockMoveY` (`vertical`) holds the way it moves the ends.
A turn does not read the move locks.

### The ends of a line

**An end whose `LockBegin` or `LockEnd` is set is not moved by a person's command, and neither end of a line whose
`LockWidth` is set** moves: the line keeps its length and its direction.

* That refuses in words a drag of the end (`connector.reconnect`, to a place or onto a shape to glue it).
* It refuses Size & Position's Begin X, Begin Y, End X and End Y (`shape.set_end`), and its Length (`shape.set_length`, which moves the
  end that is not glued). The words are these:

```text
Dynamic connector.1 is locked against moving its begin point (LockBegin), so its begin point was left where it is
```

* A resize of several shapes passes such a line over, and a turn and a flip do.
* Dragging a vertex of a drawn line is refused where it would move a held end. An end that stays where it is, is not moved.
* A command that takes the ends away is refused in the same words: a second segment makes a drawn line two-dimensional
  (`shape.vertex_add`, `shape.draw` with `continue`, `shape.close`).
* **Glue still moves the ends.** A glued end follows the shape it is glued to, whatever its lock. A layout (Re-Layout Page or Configure
  Layout) keeps the glue of a locked end and glues the other end again. The locks hold against a move of the end itself, not against a
  split: a shape dropped on the connector splits it, and both halves hold its locks.
* A move of the whole line is a move, held by `LockMoveX` and `LockMoveY` only.

### The cells a GUARD holds

**A `GUARD` holds its own cell. Everything else of the act happens, and the window says nothing.** A cell is held
when the outermost call of its formula is `GUARD`, on the shape or on its master. The cells are `PinX`, `PinY`, `Width`, `Height`,
`Angle`, `FlipX`, `FlipY`, `BeginX`, `BeginY`, `EndX` and `EndY`.

* The acts are the ones a person asks for. In the window these are a drag, the handles, the round handle, the arrow keys, Size &
  Position, and the Arrange and Position menus. The commands behind them are these: `shape.move`, `shape.place`, `shape.pin`,
  `shape.resize`, `shape.size`, `shape.rotate`, `shape.flip`, `shape.align`, `shape.distribute`, `shape.autoalign`,
  `shape.autospace`, `shape.move_off_page_breaks`, `shape.set_end`, `shape.set_length` and `connector.reconnect`.
* A shape with `PinX` held, moved by (1, 1), goes up by 1. Its `PinX` formula stays, and `PinY` changes.
* Shapes selected together move each by their own cells. A held shape stops no other.
* **The pin follows a handle only where the size changes.** A shape with `Width` held, sized from a corner, keeps `PinX`, and its
  height grows from the opposite side. A side handle that would change only a held size does nothing. The handles look as always.
* With `LockAspect`, one held size holds both.
* A held flip or angle is not changed by a flip. The pin goes where it puts the box in the mirrored place, so the box of one
  shape flipped alone does not move.
* A turned shape holds its cells in its own axes. With `Width` held, its height still changes along its own y axis.
* A line holds each of its four end cells on its own. A glued end follows the shape it is glued to, as before.
* A group holds its own cells. Its members follow the group's frame, and a member's held cell keeps its value.
* A shape that moves with another, a member of a container or a callout, holds its cells too. It stays a member or tied.
* A call whose guards leave nothing to do writes nothing. It is no error and no undo step.
* **The answer** lists under `guarded` each shape with a held cell that the act would have written: `{"id": 4, "cells": ["PinX"]}`.
  No words go with it. `shape.move` counts as `moved` only the shapes that went somewhere.
* **In the window** the preview shows what the release will do. A dragged outline goes only the free way. A held size of a resize
  preview stays, and a held angle of a turn preview stays.

**What still refuses a held cell in words, or leaves it:**

* the parts that a layout or a solution holds by its own guards: a list's items, a container's fit, Re-Layout Page, a calendar, a
  schedule;
* a cell typed in the ShapeSheet, which takes `force`;
* Edit Points and the drawing tools, a change of the interaction style, and
  `container.attach_edge` of a shape whose pin is held;
* `Protection`, which is the `Lock` cells and not a `GUARD`.

### Handles that size a list

* A task list's width handle is refused in words while the list's `LockWidth` is set.
* While `LockMoveX` or `LockMoveY` is set, that handle and the Resize List handle of the UML and Crow's Foot lists keep the pin on
  that axis. The list then grows about its pin.

### The delete lock

**`LockDelete`.** **`shape.delete` (the Delete key) and `edit.cut` do not remove a shape with `LockDelete`**, and remove every
other shape named. A locked shape never keeps the rest of the selection from going.

* **A whole group is removed with its members, even a member with `LockDelete`, in one undo step.**
* **A shape with `LockDelete` selected by itself, a member inside its group or a shape at the top of the page, is not removed, and
  makes no undo step.**
* In a mixed selection the free shapes are removed in one undo step. The locked ones stay: a group with its own `LockDelete` stays
  with its members.
* **A delete that the locks leave nothing to remove fails** in words, with no undo step.
* **A cut that the locks leave nothing to remove answers Ok** (`cut` 0, `copied`, `locked`, `says`), and makes no undo step. It still
  copies every shape named, so the clipboard changed.
* **Either keeps the selection.** One that removes some shapes drops only those from it, as the reference application does for a
  locked member selected alone. That holds by the system clipboard too (Ctrl+X in a window with one).
* **A cut that removes something copies what it removes, and nothing that stays.** `copied` counts it.
* **The window says nothing** of shapes that stayed for this lock, by the Delete key, the ribbon, the menus, Cut and Ctrl+X, and also
  when nothing at all goes. A program reads the answer: `locked` lists the shapes, `says` says why, and `quiet` is true where every
  shape of `locked` stayed for `LockDelete`. A shape that stayed for another reason (a group locked against changes to its members,
  the only phase of a flowchart) is said as before, and the answer has no `quiet`.

* **The only phase of a flowchart or a pool stays too**, with no lock on it, and so do all its phases when all are named. The words
  say how to remove the flowchart. Several go when one is left over, and with the frame named the flowchart goes whole.
* **A phase goes alone**, and a shape with `LockDelete` that stands in it does not stop it, as seen in the reference application. The
  shapes that stand in it stay, and take the phase that grows over its place.

**Containers, frames and lists.**

**A container, and a flowchart's or a pool's frame, goes whatever it holds.** What it takes along leaves out a locked member
**together with everything that member holds**, at every depth.

* A locked lane stays with all it holds, a locked container with its shapes, and a locked list of lanes with its lanes. A locked
  phase, or a locked list of phases, holds nothing in this sense: a locked list of phases still gives up its free phases.
* What stays joins no container or list. Its cells stay but for the ties that named what went, so a lane that outlives its frame is a
  shape of its own, in no list and no frame, and is saved and opened like any shape.
* **Each shape selected is asked by its own lock.** So with everything selected (Select All), a locked lane keeps only its locked
  shapes, and its free shapes go.
* It is one undo step, and nothing is selected after but what was selected by itself and stayed.
* Lock Container on a frame or a list changes nothing here. Its own refusals stay: a member of a container that stays is not taken
  from it ([containers.md](containers.md)). A locked layer on a shape that goes refuses the whole step.
* **A connector glued to two shapes is a member of what holds both**. It goes with a
  container or a frame that goes, by Delete and by Cut, unless it has `LockDelete` or stands in a locked lane that stays. One from
  lane to lane goes with the frame, also when both its lanes are locked and stay.
* The layer locks, the connectors, the callouts and the data graphics follow only the shapes that go.

The reference application was seen to do this for a container, for a cross-functional flowchart and for a BPMN pool. The general
rule (each locked member with what it holds) is DiaCraft's own.

**A container or a list kept by its own `LockDelete`, selected by itself, gives up the free shapes it holds**, removed in the same undo
step as the rest.

* As seen in the reference application, a list with its own `LockDelete` 1, deleted or cut alone, stays with its own members, and its
  items go. One undo step gives all back.
* What it gives up goes through the same locks as the shapes named. One with its own `LockDelete` stays, and is listed with it. One on
  a locked layer refuses the command, as a container's member would. A locked container (Lock
  Container) gives up none.
* **A connector glued to two shapes of it goes when one of the two goes**, by Delete and by Cut, and stays when both stay. The same
  holds in a list that stays for a locked item, below.

**A list selected by itself, with no container or frame taking it along, that holds a locked shape stays.**

* It gives up its free items, such as the free lanes of a Swimlane List, in one undo step, and stays selected. The answer lists the
  list ("holds ..., which is locked against deletion"), and then each locked item. A locked item keeps all it holds.
* The lanes that stay close the gap. So a locked lane on a locked layer after one that goes
  refuses the whole step ("laid out").
* A list whose items are all locked, a list under Lock Container and a list on a locked layer give up none, and the list stays
  whole. So does a flowchart's list of lanes with no locked lane while its frame is on a locked layer. A connector from lane to lane
  is no item: it stays with a list whose lanes are all locked.
* **A flowchart's list of lanes so kept by its own `LockDelete`, selected with no other shape of the flowchart, keeps its locked lanes
  with all that they hold**, as seen in the reference application.

**After a container that is no flowchart's frame and no pool's goes round a classifier list and its items, the one locked item that
stayed is selected**, as seen in the reference application by the Delete key and Cut.

* The container was selected alone, and holds a list typed `List` and each of its items.
* The list had exactly one locked item, which is the one shape that stays.
* Neither the container nor the list is under Lock Container, or on a locked layer.
* `shape.delete` and `edit.cut` answer it under `selected`. The window selects it, by the Delete key, Cut and Ctrl+X alike.

**A flowchart's list of lanes with no locked shape, selected itself, takes the whole flowchart with it**, as seen in the reference
application.

* The frame, the list of phases and the phases go in the same undo step, by the Delete key and Cut alike. Nothing is selected after,
  and nothing is said.
* A Cut copies the frame with all it holds, so a paste makes the flowchart again.
* The frame stays when its own `LockDelete` is set, when it or a phase is on a locked layer, or when it stands in a container.
* It stays when it holds a shape of its own besides the two lists, or when a phase or the list of phases is locked.
* It stays when it is a BPMN pool's frame, told by DiaCraft's own row or by the category `Pool`.
* It stays when the list holds no lane.
* What the lanes hold and what else is selected are not asked, and a flowchart with no phases follows the same rule.
* Lock Container on the frame changes none of this.
* A lane selected alone follows the container's rule.

**What goes** is one exact set, worked out in one place: the containers are not asked again. A locked member of a group does not keep
the group: the group goes whole. Shape operations refuse a locked operand.

**A connector that would take along, and that has its own `LockDelete`, stays.** As seen in the reference application, with
the connector-deletion preference on, a connector with `LockDelete` 1 stays when its begin shape goes by Delete or Cut. Its `BeginX`
and `BeginY` become constants, and `EndX` and `EndY` keep their formulas.

* Its glue to the shape that goes is dropped with that shape, so its end is a plain point where it was.
* It is listed under `locked` with the shapes named that stayed.

**A command that deletes shapes to make them again refuses whole, in words, a shape it would delete whose `LockDelete` is on, with
nothing changed.**

* That covers `calendar.configure`, `gantt.chart`, `gantt.task` and `timeline.configure`, for the parts they draw again.
* It covers a data graphic drawn again over its old members, and `data_graphic.remove` of a design graphic.
* It covers `container.disband`, whose frame goes. It covers `container.style` and `container.heading` of a container that wears a
  design, for the parts they draw again ([containers.md](containers.md)).
* It covers Change Position Type and `orgchart.change_family`, for a position they make again.

### Selection, format, data and group locks

**`LockSelect`.** **While the drawing's Protect Document protects shapes** (its settings hold `ProtectShapes` 1, kept from
the file), **a shape whose `LockSelect` is set is not selected.**

* A click, a rubber band and Select All in the window pass over it.
* So do `select.by_type` and `select.by_region`, whose answer counts them under `protected`.
* With the box off the lock bars nothing. Most locked shapes in the files are in drawings that do not protect shapes.
* The engine answers which shapes may be selected, every shape at any depth, and walks nothing while shapes are not protected. The
  window reads that answer into its scene.
* A program's `edit.select` with `ids` selects what it names, as for a shape on a locked layer.
* The box is set in Protect Document ([`document.protect`](draw.md#protect-document)).

**`LockFormat`.** These pass over a shape with `LockFormat`, a group with it included, whose members are not formatted
through it:

* `shape.format` (fill, line, corners, transparency) and `text.format`;
* `shape.shadow`, `shape.reflection`, `shape.glow`, `shape.soft_edges`, `shape.bevel` and `shape.rotation_3d`;
* `shape.sketch`, `shape.gradient` and `shape.quick_style`.

**`container.style`, `container.heading`, `swimlane.style` and `swimlane.rotate_label` are no formatting for this lock**, as in the
reference application. They go through for a container, a lane or a frame that holds it, and the shape keeps the lock.

The Format Painter's paint is a batch of these commands, refused whole for such a shape. A member reached through a group follows only
`LockFromGroupFormat`. A theme follows its own locks. A colour typed into `FillForegnd` in
the ShapeSheet is written.

**`LockCustProp`.**

* **Define Shape Data (`shapedata.define`) is refused for a shape with `LockCustProp`**: no field is added, taken away or redefined.
* **A value is still entered** (`shapedata.set`, the Shape Data window), as the lock "does not stop a field's value being changed".
* A row added to the `Property` section in the ShapeSheet is written.
* **Shape data sets follow the same lock**. `shapedata.set_apply`, `shapedata.set_delete`,
  `shapedata.set_rename` and `shapedata.set_define` are refused whole when a shape they would change has `LockCustProp` on.

**`LockGroup`.**

* **A group with `LockGroup` is not taken apart.** `shape.ungroup` passes it over, and lists it. Nor is a group inside one taken
  apart, as that would change the locked group's members.
* **A member of it, at any depth, is not deleted or cut** (selected inside the group), **and no shape operation consumes it.**
* **Members of it are not grouped apart.** `shape.group` of them is refused whole, as a group is one act.
* **The group itself is deleted**: the lock does not bar deleting the group.
* **`LockDelete` does not bar taking a group apart**, as in the reference application. Ungroup and Remove from Group read
  `LockGroup` alone: a group with `LockDelete` is ungrouped, and goes away with the last member taken out of it, without a word.
* Add to Group and Remove from Group read the same lock.

**`LockFromGroupFormat`.** **A format given to a group passes over a member with `LockFromGroupFormat`, and what that
member holds**, in the walk of the members. The member named by itself is
formatted. A red fill given to a group of two leaves the locked member as it was, and a blue fill given to that member makes it blue.

**The other locks.**

* `LockTextEdit` is read where a text is opened, by Spelling, and by `shape.set_text` and Replace.
* `LockVtxEdit` is read by Fit Curve, the Edit Points commands, and `shape.draw` with `continue` and `shape.close`.
  In the window the Pencil draws over such a shape's corner marks.
* `LockCrop` has no command to bar: DiaCraft has no crop command.
* `LockCalcWH`, `LockReplace` and the theme locks are read by [the local theme of a shape](themes.md) and the group and change rules.
  `LockCalcWH` also keeps the box of a path that is edited, gone on from or closed.

### Setting the locks

A person can set the Protection locks. **`shape.protect` sets and clears the 25 locks of the `Protection` section on
the shapes it names, and `shape.protection` reads them.**

* A lock is on when the value its formula works out to is not 0: its own, its master's or the root style's. An error reads 0.
* A lock is written on the shape itself as the value 1 or 0, so a 0 outranks a master's 1. It is written only where the shape reads
  otherwise.
* A call that changes nothing is no undo step, and one that changes something is one, `Protection Properties`.
* A lock whose formula is guarded is kept and listed in `guarded`. The others are written.
* A shape not on the page refuses the whole call.
* The catalogue lists the 25 cells as plain numbers, so `sheet.set_cell` makes one on a shape that holds none, as the ShapeSheet
  window does.

**The Protection dialog** (Developer, Shape Design, Protection; `window.protection`) shows 19 boxes in two columns, each read top
to bottom:

* the left column: Width, Height, Aspect ratio, X position, Y position, Rotation, Begin point, End point and From replacement;
* the right column: Text, Format, From selection, From deletion, From group formatting, From theme colors, From theme effects,
  From theme connectors and From theme index.

When the dialog is narrower than 400 points, the boxes stand in one column, in the same order.

An older list has no From replacement, so its 18 boxes are 19 here.

* Each box is ticked, clear or mixed, as the shapes selected agree, with All and None.
* OK sends one `shape.protect` with the boxes changed.
* None leaves the six locks that have no box as they are: `LockCalcWH`, `LockCrop`, `LockCustProp`, `LockGroup`, `LockVariation` and
  `LockVtxEdit`.
* Setting a lock is not enforcing it. What each lock stops is the rules above: and.

**Not built.** The rest of the Protection and behaviour cells (`Change Shape Behavior`, `Events`, `LockNoSelect`) is not built.

## Change Shape

Home, Editing, **Change Shape**: the shapes selected are replaced by the master picked, and keep what they are. The reference
application was never taken apart, so the rules no specification or reading settles are DiaCraft's own.

* `shape.change` takes at most 10,000 `ids`, and `master` as `shape.drop` takes it.
* `changed` lists the `ID`s the shapes take, and `renumbered` each beside the `ID` it replaced. `glue` names the shapes
  by the `ID`s they take.
* For a master of a stencil opened from a file, the answer also has `stencil`, `master_added`, `copied`, `notes` and
  `brought_with`, as `shape.drop` gives them. `master` is the `ID` the master has in the drawing.
* One undo step, and none when no shape changed. It is enabled while the document's `DocLockReplace` is off.
* The window's `arrange.changeShape {master, stencil?}` sends `shape.change` of the shapes selected, on the page they are on. The
  selection takes the result's `ID`s in its order, and a shape left as it was stays selected.
* What was left as it was is said in the status bar. The command is greyed out with nothing selected.

### Which shapes change

A two-dimensional shape is changed only to a two-dimensional master, and a
one-dimensional one only to a one-dimensional master. A connector holds all four of `BeginX`, `BeginY`, `EndX` and `EndY`, by
inheritance.

* **A shape that cannot be changed is skipped and listed with its reason in `skipped`, and the others are changed.** A mixed selection
  changes the shapes that fit, as picking a master does.
* Skipped are a guide, a picture, and a member that stands for a shape of its group's master (`MasterShape`): change the whole shape
  or ungroup it first.
* So is a group that holds shapes of the person's own, as a master would replace them: change the members or ungroup it first. The
  items of a data graphic are no such shapes.
* So is a shape that shows items of a data graphic the drawing does not hold, as they could not be drawn again: take the graphic off
  first.
* So are a shape with its `LockReplace` on, a shape of the other dimension, a shape whose nesting would pass 90 levels with the
  master's members, and a shape with more than 1,024 data rows.
* **A selection with nothing to change is refused in words**, with the first reason.
* A shape that is an instance of the master already is `unchanged`.

`DocLockReplace` greys the command out and refuses it, and `PageLockReplace` refuses it for the page.

* A master whose own `LockReplace` is on cannot be changed to, and the rule holds for the master the shape has too ("as old or `new` shape").
* A shape's own `LockReplace` skips the shape.
* The page's lock alone is enough: a shape whose lock is 0 is refused too.

### The shape's `ID`

**The result is a shape with an `ID` of its own: the next one free on the page**, and the old `ID` is gone. The next free
`ID` is above every `ID` on the page and every one the session has given there, so an old `ID` is never given again.

* Several shapes changed at once take their `ID`s **in the order `ids` lists them**: the order of the selection.
* The window sends its selection in the order the person made it: a click, and then each Shift+click or Ctrl+click. A selection made
  at once goes in its own order.
* Each keeps its old shape's place in the drawing order. The answer's `unchanged` and `skipped` follow the same order.
* A group master's members take the `ID`s after their shape's.
* A shape skipped or unchanged keeps its `ID`.
* The answer's `renumbered` names each `ID` given beside the old one, and the window selects the result.
* One undo gives back the old shapes, with their `ID`s and everything below.
* The Org Chart family switch is no Home, Change Shape, and keeps the `ID`s.

**What reached the old shape by its `ID` reaches the result, in the same edit.** This was seen in the reference
application for glue, formulas, ties, comments, and the shape's own text, fill and data.

* The page's `Connect` rows follow: as the shape glued to, and as the connector for a changed connector.
* Every formula of the page that names the shape by `Sheet.<id>!` follows, found in one walk of the page. That covers the glue of
  connector ends (at a point, to the whole shape or along a line) and their triggers.
* It covers the `Relationships` ties of the containers, lists and callouts the shape was in or held, on both sides, each call in its
  order. It covers fields, data graphics and the members of its group.
* A formula of the page that names its own page by `Pages[...]` follows too.
* An end at a point goes to the point gives. An end glued to the whole of the shape stays glued to the whole of the
  result, a drawn shape of no master too.
* The anchors of its comments follow.
* The two rows that make a pair of off-page references follow.
* The rows of a schedule that name the shape by its number follow. They name the timeline that a mark or a milestone stands on, and the
  shape that a synchronized milestone or an expanded timeline follows. A part of a Gantt chart names its frame so. So what stands on a
  timeline goes along with the result.
* **The links of the drawing that go to the shape go to the result**, those of other pages too (in
  [clipboard.md](clipboard.md)). A link by the old `ID`, or by a name that does not reach the result, is written
  `<page>/Sheet.<ID>`, as a rename of the shape writes it. A link by a name that the result keeps stays as it is, and so does a
  formula of a person's own. `orgchart.change_family` keeps the `ID`s, and writes a link by a position's old name so.
* The issues that Check Diagram found on the shape are on the result. One that was ignored stays ignored.

**A formula of the page that named the shape by name names it by the result's name**: `Rectangle!Width` becomes `Ellipse!Width`. That
holds where the name reached it.

* A name is looked for among the peers of the shape whose formula it is, by `NameU` or else `Name`, and the first peer of that name
  wins.
* A `<name>.<id>!` reference reaches the peer whose whole name is `<name>.<id>`, whatever its `ID`, as a second instance of a master
  is named. Else it reaches the peer of that name and `ID`.
* **A qualifier is read as the calculation reads it.** The names of all its segments, joined by points, are the name, so
  `'Big disc.v2'!`, `Big disc.v2!` and `A.B!` are told alike.
* The name before the last point, and the digits after it, are the name and the `ID`. `Big disc.v2.7!` is the shape named "Big
  disc.v2" of `ID` 7, and a name that keeps its quotes has the `ID` inside them: `'Big-disc.v2.12'!`.
* **An instance with no name of its own** is read by its master's stem and its `ID` (`Disc.7!`), when no shape is read by the whole
  name or by the name and `ID`. It **is named by `Sheet.<ID>!`** with the `ID` it takes, as the change may give it another master,
  and so another stem. A picture a group replaces is named the same way.
* A name written `Pages[<this page>]!<old name>!` follows too, looked for among the shapes of the page's top level.
* A `<name>.<id>!` reference that read the shape by its name and `ID` takes the `ID` given where the name stays. One that read it by
  its whole name keeps reading it while the name stays. Either names the result's name where the shape took one.
* **A name is written as it reads back**: bare where it is a word, or a word, a point and digits. The whole name is read first, so
  `Step.3!` reads the shape named so, whatever its `ID`. Else the name is written in single quotes.
* It is written as `Sheet.<ID>!` where what would be written reads another shape: another shape holds that name, or that name and
  the `ID` as its whole name, or the name is `ThePage`, `TheDoc`, `Styles` or `Sheet.<number>`.
* A `<name>.<id>!` reference that read another shape by that shape's whole name is not changed.

Formulas that are read before the change:

* **A formula of the shape's data, and one a `ReplaceCopyCells` list carries, is read before the change, and written after the `ID`s
  are given: it names them too**, by `ID` and by name.
* **A formula of another page that named the shape through `Pages[...]`, by `Sheet.<id>` or by name, is made the constant of the
  value it had.** No reference and no error is left.
* The page is named as the calculation finds it, by `NameU` or `Name`, and a number by `NameU`. That is the same as for a cell that
  names a shape that went. One with no value of its own keeps its formula.
* A reference by name, text in a string or a quoted name, and a `Sheet.<id>` of another page are kept.
* Not read, as no rule says what becomes of them: a formula of the document's sheet, a style or a master that names the shape
  through `Pages[...]`, and a ShapeSheet window open on the old shape (it shows nothing).
* An Undo selects the old shapes again, by the `ID`s they had ([app.md](app.md#undo-step-names)).

### What the shape keeps

The shape keeps its place in the drawing order: in front of the shapes that were below the old one, and behind
those that were above it.

* It keeps its layers, and its `Name` when the person gave it one. An automatic name, `Process` or `Process.5`, becomes `Decision`,
  or `Decision.<ID>` on a page where another shape holds `Decision`.
* It keeps its text and the text sections, its hyperlinks, actions and user cells, and **every cell it holds of its own**.
* **Its words go along**, with the format of their letters and paragraphs. They land where typing on the changed shape would put
  them: on the last member of a group with `IsTextEditTarget` FALSE, else on the shape itself (of [text](text.md)).
  - They are the old shape's own when it shows any. Else they are those of the member that typing went to.
  - So the words of a Rectangle that becomes a Task stand on the member. They come back to the shape when it becomes a Rectangle.
  - The words of the other members are not carried. `ReplaceLockText` on the master picked bars them.
  - A field of the words goes on naming its cell. A field of the width or of a Shape Data row names the shape while the words stand
    on a member, and the shape itself once they come back.
  - A field of a cell that the changed shape has not keeps the words it showed, as plain text.
* A cell with `F="Inh"` is no cell of its own. So what the old master supplied does not follow the shape, and the master picked
  gives its own in its place.
* **Its data graphic stays.** The items are drawn again on the changed shape, after the members of the master, each at its item's
  place with an `ID` of its own. An item moved by hand goes back to its place, as the frame is another. The
  colour Color by Value gives is no format of the shape's own, so it goes by the value and not.
* A locked `Data Graphic` layer does not stop the change. An item on another locked layer, or locked against deletion, refuses it.
* A connector keeps its items with their `ID`s and places.
* The `Geometry` and `Connection` sections of a two-dimensional shape are the master's: its outline and its connection points.
* A connector keeps its own route. A shape with no master gets one.

**An item of a classifier list that is changed keeps its place in the list**: the list's `DEPENDSON(2, ...)` names the
`ID` given where it named the old one. **It takes its master's size.**

* None of the old item's `Width` or `Height`, its own or its old master's, is written.
* **The list is laid out again in the same step**: the items below move, and the list grows or shrinks and keeps its top edge.
* A Separator changed to a Member in a UML Class is a 6.35 mm item, and the Class is 5.35 mm taller.

### Size, pin and angle

**The size comes from the masters, and the pin stays.** An item of a classifier list is.

* Each of `Width` and `Height` is judged alone. It is **the master's picked when the old shape's equals its old master's**, and **the
  old shape's otherwise**, written as a cell of the shape's own.
* Equal is within 1E-6 inch, as the values read. A drop writes both as cells of the shape's own, so whether a cell is local is no
  test.
* A Rectangle at its master's 40 × 30 mm becomes an Ellipse of the Ellipse master's 60 × 40 mm, and one set to 50 × 20 mm stays
  50 × 20 mm.
* A shape with one side at its master's and the other not was not measured: each side is judged alone by DiaCraft's own rule.
* A shape with no master keeps its size.
* A shape that a drop on a scaled page made larger is not at its master's size, and keeps it. One at its master's size takes the
  master's picked as the master holds it, not scaled: the trial instance follows no scale.
* **`PinX` and `PinY` stay as they were**, and `LocPinX` and `LocPinY` are the master's. A Triangle stands with its pin where the
  Rectangle's was.
* A group master's instance holds its local pin as a number at the middle of its box. It follows the size the shape keeps, whether
  or not the old shape held a local pin of its own.
* **`Angle` stays, and so do the flips.** A Rectangle at its master's size turned 30° becomes a 60 × 40 mm Ellipse at the same pin,
  turned 30°.
* Each is written as a cell of the shape's own, when the old master supplied it and the master picked would give another value.

The frame in other cases:

* The Org Chart family switch (which keeps the `ID`s), and a member of a group, keep the frame as it was.
* The old `Width` and `Height` are written where the master would give another. The middle of the box is put back where it was when
  the master's pin is elsewhere in the box, and a pin that is a formula is left as it is.
* A connector keeps its `BeginX`, `BeginY`, `EndX` and `EndY`. It gets the formulas that put its frame between them, for each of
  `PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY` and `Angle` it inherited, so that they do not depend on the master.
* **A figure drawn along a line is made as a drop of it is.** That is a one-dimensional shape with a thickness or members of
  its own, before or after the change. The shape takes the `Type`, members, `Geometry`, `Connection` points and `Height` of an
  instance of the master. It keeps its ends and the formulas of its frame. A connector's `ObjType`, `GlueType` and route are
  taken off when the master has none.
* **A line has no inside, so nobody chose its No Fill.** Where the shape drew no closed outline, its `FillPattern` 0 goes too,
  and the figure has its master's fill: a connector made a block arrow is filled as the arrow from the stencil is. A fill a
  person gave stays, and so does the No Fill of a shape that drew a closed outline, such as a road's band.
* The members of a group master's instance name the shape by its `ID`, so they scale with the size the shape takes.
* **A size the master picked keeps as a formula under its lock is the master's, and not the old shape's.** A built-in group of
  compartments is as tall as its text, `LockHeight` over a `Height` formula: the shape keeps its width, and the group is as tall
  as its compartments.

### Data, format and text

What a swap does to data is left open by the specifications. The shape data rows the shape had, local or
inherited, are given to it as rows of its own, **cell by cell, and only where the master picked would not give the same**.

* A row the master has and the shape lacks is the master's.
* With `ReplaceLockShapeData` on the master picked, a row it has too is the master's, and the shape's own values for it are not
  kept.
* The row `BpmnElementType` of a BPMN master is the master's too: it says which type of element the figure is. So a task changed to
  a gateway is a gateway to every command, and in a BPMN file.
  A pool holds its categories (`User.msvShapeCategories`) itself and keeps them, so it keeps the row and stays a
  pool.


* With `ReplaceLockFormat` on the master picked, the shape's own line, fill and text cells, its gradients and its style links are not
  kept: the master's formatting beats them.
* With `ReplaceLockText`, and a text of its own on the master picked, the shape's own text is not kept.
* `ReplaceCopyCells` is read.

**A changed shape has the look of the master picked, and the theme with it.** It holds no style link that a tool or
a theme gave it, and no cell that it held for its old master.

* **What a person gave it stays**: its own fill, line and text cells, its Quick Style, and a style given to a shape of a stencil. A
  rectangle filled with red is a red ellipse, and its line is the theme's still.
* **A shape that had no master**, such as a box the tools draw, has none of its three style links any more. They would go before what
  the master picked says. So a style that it was given goes too.
* The weight of the line is the master's, unless a person set one.
* **A shape that followed the theme follows it still**, itself or in a shape inside it. The shape of the master picked follows the
  `Theme` style as for a shape dropped on the page, whatever `Apply Theme to New Shapes` says. It is one
  undo step with the change.
* A shape that followed no theme gets none, and so does every shape of a page with no theme.

**The cells the master's `ReplaceCopyCells` names are carried over.**

* The cell is read on the master's one shape: an instance's own copy of it, and a group master's, change nothing.
* It holds a `DEPENDSON` call whose arguments each name a cell: `DEPENDSON(User.Rank,LineColor)`. `No Formula`, and a formula with no
  such call, name nothing.
* **Each cell named is carried from the old shape to the result, whatever section it is in, as a value or as a formula.** A formula
  that names other cells goes as it is. A cell the old shape holds only from its master or a style goes as the constant it has, as
  shape data does.
* This is done **after the merge and the shape data, so the list beats the three `ReplaceLock` cells**. A red line of the old shape
  stays under `ReplaceLockFormat`, and a value of `Prop.Cost` under `ReplaceLockShapeData`.
* **Where the master gives the result no such cell, only the value is copied**, with no formula, and the row is made. A `User.Rank`
  of `Width*3.4187` is the old value alone.
* An argument that is no cell reference (a number, a string, a function), a reference to a cell of another shape, and one to a cell
  the old shape lacks are skipped. No row is made for it, and the swap goes on.
* **At most 256 references are read**, in the order the call lists them: the 257th is not.
* A cell of `Geometry` or `Connection` is carried only into a row the master has.
* A list is located with the evaluator's own reading of a reference, within 100,000 steps for each shape. The writes are one undo
  step with the rest of the change.

### Glue

A connector end glued to a connection point of a two-dimensional shape is glued to **the master's point nearest
the place the old point had**. The place is a share of the shape's box, read in the shape's own frame, on its frame after the change.

* A Rectangle's point at the middle of its right side goes to a Triangle's bottom right corner. It does not go to the point with the
  old number, or to the point nearest the other end.
* The lower number wins a tie.
* The recalculation moves the end, and its glue formulas name the `ID` given. An end that goes to another point is said in the
  answer's `glue` (`glued: "point"` and `point`).
* An end whose point has gone, because the changed shape has no point at all, and an end glued to a member that is gone are glued to
  **the whole of the shape** (`glued: "whole"`). An end is let go where it is (`glued: "free"`) only when
  the shape takes no glue, as a Raised Bed does.
* An end glued to the whole of the shape stays.
* More than 4,096 such ends refuse the change.

### How it is made

* An instance of the master is dropped as `shape.drop` drops it, so that the members of a group master, the pin and the name come
  out as a drop's.
* **It follows no drawing scale**: the shape it stands for is on the page, and the trial instance
  is not a drop of a master on it.
* The instance is taken off the page again, and its `master`, members and `Type` are put on the old shape, which stays where it is in
  its list. A plain connector needs no instance.
* At most 10,000 shapes, and at most 50,000 members made in all.
* The merged sheet is bounded by the limits of a sheet before it is copied, and its sections are found by a set, one look for each.
* The recalculation is one commit for the cells the change wrote, and one for any pin it put back. Then the connectors are glued
  again, and routed once.
* A page at its cap of shapes refuses, in words, a change that needs an instance.
* The shapes named are found in one walk of the page, and each instance at the end of the page's list, where the drop put it. The
  next free `ID` of each drop is asked of the session's index of the page.
* A shape on a locked layer is refused, in words that name the layer, as every command that changes the drawing refuses one it
  names.

**Files.** The change is cells, the shape's `master` and its members. So it is saved and read back in `.diacraft`, in VSDX (the model
writer, and the splice into the file the drawing came from) and in `.odg` (the outline as the format draws it). An `.odg` has no
masters, so the shape's master is not named in it.

**Not built.** The gallery lists the masters of every open stencil that fit, and not "related shapes": the specification gives no rule
for what is related. A group master's members are the master's, so what was edited in the old members is gone. `ReplaceCopyCells`
is read only on a master of one shape: a group master names nothing, as it says nothing of the locks.

## The menu of a shape

### Action tags

A row of the Action Tag section of a shape, or of a page's own sheet, is a small button which opens a menu.
A shape's button stands beside the shape. A page's button stands on the page, at its `X` and `Y`.

* **The menu.** A `shape.actions` answer's `items` are the rows with no `TagName`. A tag's rows are those whose `TagName` is its own,
  and two tags of one name show the same rows. A row whose `TagName` no tag has is on no menu.
* **All rows.** `all: true` puts every row in `items`. That is the shape's menu, or the menu of empty paper, while the window hides
  action tags.
* **The tags.** Each is `{row, tag_name, description, x, y, x_justify, y_justify, display_mode, disabled, shows, items}`. A tag with a
  blank name has no rows. `shows` is false for a disabled tag, a shape on a hidden or locked layer and a page tag of `display_mode` 1. At most 32 tags of a shape or a
  page are read.
* **Running.** `shape.run_action` runs a row of a tag as any other row.
* **The button** is 20 points square at every zoom, and stays upright. `X` and `Y` give a point of the shape, carried through its turn, flips,
  groups and page scale. On a page they give a point from the page's lower left corner, at the page's drawing scale. A page tag with no
  finite point, or one more than a page's width or height beyond the paper, has no button. `XJustify` 0 puts the button wholly left of the point, 1 across its middle, 2 wholly right of it. `YJustify` 0
  puts it wholly above the point, 1 across its middle, 2 wholly below it.
* **When it shows.** `DisplayMode` 0 while the pointer is over the shape or the button, 1 while the shape is selected, 2 always. A page's
  tag of mode 0 shows while the pointer is over the paper or the button. One of mode 1 never shows, as a page cannot be selected, and
  Alt+Shift+F10 passes over it. A disabled tag never shows.
* **Where none shows.** No button shows on a shape a click cannot pick, in Presentation Mode, in print, export or a picture. None shows
  with a tool other than the Pointer Tool. The window of a group shows none of the page's. A background page's tags show on its own page
  only.
* **The press.** A selection handle takes a press before a button, and a button before a shape. A shape's button takes it before a page's.
  A page's button that would lie on another one moves aside, so that each can be pressed. The hand shows over a button.
* **The key.** Alt+Shift+F10 opens the menu of the shape that has the focus or is selected. With neither, it opens a tag of the page.
  With several tags it takes the next one each time.
* **The tip** of a button is the tag's `Description`. Assistive technology knows the button by it, or as an action tag, with the name of
  its shape or page.
* **The setting.** Show Action Tags on shapes (File, Options, Advanced; `window.showActionTags`) is on at first and kept with the person's
  settings.

### The items

`shape.actions` lists the rows of a shape's `Actions` section, its own and its master's, as a menu shows them.
At most 256 rows are read, and no formula is worked out to list them. Where the specifications are silent, the rules are DiaCraft's
own. Rows with a `TagName` are on the menus of action tags ([Action tags](#action-tags)).

* **The order.** The rows go by `SortKey`, compared as text in any letter case, so `10` comes before `2`. An empty key comes first,
  and equal keys keep row order. Items whose text starts with `%` come last on the menu, or in their submenu.
* **The submenus.** In that order, a row with `FlyoutChild` stands in the submenu of the nearest row above it that has none
  (`children`). One with no such row above it stays on the menu.
* There is one level of submenus. Invisible rows and rows with no text are left out after that, each with its submenu.
* **The marks of a text**, which the label lacks: `%` first puts the item at the bottom. `_` first, or after the `%`, puts a
  separator above it, as `BeginGroup` does.
* `&` before a letter or a digit makes that character the access key (`access_key`, with its place in `access_at`). `&&` shows one
  `&`, and an `&` before anything else shows as it is.
* **An item with a submenu** opens it and runs nothing itself, also when its row holds a formula. A `Disabled` or `ReadOnly` one does
  not open, and nothing in its submenu can be chosen.

Which items run, where no built-in master declares an effect:

* a formula that calls `SETF`;
* a formula that calls `HYPERLINK` or `GOTOPAGE`;
* the one call `OPENGROUPWIN()` on a group, which opens the [window of the group](window.md#the-window-of-a-group) and answers `group_window`;
* the one call `DOCMD(n)` with a whole number DiaCraft has a command for, as if the command had been chosen from the ribbon:
  * **Those that change the drawing.** 1045 to 1048 are the order of the shapes, as `shape.order`. 1057 and 1058 are the flips, as
    `shape.flip`. 2270 adds a lane before a lane, or a phase before a phase, as `swimlane.insert` and `swimlane.insert_phase`. On
    any other shape the item is greyed: no command of DiaCraft adds an item to another list.
  * **Those that open something**, each answering the word of what it opens:

    | Id | Word | What the window opens |
    |---|---|---|
    | 1009 | `document_properties` | the Info page of the File view |
    | 1032 | `field` | the Field dialog |
    | 1065 | `format_line` | the Format Shape pane with its Line section |
    | 1067 | `format_text` | the Text dialog on its Font tab |
    | 1076 | `page_setup` | the Page Setup dialog on its Page Size tab, for the page of the shape |
    | 1227 | `text_tool` | the Text Tool |
    | 1312 | `shape_data` | the Shape Data window |
    | 1496 | `page_width` | the view at the width of the page |
    | 1585, 1619 | `hyperlinks` | the Hyperlinks dialog |

Which do not, each refused in words that name the kind of call and quote nothing of the file:

* a formula with a call of an add-on or a macro anywhere in it, also in a branch that would not be reached;
* one that calls another function that acts and that DiaCraft does not run from a menu, such as `HELP`, `PLAYSOUND`, `OPENFILE` or
  `OPENTEXTWIN`;
* another `DOCMD`, and a formula that sets nothing;
* a `Disabled` or `ReadOnly` row, and a row with no formula.

**The answers.** A flip, a change of order and an added lane or phase are one undo step each, with that command's own name. An item that
opens something changes nothing and answers `opens` with its word. The window then opens it, with the shape still selected, and a
program is only told. The shape's own state is not asked when the menu is built, but for 2270: a command that refuses refuses in its
own words.

**In the window**, the items of the shape under a right click come above its usual rows, with a divider. The items whose text starts
with `%` come below all the usual rows. The letter of an access key is underlined. Pressing it chooses the first item of the open
menu, or of the open submenu, that has it.

### A page's own rows

The `Actions` rows of a page's sheet are the page's menu. `shape.actions` and `shape.run_action` take `page` with no
`id` for them, and `page` is then needed, so that a forgotten `id` does not run a row of a page.

* A right click on an empty part of the page shows these rows above the page's usual ones.
* A row with a `TagName` is on the menus of the page's tags of that name ([Action tags](#action-tags)). While action tags are off it
  is on the menu of empty paper.
* A formula there reads the page's cells, and its `SETF` calls write as they do for a shape.
* A command number that works on a shape is greyed, and says so: the order and flip numbers, 1032, 1065, 1067, 1585, 1619 and 2270.
* A built-in master declares nothing for a page's rows.

### An item that sets cells

Only `shape.run_action` runs a formula that sets cells. Opening, pasting, dropping, saving and recalculating do not,
and neither does listing the menu. It reaches nothing outside the drawing.

* **The run.** The formula is worked out once, on the sheet that holds the row. For an instance that is its own cells, also when the
  master gives the row. `IF` works out only the branch it takes.
* **Each `SETF` writes when it is reached.** The cells that read the written one are worked out before the next call reads any. What
  was read before a write stays as it was read, such as the condition of an `IF` whose branch then writes the cell it asked for.
* So `SETF(GETREF(Width),Width*2)+SETF(GETREF(Height),Width)` gives `Height` the width that the first call wrote. A cell that two calls name holds what the
  later one wrote, and the later one read what the earlier one wrote.
* **What is written.** The rules of [a `SETF` write](sheet.md) hold: the text becomes the cell's own formula, a number in its unit.
  Neither `GUARD` nor the `Lock` cells of Protection stop it.
* The cell may be the shape's, another shape's, the page's, a style's or the document's. A cell the sheet can hold and does not is
  written, and a row or a section that is not there is not made.
* **What follows a write.** The cells that read the written one are worked out, the `SETF` calls of ordinary cells among them write, and
  glued connectors are routed, as after `sheet.set_cells`. A `DOCMD` in the same formula waits until all the writes are made.
* **The step.** All of it is one undo step, **Shape Action**. An item that changes no cell makes none. A run that passes its budget of
  work is taken back whole, and the item is refused.
* **What fails.** A call in error, and a write to another shape on a locked layer, change nothing and are counted in `notes`. The
  other calls are made. When nothing can be done, the item is refused in the same words.
* An item of a shape on a locked layer is refused, as every command on it is.
* **The caps.** One choice makes at most 64 writes (a cell written twice counts twice), and the writes it sets off are held to the caps of [a `SETF` write](sheet.md). The calls past
  them are counted in `setf_dropped`. Writes and commands together are at most 64.

### An item that follows a link or goes to a page

An item whose formula calls `HYPERLINK` or `GOTOPAGE` runs as an item that sets cells does, with its writes first,
in order, and the call taken after them. A formula that holds no `SETF` changes nothing and makes no undo step.

* **Where it goes** is answered under `follow`, as `hyperlink.follow` answers for a link: `page`, `id`, `link` (the row's name),
  `new_window`, `extra_info`, `kind` and `target_page`, `target_shape` or `url`. The window goes there as a click on a link does, so
  a click that a program sends opens no address. A command opens nothing.
* **The rules of a link apply**: web, FTP and mail addresses and
  the links of this drawing, and no file, path or other scheme. A refused address is said in the words of a link. It refuses an
  item that did nothing else, and is a note in `notes` beside one that wrote cells or called a command.
* `HYPERLINK` with an empty address and a sub-address is a link of this drawing. With neither, it does nothing.
* **`GOTOPAGE` goes to the first page with that name.** A name that no page has is said in words and goes nowhere: a page name is
  never made into a web address.
* One choice follows one link or goes to one page: the last that the formula reaches. The earlier ones are counted in `notes`.

### The effects of a built-in master

A built-in master may declare what a row of its menu does, in the metadata its family writes
([stencil families](stencils.md#stencil-families)).

* An effect restores the default size, chooses one value of a group, turns a value on or off, steps a whole number, opens a window
  dialog, or runs a handler of the program's own.
* Each stencil family declares its own.
* **Which shape.** The declaration is for an instance of that master: the shape's own `Master`, matched by the drawing master's
  `BaseID`, else its `UniqueID`. The `BaseID` an earlier release wrote counts too. A member of a
  group master's instance has none.
* **Which row.** The effect runs while the row holds no `Action` formula (or 0), or the exact formula the declaration gives, white
  space and one leading `=` apart.
* Any other formula is the file's, and says whether it runs. No formula is worked out to run an effect. A `Disabled`,
  `ReadOnly` or invisible row is refused as any other.
* **What it writes.** The `Value` cells of the shape's own `User` and `Property` rows that the declaration names, with constants of
  the declaration.
* Some items of BPMN Shapes write more than one row, in the same step. A row the shape lacks is passed over.
  - A Trigger/Result item of an event writes every row that holds the trigger.
  - An Event Type item keeps a trigger that the chosen type allows, one its Trigger/Result menu shows. Else the trigger rows take
    None, `notes` says `This type of event has no Timer trigger. The trigger is now None.` with the trigger's name, and the event
    keeps the trigger. A later type that allows it gives it back to an event that has none.
  - On a Task, **Call** chosen again writes Default. A sub-process keeps Call.
  - Activity Type > Task sets a boundary of Event or Transaction back to Default and clears `BpmnIsATransaction`, but for a row
    a `GUARD` holds.
* A missing cell refuses the effect, and `GUARD` is honoured. A shape on a locked layer, or a group with a member on one, is refused.
* All writes of one effect are one undo step, and an effect that changes nothing records none.
* **Choices and toggles.** The `Checked` cells that hold a constant follow, and a formula there stays. A choice whose row has no
  `Checked` cell shows ticked while the cell holds its value. Every row of BPMN Shapes that says a kind of activity, event,
  gateway, flow or lane has a formula of its Shape Data there, so another program that reads the file shows the same tick. The
  Text Annotation's Orientation and Resize with Text have one of its `User` rows.
* **Steps.** The number stays whole, between the lower end and the upper end of the declaration, at most 1,024, and wraps where the
  declaration says so.
* **Handlers.** A handler of the program's edits a copy of the drawing, in one undo step, all or nothing.

**Set to Default Size** reads `User.DefaultWidth.Value` and `User.DefaultHeight.Value`.

* A number typed as a literal is a size on paper, and is multiplied by the shape's `DropOnPageScale`.
* A formula is taken as it works out, which is how the catalogue's own defaults follow the drop scale.
* It refuses a size that is not more than 0 or is past 1,000,000 inches, a connector, and a size lock the change would break.
  The size locks are `LockWidth`, `LockHeight`, and `LockAspect` when the proportions differ. A size that `GUARD` holds stays.
* It resizes about the pin, and fits the page, the containers and the guide holds, as a resize does.
* DiaCraft has no rule that shows or greys the row when the size changes: when the reference application does so is not known.

**The direct command.** `shape.restore_default_size` asks for the same effect of a shape whose master declares it. A stored `Disabled`
or `ReadOnly` cell, or a formula of the file's own in that row, refuses it. A hidden row does not.

Some shapes have an effect by the part they are, whatever master they have, and also with none. The other
rules of a declared effect hold for these rows: a formula of the file's own keeps the row.

* **A lane of a BPMN pool** is a lane of a structure with the Shape Data row
  `BpmnMultiInstance`. Its row `Row_1`, **Multi-Instance**, turns that value over, and the lane's mark follows.
* **The frame of a BPMN pool** is the frame of a structure with the Shape Data row `BPMNMainPool`. Its row `Row_1`, **BPMN
  Attributes...**, writes nothing and opens the card that asks for Shape Data (`ask_shape_data`). The card asks for ElementType,
  Categories, Documentation, ProcessRef, ParticipantRef and MainPool.
* The lanes and the frame of a cross-functional flowchart have neither item.
* **A BPMN flow with no built-in master** is a one-dimensional shape with the category `Connecting Object` and a kind of flow in the
  Shape Data row `BpmnConnectingObjectType`. Its rows choose the kind, the condition and the direction, as those of the Sequence Flow
  master do. The flows that the Connector tool and AutoConnect draw are such shapes.
  A kind that BPMN does not allow where the flow is, is refused in words,
  for a flow of either sort.
* **A plant of a garden plan** is a shape whose `User.DiaCraftPart` row says so. Its row `RepeatPlants` opens the card that
  repeats the plant.

## The stencil list and drops

`stencil.list` and `shape.drop` are the commands of the Shapes window. The stencils themselves, their files, their catalogue and the
scale of their masters are on [the stencil page](stencils.md).

### What the list holds

`stencil.list {page?}` answers `{stencils, available}`.

* `page` is a page whose units size a master that has a US and a metric size. Left out, it is the drawing's first page that is not
  a background, and US with no drawing.
* Each stencil is `{id, name, builtin, category, category_path, also_paths?, masters}`. Each master is `{id, name, width, height,
  connection_points, one_d, ends, part, autoconnect, observed?, member_of?}`, with the sizes in inches.
* A master of a stencil the scale table holds is listed at the size a drop makes, in drawing units of its own scale ([The scale of a
  built-in master](stencils.md#the-scale-of-a-built-in-master)).
* A built-in stencil names its `category` and its `category_path`. `also_paths` holds the paths
  of the other folders it stands in.
* `observed` is a source's sizes that make no variant, and `member_of` the stencil a drop must name for a master whose membership
  there differs ([Stencil families](stencils.md#stencil-families)).
* `one_d` is on a connector or a one-dimensional figure. It has `ends: {begin, end, pattern}`, the
  line-end numbers and the line pattern its cells resolve to.
* `part: true` is on a master whose drop is put in a structure. `autoconnect: false` is on one that is no connector, and that the
  AutoConnect strip never offers.
* A built-in master with a US and a metric size, such as the Basic Flowchart's Decision, also says `units` (the size listed) and
  `variants` (both sizes) ([The catalogue of a master](stencils.md#the-catalogue-of-a-master)).
* A master that is a group a rule builds, such as the Planting Key, has `built`.

`stencils` lists the built-in stencils that are open, in the order the Shapes window lists them. They are Basic Shapes (`basic`), Basic
Flowchart (`flowchart`), Decorative Shapes (`decorative`), Arrow Shapes (`arrows`), Gane-Sarson (`gane-sarson`), the
Cross-Functional Flowchart Shapes (`cross-functional`) and the Organization Chart Shapes (`orgchart`).

* All seven are open, in that order, until a template changes the subset, or `stencil.open {id}` adds one.
* Then come the stencils opened from a file (`file-1`, ...), whose masters also say `hidden` and `icon` ([Stencil
  files](stencils.md#stencil-files)).
* `available` lists the shipped built-in stencils that are not open, each as `{id, name, builtin, category, category_path,
  also_paths?, masters_total}`. `masters_total` counts the masters a person sees.
* A stencil with no masters is in neither list.

### What a drop takes and answers

`shape.drop {master, stencil?, page, x, y, snap?, into_group?, attach?}` puts an instance of the master with its centre at `x`, `y`.

* `master` is an id such as `right_triangle` or `predefined_process`, or the name, in any case, from any built-in stencil. For a
  stencil opened from a file it is its `ID` or its name.
* `stencil` is `basic`, `flowchart`, `decorative`, `arrows`, `gane-sarson`, `cross-functional`, `orgchart`, or an opened file's id
  such as `file-1`. Left out, the built-in stencils are searched.
* `into_group` is the group the shape was let go over.
* `attach` is `{to, edge, along?}`. The shape is attached to the side `edge` of the shape `to` as `container.attach_edge` attaches it,
  in the same undo step. A drop that cannot attach is refused and drops nothing. A master that
  places what it makes by a rule attaches nothing, and `notes` says so.
* The fields of the shape show their values at once, in the drop's own undo step.

A dropped UML Node, Artifact, Deployment Spec or Component (either stencil) takes the page's next number of its kind into its
`User.Label`, and so do its pasted and duplicated copies. The page's sheet holds the count in `User.NodeCount`, `User.ArtiCount`,
`User.DeploymentSpecCount` or `User.CompCount`, a page with none starts at 1, and the raise is part of the same undo step. Instances take no number.

A master that the drop brings in takes a free name: where a master of the drawing holds its name, a point and
a number follow it ([stencils.md](stencils.md)). So two masters of one name never come from a drop, and the US and metric
masters of one built-in shape are `Rectangle` and `Rectangle.1`.

It answers `{id, master, name, page, width, height}`. `width` and `height` are the size on paper, in inches, that the shape has
once the drop is done. A figure drawn along a line answers its length and its thickness, and a connector the length between its
ends. A side that is zero on the shape answers the size the master gives it. Some drops answer more:

* A position of the Organization Chart Shapes dropped inside another position also answers `reports_to` and `connector`,
  and a `notes` entry when it was left unlinked.
* A position master of the ten org chart families, dropped as the master of its kind in the page's chart family, also answers
  `family`.
* For a stencil opened from a file it also answers `stencil`, `master_added`, `copied: {styles, colours, faces}` and `notes`.
* The masters that a formula names by `USE()` come with the shape, and `brought_with: [{id, name}]`
  lists those that were added.
* Those `notes` name the patterns that differ from the drawing's own or could not come, and references to parts of the stencil's
  file that the master keeps beside its shapes. Those are left out, as the drawing does not have those parts.
* A master dropped beyond the range of eight of the page's drawing scale also answers `drop_on_page_scale`: the factor written as the
  shape's `DropOnPageScale`.
* A ratio of scales that could not be used gives a `notes` entry that says the master was dropped at its own size ([Dropping a master
  on a page of another drawing scale](stencils.md#dropping-a-master-on-a-page-of-another-drawing-scale)).
* A master that is a group a rule builds, such as the Planting Key, answers `master: null` and `built` in their place.
* A BPMN event that `attach` puts on a task or a collapsed sub-process answers `attached_to`.
* A part of Drain, Waste and Vent Fittings that joined another answers `fitted`.
* A part that was cut into a pipe answers `split: {cut, added}`, the ids of the two pipes, as a valve on a pipeline does.

A text row of a master's Shape Data that its source gives as the number 0 starts empty, not as `0.0000` or `0`; a number, currency,
date or list row keeps what the source gives.

### Drain parts that join

Our rule. **A pipe or a fitting of Drain, Waste and Vent Fittings joins a free end of another, in the one undo step of its
drop or its move.** An end is free when no part is joined to it and it looks along the page. A part dropped from the Document
Stencil or from a stencil file joins and is cut in the same way, as the rules read the part's own cells.

* **On an end.** `shape.drop` with `x`, `y` within 0.15 inches on paper of a free end puts the part there. It joins an inlet by its
  outlet and an outlet by its inlet, and the side is up on which its other inlets look up the page.
* **Beside an end.** A part dropped or moved so that an end of its own comes within 0.08 inches of a free one joins by that end and
  keeps its side. The nearest pair is taken. A move of more than 64 parts joins none.
* **It takes the size** of the other end in the row of its own: `Size`, `Branch` or `Small`. On a drop it takes `Material` and `Service`
  too, but a part for vents stays one. A part without that size keeps its own, and `notes` says "Vent Tee has no 6 in size. It joined
  at 2 in: put a Reducer between the two."
* **It follows.** Its `Angle`, `PinX` and `PinY` are formulas of the other part's cells, and `User.JoinEnd` is the number of its own end,
  from 1.
* **A pipe is glued** by its end instead, as `connector.reconnect` glues it, and stretches between two fittings. A fitting that joins a
  pipe's end stands there with plain numbers and the pipe holds on. A pipe takes the size where its other end is free or of that size.
  `connector.reconnect` gives a pipe its size in the same way.
* **It lets go** when it is moved or turned by itself, and when the part that holds it is deleted or grouped. It also lets go when a
  change of view turns the joined end to the reader, and in a copy made without that part. The three cells become numbers and
  `User.JoinEnd` 0. A flip, Swap Sides and any other view write the joins of a part again. Parts moved, turned or copied together
  stay joined.
* **No loops, no locked parts.** A part joins none that hangs on it, nor one at the end of a chain of more than 256. A part with
  `LockMoveX`, `LockMoveY` or `LockRotate`, or on a locked layer, is not joined; others may join it.

`shape.drop` answers `fitted: {end, to, to_end, size, swapped}`: the end of the part, the `id` of the other and its end, both counted
from 0, the text of the size, and whether the part's sides are swapped. `shape.move` answers `fitted` as a list of the same, each with
the part's `id`. A part that joined splits no connector. One edit looks at the first 20,000 shapes of its page.

Our rule (for drain pipes). **A sanitary, double sanitary, vent or test tee, a wye, a double wye, the
combination or a coupling dropped on a pipe is cut into it,** in the drop's one undo step. The pointer is within half the pipe's
width of its axis, or 0.08 inches on paper if that is more, and on no free end.

* The part takes the pipe's size, material and service, as by a join of its run. Its sides are swapped so that its branches look up.
* The middle of its run goes to the pointer's place on the axis. Its outlet looks to the lower end of the pipe on the page, or to the
  pipe's end when both are at one height.
* The pipe stops at the near face. A copy of it, with its data, runs from the far face to where the pipe ended, glued there as it
  was. Parts that held by formulas on that end hold the copy.
* `shape.drop` answers `split: {cut, added}` and no `fitted`.
* **It cannot** when half of the part's run does not fit between the pointer's place and each end of the pipe, when the part lacks
  the pipe's size, or when an end or the layer of the pipe is locked. Nothing is cut and the part stays where it was dropped. `notes`
  says "The pipe is too short for this Wye. It was not cut.", "Vent Tee has no 6 in size. The pipe was not cut." or "The pipe is
  locked. It was not cut."

Our rule. **The menu of a part** runs by `shape.run_action`, each item one undo step:

* `JoinNearest` (Join to Nearest End), on a part that is not joined, joins it as a drop on the nearest free end within 2 inches on
  paper of any end of its own. A pipe glues the nearest of its free ends. `notes` says the size the part lacks. It is refused with
  "No free end is near this part.", or with "This part already holds the other one." when only parts that hang on it are near.
* `NextEnd` (Join by Next End), on a joined part, holds it at the same place by its next own end that is free, in the order of the
  ends. With none it is refused with "No other end of this part is free."
* `LetGo` (Let Go), on a joined part, writes its place and turn as numbers and lets it stay.

A part with a locked place or turn, or on a locked layer, is refused by the two joins with "This part is locked and was not joined."

**Sizes that do not match.** A change of a size changes no other part. When it leaves two joined ends unlike, `notes` of
`shapedata.set` and of `shape.run_action` says "This 4 in end is joined to a 3 in end."

**Files.** `.diacraft` and VSDX keep the joins. An `.odg` keeps places and sizes as numbers: the next change of a size or a view sizes
the part by its data again, and a move to the end joins it again.

### Doors, windows and wall fixtures

The doors, windows, openings and wall fixtures of the Building Plan stencils sit in a wall. Any command
that changes the pin of one puts it in the wall under it, in the same undo step.

* **What counts as a wall.** The straight walls do, and so does each straight side of a room: Room, "L" Room and "T" Room of the
  two wall stencils, and the three rooms of Indoor. The inner sides of an "L" and a "T" count too. A side is as thick as the room
  draws it.
* **Which wall takes the shape.** Its pin is within the wall's length and within one thickness of its band. A side of a room takes
  it from 1.75 thicknesses inside the room and from 3 outside.
* Of several walls the one whose middle is nearest takes it, and of several as near the one of the lower `ID`.
* **While a master is dragged** from the Shapes window, its preview stands as the drop will: turned to the wall under the pointer
  and, for a door, a window or an opening, as thick as it. Off every wall it is as large as the master is.
* **What is written.** `PinX`, `PinY` and `Angle` are formulas of the wall's ends, or of the room's `Geometry`, pin, turn and
  flips. The `Height` of a door, a window or an opening is a formula of the thickness. A fixture has its back to
  the side it was let go on, inside the room or outside.
* **How a room turns an opening.** As its wall, and the walls of a room run clockwise from the upper one. In a room that is not
  turned that is 0 degrees on the upper wall, -90 on the right, 180 on the lower and 90 on the left.
* The lower and the right wall also turn both flips over, so a door looks the same on two facing walls. It opens into the room
  from the lower and the right wall, and out of it from the other two.
* **What the menu reverses stays.** Reverse Left/Right and Reverse In/Out Opening, and a flip of the door, are kept from side to
  side. `FlipX` and `FlipY` read the `User` cells of the menu, or their opposite where the wall turns the door over.
* **The opening.** The wall or the room leaves out its lines across the opening and closes its band at the two edges. On a wall
  that two rooms share, both are open. The room then holds a `Geometry` section of its own, which goes with its last opening.
* **Resizing a room** keeps each shape as far from the outside corner its wall begins at. The lower wall begins at its right end, the
  right wall at its upper end, the upper wall at its left end and the left wall at its lower end.
* A wall that begins at the inner corner of an "L" or a "T" keeps what it holds as far from its other end.
* In a room too small for that distance the shape stands at the end of the side. A shape let go over a corner is put beside it.
* **A Reposition Wall handle** of an "L" or a "T" moves the wall it stands at, across itself, and what sits in the wall goes along.
  The wall stops where the one beside it would be shorter than it is thick.
* **With the wall or the room** a shape moves, turns, flips and is copied. Delete the room and the shape stays where it is, held by
  nothing.
* A room's band does not join a wall's. A room whose corners were moved out of square takes no door.
* **Auto Size** gives a space the inside of the room round it, as it does between walls.

### Stencil categories

More Shapes "opens a menu of stencil categories similar to the template categories". `stencil.list` names the
`category` of each built-in stencil, open or in `available`, in the words of the template categories:

* Basic Shapes, Decorative Shapes and the Embellishments are `General`;
* Basic Flowchart, Arrow Shapes (also under Business > Business Process), the Cross-Functional Flowchart Shapes and BPMN Shapes are
  `Flowchart`;
* the Organization Chart Shapes are `Business`;
* Network and Peripherals and Computers and Monitors are `Network`;
* Gane-Sarson, the UML stencils, C4, Crow's Foot and Chen's are `Software and Database`.

A stencil opened from a file has none.

### The folders of More Shapes

The folders of More Shapes are written once, by stable ids, and each stencil's registration names the folder it
stands in. A stencil may stand in more folders.

* `stencil.list` answers `category_path`, the folders from the category down to that one, as `[{id, name}]`. It holds at most four,
  with `last: true` on a category listed after the others. `category` stays the name of the first.
* The ids are `business`, and in Business `business-process`, `brainstorming`, `charts-graphs`, `drill-down-diagram` and
  `org-chart`.
* They go on with `flowchart`, `general`, `engineering`, and in Engineering `electrical-engineering`, `mechanical-engineering` and
  `process-engineering`.
* Then come `icons`, `infographics`, `maps-floor-plans`, and in Maps and Floor Plans `building-plan` and `map`.
* Then come `network`, `schedule`, `software-database`, and in Software and Database `database`, `software`, `web-diagram` and
  `wireframe`.
* The last in the menu is `drawing-aids` (**Drawing Aids**, DiaCraft's own name for the reference application's extras category).
* **A folder is listed only when a stencil under it is.** A stencil that is not shipped, or holds no master that can be seen, is in
  no `available` and makes no folder. A stencil file is in none.

**The window** draws the tree it makes of the stencils it holds.

* The categories are in alphabetical order, the ones marked last after the others. In each folder come the folders in alphabetical
  order, and then the stencils, the open ones first, with a check mark.
* A folder opens a submenu, to four deep, and a stencil is listed once in each of its folders.
* A folder and a row are told apart by their ids: a change of their names keeps the menu that is open, and the row with the
  keyboard.
* Choosing a stencil that is open closes it. Choosing one that is not runs `stencil.open {id}` and then `window.stencil`, so nothing
  is opened twice. The menu stays open.
* So a drawing made from a template, which opens only the stencils its kind needs, can open the rest.
* A list that names no folder (a list the app was given) is plain, and one that names a `category` only has that one folder.

### Masters in the drawing

**Masters.** `shape.drop` copies the master into the document's masters if the document does not hold it, by the master match rule.
A built-in stencil's master is known by its `BaseID` while nobody changed the drawing's copy. After a
change of that copy, the next drop brings the stencil's master in beside it. For a master of an opened stencil, see
[Stencil files](stencils.md#stencil-files).

* Every master of the built-in stencils has a fixed GUID, numbered from 1 in stencil order, with a series for each
  library. These are the masters' `BaseID`s, and the `UniqueID` is a GUID of its own.
* `{D1AC0001-…}` is Basic Shapes, `{D1AC0002-…}` Basic Flowchart, and `{D1AC0004-…}` to `{D1AC0006-…}` Decorative Shapes, Arrow
  Shapes and Gane-Sarson.
* `{D1AC0007-…}` is the Cross-Functional Flowchart Shapes, and `{D1AC0008-…}` the Organization Chart Shapes.
* `{D1AC0003-…}` is the text 0.2.3 gave a master copied into a drawing when its own `UniqueID` was taken there.
* The drop then adds an instance that holds only `PinX` and `PinY`, and the rest is inherited.
* A master dropped beyond the range of eight of the page's drawing scale also gets `Width`, `Height` and `DropOnPageScale` on the
  instance ([dropping a master on a page of another drawing scale](stencils.md#dropping-a-master-on-a-page-of-another-drawing-scale)).
* A resize makes the instance hold `Width` and `Height`, and `Inh` cells with the results that differ from the master's.
* Masters stay in the document whether or not an instance is left.

## Drawing properties

`document.properties` reads the summary fields and the first 256 custom properties a person gave the drawing. Each has an index, and
`custom_total` counts them all. Index and count are of the person's properties only.

A program writes five names into a file for itself: `BuildNumberCreated`, `BuildNumberEdited`, `IsMetric`, `RecalcDocument` and
`TimeEdited`. They are not listed, and `document.set_properties` refuses a property of one of those names, in any letter case. The
help topic [Open a recent drawing](../../help/topics/files/reopen-drawings.md) says which types of file keep them.

* File > Info shows the summary fields from it, and edits each in place. Its Custom Properties button opens a draft of the custom
  list.
* `document.set_properties` takes changed summary text and a custom operation list.
* A row that is there is named by its original index, and a row to add has none. `remove: true` with an original index deletes a
  row.
* Types are `text`, `number`, `date` and `yes_no`. Dates use ISO text, and yes/no takes `true` or `false` as text.
* The dialog offers Add property while fewer than 256 properties would stand after OK, so taking one away lets another be added. It
  holds 512 rows at most, the rows taken away among them.
* One `custom` list takes 512 operations at most: 256 removals and 256 additions are one step.
* Each accepted edit is one undo step. An opaque property that the command cannot safely edit stays unchanged.
* Save writes them into the drawing's file: the properties parts of a VSDX file, `meta.xml` of an `.odg`, and `office:meta` of a flat
  `.fodg` (in [File commands](file.md)).

## Names and the Drawing Explorer

`shape.rename {id, name, page?}` gives a shape a `Name` and `NameU`, both marked as given by a person. Its `ID` and text stay. The
step is **Special Properties**. `style.rename {id, name}` renames a style sheet a person made, in one step named **Rename Style**.

* A name is trimmed, and holds 1 to 255 characters, with no control character.
* A shape takes no name another shape of its level holds, in any letter case, nor `Sheet.<number>` with a number that is not its
  `ID`.
* A built-in style keeps its name. A style takes no name another style holds.
* **A formula or link that read a shape by its name reads it by `Sheet.<ID>`**, so no value changes. That includes `Pages[..]!<name>!`
  and a link's sub-address.
* A formula that read a shape by its master's stem and `ID` (`Disc.7!`), or another shape by a name the renamed one takes
  (`Box.2!`), is written the same way.
* A formula that reads a shape's own name (`NAME()`) is worked out again, and a field with it shows the name given.
* A formula that reads a style by its universal name keeps reading it: that `NameU` stays.
* A Replace All of many shape names walks the drawing once, not once for each name.

The Drawing Explorer's window commands are in [the control protocol](../control-protocol.md).

## ScreenTips

With one shape selected, choose Insert, Text, ScreenTip to edit the shape's tip.

* OK changes the `Comment` cell, and Cancel changes nothing.
* A tip of many lines scrolls in its box. A tip that a file holds longer than the box edits is kept when the text is confirmed
  unchanged.
* A shape that has a tip shows it once the pointer has rested on the shape, through the window's one tip widget. Show other
  ScreenTips governs it, and the ScreenTip style does not.
* The tip is of the top-most shape drawn under the pointer, a shape on a locked layer too: its tip is read, not changed. Over a
  group it is the member's own tip where the member has one, else the group's. A shape on hidden layers only shows none.
* A tip shows 12 lines at most, the last ending in an ellipsis, and a screen reader is told the whole of it. Two shapes with the
  same words have two tips.
* It is not painted into an exported image or a print.
* The cell is kept in `.diacraft`, VSDX and `.odg`. A tip given to a group that an `.odg` file holds with no name is data of that
  group, and the save into the file is refused in words until the group has a name.
* A tip whose lines a file ends with a carriage return shows them as lines. The dialog saves them with line feeds, as
  `shape.set_screen_tip` takes them.
* `shape.screen_tip` reads the effective `Comment` text, through the master and the styles, at most 4,096 bytes and cut at a
  character boundary.
* `shape.set_screen_tip` writes the text plain, at most 4,096 bytes, with no control character but a line feed and a tab. A locked
  layer or a guarded `Comment` refuses the write.

# Drawing commands

<!-- generated: commands draw -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `connector.edit_path` | Edit Connector Path |  |  | id: whole number, the connector; leg: whole number, the leg to move, counted from 0 at the begin (see connector_path); to: number, the line the leg goes to, in inches on the page. It is the height of a level leg, the place along x of an upright one; page: whole number, optional. The id of the page (default: the first page with the connector); snap: true or {zoom, scaling, view}, optional. Snap the leg's line by the document's Snap & Glue settings, as the middle of the leg moving along the one axis it can move on (the grid, the guides and the other shapes pull it). The answer then has `to`, the line it went to, and `snap` | edit |
| `connector.line_jumps` | Line Jumps | Design > Layout > Connectors |  | show: true or false, optional, the Show Line Jumps toggle, page only. On gives a page whose code is 0 the drawing's own code: the one its root style holds when that is 1 to 5, else 1. Off makes it 0; code: whole number 0 to 5, optional. Which of two crossing connectors jumps (0 none, 1 horizontal lines, 2 vertical lines, 3 last routed, 4 top of the drawing order, 5 bottom); style: whole number 0 to 9, optional. 0 and 1 arc, 2 gap, 3 square, 4 to 9 two to seven sides; dir_x: whole number 0 to 2, optional. The side of a jump on a leg of 45 degrees or less to the level (0 and 1 up, 2 down); dir_y: whole number 0 to 2, optional. The side of a jump on a steeper leg (0 and 1 the side that looks up, 2 the one that looks down, and on a nearly upright leg left and right); factor_x: number 0 to 10, optional. The size of a jump on a leg of 45 degrees or less as a multiple of the page's line to line spacing (page only); factor_y: number 0 to 10, optional. The same on a steeper leg (page only); ids: array of whole numbers, optional. The connectors whose own code, style and sides are set: they override the page's, and 0 gives the page's back. When it is left out the page's cells are set; page: whole number, optional, the id of the page (default: the first page holding all the connectors) | edit |
| `connector.path` | Connector Path |  |  | id: whole number, the connector; page: whole number, optional, the id of the page (default: the first page with the connector) | query |
| `connector.reroute` | Reroute Connector |  |  | ids: array of whole numbers, the connectors; mode: text, freely (0: whenever the application sees a need), as_needed (1), never (2) or on_crossover (3). The mode on_crossover reroutes only when a leg would pass through a shape it is glued to, and it is what a path edited by hand gives; page: whole number, optional. The id of the page (default: the first page holding all the connectors) | edit |
| `connector.reset` | Reset Connector | Design > Layout > Connectors |  | ids: array of whole numbers, the connectors to take back to the route their style gives; page: whole number, optional, the id of the page (default: the first page holding all the connectors) | edit |
| `connector.style` | Connector Style | Design > Layout > Connectors |  | style: text, right_angle, straight, curved, org_chart, flowchart, tree, network, centre_to_centre or simple (the last six write the style's code with straight legs); direction: text, optional. For an org_chart, a flowchart, a tree or a simple style it is top_to_bottom (the default), left_to_right, bottom_to_top or right_to_left, and for a simple style level_first or upright_first too. The other styles take none and refuse it; ids: array of whole numbers, optional, the connectors to give the style and route again (a path edited by hand is undone). When it is left out the style is the page's, and it reaches at once the connectors there with no style of their own (not one held by its reroute setting, a hand edit or a locked layer); page: whole number, optional, the id of the page (default: the first page holding all of them) | edit |
| `document.protect` | Protect Document | Developer > Show/Hide |  | styles: true or false, optional. No style is made, changed, renamed or deleted while it is on, and a shape may still take one; shapes: true or false, optional. A shape whose LockSelect is set cannot be selected while it is on; preview: true or false, optional. The picture the file holds is not made anew at a save while it is on, and a file with none gets none; backgrounds: true or false, optional. No background page is changed, renamed or deleted while it is on; masters: true or false, optional. No master is made, changed, renamed or deleted while it is on, and a drop still brings the master its shape uses. Give at least one. A box that is not named stays. One undo step named Protect Document | edit |
| `document.protection` | Document Protection | Developer > Show/Hide |  | none | query |
| `document.sketch` | Hand-Drawn | Design > Hand-Drawn |  | on: boolean, true draws the whole drawing as if by hand and false draws it plain again. Writes SketchEnabled on the root style and on every style that holds one, in one undo step (none when nothing changes). No shape's own SketchEnabled is written, deleted or overridden, a shape added later follows the styles, and so do the shapes of a page design. The ground of a design and the Sketch Paper stay plain. Answers {on, styles_changed, kept_own} and, when kept_own is above 0, says, the words of the status bar. Its styles_changed counts the styles written. Its kept_own counts the shapes, members of groups included and design shapes not, whose own SketchEnabled (theirs or their master shape's) says other than on; amount: whole number, optional. It runs from 0 to 25 (a number outside is held to the range). It is the curve of the sketch, written on the root style when on is true (5 where the root holds no value of its own but a file's); line: number, optional, from 0 to 100 (a number outside is held to the range). It is the percent the sketched line changes, written when on is true (20); fill: number, optional, from 0 to 100 (a number outside is held to the range), the percent the sketched fill changes, written when on is true (20); weight: number, optional, from 0 to 50 (a number outside is held to the range). It is the points added to the weight of a sketched line, written when on is true (0) | edit |
| `page.handwriting` | Handwritten Labels | Design > Hand-Drawn |  | on: boolean, true draws the words of the pages by hand, in the handwriting face DiaCraft carries, and false draws them in their own faces again. A label smaller than 10 points is drawn at 10. No cell of a shape is written, so TEXTWIDTH and TEXTHEIGHT give what they gave. Words on the ground of a page design and on the Sketch Paper keep their face, and so do letters the handwriting face does not have. The mark is the User row DiaCraftHandwriting of the page or of the document, 1 or 0. The call is one undo step, and none when nothing changes. Answers {on, scope, pages, changed_pages}, the pages asked for and those whose look the call changed; scope: text, optional, page (the default) or all. With all, the mark is on the document, every page follows it, and so does a page added later; page: whole number, optional. The id of the page (default: the first page that is not a background page). A background page has a mark of its own | edit |
| `shape.arc_eccentricity` | Set Arc Eccentricity | Home > Tools > Drawing Tools |  | id: whole number, the shape; section: whole number, the IX of its Geometry section (0 for the first); row: whole number, the IX of an EllipticalArcTo row; angle: number, degrees. The direction of the major axis (the row's C); ratio: number, more than 0 and at most 1000, the major axis over the minor (the row's D, 1 for a circle); page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.close` | Close Shape | Draw > Create |  | id: whole number, the shape whose open path is closed with a straight segment from its end vertex to its first, so that it takes the fill; page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.combine` | Combine | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to combine, one at least, all on the page or all members of one group, the first named being the first shape. One shape is made with a section for each section of each original, in front, so that where they overlapped there is a hole, with the first shape's text and formatting. The originals go; page: whole number, optional, the id of the page (default: the first page holding all the shapes); drop_pictures: true or false, optional (default false). With true a picture counts as the rectangle of its box and goes with its shape, and without it a shape that shows one is refused | edit |
| `shape.connection_edges` | Show Connection Point Edges |  |  | id: whole number, the shape (give id or ids, not both); ids: array of whole numbers, the shapes to describe, an ID named twice told once; page: whole number, optional. The id of the page (default: the first page holding all the shapes); min_gap: number, optional, paper inches. The least distance between points that a doubling keeps, from 0.01 to 2 (default 3 mm, 0.11811) | query |
| `shape.connection_points` | Double or Halve Connection Points | Home > Tools |  | id: whole number, the shape (give id or ids, not both); ids: array of whole numbers, the shapes to change in one undo step, an ID named twice counted once; action: text, double or halve. With double a point is added at the middle of every portion of the edge, from one point to the next and from each end of an open edge to the point nearest it, every old point staying. With halve the points of the newest doubling of the edge are taken away, never an original point; edge: whole number, optional, with one shape only. It is the edge as shape.connection_edges numbers it (without edge or at every edge of every shape is changed); at: object {x, y}, optional, a place on the page in inches, not with edge. The edge of the shapes named nearest it within reach is the one changed, and when none is that near every edge is; reach: number, optional, with at. It is in inches, more than 0 (default 5/72, five screen points at full size); page: whole number, optional. The id of the page (default: the first page holding all the shapes); min_gap: number, optional, paper inches. The least distance between points a doubling keeps, from 0.01 to 2 (default 3 mm, 0.11811) | edit |
| `shape.controls` | Control Handles |  |  | id: whole number, the shape (a top-level shape, a group or a member of a group: a member's handles are its own rows), its Control rows read as handles; page: whole number, optional. The id of the page (default: the first page with the shape). Answers {page, id, shown, handles: [{index, row, x, y, local_x, local_y, x_behavior, y_behavior, visible, drag_x, drag_y, can_glue, tip}]}. Its shown is false when the shape's NoCtlHandles hides them. In each handle index is the row's place from 0, row its name (Row_n for a row with none), x and y its place on the page in inches, and local_x and local_y in the shape's frame. The behaviours are as the cells hold them (null for one that is no whole number, which reads as 0). Its visible is false for a row whose X or Y Behavior is 5 to 9 or whose place is past any page. Its drag_x and drag_y are false on an axis the behaviour holds (1 or 6), and tip is the row's Prompt. At most 1024 rows are read, and a shape with more is refused in words | query |
| `shape.draw` | Draw a Shape | Home > Tools > Drawing Tools |  | page: whole number, the id of the page; tool: text, rectangle, ellipse, line, freeform, arc or pencil; points: array of [x, y] pairs, inches from the page's left and bottom edges, at most 5000 of them. The rectangle, ellipse, line and arc tools read the first and the last (the two ends of a drag: a rectangle's and an ellipse's opposite corners, a line's and an arc's ends). The pencil and the freeform tool read the whole stroke; shift: true or false, optional (default false). Shift held gives a square, a circle, or with the line and pencil tools a straight segment from the first point held to a step of 45 degrees. The arc and freeform tools do not read it; tolerance: number, optional, 0.0001 to 10 inches (default 0.03125). It is the most the pencil's stroke may tremble off its segment, or the curve of the freeform tool may stand from the stroke; smoothing: number, optional, 0 to 1 (default 0.5). It is how much the freeform stroke is smoothed before the curve is fitted; continue: whole number, optional, the id of a shape on the page whose open path goes on from its end vertex. It works with the line, arc, freeform and pencil tools. The first point is taken to be that vertex, and the shape's box grows to the path drawn on; vertex: text, optional, start or end (default end), with continue: the vertex the path goes on from. From start the added segments come before the path, and the stroke's last point becomes the path's first vertex; close: true or false, optional (default false). The last point is put on the first vertex of the path (the stroke's own with the freeform tool, the shape's with continue, the other vertex of it when vertex is start). A pencil stroke that ends where it began makes no shape. The path is closed and takes the fill; begin: object, optional, {id, point}, {id, x, y} or {guides}. It is what the first end of the drawn shape is glued to in the same undo step: id a shape on the page and point the number of its connection point from 0, or x and y a place in inches near the edge of the shape or the path of the line id, as connector.add's from. Only a drawn shape with two ends takes it (a line, an arc, a pencil or freeform stroke of one segment), so it is refused for any other and with continue. {guides} in its place, an array of one or two whole numbers, names the guide that holds the end where the line comes to it, the guide point it goes to, or the level and the upright guide that cross there. An end that cannot be glued (the shape, the point or the guide is not there, or the shape's layers allow no glue) stays where the points have it, and the result's notes say why; end: object, optional, {id, point}, {id, x, y} or {guides}. It is the same for the last end of the drawn shape | edit |
| `shape.fit_curve` | Fit Curve | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to fit, one at least, all on the page or all members of one group. Each stays the same shape, and the paths that can be made of fewer segments (lines, splines and with flag 2 arcs) within the tolerance get their rows replaced. Its box is refitted unless it keeps its size. The answer's not_fitted lists the shapes left as they were that hold something to fit (the tolerance was too tight, or the library gave up); tolerance: number of 0 or more, in the cells' own units like the distance. It is how far the fitted paths may stray from the old ones (0 asks for an exact match and changes nothing); flags: whole number, optional. It is 0 or a sum of 1 (periodic splines: a closed path is fitted as a loop), 2 (circular arcs for what is circular) and 4 (break at abrupt changes of direction); page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.fragment` | Fragment | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to break up, one at least, all on the page or all members of one group, the first named being the first shape. They make a shape for each region the shapes make together, lines among them cutting the regions, in front, with the first shape's formatting and no text. The originals are gone; page: whole number, optional, the id of the page (default: the first page holding all the shapes); drop_pictures: true or false, optional (default false). With true a picture counts as the rectangle of its box and goes with its shape, and without it a shape that shows one is refused | edit |
| `shape.intersect` | Intersect | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to intersect, one at least, all on the page or all members of one group, the first named being the first shape. One shape is made for the area all of them cover, in front, with the first shape's text and formatting, and the originals go. A call with no common area is refused; page: whole number, optional, the id of the page (default: the first page holding all the shapes); drop_pictures: true or false, optional (default false). With true a picture counts as the rectangle of its box and goes with its shape, and without it a shape that shows one is refused | edit |
| `shape.join` | Join | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to join, one at least, all on the page or all members of one group, the first named being the first shape. They make one shape, in front, with the first shape's text and formatting and one section for each chain of their paths whose ends meet. The originals are gone; page: whole number, optional, the id of the page (default: the first page holding all the shapes); drop_pictures: true or false, optional (default false). With true a picture counts as the rectangle of its box and goes with its shape, and without it a shape that shows one is refused | edit |
| `shape.move_control` | Move Control Handle |  |  | id: whole number, the shape whose handle is dragged (a top-level shape, a group or a member); row: text or whole number, the Control row. It goes by its name in any letter case (Length, Row_1) or by its place from 0 as shape.controls lists it; x: number, optional. Inches from the page's left edge to where the handle goes (with y); y: number, optional, inches from the page's bottom edge; dx: number, optional. How far the handle goes to the right in inches (with dy, in place of x and y); dy: number, optional, how far it goes up in inches; page: whole number, optional. The id of the page (default: the first page with the shape). The handle goes there held on each axis its behaviour holds (1 or 6). Each axis that moves is written so that its behaviour holds through a resize: a share of Width or Height (0), Width\*0.5 and the distance from the middle (3), Width less the distance from the edge (4), a length (2). A BOUND or SETATREF formula is kept and takes the number, and a cell GUARD protects stays. A master that has its own construction for the row answers the drag with its writes instead (law in the answer). One undo step, none when nothing moved. Answers {page, id, index, row, changed, x, y, local_x, local_y, guarded, law}: where the handle ends up, the cells a guard kept and the master whose construction answered. A hidden handle, a shape whose NoCtlHandles hides them, a row the shape does not have and a shape on a locked layer are refused in words | edit |
| `shape.offset` | Offset | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to offset, one at least, all on the page or all members of one group; distance: number above 0, at least 0.0001, in the cells' own units. These are inches on a page of the default scale, the drawing's units on a scaled one. For each path of each shape two shapes are made in front, one on each side of it (outside and inside a closed path, left and right of an open one). Each is a path a distance from it with the line format of its own original, no fill and no text, and the originals stay. A side that vanishes (an inner path of a shape narrower than the distance) is not made; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.segment_bend` | Bend Segment | Home > Tools > Drawing Tools |  | id: whole number, the shape; section: whole number, the IX of its Geometry section (0 for the first); row: whole number. It is the IX of the row that ends the segment, a LineTo, ArcTo or EllipticalArcTo row; x: number, inches from the page's left edge. It is the place the segment passes through (its control point); y: number, inches from the page's bottom edge; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `shape.subtract` | Subtract | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes, one at least, all on the page or all members of one group, the first named being the first shape, which needs a fill area. The area of every shape after the first is taken away from that of the first. A line, an open path or a connector there takes nothing away and goes. One shape is made of what is left, in front, with the first shape's text and formatting and no Shape Data. A group first counts as its lowest member. The originals are gone, and it is refused when nothing is left; page: whole number, optional, the id of the page (default: the first page holding all the shapes); drop_pictures: true or false, optional (default false). With true a picture counts as the rectangle of its box and goes with its shape, and without it a shape that shows one is refused | edit |
| `shape.trim` | Trim | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to trim, one at least, all on the page or all members of one group, the first named being the first shape. They make a shape for each stretch of each path between the places where it crosses or touches, and at the ends of the others that lie on it, nothing merged, in front, with the first shape's formatting and no text. The originals are gone; page: whole number, optional, the id of the page (default: the first page holding all the shapes); drop_pictures: true or false, optional (default false). With true a picture counts as the rectangle of its box and goes with its shape, and without it a shape that shows one is refused | edit |
| `shape.union` | Union | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes to unite, one at least, all on the page or all members of one group, the first named being the first shape. They make one shape with the outline of all of them, in front, with the first shape's text and formatting. A line or a connector among them adds nothing, and the originals are gone; page: whole number, optional. The id of the page (default: the first page holding all the shapes); drop_pictures: true or false, optional (default false). With true a picture counts as the rectangle of its box and goes with its shape, and without it a shape that shows one is refused | edit |
| `shape.update_alignment_box` | Update Alignment Box | Developer > Shape Design > Operations |  | ids: array of whole numbers, the shapes, one at least, of the page or members of groups. The width and height of each become those of the box round what it draws (for a group, round its members and its own paths), and nothing drawn moves on the page. A shape with `LockCalcWH`, a 1-D shape, a guide, a picture, a shape with no path that is no group, one whose formulas would move a point, and one in a group with `LockGroup` are left as they are. One on a locked layer is passed over, and each is listed in the answer's `skipped` with its words. When every shape named is left so, the command is refused in the words of the first; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.vertex_add` | Add Vertex | Home > Tools > Drawing Tools |  | id: whole number, the shape; x: number, inches from the page's left edge, the place on the outline where the vertex is added; y: number, inches from the page's bottom edge; section: whole number, optional. The IX of the Geometry section (default: the section whose outline is nearest the place, the last on a tie); reach: number, optional, more than 0 and at most 10 inches (default 0.05). It is how far from the outline the place may be; page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.vertex_delete` | Delete Vertex | Home > Tools > Drawing Tools |  | id: whole number, the shape; section: whole number, the IX of its Geometry section (0 for the first); row: whole number, the IX of the row whose vertex goes. The next segment then draws from the vertex before it; page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.vertex_move` | Move Vertex | Home > Tools > Drawing Tools |  | id: whole number, the shape; section: whole number, the IX of its Geometry section (0 for the first); row: whole number. It is the IX of the row whose vertex moves; point: whole number, optional. It moves a control point instead of the vertex, from 1: an inner point of a NURBSTo row, or an end of an axis of an Ellipse row (1 and 3 the first axis, 2 and 4 the second), whose other axis stays square to it; x: number, inches from the page's left edge, where the vertex or the point goes; y: number, inches from the page's bottom edge; page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.vertices` | List Vertices | Home > Tools > Drawing Tools |  | id: whole number, the shape whose points are listed; page: whole number, optional, the id of the page (default: the first page with the shape) | query |
| `style.add` | Add Style | Developer > Show/Hide |  | name: text, the name of the new style, trimmed, 1 to 255 characters with no control character, which no style holds in any case; based_on: whole number, optional, the id of the style it is based on (default 0, No Style); includes_text: true or false, optional, whether the style defines text (default true); includes_line: true or false, optional, whether it defines lines (default true); includes_fill: true or false, optional, whether it defines fill (default true); hidden: true or false, optional, whether it is left out of the lists that offer styles (default false); shape_format: object, optional, the line and fill it is given, keys as shape.format takes them but for the shapes and the pattern masters; text_format: object, optional, the letters and paragraphs it is given, keys as text.format takes them but for the shapes and ranges. One undo step named Define Styles | edit |
| `style.apply` | Apply Style | Developer > Show/Hide |  | id: whole number, optional, the id of the style to give. Give id or name; name: text, optional, the name of the style to give instead of its id, in any case; ids: array of whole numbers, the shapes that take it, a group with its members; page: whole number, optional, the id of the page (default: the first page holding all the shapes); preserve: true or false, optional, whether the shapes keep their own formatting of text, line and fill (default true). One undo step named Define Styles | edit |
| `style.delete` | Delete Style | Developer > Show/Hide |  | id: whole number, the id of the style to delete, which is no built-in one. The shapes and styles that have it take the style it was based on and keep their own formatting. One undo step named Define Styles | edit |
| `style.list` | Styles | Developer > Show/Hide |  | none | query |
| `style.set` | Change Style | Developer > Show/Hide |  | id: whole number, the id of the style to change; based_on: whole number, optional, the id of the style it is based on, which is neither itself nor one based on it; includes_text: true or false, optional, whether the style defines text; includes_line: true or false, optional, whether it defines lines; includes_fill: true or false, optional, whether it defines fill; hidden: true or false, optional, whether it is left out of the lists that offer styles; shape_format: object, optional, the line and fill it is given, keys as shape.format takes them but for the shapes and the pattern masters; text_format: object, optional, the letters and paragraphs it is given, keys as text.format takes them but for the shapes and ranges. One undo step named Define Styles | edit |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `connector.edit_path` | `{page, id, changed}`, and with `snap` also `to`, the line the leg went to in inches, and `snap` |
| `connector.line_jumps` | `{page, changed}` |
| `connector.path` | `{page, id, points, style, route_style, reroute, hand_edited, editable}`; `points` are the route's corners in paper inches, null for a curve, and `route_style` is `{style, direction, code, own}` |
| `connector.reroute` | `{page, mode, changed}`, `changed` being how many connectors changed |
| `connector.reset` | `{page, reset}` |
| `connector.style` | `{page, style, direction?, styled, default_changed}` |
| `document.protect` | `{styles, shapes, preview, backgrounds, masters, changed}`; one step, `Protect Document`, none when no box changes |
| `document.protection` | `{styles, shapes, preview, backgrounds, masters}`; no undo step |
| `document.sketch` | `{on, styles_changed, kept_own}`, and `says` when `kept_own` is above 0: the words the window shows in its status bar |
| `page.handwriting` | `{on, scope, pages, changed_pages}`: the pages asked for, and those whose look the call changed; one step, `Handwritten Labels` |
| `shape.arc_eccentricity` | `{page, id, section, row, rows, width, height, changed}`; one step, `Edit Segment` |
| `shape.close` | `{page, id, rows, closed, width, height}`; one step, `Close shape` |
| `shape.combine` | `{page, ids, deleted, changed, not_fitted, without_path}`, `changed` and `not_fitted` empty |
| `shape.connection_edges` | `{page, min_gap, units_per_inch, scale_note, shapes: [{id, refused, edges, other, points, can_double, can_halve, truncated}]}`; each edge is `{edge, kind, section, rows, steps, length, from, to, path, points, added, newest, gap, adds}` |
| `shape.connection_points` | `{page, action, changed, min_gap, scale_note, shapes: [{id, edges, skipped_edges, points_before, points_after, skipped}], reglued, renumbered}`; one step, `Double connection points` or `Halve connection points` |
| `shape.controls` | `{page, id, shown, handles: [{index, row, x, y, local_x, local_y, x_behavior, y_behavior, visible, drag_x, drag_y, can_glue, tip}]}` |
| `shape.draw` | `{page, id, tool, rows, closed, continued, width, height}`, and `begin` and `end` when given: the point that end is glued to, or null with the reason in `notes`. A container on a locked layer that was passed over is told in `notes` too |
| `shape.fit_curve` | `{page, ids, deleted, changed, not_fitted, without_path}` |
| `shape.fragment` | `{page, ids, deleted, changed, not_fitted, without_path}`, `changed` and `not_fitted` empty |
| `shape.intersect` | `{page, ids, deleted, changed, not_fitted, without_path}`, `changed` and `not_fitted` empty |
| `shape.join` | `{page, ids, deleted, changed, not_fitted, without_path}`, `changed` and `not_fitted` empty |
| `shape.move_control` | `{page, id, index, row, changed, x, y, local_x, local_y, guarded, law}`; one step, none when nothing moved |
| `shape.offset` | `{page, ids, deleted, changed, not_fitted, without_path}` |
| `shape.segment_bend` | `{page, id, section, row, rows, width, height, changed}`; one step, `Edit Segment` |
| `shape.subtract` | `{page, ids, deleted, changed, not_fitted, without_path}`, `changed` and `not_fitted` empty |
| `shape.trim` | `{page, ids, deleted, changed, not_fitted, without_path}`, `changed` and `not_fitted` empty |
| `shape.union` | `{page, ids, deleted, changed, not_fitted, without_path}`, `changed` and `not_fitted` empty |
| `shape.update_alignment_box` | `{page, ids, unchanged, skipped}`; each skipped shape is `{id, why}`; one step, `Update Alignment Box`, also when every box fits already |
| `shape.vertex_add` | `{page, id, section, rows, width, height, changed}`; one step, `Add Vertex` |
| `shape.vertex_delete` | `{page, id, section, row, rows, width, height, changed}`; one step, `Delete` |
| `shape.vertex_move` | `{page, id, section, row, rows, width, height, changed}`; one step, `Edit Segment` |
| `shape.vertices` | `{page, id, editable, reason?, cut, sections: [{section, closed, no_show, rows: [{row, kind, x, y, control?, points?, editable, reason?, ellipse?}]}]}`; no undo step |
| `style.add` | `{id, name}`; one step, `Define Styles` |
| `style.apply` | `{page, changed}`, how many shapes changed, and `locked` and `says` for shapes passed over for their locks; one step, `Define Styles` |
| `style.delete` | `{id, shapes, styles}`, how many shapes and styles took the style it was based on; one step, `Define Styles` |
| `style.list` | `{styles: [{id, name, based_on, text, line, fill, hidden, built_in}]}`; no undo step |
| `style.set` | `{id}`; one step, `Define Styles` |

The connector commands of this page route as [the connectors page](connectors.md) says, which holds the rules of styles,
hand-edited paths, reroute and line jumps. The rules of control handles are with the masters that hold them, on [the
stencils page](stencils.md).

## The drawing tools

The Rectangle, Ellipse, Line, Freeform, Arc and Pencil tools of `Home > Tools > Drawing Tools` draw through `shape.draw`.

* **`shape.draw`.** It makes a shape from the points of a drag, in paper inches on the page, the drawing scale applied at the
  edge as for `shape.drop`.
  - The Rectangle, Ellipse, Line and Arc tools read the first and the last point. The Pencil and the Freeform tool read the
    whole stroke.
  - At most 5,000 points, counted before any is read. A point that is no number or lies a million drawing units from the
    origin is refused in words. So are a stroke that is one spot, a rectangle, ellipse, line or arc under a thousandth of an
    inch, and a `tolerance` or `smoothing` out of range.
  - The shape goes on top, and its `ID` is above every `ID` the page has held. A page with a theme gives it the theme in the same undo step, and a page with Auto Size on grows to take it in.
  - One undo step: `Add Rectangle` for the Rectangle tool, `Add 1-D Shape` for a shape that comes out 1-D, `Add Segment` for a
    path that goes on, else `Draw a Shape`.
* A drawn shape has no master, as a text box. A path of one open segment of the Line, Arc, Pencil or Freeform tool
  is a 1-D shape; every other drawn shape has a box.
  - Its frame is the box round what it draws: `PinX` and `PinY` the middle, `Width` and `Height` its size, `LocPinX` and
    `LocPinY` the formulas `Width*0.5` and `Height*0.5`. `Angle`, `FlipX`, `FlipY` and `ResizeMode` are 0, and the seven cells
    of the text block hold their formulas, so it holds text and is resized, turned and flipped as any shape.
  - Its one `Geometry` section holds the tool's rows, each coordinate a share of the box: `Width*0.25`, and `Width*0`,
    `Width*1`, `Height*0` and `Height*1` written out. The constant 0 stands where the box is flat. So a resize takes the path
    with the box.
  - A path that comes back to its first vertex ends in a closing row whose `X` and `Y` are `Geometry1.X1` and `Geometry1.Y1`.
  - The Rectangle tool's rows are relative rows of plain numbers: `RelMoveTo` (0, 0), then `RelLineTo` (1, 0), (1, 1), (0, 1)
    and the closing (0, 0). The Ellipse is one `Ellipse` row.
  - `NoFill` is 1 for an open path and 0 for a closed one, and the other four flags are 0. The shape is linked to the root
    style, so a closed shape takes the style's fill and every shape its line. It holds no fill or line cell of its own.
  - No tool gives a drawn shape connection points, the Rectangle and the Ellipse as little as the others, so a connector added
    to one glues to the whole of it. A drawn shape that holds points, as
    one from a file may, keeps them. A drawn shape has no name (`NAME()` answers `Sheet.<id>`).
* A path the Line, Arc, Pencil or Freeform tool draws that is open and has one segment (a `MoveTo` and one
  `LineTo`, `EllipticalArcTo` or `NURBSTo`) is a 1-D shape. A path of two or more segments, as one that is carried on, a closed path, the
  Rectangle and the Ellipse have a box.
  - It holds `BeginX`, `BeginY`, `EndX` and `EndY` as values at the first and the last vertex. `PinX` is `(BeginX+EndX)/2`,
    `PinY` `(BeginY+EndY)/2`, `Width` `SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)`, `Angle` `ATAN2(EndY-BeginY,EndX-BeginX)` and
    `LocPinX` `Width*0.5`.
  - `Height`, a value, is the extent of the path across its chord: 0 for a line, the bow of an arc. `LocPinY` is the share of
    it at which the chord lies. `FlipX`, `FlipY` and `ResizeMode` are 0.
  - The `Geometry` section has `NoFill` 1, its coordinates `Width` and `Height` times their shares, the first vertex at
    `Width*0` and the last at `Width*1`.
  - It has no text block cells, so words sit on the middle of the line, and no `ObjType`, connection points or master.
  - It is no connector. Its ends glue as any 1-D shape's (`connector.reconnect`, an end handle's drag, and as it is drawn).
    A flip toggles its `FlipY`, as for any one-dimensional shape that is no connector and no dimension
    ([FLIP-1D-1](shapes.md)), and other connectors glue to a place on it.
  - In the window it has its two end handles and no leg handles. A connector can start on it, and an AutoConnect arrow can be
    let go on it, leaving the connector's end loose at the place.
  - Nothing routes it: glued at an end it stays straight, bowed or curved between its two ends. No line that is no
    connector is routed. `connector.style`, `connector.reset`
    and `connector.edit_path`, which name it, refuse it in words: the connector commands are for connectors only. The
    window shows no connector rows in its right-click menu and greys Design's Connectors items.
* An end drawn from or onto a connection point is glued to it. `shape.draw` takes `begin` and `end`, each `{id,
  point}`: a shape on the page and the number of one of its connection points. Each may be `{id, x, y}` too: a place on
  [the edge of a shape](connectors.md#glue-to-the-edge-of-a-shape), or on the path of a line.
  - The end is put on that point before the stroke is fitted, and glued there by point glue, the cells and `Connect` row
    `connector.reconnect` writes, in the step that draws the shape.
  - Only an added 1-D shape takes them: a call that draws a shape with a box, or goes on with `continue`, is refused. An end
    that cannot be glued stays where the points put it, and `notes` say why.
  - In the window, a press or a release on a connection point glues that end, and the point lights while the end is on it.
    With Shape geometry ticked in Snap & Glue, the edge of a shape takes the end too, and so does the path of a line or a connector.
    With Shape vertices the corners of a shape do. With Vertices ticked under Snap to, an end goes onto the
    end or a corner of another line and is free there, whichever tool draws the line. Nothing is glued with Glue off, an end
    Shift holds to a step of 45 degrees is not glued, and nor is an end inside a shape away from its connection points.
  - With Alt held every pull is off, but an end that is on a connection point is still glued. The window looks for a point
    within 5 screen points under Alt; without Alt, the pull of points reaches the strength set for them (10 points by
    default). A connector's end is glued within 10 screen points, with Alt or without.
* In an `.odg` a connector stays glued to a point of a drawn line, arc or curve, and to one of a line from a
  stencil.
  - A line is a `draw:line`. An arc, a curve or a figure along a line is the `draw:path` or the `draw:polyline` it draws.
  - Each connection point is a `draw:glue-point` of that element, row *r* of the `Connection` section with the id *r* + 4. The
    style says the rows are its own (`diacraft:glue="own"`), so a read adds no standard rows. The points a master gives count.
  - The connector's end names the point (`draw:end-shape`, `draw:end-glue-point`), so LibreOffice moves the end with the line.
    A save of an added file and a save into the file write the same, and a turn, a flip or a stretch writes the points again.
  - LibreOffice places a point of a `draw:line` on the box of its two ends on the page, and one of a path or a polyline on the
    box of its outline, both in the page's axes. The writer writes it there, whatever height the frame has and wherever its pin
    is in it. The reader reads every such element the same way.
  - **An end on a point past that box is written free** at its place, with the glue in DiaCraft's data. A member of a group,
    and a stencil's figure of several outlines, are written as the line between their ends. So the top of a level arc in a
    group is such a point.
  - So is an end on a line whose rows have a gap in their numbers, or on a drawn line whose points are the four side middles.
  - A line or an arc that is itself glued is a `draw:connector`, which keeps no point: an end on it is free in the same way.
  - An arc that another program moved or edited is the path the file says, with the points of that path. A connector stays on
    its point.
* A `MoveTo` to the lower left corner and four `LineTo` rows round and back, closed. Shift makes a square: the
  side is the longer of the two the pointer went, on the side of the press the pointer is on.
* One `Ellipse` row, closed: the centre, the end of the horizontal axis and the end of the vertical one, as
  `Width*0.5`, `Width` and `Height`. Shift makes a circle.
* A `MoveTo` and a `LineTo`, open: a 1-D shape from where the drag started to where it was let go. A path goes on
  from its end.
* A `MoveTo` and one `EllipticalArcTo`: a quarter of the ellipse whose half-axes are the two sides of the drag, its
  width and its height, level on the page. It bows to the left of the way the pointer went, so a drag from the lower left to the
  upper right arches over.
  - `A` and `B` are the point half-way round, `C` keeps the ellipse level on the page (the shape's `Angle` turned back) and `D` is
    the width of the drag over its height. So a drag from (1, 5) to (3, 6) writes `C` -0.4636 rad and `D` 2.
  - A drag of equal sides is a quarter of a circle, `D` 1: its middle stands 0.2071 of the chord, `tan(22.5 degrees) / 2`,
    from the chord.
  - A level or an upright drag, or one whose side is under a thousandth of the other, makes an arc of no height: the control
    point is on the chord, `D` is 1, and it draws straight.
  - It is a 1-D shape whose `Height` is the arc's extent across its chord.
  - `C` and `D` hold `_ELLIPSE_THETA` and `_ELLIPSE_ECC`: the axis angle and ratio and the width and height as drawn, then the
    shape's `Width` and `Height`. So a stretched arc stays the stretched image of the arc that was drawn. The calls read the
    longer axis: a drag taller than wide shows `C` a quarter turn on and `D` the height over the width.
  - With no width or no height, as a level or upright drag has, `C` and `D` are numbers. A resize writes neither cell, and the
    numbers or other formulas a file holds there stay.
  - A shape that holds an `ArcTo` row, as one from a file may, keeps it: it draws the same curve and Edit Points serves it too.
* Shift makes a square with the Rectangle, a circle with the Ellipse, and a straight segment at a step of 45
  degrees with the Line and the Pencil. The direction from the press turns to the nearest step and the length along it is kept, so
  the end is never farther than the pointer. With the Arc and the Freeform it does nothing.
* One stroke is one segment, between its first and its last point: an arc (`EllipticalArcTo`) or a
  straight line (`LineTo`), which a person then edits by its vertices. A program's `shape.draw` with the pencil gets the same.
  - It is an arc where the stroke stays on one side of its chord, stands at least 0.11 of the chord from it and follows the
    circle through its two ends and its farthest place. A tremble within `tolerance` on the other side does not count.
  - Else it is a straight line from begin to end: a slight bow, a corner, a zigzag and an S. A stroke follows the circle where
    it leaves it by no more than a quarter of the arc's height.
  - The arc stands no farther from its chord than the stroke does, within the same quarter. A stroke out and back is a straight line.
  - The arc's `A` and `B` are its middle, with `C` 0 and `D` 1: the circle that was fitted. Both cells hold the Arc's two calls,
    with 0 and 1, so a stretched arc stays the stretched circle.
  - A stroke that ends where it began, on it or within `tolerance` after going away, makes no shape and no step, and the call
    says why.
  - The tolerance is `tolerance`, one thirty-second of an inch by default; the window sends three screen points.
  - The stroke is a 1-D shape.
* The stroke is thinned, a point kept when it is half the tolerance from the last, and refitted as a chain
  of cubic Beziers by the path library.
  - The corner threshold is 60 degrees: a sharper turn stays a corner. `smoothing`, 0 to 1 and 0.5 by default, is the spread
    of a Gaussian along the stroke, a quarter of an inch at 1, applied before the refit. The tolerance is how far the curve may
    stand from the smoothed stroke.
  - The chain is one `NURBSTo` row of degree 3, whose knots are those of a composite Bezier: 0 four times, each whole number to
    `n - 1` three times, then `n`. Every weight is 1, and the control points are shares of the box.
  - The curve begins and ends on the stroke's first and last points to the last digit. At most 2,000 cubics. Two points are a
    `MoveTo` and a `LineTo`.
  - An open stroke is a 1-D shape whose chord runs from its first point to its last; a closed one has a box. In the window the
    tolerance goes by `window.freeformPrecision` and the smoothing is `window.freeformSmoothing`.
* `continue: id`, with the Line, Arc, Freeform and Pencil tools, carries on the open path of a shape from
  its end vertex, or from its first vertex with `vertex: "start"`.
  - The shape must be on the page itself, have no master, and have one `Geometry` section of a single run that ends at a vertex
    and is not closed. Any other is refused in words (`the path of shape 1 is closed`, `an instance of a master`, `is in a
    group`, `has 2 paths`). A path of more than 4,096 rows is not carried on, and a Rectangle or Ellipse is refused by name.
  - A shape that Edit Points refuses is not carried on either, but for a glued drawn line.
  - Every row is written again, so a `GUARD` or a formula of another cell in one of them refuses the stroke by name. So does a
    `GUARD` in `Width`, `Height`, `PinX` or `PinY`.
  - With `LockCalcWH` set, the box stays and the rows are written as shares of it, as an edit of points writes them.
    A box with no width or no height takes no point off it.
  - A drawn line also refuses with `LockBegin`, `LockEnd` or `LockWidth` set, as the stroke takes its ends away,
    and with a `GUARD` in a cell of its ends or its box.
  - A formula that names a row of the path follows the row to the number it takes, as `sheet.add_row` does.
  - Where the stroke could not go on, the window starts another shape.
  - The first point of the stroke is taken to be the vertex it goes on from, so the two join to the last digit. From the first
    vertex the stroke's rows are turned round and put before the path. With `close` the stroke's last point goes on the
    path's other vertex.
  - `vertex` is `start` or `end`, `end` by default, and goes with `continue` alone. Any other word, or `vertex` without
    `continue`, is refused.
  - The rows are carried exactly and the whole path is written again as the shares of its grown box, in the shape's own frame.
    So tools mix in one shape, and a turned or flipped shape goes on where the person drew. The pin moves so nothing drawn
    moves on the page.
  - One undo step per segment, `Add Segment`, so Ctrl+Z takes them away in reverse order.
  - A 1-D shape that goes on becomes a shape with a box: its ends and their glue go, the frame cells become values and the box
    keeps the line's angle. One Undo gives back the 1-D shape with its cells and glue.
* `close: true` puts the last point of the stroke on the first vertex of the path, and the path is closed with
  `NoFill` 0. The window sends it when the pointer is let go within reach of that vertex.
  - The closing row holds `Geometry<n>.X<first>` and `Geometry<n>.Y<first>`, whichever tool drew it, so an edit of the first
    row moves the closing point and the path stays closed. A path of two rows, and the Rectangle's and Ellipse's rows, hold
    numbers.
  - **`shape.close {id}`** closes an open path with a straight segment from its end vertex to its first (`Draw > Create > Close
    Shape`). A closed path and an ellipse are refused. Closing a 1-D line or arc adds a segment, so the shape gets a box.
  - A close is refused where a stroke that goes on is, and where `NoFill` holds a `GUARD`.
* **Cost.** The points are counted before any is read. A stroke is fitted in steps at most a few times its points, and a path
  carried on reads at most 4,096 rows. Refusals are in words.
* **Files.** `.diacraft`, VSDX and `.odg` keep a drawn shape as any shape of rows and cells. An `.odg` writes a drawn line as a
  `draw:line` between its ends at any angle, and an arc or Freeform curve as a `draw:path` of cubics. One glued at an end is a
  `draw:connector` of the type `line`. DiaCraft's data carries the rows, so the shape reads back as drawn. A connector glued to
  either is written with that end at its place and the glue in DiaCraft's data.

### The drawing tools in the window

* **The tools.** `Home > Tools > Drawing Tools` (and `Developer > Shape Design > Drawing Tools`) set the window's
  `tool.rectangle`, `tool.ellipse`, `tool.line`, `tool.freeform`, `tool.arc` and `tool.pencil`, on Ctrl+8, Ctrl+9, Ctrl+6,
  Ctrl+5, Ctrl+7 and Ctrl+4. A tool is a mode that stays on until the Pointer Tool (Ctrl+1) or Esc. The split button's own
  part runs the tool used last, the Rectangle at first.
* **A drag.** Released, it sends `shape.draw` with `shift`, `tolerance` and `smoothing`, and `continue` or `close` where they
  apply. The shape drawn is selected.
* **Close Shape.** `Draw > Create > Close Shape` sends `draw.closeShape`: one `shape.close` for each shape selected, in one
  `command.batch`, quiet with nothing selected.
* **Our rule.** `window.freeformPrecision {precision?}` is the window's Freeform precision, 0 to 10 and 5 at
  first, kept with your settings and shown by the slider of File, Options, Advanced. It says how far the curve of the Freeform tool
  may lie from the way of the pointer.
  - At the step *n* the tolerance is 3 × 2^((*n* − 5) × 0.4) screen points: 0.75 at 0, 3 at 5 and 12 at 10. A value between two
    steps counts as the nearest one.
  - On the page it is never less than 0.002 in and never more than 0.5 in.
  - The preview and the shape that is made go by the same number. The Pencil and the Line do not go by it.
* **`window.freeformSmoothing {smoothing? or percent?}`.** The window's Freeform smoothing, 0 to 10 and 5 at first, kept with
  your settings and shown by the slider of File, Options, Advanced. `percent` is the same setting on a scale of 0 to 100;
  giving both is refused.
* **The preview is the engine's.** While the button is down the window asks the engine what the release would make, from the
  points and settings it will send. A stroke of more than 1,500 points is painted as the pointer made it. Nothing is sent
  while the button is down, and Esc drops the stroke.
* **What a drag reads.** The Rectangle, Ellipse, Line and Arc snap the press, and the end unless Shift is held (the Arc does not
  read Shift); Alt turns the snap off. The Pencil and Freeform read every place the pointer went, at least two screen points apart, at most 4,999. The
  tolerance sent is three screen points in inches at the zoom, and for the Freeform the points.
* **Drawing aids.** While Snap and Drawing aids are on, the end of a Line or Arc drag goes onto a direction from its start: one
  of eight, in steps of 45 degrees. A Rectangle or Ellipse takes the four diagonals, so it is an exact square or circle.
  - The reach is 12 screen pixels, square to the direction, at any zoom. The nearest direction wins, so a short line finds one
    too. A dotted line runs on past the end.
  - The start snaps as always. A pulled end is on the direction, not on the grid or ruler. Shift holds as before (the Arc does
    not read it), and Alt turns the pull off.
  - A connection point, vertex, handle, crossing, shape outline, guide point or extension line holds the end, and no direction
    pulls it. An end that glues stays there. An end on the other vertex of a path it goes on closes it.
  - A guide holds one coordinate only. The end goes where the direction meets the guide, and the dotted line shows. The guide holds
    the end alone where the two run alike or meet over 24 pixels from the pointer, and so do two crossing guides.
  - An end that the Pointer tool drags later is pulled too, from the line's other end. That holds for a drawn line of one
    straight segment and for a straight connector. A routed connector, an arc, a path of several segments and a
    one-dimensional shape of a stencil take no pull.
  - It is the person's setting (`window.drawingAids`), on at first, and no part of a drawing. The window pulls the
    drag, so `shape.draw` of a program draws what it says.
* **A path goes on** when a tool that goes on is chosen and one shape is selected whose path can be carried on. A press within
  reach of its end vertex is a stroke from it. The two ends are marked: a filled mark at the end, a ring at the start.
  - A stroke let go within reach of the first vertex, or a fresh Freeform stroke that came back to its start (the Pencil makes no shape of one), is
    sent with `close`. The ring is lit and `window_state.drawing.closing` is true while it would.
  - **A press and release that did not move** draw nothing. With every drawing tool it selects the shape under it, and on empty
    paper it clears the selection. The tool stays on.
  - A click on an end or a corner of the selected path selects that vertex and keeps the shape, also where another lies over it.
  - **What the one shape selected shows.** With the Rectangle and Ellipse: the eight handles and the rotation handle, which take
    no drag. With Line, Arc and Freeform: a square at each corner and end, and no handle. With Freeform also its curves' control
    points. The Pencil's marks are those.
  - Several shapes selected show their outlines alone, with no handle and no mark.
  - **The first vertex** of an open path goes on too, and the Pencil's on a path of several segments also.
  - **An inner corner** of the selected path is moved by a drag with Line, Arc or the Pencil, one `Edit Segment` step. With Freeform
    the drag draws from it.
  - The mark of the vertex selected is not drawn, so that the vertex shows as selected.
* **Extension lines.** While a tool is on, the window shows dotted the lines of the sources the pointer came near
  ([SNAP-EXT](page.md#extension-lines)). A straight Pencil or Freeform stroke has its ends on them, and the line being drawn is
  red while a tangent holds its end. Alt, and Shift for the end, switch them off.
* **The cursor** is the crosshair for every drawing tool.

## Edit Points

The Pencil is the vertex editor. `shape.vertices` and five edits name a row by the `IX` of its section and its own `IX`, as the
ShapeSheet names `Geometry1.X3`.

* **`shape.vertices`.** Each `Geometry` section in order, `section` its `IX` (0 for `Geometry1`), with `closed` and
  `no_show`. Each row has its `IX`, `kind` and vertex on the page in inches, an `Ellipse` row's centre. Its `control` is the middle of its segment where it has one: a `LineTo`'s middle, an `ArcTo`'s point half-way along, an `EllipticalArcTo`'s `A`
  and `B`. An elliptical arc also has its `ellipse`: `centre` and the ends of its `major` and `minor` half-axes. A shape that
  cannot be edited is listed `editable: false` with the reason. At most 4,096 rows, and `cut` says there were more.
  - `points` lists a row's control points, numbered from 1. For a `NURBSTo` row they are its inner points.
  - For an `Ellipse` row they are the four ends of its two axes: ends 1 and 3 on the first axis, ends 2 and 4 on the second.
* **The edits.**
  - `shape.vertex_move` puts the row's vertex at the point; a closed path's first vertex and its closing row move together.
    With `point` it moves that control point instead.
  - A curve's inner point goes alone. Its count, degree, knots and weights stay, and its points are written as shares of the
    box fitted again.
  - An ellipse's axis turns to the place its end is put. The other axis keeps its length and stays square to it, or stays as it is
    when the two were not square. The one `Ellipse` row stays, and the centre stays where it was.
  - `shape.vertex_add` makes the point of the outline nearest the place, within `reach` (0.05 inch, at most 10), a vertex. A
    `LineTo` splits in two, and an arc into two arcs of the same kind on the same curve. Without `section` it takes the nearest
    section, the last on a tie.
  - `shape.vertex_delete` takes the row out, and the next segment draws from the vertex before. The first vertex of an open
    path makes the next one the `MoveTo`. The first vertex of a closed path, which its closing row ends on too, makes the vertex
    before it the first: the segments left keep their order and curves, and the path stays closed. A path of two vertices is
    refused (`a path needs two points`).
  - `shape.segment_bend` passes the segment that ends at the row through the place, and no place makes the segment a line
    again. A `LineTo` becomes an `EllipticalArcTo` whose control point is the place, with `C` 0 and `D` a share of
    `Width/Height` that comes to 1; at the middle of the segment it stays a line. An arc keeps its kind, `C` and `D`; on the
    chord it draws the chord. An `ArcTo` takes the bow of the place from the chord, 0 on the chord. A box with no height or no
    width has no share to give, so `D` is the number.
  - `shape.arc_eccentricity` sets the `C` and `D` of an `EllipticalArcTo` (the axis angle and the ratio, above 0 and at most
    1,000), the arc staying through both ends and its control point.
* The rows are read in the shape's own frame, so a turned or flipped shape is edited where its vertices lie on the
  page. The result is written as cells.
  - With `LockCalcWH` clear and the path's box changed, the frame is refitted as refits it, and every row of
    every section is written again as shares of the box. A relative row stays relative with its shares.
  - A closing row that holds `Geometry1.X1` and `Geometry1.Y1` keeps them.
  - A formula that names a row which takes another number is written with that number, as `sheet.add_row` does.
  - With `LockCalcWH` set, or when the box did not change, the frame stays and only the changed rows are written, as shares of
    the kept box (`Height*-0.5` may occur). A flat box that is held cannot take a point off it.
  - Cells that follow `Width` and `Height`, and connectors glued to the shape, follow the box. An arc next to a moved vertex
    keeps its shape.
  - An arc whose `D` is a share of `Width/Height` keeps that form, its share worked out again, so a later resize stretches the
    arc with the shape.
  - A drawn arc's calls are written again with the axis angle, the ratio and the box the arc then has, so the edit
    does not change the ellipse by itself. A segment drawn on writes them again too.
  - A shape of more than 4,096 rows is not edited.
  - A drawn 1-D line that an edit leaves one segment stays 1-D: its ends, `Height` and `LocPinY` are written, and `Width`,
    `Angle` and the pin follow by their formulas. One that holds a number only is written too. A `LocPinX` that holds a
    number under a formula in `PinX` keeps its share of the line.
  - An edit that would put both ends of a drawn line on one place is refused. Add Vertex gives the line a box first. A glued
    drawn line is refused as a connector is.
  - An edit that would move an end that `LockBegin`, `LockEnd` or `LockWidth` holds, or take the ends away, is refused in the
    words. An end that stays where it is, is not moved.
* **A member of a group** is listed and edited at any depth, with its points given on the page, through groups that are turned or
  mirrored too. The group itself has no points.
  - The groups round it are fitted again in the same step, as after a move of a member, and the other members stay
    where they are on the page.
  - A cell that ties the member to its group's size keeps its tie, its share worked out again: `Width`, `Height`, `PinX`, `PinY` and a row's
    cell. An edit whose tie no share can give is refused.
  - The drawing tools do not carry a member's path on.
* Refused in words, with nothing changed:
  - a shape with `LockVtxEdit`, in the lock's words and how to clear it; `shape.vertices` lists it with every row `editable:
    false` and that reason. The window says no words for it;
  - a shape on a locked layer, a guide, a connector (`connector.edit_path` serves it), a group, a picture or OLE object, a
    container or list, and a shape with no `Geometry`;
  - a member of a group that keeps its members (`LockGroup`), in the words of that lock, and a part of a data graphic;
  - a row an edit cannot keep, such as an `InfiniteLine`. A hidden section is listed hidden and takes no edit, and an `Ellipse`
    row has no vertex to move: it takes a `point`. An end put on the centre is refused.
  - The end vertex of a `NURBSTo`, spline or `PolylineTo` row moves. Only a `NURBSTo` row's inner points move too. Such a row is
    not deleted, split or bent.
  - `shape.draw` with `continue` and `shape.close` are refused on such a shape too, but for a glued drawn line.
  - A cell the edit would overwrite that holds a `GUARD`, or a formula of another cell such as `Controls.X1`, refuses the edit
    by name (`Geometry1.X3 holds GUARD ...`). A closing row's reference to its own first row is no such binding. With a refit
    every row counts; with `LockCalcWH` only the rows written.
  - `shape.vertex_add` refuses a place beyond `reach` of every outline and a place that is a vertex already.
    `shape.arc_eccentricity` takes only an elliptical arc row. `shape.segment_bend` takes a `LineTo`, `ArcTo` or
    `EllipticalArcTo` row.
* On an instance of a master the rows an edit writes become local rows, cell by cell over the master's,
  and the master is never changed. A deleted vertex of a master's row is a local row with `Del`; one the instance holds is
  taken out. An added row takes its place by `IX`, the rows after it numbered on only as far as they would meet it. The first
  row of a path stays the move. A section the edit writes takes its `NoFill` with the value it shows, so a later change of the
  master's flag does not reach it.
* With the Pencil on and exactly one shape selected, the window draws a square at each vertex and a round
  mark at the middle of each segment, turned and flipped with the shape.
  - A curve shows a round mark at each inner point, and an ellipse shows a square at each end of its two axes and no other mark.
    A drag moves that point, snapped as a vertex is, one `Edit Segment` step.
  - A connector shows a square at each end and a round mark on its middle leg. The end marks move the ends, and the middle
    one moves the leg with both ends still glued, one `Manual Edit` step. A straight or curved connector shows its ends only.
  - A selected group shows no marks. A press on it moves the group, one step as with the Pointer Tool, and a click selects
    the member pressed.
  - At most 4,096 marks show on a shape, its vertices, round marks and points together. The rows past them show none, and a row
    whose points do not fit shows its vertex alone.
  - While the marks show, the selection is its box alone: no size handles, rotation handle, pin, control or leg handles, end
    handles or AutoConnect arrows, and a press or a finger finds none. A shape with no marks, such as a group or a picture, keeps
    its handles.
  - A shape with `LockVtxEdit` shows the squares at its vertices in their usual look, with no round marks and no eccentricity
    handles. No mark takes a press: a drag from a square draws another shape, as on empty paper, and no words show. No vertex can
    be selected, so Delete, Tab, the arrows and Insert act on the drawing.
  - A vertex the engine will not edit for another reason is grey, takes no press and says why on hover. The vertex selected is
    filled.
  - A press selects a vertex and a drag moves it: one `shape.vertex_move` on the release, snapped as a shape's move, this
    shape's own other vertices included; Alt turns the snap off. A drag that comes back sends nothing, and Esc drops it.
  - A drag of a round mark bends the segment (`shape.segment_bend`). Let go on the line, the arc lies flat and keeps its mark;
    a drag that comes back to where it began sends nothing. Ctrl+press on an elliptical
    arc's round mark shows its two eccentricity handles: the major one turns the axis and the minor one stretches the ratio.
  - While a vertex, a round mark or an eccentricity handle is dragged, the outline shows where the release puts the path, and
    the box round that outline takes the place of the selection's box. With `LockCalcWH` set, or when the box of the path does
    not change, the selection's box stays. It stays too for a shape of more than 600 rows, which shows no outline. A line, and
    a shape with `NoAlignBox` 1, show no box.
  - Ctrl+click on the outline within five screen points adds a vertex. Delete takes the vertex selected out, or the shape when
    none is.
  - A press on either end vertex of an open path that is not selected draws on from it. A click there selects the vertex, and the
    next drag moves it, one `Edit Segment` step.
  - A drawn 1-D line that is not glued shows the same marks.
  - Esc clears the vertex and handles, and a second Esc leaves the tool.
  - Keys: Tab and Shift+Tab select the next and previous mark, control points and vertices in the order of the path. The arrows
    move it by the nudge step, Shift with them by one screen point. Delete and Insert leave a control point as it is and say so.
    Insert adds a vertex at the middle of the next segment; at the last vertex of an open path it changes nothing and says so.
  - Each mark is named to a screen reader "vertex n of m" or "control point n of m", with its place. `ui.inspect`'s `points`
    lists the marks (`section`, `row`, `kind`, `at`, `editable`), the vertex selected and the handles shown.
* **Files.** A vertex edit is a cell write, so every format keeps it.

## The hand-drawn switch of a drawing

`document.sketch` switches the hand-drawn look of a whole drawing on or off. It is one undo step, none when it changes nothing,
and opens no dialog. The look of one shape is `shape.sketch`, on [the format page](format.md).

In the window it is the Hand-Drawn button of the Design tab, in the group of that name after Variants. A press sends `on` true, or
`on` false while the button shows as pressed, which it does while the root style's `SketchEnabled` is not 0. Its menu sends the same
two calls as Sketch All Pages and No Sketch, marking the one that holds, and has Add Paper or Remove Paper (`format.paper`).

* It writes the styles, and no page.
  - `SketchEnabled` is written on the root style and on every style that holds the cell. A shape with no setting of its own
    follows the styles, so there is no switch for one page and nothing to do when a shape is added.
  - With `on` true the root also takes `SketchAmount`, `SketchLineChange`, `SketchFillChange` and `SketchLineWeight`. Each is the
    value the call gives, else the root's own unless it is what the reference app's files hold (5, 0.14, 0.1 and 3 pt), else
    DiaCraft's default (5, 0.2, 0.2 and 0 pt). The root's `SketchSeed` stays.
  - With `on` false only `SketchEnabled` is written; the four values are checked and not used. A number out of range is held
    to it. The cells are constants, so a theme does not change them. A style cell under `GUARD` is left and not counted.
* No shape's own `SketchEnabled`, on itself or its master's shape, is written, deleted or overridden, so
  locks make no difference. `kept_own` counts the shapes of every page, group members included and background shapes not,
  whose own setting says other than `on`. The status bar then says `N shapes keep their own sketch setting` (`1 shape keeps its
  own sketch setting`). A value a shape only caches from a style follows the style.
* Page backgrounds stay plain. Every shape a background design makes holds `SketchEnabled` 0 from the
  moment it is applied, and `document.sketch` gives 0 to a design shape that holds none. A value such a shape holds is kept.
  Borders, titles and their footers follow the switch, and the sheet of paper under a border stays plain. A design another
  program made follows the styles or its own cells like any shape.

## The handwritten labels of a page

`page.handwriting` draws the words of a page or of the whole drawing in Caveat, the handwriting face DiaCraft carries, or in their
own faces again. It is one undo step, `Handwritten Labels`, none when it changes nothing, and opens no dialog. It works in the
drawing alone: a master keeps its faces in its own window, and a stencil has no page.

* It writes a mark, and no cell of a shape, so no lock stands against it.
  - The mark is the row `User.DiaCraftHandwriting` of the page's sheet or of the document's, 1 or 0. A page's own row decides for
    it, a page without one takes the document's, and without either the page is not handwritten. Only the number 1 means yes.
  - `scope` `all` writes 1 on the document, or takes that row out, and takes the row out of every page. So a page added later, by
    any program, follows the drawing. `scope` `page` gives the page a row only when the document says otherwise.
  - A copy of a page takes its row along. A page added with the setup of another one does not. A background page has a mark of its own, and
    its words follow it under every page.
  - The row is in the file like every `User` row: `.vsdx`, `.odg` and `.diacraft` keep it.
* The words of every shape and connector of the page are handwritten: those of a group's members, of a
  border's title and of the shapes of a background design too. Words on the ground of a page design and on the Sketch Paper keep
  their face, and so do a print's header and footer and the tiles of the Shapes window.
* The face stands before the ones a letter would be drawn in, letter by letter.
  - Latin and Cyrillic letters, digits and signs are handwritten. A letter the face neither holds nor can build, such as a Greek
    one, keeps its own. A run in a symbol font keeps its signs, and a bullet its mark.
  - It is the face DiaCraft carries, also on a computer with another font of that name. A bold or a slant is made up.
  - A size above 0 and below 10 points is drawn at 10 points, for the whole run. The cells keep theirs.
* The window, PNG, PDF and print draw it, and the caret, the selection and the text's background follow
  it. A PDF holds a subset of the face, SVG and EMF hold the letters as outlines. `TEXTWIDTH`, `TEXTHEIGHT` and the shapes sized
  by them are measured in the file's own faces, so no value changes, and a label can break its lines in other places.
* **In the browser** the program carries no handwriting face. The window asks for the file once in a session. It does so for a
  page on view that is handwritten, or whose background is. It does so for a text there that names the face, or one it stands in
  for, and when a person picks it in the Font box. Until it has come each text stands in its own face. When it comes, no cell
  changes and there is no undo step. A face that cannot be had is said once on the status bar.
* In the browser, a print, an export, a copy for the system clipboard and the print preview of words drawn
  in the face ask for it and wait. Nothing is written in another face meanwhile. A card says what waits and can cancel it. When
  the face cannot be had, the card says so, with **Try Again**, **Use Stand-in Typeface** and **Cancel**.

## Shape operations

Union, Combine, Fragment, Intersect and Subtract build shapes out of the geometry of the shapes named.

* **The commands.**
  - `shape.union`: one added shape with the outline of all, a section for each boundary (each outer one and each hole), with
    the first shape's text and formatting. The originals are deleted.
  - `shape.combine`: one added shape with a section for each shown section of each original, in selection order then section
    order, so where they overlap there is a hole. Its rows are the originals' own, carried exactly.
  - `shape.fragment`: an added shape for each region the shapes make together, with the first shape's formatting and no text.
    Open paths and `NoFill` 1 paths cut the regions and leave nothing of their own. It takes one shape or more.
  - `shape.intersect`: one added shape for the area every operand covers. It is refused when no area is common to all.
  - `shape.subtract`: one added shape for the first shape's area less the areas of all the others, with the first shape's text
    and formatting. The originals are deleted. It is refused when nothing is left.
* Union, Combine, Intersect, Subtract and Join run with one shape, and so does Fragment. A plain shape
  takes its place, with no master and no Shape Data. Its words stay with the first five, and Fragment's has none.
  Subtract of one shape makes its outline, as Union does. A lock on the shape refuses it as for several.
* A group takes part with the paths of all its members, at every depth, and its own figure, each
  where it is drawn. Offset, Trim, Join, Combine and Fragment take each path by itself.
  - In Union, Intersect and Subtract the members count one by one. Union makes their outline, Intersect keeps where all of
    them overlap, and Subtract cuts the rest out of the lowest member of the first group.
  - A command that deletes its operands deletes the whole group.
  - A group first gives the words and the look of its own sheet, and its layers. Fragment and Trim give no words, and Offset's
    copies take each member's look.
  - A guide, a connector and a shape with no path go with the group. The answer's `without_path` counts them. A picture counts as its box.
  - `LockDelete` of the group refuses the command, and one of a member does not. A member on a locked layer, or a container or
    list among the members, refuses it.
* **`ids` and the answer.** `ids` lists the shapes with the first shape first: the one whose text and formatting a result takes,
  and Subtract's first shape. The shapes must share one container: all on the page, or all members of one group. The answer's
  `ids` names the shapes made, the last in front, and `deleted` the shapes deleted. Made shapes get ids above every one on the
  page and the session's high-water mark.
* **One undo step.** A command that is refused changes nothing and adds no step.
* **The path library.** The path work is the Craft apps' shared library, `craft-pathops`, at its default limits, never raised. A refusal reaches the person in words, and changes nothing.
  - `TooComplex`: "the shapes have too many path elements, or their edges cross or meet in too many places, to be worked on in
    bounded time".
  - `Degenerate`: "the shapes are too degenerate to combine".
  - `NonFinite`: "a shape's geometry holds a number that is not finite".

### What is read of an operand

* **The rows** are the shape's effective ones, its master's and its own, read as the renderer reads them, so what is worked on
  is the curve that is drawn. Arcs, ellipses, NURBS, splines and Beziers stay curves.
* **The pose.** The paths are carried through the shape's own pose into its container's coordinates. The groups round a member
  play no part, so a turned or flipped operand takes part with its real outline.
* **Sections.** A section with `NoShow` 1 is not read. A section with `NoFill` 0 gives its fill ring, which closes an open path
  by a straight edge, whatever `FillPattern` says. A section with `NoFill` 1, or whose path is open, is a
  cutting line for Fragment.
* **Refused operands.** A guide, an embedded object or ink, a picture with no `drop_pictures`, a connector, a container or list, a shape with no shown geometry
  and a shape on a locked layer are refused. But Union takes a connector, and Subtract takes one after the first shape. Fit Curve
  and Edit Points refuse a group with members too.
  - A group with no members, of its own or of its master, is the shape it draws, and takes part as one. Edit Points
    and the connection points take it too. What an operation makes of it is a plain shape.
  - **A picture** counts as the rectangle of its box, turned and flipped with it. A crop does not change the box. The seven operations that
    remove their shapes take it with `drop_pictures: true` alone, and the picture goes with the shape. Offset takes it and keeps it.
  - A shape with an outline of its own that shows a picture, such as a position of an organization chart, is worked on by its outline and
    needs `drop_pictures` too. A group that holds an embedded object or ink is refused by the seven.
  - The window asks **Remove the picture?** before the command runs, and OK sends `drop_pictures`.
  - A connector is a 1-D shape with a glued end, or one of DiaCraft's that keeps a route. A container or list is a shape with
    `User.msvStructureType` `Container` or `List`, or whose `Relationships` formula holds `DEPENDSON(1, ...)` or `DEPENDSON(2,
    ...)`.
  - A shape is on a locked layer when any layer its own `LayerMember` names has `Lock` set. A page
    of more than 4,096 layers is refused in words.
  - Intersect needs a fill area in every shape, and Subtract in the first. Union and Fragment need one shape with one. Combine,
    Union, Subtract and Fragment take lines for the rest, and plain unglued lines are accepted.
  - Union also takes a connector beside a shape with a fill area. A line, an open path or a connector
    there adds nothing and goes, and its words go with it. A lock on its deletion refuses the command.
  - Subtract asks a fill area of the first shape alone. A line, an open path or a connector after it
    takes nothing away and goes, and its words go with it. A lock on its deletion refuses the command.
    - When every other shape is such a line, the first shape is made anew, as Subtract of one shape makes it.
    - What has a fill area is taken away, an open path with `NoFill` 0 among them (below).
  - An operation that would leave nothing is refused in words. Nothing changes: the shapes stay, and
    there is no undo step. Other programs delete the shapes in these cases without a word. DiaCraft keeps them on purpose.
    - Intersect of shapes with no common area: "the shapes have no area in common".
    - Intersect with an open line: "Intersect needs a fill area in each shape, and shape N has none (only lines, or `NoFill` on
      every path)".
    - Subtract where nothing remains. With the line selected first: "Subtract needs a fill area in the first shape, and shape N
      has none (only lines, or `NoFill` on every path)". With the first shape wholly covered: "nothing of shape N is left once
      the others are taken away".
    - In the window, the two refusals for a fill area leave the menu entry quiet, and its tooltip says the words. The other two
      come from the result, so the status bar says them after the run.
* **A fill area.** A section has one when it takes the fill and its ring is thicker than 1E-5 in some direction. That is judged
  from the ring, by no sweep. A shape whose rings cover nothing under the odd-crossings rule passes the check, and the command
  is then refused by its result: "no area to unite", "no area in common", "nothing of shape N is left", "no region".
* **The locks.** A shape that would be deleted and has `LockDelete` refuses the command. `LockVtxEdit` refuses Fit Curve alone,
  and `LockFormat` refuses nothing.
* **Counted before it is done.** A command takes at most 5,000 shapes. A shape of more than 1,024 `Geometry` sections, counted
  over the shape, its master and styles, is no operand.
  - The operands together may hold at most 8,192 sections, 200,000 rows, 1 MiB of constructor text, 524,288 path elements and
    50 million multiplications of spline work. Each is charged from the sheet's own counts before any section is merged.
  - A command makes at most 10,000 shapes; Fragment says "more than 10000". A made shape holds at most 8,192 sections.
  - The library bounds what the crossings of the edges cost. A sweep may do 100,000,000 units of work, and the straight edges
    may cross 1,048,576 times, which is counted before the sweep. Past a limit the command is refused in words.
  - The engine makes one call of the library a command. Trim makes a second when it cannot place a piece on the paths that touch.

### What is written

* **The loops.** The library's contours are read as loops. Vertices closer than 1E-5 merge, vertices a straight run passes
  through are taken out, a region under 1E-8 of area is dropped, and outer boundaries run anticlockwise and holes clockwise.
  The unit of these tolerances is the cells' own: the inch on a page of the default scale, the drawing unit on a scaled page.
  Curves stay within 1E-5 of the library's exact result.
* **Sections.** A loop is one section: `MoveTo`, a `LineTo` for each straight edge, and one clamped cubic `NURBSTo` for each
  curved one, `NURBS(1,3,0,0,x1,y1,0,1,x2,y2,0,1)` with the control points as shares of the box.
  - Each coordinate is `Width*k` or `Height*k` with the share to twelve places (`Width*0.666666666667`), the constant 0 for 0
    and plain `Width` for 1.
  - A closed loop ends on the formulas its `MoveTo` starts with. All five flags are 0, and rows are numbered from `IX` 1.
* **The frame of a made shape.** Unturned and unflipped, 2-D. `Width` and `Height` are the box that holds the geometry, a curve
  counting by its true extent. `PinX` and `PinY` are its middle, `LocPinX` `Width*0.5` and `LocPinY` `Height*0.5`, and the
  text block is the whole shape. A made shape has no master, name or `UniqueID`. A piece of Trim that is straight or one
  arc is one-dimensional instead.
* **Near the origin.** The work is moved so that the middle of everything is the origin, and moved back for the pin. A small
  shape far out is as easy as one near the origin; a shape that really is that large is refused (`Degenerate`).
* **What a made shape takes from the first shape.**
  - Its three style links; every direct cell of Line Format, Fill Format (with shadow, gradient, effect, theme and Quick Style
    cells) and Text Block Format that it or its master holds; the `FillGradient` and `LineGradient` rows; and `LayerMember`.
  - Where the command gives text (Union, Combine, Intersect), the text with its runs and the `Character`, `Paragraph` and `Tabs`
    rows it names. Fragment gives no text and none of those rows.
  - The sections are shared among the shapes a command makes. What they hold, the cells the first shape holds (up to 97) and the
    frame's cells, times the shapes made, is charged before any is built, and refused past 500,000.
  - A section of more than 1,024 rows, or more than 8 sections of one name, is refused in words. A value a style supplies is not
    copied; the link is.
  - Not carried: Shape Data, User-defined cells, Hyperlinks, Actions, Action Tags, Controls, Connection Points, Scratch, Events,
    Protection, Miscellaneous, Glue Info and Shape Layout. A field becomes the text it shows, and a formula that names anything
    but a direct cell of the made shape becomes its value.
* **Fragment's regions.** One face for each region any fill covers, a face with holes as one path of several contours; a
  cutting line leaves nothing. Two faces that only touch are two: the four corners a circle leaves in its square are
  four shapes. In a Union, an Intersect or a Subtract they are a section each. The faces are ordered by the top of each
  face's box, highest first, then by its left side, leftmost first, compared to a hundred-millionth; the last is
  frontmost.
* **Combine's rows are carried, not computed.** A pose is a move, a turn and flips, never a scale, so every row is carried by
  moving its points through the pose.
  - An `ArcTo`'s bow is kept by a turn and changes sign under a flip of one axis. An elliptical arc's `C` turns and reflects with
    the points, and its `D` stays. Knots, weights and degree stay.
  - `RelMoveTo`, `RelLineTo` and `RelEllipticalArcTo` are written as `MoveTo`, `LineTo` and
    `EllipticalArcTo` with their shares as formulas. `RelCubBezTo` and `RelQuadBezTo` keep their kind with their shares worked out for the made shape's box. A `POLYLINE` or `NURBS` constructor is moved point by point.
  - A constructor that cannot be read is carried as what it draws, and an `InfiniteLine` is left out. Each section keeps its own
    `NoFill`, `NoLine`, `NoSnap` and `NoQuickDrag`, and a section with `NoShow` 1 is dropped.
* **Glue, containers and order.** The originals go by the engine's own delete: a connector glued to one keeps that end where it
  is, unglued, and is neither glued to the made shape nor deleted. A shape held to one by alignment is released, and jumps are
  settled. A made shape has no connection points.
  - A command that makes one shape puts it where the first shape was in containers and lists. Only the
    first shape's ties of kinds 4 and 5 go to the made shape, and each `Relationships` formula that holds the first shape as a
    member holds the made shape instead. Each of many made shapes joins the container it is made inside, as a dropped shape does.
  - Callouts' ties are not carried.
  - The made shapes are appended to the container's list, so they are frontmost in it.

### Shape operations in the window

* **The Operations menu.** `Developer > Shape Design > Operations` has nine rows. The Draw tab's last group, `Shape
  Operations`, has the same menu and a tenth row, Fit Curve. Both run the same commands with the same states and words.
  - Union, Combine, Fragment, Intersect, Subtract, Join and Trim run the window's `operations.union`, `operations.combine`,
    `operations.fragment`, `operations.intersect`, `operations.subtract`, `operations.join` and `operations.trim`.
  - Each names the shapes selected and the page they were selected on, sends the engine's command and selects the last
    shape it made, alone.
  - Offset and Fit Curve open their dialogs, and Update Alignment Box, the last row, runs `operations.updateAlignmentBox`.
  - A quiet row says why on hover. No row is in the canvas menu.
* **The order of `ids`** is the order the window keeps its selection in. A click selects one shape, and a Shift-click or
  Ctrl-click adds one at the end, so a click selection is in click order. A rubber band takes shapes in drawing order, back to
  front, after what Shift kept. Select All is the page's order, and `edit.select {ids}` keeps the order given.
* **The page.** A selection that is not of the page on view is refused with "the shapes selected are on another page than the
  one shown", changing nothing. Every window command that acts on the selection takes its page from the selection this way:
  these seven, `format.*`, `format.rotateText`, `arrange.*`, and `clipboard.copy`, `.cut` and `.duplicate`. The panes show
  nothing of a selection of another page.
* **Enabled.** An entry is enabled only when the engine's check says its operation can run on the selection, with one shape or
  more.
  - The check refuses a guide, connector, container, list, picture and shape with no geometry. Fit Curve refuses a group with members. The check also refuses `LockDelete` on a shape the
    command deletes, `LockVtxEdit` on a shape Fit Curve changes, and a locked layer.
  - The Operations button is enabled when any entry is. A quiet entry's tooltip is the engine's words, for example that a shape
    cannot be deleted (`LockDelete`). A command run by name while quiet is refused with them.
  - The engine is asked when the selection or the drawing changes, never for a frame. The answer is kept for the drawing's
    generation, revision, page and selection.
  - A run that the result refuses puts the engine's words in the status bar and changes nothing. Ctrl+Z brings the originals
    back with their ids and cells.

## Join and Trim

Join and Trim work on paths. They read operands, write frames and rows, and handle glue, containers, undo and counts as [Shape
operations](#shape-operations) does.

* **`shape.join`** makes one added shape, in front, with the first shape's text and formatting, holding a section for each chain
  of the paths whose ends meet. The originals are deleted.
* **`shape.trim`** makes an added shape for each stretch of each path between the places where it is cut, with the first shape's
  formatting and no text. A path is cut where it crosses or touches another or itself, and at the ends of the others that lie on
  it. The originals are deleted. Trim takes one shape: it cuts a shape where it crosses itself.
* Both refuse what the five refuse, take shapes of one container and are one undo step each. Join of one shape joins the paths
  of that shape.
* An operand is the stroke of each shown section as drawn, cut into paths, one for each `MoveTo`. A
  path is a start and segments, each a line or one cubic Bezier: a quadratic is raised to a cubic, and an arc, ellipse, spline
  or NURBS is the cubics it is drawn as. It is closed when its ends meet within 1E-5. A path that draws nothing is left out.
* **Join.** Paths are taken in the order the shapes were named, then sections, then paths.
  - A closed path is a section of its own. A chain starts with the first path not used. While some unused path has an end
    within 1E-5 of the chain's tail, the earliest such path is attached, turned round if needed; then the same at the head. A
    chain whose ends met is closed.
  - Where three or more ends meet, the earliest pair joins and the rest go to other chains. One shape comes out even when
    nothing abuts.
  - The joining vertex is written once, and a join moves what it joins by 1E-5 at most. Segments in line are not merged. A line
    stays a `LineTo`, and a curve is one `NURBSTo` cubic.
  - A joined shape is filled only when every chain is closed: each is then `NoFill` 0. When one chain
    is open, every chain is `NoFill` 1, a closed one too. The other flags are 0. Paths that cross without abutting are not cut.
  - Ends are found by a hash of cells 1E-5 wide, each entry looked at charged a step; past 40 million the command is refused.
* **Trim.** Every path of every operand, open or closed, is cut where it crosses or touches another path or itself, and at
  the ends of the others that lie on it. Each stretch between two cuts is one shape. A line stays a line, and a curve is cut
  exactly where it is met.
  - A piece of one straight segment is a line with a begin and an end, each a plain number, in the
    direction of its path. So are a line nothing cuts, the piece of a rectangle's edge and a stretch between two cuts. Its frame is a
    drawn line's: `Height` 0, `Angle` its direction, no text block. Its ends are in the coordinates of the page or
    of the group that holds it, no end is glued when it is made, and its format is the first shape's, arrowheads included. A
    piece of two segments or more, one with a curve that is no arc and a closed path keep their box.
  - A piece that is one arc is a shape with a begin and an end too, with its bow kept, as the Arc
    tool makes it. `Height` is how far the arc stands from its chord. Its row is an `EllipticalArcTo`, whose
    calls in `C` and `D` keep the arc's shape when it is stretched.
    - An arc is what an `ArcTo`, `EllipticalArcTo`, `RelEllipticalArcTo` or `Ellipse` row draws. So a piece of a circle or an
      oval takes the rule, the longer way round too.
    - Its ends are dragged and glued as a drawn arc's are. A piece that runs from one arc row into another keeps its box.
  - Nothing is merged. A stretch that two paths run along stays once for each of them, in that
    path's own direction. Two equal lines stay two lines, and two equal rectangles two closed rectangles.
  - The pieces come in the order the operands were named, and each path's pieces in path order from
    its start. The last piece is frontmost.
  - A closed path that is cut anywhere is cut at its start too, so the piece before the first cut and
    the piece after the last one are two. A path cut at its start alone is one open piece that starts and ends there.
  - **Open and closed pieces.** A path nothing cuts comes back whole, and a closed one stays closed with `NoFill` 0. Every
    other piece is open, `NoFill` 1, even where its ends meet.
  - An end of an open path within 1E-5 of a segment is moved onto the nearest point of it first, so the
    touch is found. An end within 1E-5 of another open path's end cuts nothing. Only ends move.
  - Two paths that touch and do not cross, a line on a circle for example, are each cut in the one
    place they touch, on whichever side of a curve and at any size. A closed one is cut at its start too. They touch where they come within 1E-5 of each other in one
    direction and part again on both sides, or where one of them ends or turns a corner there.
    - Beside the place the two are one, for 0.0045 to each side of a line on a circle of radius 1. A third path that crosses or
      ends there cuts both where it does, and the touch makes no cut of its own.
    - A curve that dips deeper than 1E-5 crosses in two places. Two paths that run along each other farther than a touch share a
      stretch and do not touch.
    - A side that two paths share stays with both, each with the cut of the touch.
  - Stretches shorter than 1E-5 are not made. Stacked copies of one square give a closed square for each; thousands of copies
    are refused by the library.
  - A command makes at most 10,000 shapes, and more than 10,000 paths are refused before the library is
    asked: "Trim would make more than 10000 shapes". The cap holds for the pieces of all the paths, up to twice as many as the
    stretches that no two paths share. The snapping is charged 20 million steps, the search for where a closed piece starts 50
    million and the search for the places on each path 100 million, and a refusal names them. The search for touches is charged
    60 million, a nearest point 16 of them, and drawings of straight lines only make none.

## Offset and Fit Curve

Offset and Fit Curve also work as [Shape operations](#shape-operations) does. Each is one undo step. A Fit Curve that finds
nothing to make smaller is neither refused nor an undo step; a tolerance of 0 changes nothing. Both take one shape or more.

* **The locks.** Neither deletes an operand, so `LockDelete` refuses neither. Fit Curve edits the vertices of every shape, so
  `LockVtxEdit` on one refuses it. Offset edits none.
* The arguments are in the cells' own units: inches on a page of the default scale, the units the cells hold
  on a scaled page. The window's dialog turns the page's measurement units into them.
* **`shape.offset`.** For each shown section of each shape named, up to two added shapes in front, one on each side: outside and
  inside a closed path, left and right of an open one. Each holds a path or more, with the line format of its own original,
  `FillPattern` 0 written on itself, and no text. The originals stay.
  - A copy of a path of one straight segment is a line with a begin and an end, as a straight piece
    of Trim is, in the direction of its original. A copy of a bent or curved path keeps its box.
  - Each section is worked near its own centre. A section gives one shape for its outer or left sides and one for its inner or
    right sides, so a shape of two sections gives four.
  - The copies go to the front in the order named, outer or left side first, and the last of them is selected after. Each
    joins the container it is made inside.
  - Closed paths of a section are one fill by the odd-crossings rule. The fill is grown by the distance for the outer side and
    shrunk for the inner, each corner mitred up to a limit of 4; a corner sharper than about 29 degrees is bevelled. A ring keeps
    its hole. An inner side that vanishes is not made: Offset 0.5 of a square of 2 gives both squares, Offset 1 only the outer.
  - An open path's two sides are the outline of its stroke at twice the distance, cut at its butt caps. The left side runs the
    way the path runs. A path that crosses itself, doubles back, or bends so that its sides meet is refused in words ("Offset
    cannot make the two sides of a path that ...").
  - Curved edges are within 1E-4 of the exact offset, and no vertex of a result is nearer than 1E-5 to another.
* **The distance.** A number above 0, at least 0.0001 and at most 350,000,000:
  half a section's size plus twice the distance must come to at most 700,000,000. Zero, a negative
  or a non-finite distance is refused ("Offset needs a distance above 0").
* The calls of one command share one limit of 100,000,000 units of the library's sweep work. Each
  call gets a part in proportion to its segments, at least 2^16 units, and is refused when its sweep reaches it.
  - The call gets the same part of the limit of 1,048,576 crossings. The library counts the crossings of straight segments
    before it sweeps, so a call past its part is refused at once.
  - A stroke's outline is held to 65,536 crossings, or to its part when that is less.
  - A command makes at most 10,000 shapes, and a side of more than 8,192 paths is refused before any library work. The copies'
    formatting is charged before any is built, 500,000 cells and rows in all.
* **`shape.fit_curve`.** Each shape stays the same shape with every cell. Its paths are read in its own frame, and the sections
  whose paths the fit makes of fewer rows are replaced.
  - A formula in a row of a replaced section is not kept, a `GUARD` neither.
  - Smaller is fewer rows: a section the fit cannot make smaller keeps its rows exactly, so one `Ellipse`
    row is not made into cubics. A hidden section, or one the fit leaves, keeps its flags.
  - The box is refitted to the geometry in the shape's own axes, `Angle`, flips and local pin formulas kept, and the pin moves
    so nothing moves on the page. An instance gets the master's sections marked deleted (`Del`), and the added ones are local.
  - A shape that holds `LockCalcWH`, has two ends, or keeps any section of its own, keeps its frame exactly
    and the geometry is written in it. A side of no length of that frame takes its places as plain lengths, not as shares of
    the side. Only a shape with neither width nor height is refused.
  - **`flags`** are a sum of 1 (`visSplinePeriodic`: a closed path is fitted as a loop), 2 (`visSplineDoCircles`: circular arcs
    for what is circular) and 4 (`visSplineAbrupt`: a spline breaks where the direction turns more than 30 degrees). Any other
    number is refused in words.
  - **Circles.** Before the library sees a run, the engine finds stretches a circular arc follows within the tolerance and writes
    each as one `ArcTo`. A stretch is at least five points, at most 256 segments and half a circle, bows more than the
    tolerance, and stays within 95 per cent of the tolerance. A 36-sided polygon on a circle of radius 1 fitted to 0.02 is two
    half circles.
  - Every stretch of every shape goes to the library as a subpath of one path, so its counts bound the
    command. A stretch the library dropped stays as it was.
  - `not_fitted` names each shape the fit left that holds a section of more than two rows. With a
    tolerance of 0 it is empty.
  - The points looked at for arcs are charged a step each; past 40 million the command is refused ("Fit Curve would look at more
    than 40000000 points for circles"). The shapes are changed together, the page recalculated twice in all. Shapes that cover
    more than 5E13, and a tolerance above that, are refused.
* **The dialogs.** The Developer tab's Offset row opens Offset (`operations.offsetDialog {close?}`): a Distance box in the page's
  unit, holding the last distance used, selected, and 0 the first time the program runs. Fit Curve is in the Draw tab's menu only,
  and opens `operations.fitCurveDialog {close?}`.
  - Fit Curve has a Tolerance box, a hundredth of an inch by default and a quarter of a millimetre on a metric page, and boxes
    for the flags, none ticked: Periodic splines, Circular arcs and Break at abrupt changes.
  - Nothing is sent until OK. OK reads the length as the panes read one, through the page's drawing scale, and runs
    `operations.offset {distance}` or `operations.fitCurve {tolerance, flags}`, which clear the selection on success.
  - A refusal stays in the dialog, which stays open. Cancel, Escape and `close: true` change nothing, and Enter is OK while
    nothing has the keyboard.
  - Both rows are enabled when the engine's check says the operation can run, by a scan of the row types.
  - The window state has `offsetDialog`, the text in the box or null, and `fitCurveDialog`, `{tolerance, flags}` or null.

## Update Alignment Box

`shape.update_alignment_box {ids, page?}` makes the box of each shape the box of what it draws. Nothing drawn moves on the page.
The answer lists the shapes fitted, those whose box fits already within a millionth of an inch, and those left with why. A call
that leaves every shape named is refused in the words of the first. Else it makes one undo step, `Update Alignment Box`, also
when every box fits already. Such a step holds no change: Undo and Redo of it leave the drawing as it is, and a saved drawing
stays saved.

* **A shape with paths.** The frame it gets is the box of its `Geometry` sections. A section with `NoShow` 1 is left out unless all
  have it.
  - `Width` and `Height` become the box's, and `PinX` and `PinY` move for it. `Angle`, `FlipX` and `FlipY` stay.
  - `LocPinX` and `LocPinY` keep their formulas. A number at the middle of the side stays at the middle.
  - Every point row is written again for the frame, as Edit Points writes rows.
  - A cell with a formula of its own (neither a number nor a share of `Width` or `Height`) is not written. When its point would
    move, the shape is left.
  - A connection point, control handle or text block pin held as a number moves with the frame's corner, so it stays on the
    page. A formula follows the box. A connector glued to the shape follows it and is routed again.
* **A group.** The frame it gets is the box of its members, a line counted by its two ends, and of its own paths. Members keep their
  places and their ties to the group's size, and members of a member group are not fitted. The group keeps this frame after a
  member edit.
* **Left as they are,** each with words of why: a shape with `LockCalcWH`, a 1-D shape, a guide, a picture, and a shape with no
  path that is no group. So are a shape on a locked layer, a shape in a group with `LockGroup`, and a shape whose `Width`,
  `Height` or pin holds `GUARD`.
* **`UpdateAlignBox`.** With the cell 1, `shape.move_control` fits the box when the handle is let go, in the same step. The
  handle stays where it was put. A shape the command would leave is left, with nothing said.
* **The window.** The command is the last row of both Operations menus. It needs a shape selected, keeps the selection, and says
  in the status bar what it left. A selected shape with `NoAlignBox` 1 has no line round it, and one with `NoObjHandles` 1 has
  no sizing, rotation or end handles.

## Connection points: double and halve

A key, a right-click row and a ribbon row double the connection points of one edge of a shape, or of all its edges, and halve
them again, with every connector kept glued. These commands are DiaCraft's own.

* **`shape.connection_edges`** answers, for each shape, its edges and where its points are, and what a doubling of each edge
  would make under the minimum distance. It changes nothing and is no undo step.
  - Lengths and places are paper inches on the page. `units_per_inch` is the factor to the page's drawing units, and
    `scale_note` says once that a scale cell of the page that is no usable number was read as one inch.
  - An edge's `kind` is `straight`, `curved` or `closed`. Its `section` is spelled as the ShapeSheet does (`Geometry1`). `rows`
    are the first and last `IX` that drew it and `steps` how many steps it draws.
  - `from`, `to` and `path` (at most 32 places along it at equal lengths) are `{x, y}` on the page. `points` are its connection
    points along it.
  - `added` are the points a doubling made, `[{point, generation}]`. `newest` is the newest generation, or null when all are
    originals.
  - `gap` is the smallest gap a doubling would make, and `adds` the points it would add, 0 when it has no room under `min_gap`.
  - `other` are the rows on no edge; `can_double` and `can_halve` say what a call could do; `truncated` says there are more
    edges than are listed.
  - A shape that cannot be read is told with `refused`, and the rest are still told.
  - `min_gap` is 0.01 to 2 paper inches, 3 mm by default.
* **`shape.connection_points`** doubles or halves (`action`) the edges of the shapes named. `edge` picks one edge of one shape;
  `at` picks the edge nearest a place within `reach` (5/72 inch by default), and every edge when none is that near. Without
  either it acts on every edge.
  - Its answer lists, per shape, the edges changed (`before`, `after`, `generation`), `skipped_edges` without room, the point
    counts and `skipped` words. Its `reglued` lists each connector end that went to another point (`to` null for whole-shape
    glue), and its `renumbered` counts the other formulas written again.
  - Refused in words, with nothing changed: another `action` (`set_count` is answered "set_count was dropped: double or
    halve"), and `edge` with several shapes, with `at` or past the last edge. So are a bad `at`, `reach` or `min_gap`, `reach`
    without `at`, nothing to halve, no edge with room, and no shape that can change.
* The outline is what the `Geometry` sections draw, the effective rows read one row at a time in the shape's own
  frame. A section with `NoShow` 1 gives no edge.
  - A straight step is an edge of its own: a `LineTo`, an `ArcTo` of bow 0, each piece of a `PolylineTo`.
  - The curved steps of one row are one curved edge. A closed curve is one closed edge: an `Ellipse` row, or curved rows from
    one move that end where they began and turn nowhere by more than 1 degree. A rounded rectangle has eight edges.
  - The two ends of an open run and each join are corners. An edge under a millionth of an inch is no edge. Edges are numbered
    from 0, sections in `IX` order then as drawn. An `Ellipse` row starts at its right end and runs counterclockwise.
  - `Rounding` is not applied: a point near a rounded corner stands off the drawn round, by at most 0.42 of the
    radius.
* A row of the `Connection` section is a point of an edge when it lies within a thousandth of an inch of it, and on
  an open edge farther than that from both ends. It must be an ordinary row (no formula in `D`) that takes connectors (`Type` 0
  or 2). A row near two edges is the nearer's, then the lower-numbered's. Every other row is kept on no edge.
* A doubling puts a point in the middle, by arc length, of each portion of an edge: from one point to the next,
  and from each end of an open edge to its nearest point. An open edge's N points become 2N + 1 (0, 1, 3, 7) and a closed
  edge's 2N.
  - Nothing moves. The old points keep their rows, formulas and places. A doubling writes no cell of any connector, no
    `Connect` row and no other formula.
  - An empty closed edge gets two points, its start and halfway round: 0, 2, 4, 8.
  - The points take one more than the edge's newest generation (1 when all are originals), at most 8 under the cap of 256 points
    a shape may hold.
* The smallest gap a doubling makes is half the shortest portion. An edge doubles only when that gap is at least
  the minimum, all or nothing, so the spacing stays even.
  - Lengths are measured along the edge on the printed page, by the drawing scale. A 2-metre wall at 1:100 is 20 mm on paper and
    gets 0, 1, then 3 points under 3 mm. A 1-inch edge with a middle point goes 1, 3, 7 under 3 mm, then has no room.
  - Points added by hand, from a file or from a master never move.
  - The minimum is a box on `File > Options > Advanced`, under Editing options: a length with a unit, millimetres by default, 3
    mm at first, from 0.254 mm to 50.8 mm. A value outside, or no length, keeps the dialog open with `Type a distance from 0.01 in
    to 2 in (0.254 mm to 50.8 mm).`. OK sends one `window.connectionMinGap {inches}`.
  - It is one of the person's settings (`connection_min_gap` of `[interface]` in `config.toml`, in paper inches), not in a
    drawing, so setting it is no undo step. A missing key, `nan` or `inf` gives 3 mm, and a number out of range is brought to
    the nearest end, each said in words. The default does not follow a choice of units.
  - The window sends it as `min_gap` on every call. A program that sends none gets 3 mm.
* A halving takes the points of the newest generation of each target edge, and never an original: 7, 3, 1, then
  nothing. A point from the master or a file, or one put in by hand after a doubling, is an original, and so is every point of a
  shape whose marker is lost.
  - A point moved along its edge stays added; one moved off every edge belongs to none and stays.
  - A shape with a guarded point to take is skipped ("connection point 5 of shape 3 is guarded (GUARD) and was not changed").
  - There is no count set by number.
* A shape that cannot take points is told, not refused as a call:
  - a group with members: "shape 12 is a group: select a shape inside it to change its connection points";
  - a line, connector or guide: "shape 9 is a line or a connector: connection points are put on two-dimensional shapes";
  - a shape on a locked layer, in the lock's words;
  - a shape with no outline: "shape 4 draws no outline: it has no edge to put connection points on".
  - DiaCraft's Text tool box holds a rectangle, so it has four edges and four points.
* The points of a shape are numbered 0, 1, 2 with no gap, whatever adds or deletes one: a file of the drawing
  counts a point by its place among the points the shape has. A doubling appends its rows after the last point, edge by edge and
  along each edge, and renumbers none. A halving removes the rows it takes and the rows after them move up, and so does any
  other deletion ([sheet.md](sheet.md#connection-points-of-a-shape-of-a-page)). A section keyed by name keeps its names, and an
  added row takes the first free `Row_<n>`. A drawing of an earlier DiaCraft may hold a gap: it is closed when a point is added
  to the shape or taken from it. A `.vdx` that holds one is numbered anew as it opens ([file.md](file.md#legacy-xml-drawings)).
* The marker is the `User` row `DiaCraftAddedPoints`, whose value is
  `0*(1*Connections.X5+1*Connections.X6+2*Connections.X9)`: each added point by reference, with its generation as the factor.
  Its value is 0, so it moves with its row through renumbering, copying and moving, and means nothing to another program.
  - It is read safely. A formula of any other form, or of more than 256 terms or 8 KiB, makes every point an
    original. A row two terms name is an original, whatever spelling names it, and so is a row whose term gives a generation
    outside 1 to 255. A term that names a missing row is ignored. A name is read as a reference reads it: the exact spelling
    first, another case only when none has it.
  - A doubling adds a term for each point; a halving drops the terms of the points it takes, and the row goes with its last
    term.
  - Change Shape drops the marker of a 2-D shape, a duplicate keeps it naming its own rows, and the ShapeSheet's
    row commands keep it right. A deleted row's term reads `REF()`, which voids the marker and makes every point an original.
* A point on a straight edge is worked out from the cells of the edge's two ends, each axis on its own.
  - Both ends shares of the box give a share as the masters write one (`Width*0.75`, `Width` for 1, the constant 0, nine
    places). Both plain lengths give a constant in inches.
  - Anything else gives a formula over the two ends: `Geometry1.X2+(Geometry1.X3-Geometry1.X2)*0.25`, inside `Width*(...)` for a
    relative row. A `PolylineTo` piece is read from its constructor.
  - A cell that disagrees with the edge as drawn, or a row type not read, gives the plain length of the place.
* A point on a curved or closed edge has `X` = `PNTX(POINTALONGPATH(Geometry<s>.Path,<t>,0,<seg>))`, and `Y`
  the same in `PNTY`. In it, `<seg>` is the drawn row the place falls in, from 1 with moves left out, and `<t>` the share of that
  row's length, to nine places. The value written is the calculator's own, held within 1E-6 inch of the engine's place or the
  shape is skipped. So the point stays on its curve through a resize.
* A path cell is worked out again only when its section, its shape's size or its rounding changes.
  - A section is followed by formula only when it draws at most 1,024 steps; a longer curve is refused in words, and a straight
    edge of it is still doubled.
  - The shape's follow cost, for every path-form point it will hold, is held to 2,000,000 calculation steps, with words that say
    what a resize would cost.
* `DirX` and `DirY` are constants, and an added point faces into the shape. When every point of the edge has one
  direction the added ones take it, turned round if it faces out; otherwise the unit inward normal of the edge at the place, and
  nothing on an open run. `Type` is the edge's points' when they agree, else 0. Points of `Type` 1 face out. An added row holds
  `X`, `Y`, `DirX`, `DirY` and `Type` and no other cell.
* A shape that inherits its points takes them as its own when a call changes them. A doubling or a halving
  writes every row the shape will hold with every cell, and every inherited row it will not hold is a `Del` row of its own. A
  deletion writes so only the rows that move. The master is not changed, and a later edit of it does not reach a row the shape
  holds.
* A halving brings every reference to a row along.
  - The `Connect` rows of the page, and every formula of the page's shapes, members and page sheet that names a row of the shape
    by `Connections.X<n>` or `Connections.<name>.X`, are rewritten character for character. Strings, other shapes, other pages
    and other sections are left.
  - A connector end on a row that moved up keeps its place, and only its number changes.
  - A connector end on a removed point goes to the nearest remaining point on the same edge, else the nearest point of the shape
    that takes connectors. Of two as near, it takes the one nearer the connector's other end, then the lower row.
  - With no point left the end is glued to the whole shape (`ToPart` 3, `ToCell` `PinX`) and nothing is unglued.
  - Another formula that names a removed row goes to its successor. When the shape would keep no point, the halving is refused:
    "halving would remove the last connection point of shape 5, which the formula of Sheet.9!User.Anchor names".
  - A connector on a locked layer is renumbered too, so its glue holds.
* Every list is bounded before it is made and every loop is charged.
  - Per shape: 256 connection rows, counted over the shape and its master before any is merged; 64 `Geometry` sections; 200,000
    rows in a section; 4,096 edges, past which the shape is `truncated`.
  - Per call: 1,000,000 rows of sections merged, 1,000,000 steps drawn, 50,000,000 multiplications of spline work and 1,000,000
    arc calls. A call that spends one stops: the shape that met the limit and every shape after it are refused in words.
  - The edit adds per call: 65,536 rows written, 4,096 `Connect` rows renumbered, 4,000,000 formulas and 64 MiB of formula text
    looked at, and 2,000,000 calculation steps for the path formulas' trial runs.
  - A shape of more than 4,096 edges is skipped by a call on every edge. A shape past 256 points after the doubling is skipped
    ("shape 5 would have 263 connection points, past the 256 a connector looks at: it was left as it was").
  - All is read and every budget charged before anything is written, so a refusal leaves the document as it was.
* In the window:
  - **Keys.** Ctrl+Alt+K doubles and Ctrl+Alt+Shift+K halves (Command+Option+K and Shift+Command+Option+K on a Mac), as the window
    command `window.connectionPointsDo` (`action` `double` or `halve`, `target` `pointer`, `all` or `menu`).
  - **The target.** The key's target is the edge of a selected shape nearest the pointer within five screen points, a tie to the
    earlier edge. Else, with the pointer inside a shape, off the drawing or elsewhere, it is every edge of every shape selected.
    The right-click rows' target is the edge at the click, else every edge; the ribbon's is every edge.
  - **The window asks the engine.** It reads `shape.connection_edges` for the shapes selected and keeps the answer for the
    drawing's generation, revision, page, selection and minimum distance. It reads at most 256 shapes and 16,384 edges, and picks
    the edge from each `path`. A program's `at` and `reach` pick the same edge.
  - **Enabled.** Double when the target edge has room and its shape takes the points, and for every edge when some shape selected
    can double. Halve when the target edge has a point a doubling made, and for every edge when some shape has one. A row that
    cannot run is greyed with the engine's reason as its tooltip, and a key that cannot run does nothing.
  - Past the window's caps both rows stay on, the call carries the pointer's place as `at` and `reach`, and the engine's words say
    what it did. No selection, a connector alone or a group leaves both greyed.
  - The keys stand aside while text is edited, while a menu is open, and for a press that typed a character, such as AltGr+K on
    the Czech, Hungarian and Slovak layouts.
  - **The status bar** says what changed: "Connection points doubled on 1 edge of shape 3 (1 to 3)", or "... on 4 edges of
    shape 3 (4 to 12 points in all)". Then come the words of any shape left and how many edges had no room.
  - **The rows.** The shape's right-click menu has a `Connection Points` submenu after Container and before Format Shape; a
    connector's menu has none. `Home > Tools > Connection Point` is a menu of `Double Connection Points` and `Halve Connection
    Points`. `View > Connection Points` is not turned on by a key.
* **Files.** VSDX writes a shape's `Connection` section as rows of its own, a master's rows dropped as `Del` rows, and the marker
  as a `User` row. A save in place differs only in the changed sections and renumbered cells and `Connect` rows. `.diacraft`
  holds the model and reads back equal.
  - An `.odg` shape the save writes from its rows lists every connection point as a glue point of its geometry from row 0, with
    escape directions when every row has a way out. A point whose formula is no share of the frame is written from its value,
    with its formula in DiaCraft's data. The style says the rows are its own (`diacraft:glue="own"`), and a connector glued to row
    *r* names glue point *r* + 4.
  - A shape of the file gets a `draw:glue-point` for each row past the four standard points and its geometry's points, with the
    row's number as `draw:id` and `svg:x` and `svg:y` in centimetres from the frame's centre. Elements of rows that are as they
    were stay, those a halving took or an edit changed go. A picture, an arc and a line get them too.
  - A point that is deleted moves the rows after it up by one. Their elements stay, and get the numbers that the rows then
    have as `draw:id`. So a point placed by `draw:align` keeps its corner in other programs, and a connector names its point
    by that number.
  - The same elements are written whether the file is saved in place or written from the model.
  - A turned or flipped shape has its elements in the page's axes, where LibreOffice places them, with the page's own escape
    direction: `left`, `right`, `up` or `down` along an axis, `auto` otherwise.
  - A flip, a turn and a text given to a shape of an `.odg` file are in a Save As from the model. A text given to a fontwork
    shape is refused in words. A save into the file writes them again for a flip and for a turn, when it can (in
    [File commands](file.md)).
  - A flipped shape keeps its size: a plain element written as a custom shape says `draw:auto-grow-height="false"` in its style
    when it holds text and its own style has none.
  - The marker rides in DiaCraft's data; a program that drops it leaves every point an original.
  - A whole-shape end of an `.odg` connector on a shape whose rows are its own glue points goes on the middle of a
    side of its frame, where LibreOffice puts it.

## Protect Document

`document.protect {styles?, shapes?, preview?, backgrounds?, masters?}` turns the boxes of Protect Document on or off, one undo step
**Protect Document**, and answers the five boxes and `changed`. `document.protection` reads them. In the window, the drawing's row
of Drawing Explorer opens the dialog (`window.protectDocument`). While Styles is on, `window.defineStyles` is refused and the rows
**Define Styles...** and **Delete Style** are gray.

* **Where a box is kept.** Styles, Shapes, Backgrounds and Master shapes are `ProtectStyles`, `ProtectShapes`, `ProtectBkgnds` and
  `ProtectMasters` of `DocumentSettings`. Preview is the cell `LockPreview` of the document's sheet.
* **Styles and Master shapes are judged once a command ends.** A command is compared as a whole, so a batch counts once, and only the
  parts it touched are looked at. A drawing with neither box on is not compared. Undo, Redo and opening a file are never refused.
* **Styles.** No style is made, changed, renamed or deleted, by a command or in the ShapeSheet. A shape still takes a style, and a
  drop or a paste brings the styles its shapes have. The `Theme` style stays the themes' own.
* **Backgrounds.** `page.delete` refuses a background page, and nothing else is stopped: its setup, its name and its shapes change as
  before.
* **Master shapes.** No master is made, changed or deleted, and `master.edit` is refused. A drop or a paste brings in the master its
  shape uses.
* **Shapes.** A shape whose `LockSelect` is on is not selected (in [shapes](shapes.md#selection-format-data-and-group-locks)).
* **Preview.** A save of `.diacraft` or `.odg` leaves the picture of the file as it is, and a file with none gets none.
  `file.open {as_copy}` clears the box in the copy.

A refusal names the box and says where to take it off.

## Styles

A style holds the text, line and fill formats that shapes share. `style.list` answers each with `id`, `name`, `based_on`, `text`,
`line`, `fill`, `hidden` and `built_in`.

* **`style.add`** makes a style, based on style 0 unless `based_on` says otherwise, with `includes_text`, `includes_line`,
  `includes_fill`, `hidden` and its looks. **`style.set`** changes them.
* **The number (`id`)** of a style that DiaCraft makes, or that comes with a stencil's shape or a paste, is 7 or more. 0 is No Style.
  Text Only, None, Normal and Guide have 1 to 4 and Theme has 6, each where the number is free. Another program shows the styles 1, 2
  and 3 of a VSDX file under these names, whatever the file calls them.
* **The looks** are `shape_format` (keys of `shape.format`) and `text_format` (keys of `text.format`): what formatting a shape that has
  the style would write is written to the style's sheet.
* **A style is not based on itself** or on one that is based on it.
* **`style.delete`** gives what has the style to the style it was based on, in the same family, and keeps each shape's own cells.
  Built-in styles are not deleted. A walk past 4,000,000 shapes is refused.
  * A shape of a stencil does not go back to the look that it was dropped with: on No Style it has a white fill and a black line.
* **`style.apply`** gives a style, by `id` or `name`, to shapes for each of text, line and fill that the style includes. With
  `preserve` false, their local cells of these go, the guarded ones aside. What the style leaves out keeps its style and its cells.
  `style.add`, `style.set`, `style.delete` and `style.apply` are each one undo step **Define Styles**.
* **A style given to a shape of a stencil goes before what the stencil's shape says.** The shape shows the line, the fill and the text
  of the style, and of the styles it is based on down to No Style. So a style that includes the fill and names none gives the white
  fill of No Style. The stencil's shape gives what none of these says, such as the formats of a second run of its text.
  * A later change of the style reaches the shape.
  * **With `preserve` true**, what the shape shows from a plain value of its stencil's shape becomes its own and stays, such as
    letters of 10 pt. What that shape works out by a formula, such as a line weight of the theme, is the style's to say.
  * No Style given to a shape of a stencil that came from an `.odg` is held in cells of the shape, for the file has no name for it.
  * The shapes of one call may take at most 4,000,000 cells from their stencils' shapes. More is refused, and nothing changes.


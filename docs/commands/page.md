# Page commands

<!-- generated: commands page -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `guide.add` | Add Guide | View > Visual Aids |  | page: whole number, the id of the page; orientation: text, optional, vertical or horizontal, with at, for a line guide; at: number, optional, with orientation. It is inches from the page's left edge for a vertical guide, from its bottom edge for a horizontal one; x: number, optional, with y and neither orientation nor at, for a guide point. It is inches from the page's left edge; y: number, optional, with x, inches from the page's bottom edge | edit |
| `guide.delete` | Delete Guide | View > Visual Aids |  | id: whole number, optional, the guide, with no ids; ids: array of whole numbers, optional. Several guides of one page, points and lines, deleted together in one undo step named Delete (all or none), with no id; page: whole number, optional. The id of the page (default: the first page with the guide or guides) | edit |
| `guide.list` | List Guides |  |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `guide.move` | Move Guide | View > Visual Aids |  | id: whole number, the guide; at: number, optional, the place a level or upright guide goes to, in inches; x: number, optional, with y. It is the place a guide point goes to, or the pin of a guide that is neither level nor upright, in inches from the page's left edge; y: number, optional, with x, inches from the bottom edge; pin: object, optional, {x, y} in inches with either left out, the pin of a line guide as the Size & Position window types it (one undo step named Size & Position). The axis across the guide moves it and the shapes held to it follow, and the other moves nothing on the page; angle: number, optional, degrees counterclockwise from level. It turns a line guide about its pin (one step named Size & Position), and the shapes and line ends held to it stay held; orientation: text, optional, horizontal, vertical or rotated, turns a line guide so to lie level or upright. The value rotated changes nothing and is a step all the same, but for a guide that is rotated already; ids: array of whole numbers, optional. Several guides of one page moved together by dx and dy in one undo step named Move Objects, with none of id, at, x, y, pin, orientation and angle. A guide point and a guide that is neither level nor upright move by both, and any other line guide across its own direction only; shapes: array of whole numbers, optional, with ids. Shapes of the page that move by dx and dy in the same step. One held to a moved guide goes with it on that axis and is not moved twice; dx: number, optional, with ids. Inches to the right (a vertical line guide moves by it); dy: number, optional, with ids, inches up (a level line guide moves by it); keys: true or false, optional. The arrow keys say true, which names the step Move Objects; unit: object, optional, {x, y} with either left out, with pin or with x and y. The unit of length each is to show in, by its code (IN, FT, F_I, MM, CM, PT); page: whole number, optional. The id of the page (default: the first page with the guide). A guide's own move lock holds its axis: the answer lists under locked the guides held, with says, the words why, and a move held whole is refused | edit |
| `layer.add` | New Layer | Home > Editing > Layers |  | name: text, the layer's name. It is not empty, at most 255 characters, no control character, not another layer's of the page and not one of the five names the OpenDocument format reserves (layout, background, backgroundobjects, controls, measurelines); page: whole number, optional. The id of the page (default: the first page that is not a background); visible: true or false, optional (default true); print: true or false, optional (default true); active: true or false, optional (default false). A locked layer cannot be active; lock: true or false, optional (default false); snap: true or false, optional (default true); glue: true or false, optional (default true); color: text, optional. The layer's colour as #rrggbb, or none (default none), laid over the shapes that are on this layer alone; transparency: number, optional, from 0 (opaque, the default) to 1 (clear) | edit |
| `layer.apply` | Apply Layer Changes | Home > Editing > Layers |  | page: whole number, optional, the id of the page (default: the first page that is not a background); delete: array, optional, at most 4096, each the parameters of `layer.delete` without `page`; set: array, optional, at most 4096, each the parameters of `layer.set` without `page`; add: array, optional, at most 4096, each the parameters of `layer.add` without `page`; unreferenced: true or false, optional (default false), then remove every layer no shape is on; label: text, optional, the name of the one undo step (default "Layer Properties") | edit |
| `layer.assign` | Assign to Layer | Home > Editing > Layers |  | ids: array of whole numbers, the shapes; layers: array of layers. Each is a whole number (the layer's number) or text (its name), empty for none; mode: text, optional, replace (the default: the shape is on these layers and no others), add or remove; preserve_members: true or false, optional (default true). False puts a group's layers on its members too, at any depth; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `layer.delete` | Remove Layer | Home > Editing > Layers |  | layer: a whole number (the layer's number) or text (its name), the layer to remove; unreferenced: true to remove every layer no shape is on, instead of one; shapes: text, optional. It is keep (the default: the shapes that were on the layer stay, on no layer if it was their only one) or delete (the shapes that are on none but the removed layers are deleted); page: whole number, optional. The id of the page (default: the first page that is not a background). The layers after a removed one move up, and the shapes' layer numbers follow | edit |
| `layer.list` | Layers | Home > Editing > Layers |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `layer.set` | Layer Properties | Home > Editing > Layers |  | layer: a whole number (the layer's number) or text (its name), the layer to change; page: whole number, optional, the id of the page (default: the first page that is not a background); name: text, optional. The name the layer takes (the shapes stay on the layer); visible: true or false, optional, show or hide the layer; print: true or false, optional; active: true or false, optional. Shapes made after it join the layer (refused for a locked layer); lock: true or false, optional; snap: true or false, optional; glue: true or false, optional; color: text, optional. It is #rrggbb or none; transparency: number, optional, from 0 to 1. Locking an active layer makes it inactive, and the answer says so | edit |
| `page.add` | Add Page | Page |  | name: text, the name of the page added (optional, at most 31 characters, not "page" and digits in any case, and not the name of another page, compared without regard to case). Without it the page is called "Page-N" for its id N, or for the next N no page is called by, and a background page "VBackground-N" for the first N no page is called by); like: whole number, optional. The id of a page whose setup (size, orientation, scale, units, shadow, ruler and grid) the page added copies. When that page is a foreground page, the page added also takes its background page. Without it the page added takes the units, size, orientation, drawing scale and family of the scale of the first page that is not a background, its printer paper with the way the paper is held, and its space between shapes, block size and line spaces, with the usual ones of the page's units for those that page does not have. The size is fixed and Auto Size is off: the page added neither fits its size to its shapes nor grows by itself. Nothing else of that page is taken. A drawing with no such page gets a US Letter page held in landscape; after: whole number, optional. The id of a page that is not a background, which the page added is put right after (default: after the last page that is not a background). A background page has no place among them, so `after` with `background` is refused; background: true or false, optional (default false). With true the page added is a background page, kept with the background pages before the pages that are not backgrounds, and the pages that are not backgrounds name it in Page Setup | edit |
| `page.auto_size` | Auto Size | Design > Page Setup |  | on: true or false, whether the page grows by whole sheets of its printer paper (each the paper less its two margins) when a shape is put or moved past its edge or a connector is routed past it, and loses the whole sheets at its edges that hold nothing any more. Turned on, it loses those it has at once; page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `page.background` | Page Background | Design > Page Setup |  | background: whole number, the id of a background page the page is shown over, or null or the text none for no background. A page names at most one, never itself and never a page that names it back, and a background page may have one of its own; page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `page.delete` | Delete Page | Page |  | id: whole number, the id of the page to delete, with its shapes (a drawing keeps one page that is not a background, and the pages that named a background page deleted name none) | edit |
| `page.duplicate` | Duplicate Page | Page |  | id: whole number, optional, the id of the page to copy (default: the first page that is not a background): the copy has its shapes, connections, layers and page cells, and is a background page when the source is. A copy of a page that is not a background is named as an added page is ("Page-N") and put right after it. A copy of a background page is named "Background-N" (the number of background pages plus one, or the next no page is called by) and put after the last background page | edit |
| `page.fit_to_drawing` | Fit to Drawing | Design > Page Setup |  | page: whole number, optional, the id of the page (default: the first page that is not a background). The page takes the size of the box round the shapes it shows (not its guides, nor the shapes of hidden layers, their lines' widths in) with its print margins round it. Its shapes are carried so that the box sits inside the margins, and Auto Size goes off. A page that shows no shape is left as it is, and the answer says so | edit |
| `page.move` | Reorder Pages | Page |  | id: whole number, the id of the page to move (not a background page); to: whole number, the place it takes among the pages that are not backgrounds, counted from 0; renumber: true or false, optional. It names the pages with a default name (Page-1, Page-2, ...) for the places they come to, and is refused when a name it would give is another page's (default false) | edit |
| `page.orientation` | Page Orientation | Design > Page Setup |  | orientation: text, portrait or landscape: the page and the printer paper are turned to it; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.paper` | Printer Paper | Design > Page Setup |  | preset: text, optional, the id of a size in page.presets that is a paper; kind: whole number, optional. A paper kind from page.presets (give a preset or a kind, or neither); orientation: text, optional, portrait or landscape, the way the paper is held; page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `page.picture` | Page Picture |  |  | page: whole number, optional, the id of a page of the active document, as document.inspect lists it, a background page too (default: the first page that is not a background); max_side: whole number from 32 to 4096, optional (default 1024), the length in pixels of the longer side of the picture. The answer holds the PNG in base64, and a program over MCP uses the tool page_picture, which hands over the picture itself | query |
| `page.presets` | Page Presets | Design > Page Setup |  | none | query |
| `page.rename` | Rename Page | Page |  | id: whole number, the id of the page to rename; name: text, the name it takes, at most 31 characters, not "page" and digits in any case, and not the name of another page, compared without regard to case | edit |
| `page.ruler_grid` | Ruler & Grid | View > Show |  | grid_x: text, optional, fine, normal, coarse or fixed, the horizontal Grid spacing (XGridDensity 8, 4, 2 or 0). With fine, normal and coarse the lines change with the zoom, and fixed keeps them the Minimum spacing apart at every zoom; grid_y: text, optional, the vertical Grid spacing (YGridDensity); min_spacing_x: number, optional, paper inches, 0 or more. It is the horizontal Minimum spacing (XGridSpacing), the least gap between the lines along x, and for a fixed grid the gap, which must then be more than 0; min_spacing_y: number, optional. The vertical Minimum spacing (YGridSpacing); grid_origin_x: number, optional, paper inches from the page's left edge. It is the horizontal Grid origin (XGridOrigin), where the grid starts along x; grid_origin_y: number, optional, paper inches up from the page's bottom edge, the vertical Grid origin (YGridOrigin); subdivisions_x: text, optional, fine, normal or coarse. It sets the ticks of the top ruler (XRulerDensity 32, 16 or 8); subdivisions_y: text, optional, the ticks of the left ruler (YRulerDensity); ruler_zero_x: number, optional, paper inches from the page's left edge. It is where the top ruler reads 0 (XRulerOrigin); ruler_zero_y: number, optional, paper inches up from the page's bottom edge, where the left ruler reads 0 (YRulerOrigin); grid_follows: boolean, optional, false when it is left out. With true, on an axis that gives ruler_zero and not grid_origin, the grid's origin takes the new zero when the two were equal before, and a call that gives only the zeros is the undo step Ruler & Grid; page: whole number, optional. The id of the page (default: the first page that is not a background). Give at least one value. A cell that holds the value given already is left as it is, and the others are written as one undo step | edit |
| `page.ruler_grid_settings` | Ruler & Grid Settings | View > Show |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.scale` | Drawing Scale | Design > Page Setup |  | preset: text, optional, the id of a scale in page.presets (none, arch_1_4, metric_1_100, ...); paper: number, optional, with drawing a custom scale: a length on paper (give a preset, or paper and drawing); paper_unit: text, optional. The unit of paper: in, ft, yd, mi, mm, cm, m or km (default: the page's present unit); drawing: number, optional, the length in the drawing that paper stands for; drawing_unit: text, optional. The unit of drawing, as paper_unit (default: the page's present unit); page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.setup` | Page Setup | Design > Page Setup |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.size` | Page Size | Design > Page Setup |  | preset: text, optional, the id of a size in page.presets (letter, a4, ...). The page takes that size in the orientation it has, and when the size is a paper the printer paper follows; width: number, optional. With height it is a custom size in inches on paper (give a preset, or both width and height); height: number, optional, see width; origin_x: number, optional, with a custom size. It moves the origin horizontally in inches on paper, positive to the right, and carries the shapes by the opposite amount; origin_y: number, optional, with a custom size. It moves the origin up in inches on paper, and carries the shapes by the opposite amount; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.type` | Page Type | Design > Page Setup |  | type: text, foreground or background. The page is made a background page (put with the background pages, and the pages that are not backgrounds can name it) or a page that is not one. Made one that is not, the pages that named it name none, the answer says how many, and it goes after the other pages. A drawing keeps one page that is not a background; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.units` | Measurement Units | Design > Page Setup |  | units: text, the units the page measures in: one of the twenty of page.presets' units by its code or its name, in any case. They are IN_F Inches, F_I Feet and Inches, YD, MI_F Miles, IN Inches (decimal), FT, MI, MM, CM, M, KM, P Picas, PT Points, C Ciceros, D Didots, EW Weeks, ED Days, EH Hours, EM Minutes and ES Seconds. The rulers, Size & Position and the labels show lengths in them, and the drawing scale and every length are unchanged (DrawingScale keeps its number and takes the unit); page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `snap.at` | Snap At |  |  | page: whole number, the id of the page; x: number, optional. A place in inches from the page's left edge (give x and y for a place, or left, bottom, right and top for a box); y: number, optional. Inches from the bottom edge; left: number, optional, a box's left edge; bottom: number, optional; right: number, optional; top: number, optional; ids: array of whole numbers, optional. The shapes that move (never a target, and with a box their connection points are pulled with it to guides and handles, where the box would put them), one shape with keep or rotate; connect: boolean, optional. The place is the end of a connector (glue targets as well), and goes with x and y alone: not with a box, edges, nudge, keep or rotate. Without it the place is the end of a line, which goes onto other lines too while snap_geometry is on; zoom: number, optional. Screen points to an inch (default 96); scaling: number, optional, the screen's device pixels to a point (default 1 at 100% display scaling, 1.25 at 125%), which the grid's lines depend on; edges: array of text, optional, with a box, which without them goes to a guide first, then to other shapes' handles and outlines, then to the other lines. The sides of it that a resize moves, from left, bottom, right and top, and the answer's box is the one the resize comes to; keep: text, optional, proportions, with edges. The resize keeps the proportions of the one shape in ids and snaps inside them, the answer's landed being the box; lock: text, optional, x or y, with a place or a box. The move keeps to that page axis, the snap goes along it only, and the box is where the move keeps it; nudge: object, optional, with a box. It is {direction, tick}, one press of an arrow key, direction being right, left, up or down. The box moves until a side of it comes to a ruler tick or a grid line, as snapped to, or to a guide before that. With none ahead it moves by tick inches (the ruler's tick at the zoom when it is left out). The answer's dx and dy are then the press; view: array of four numbers, optional. [x0, y0, x1, y1], the visible part of the page in inches. A resize then stops at the width or height of a shape in it (every shape when it is left out); hovered: array of objects, optional, with a place. It is [{shape, x, y}], at most 3 places of shapes the pointer came near, the last one first, each with where it was over it. The place is pulled along their extension lines while snap_extensions and the ext_ options have them on; rotate: object, optional, with one id and no place or box. It is {angle, radius}, a turn by the rotation handle, angle being the pointer's in degrees counterclockwise and radius how far it is from the pin in inches. The answer's angle is where the turn comes to | query |
| `snap.set` | Snap & Glue | View > Visual Aids |  | snap: boolean, optional, the Snap switch (SnapToggle); glue: boolean, optional, the Glue switch (GlueToggle); ruler: boolean, optional. Snap to the ruler's subdivisions (flag 1 of SnapSettings); grid: boolean, optional, snap to the grid (2); guides: boolean, optional, snap to guides (4); snap_handles: boolean, optional. A shape snaps to the corners and side middles of other shapes' boxes (8); snap_vertices: boolean, optional. A line's end and a drawing tool's point snap to other shapes' vertices, and a dragged shape does not (16); snap_connection_points: boolean, optional. A line's end and a drawing tool's point snap to other shapes' connection points (32); snap_geometry: boolean, optional. A shape snaps to other shapes' outlines, and the end of a line to other lines and connectors too (256); alignment_box: boolean, optional. Snap to the edges and middles of other shapes (512); snap_extensions: boolean, optional, a drawing tool's point snaps along the shape extension lines that the ext_ options turn on (1024); intersections: boolean, optional. A line's end and a drawing tool's point snap to where shape geometry crosses (65536); glue_guides: boolean, optional, a connector's end glues to guides (flag 1 of GlueSettings); glue_handles: boolean, optional. It glues to the middle handles of the sides of a shape's box (2); glue_vertices: boolean, optional, to a shape's vertices (4); glue_connection_points: boolean, optional, to connection points (8); glue_geometry: boolean, optional. It glues to a point on a shape's outline, and on the path of a line or a connector away from its ends and bends (32); ext_alignment_box: boolean, optional. The sides of a shape's alignment box, run on (flag 1 of SnapExtensions); ext_centre_axes: boolean, optional, the lines through the middle of the box (2); ext_tangents: boolean, optional. The tangent of a curve where the pointer was over it (4); ext_segment_ends: boolean, optional, the ends of a segment (8); ext_segment_midpoints: boolean, optional, its middle (16); ext_linear: boolean, optional. A line run on from its end (32); ext_curved: boolean, optional, a curve run on from its end (64); ext_perpendicular_end: boolean, optional. The line at right angles to a segment at its end (128); ext_perpendicular_mid: boolean, optional, at its middle (256); ext_horizontal_end: boolean, optional, the level line through an end (512); ext_vertical_end: boolean, optional. The upright one (1024); ext_ellipse_centres: boolean, optional, the centre of an ellipse or an arc (2048); ext_isometric: boolean, optional. The lines through an end at the isometric angles (4096); isometric_angles: array of numbers, optional, at most 10 angles in degrees from -360 to 360, counterclockwise from level (SnapAngles), in place of the ones the drawing lists; dynamic_grid: boolean, optional. The dynamic grid (DynamicGridEnabled: alignment with other shapes, the page margins, equal spacing); strength_ruler: whole number, optional, 0 to 999 screen pixels. It is how far the ruler's subdivisions pull a shape (4 at first, the Rulers slider of the Advanced tab); strength_grid: whole number, optional, 0 to 999 pixels. It is how far the grid's lines pull (5 at first, Grid); strength_guides: whole number, optional, 0 to 999 pixels. It is for guides (10 at first, Guides); strength_points: whole number, optional, 0 to 999 pixels, connection points, vertices and handles (10 at first, Points); strength_geometry: whole number, optional, 0 to 999 pixels. It is for shape outlines and where they cross (8 at first, Geometry); strength_extensions: whole number, optional, 0 to 999 pixels, the dynamic grid's alignment lines, margins and spacings (13 at first, Extensions) | edit |
| `snap.settings` | Snap & Glue Settings | View > Visual Aids |  | none | query |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `guide.add` | `{page, id, orientation, at}` for a line guide, `{page, id, x, y}` for a guide point; one undo step, `Add Guide` |
| `guide.delete` | `{page, id}`, or `{page, ids}`; one undo step, `Delete`, that one Undo brings back whole |
| `guide.list` | `{page, guides: [{id, orientation, at, angle, pin}], points: [{id, x, y}], left_out}`; `pin` is the guide's `{x, y}`, `angle` its degrees, and `left_out` counts the guides past the 1,000th. A guide that is neither level nor upright has the orientation `rotated` and no `at` |
| `guide.move` | `{page, id, at, moved}` for a line (step `Set Pin`, or `Move Objects` with `keys`), `{page, id, x, y, moved}` for a point, `{page, ids, dx, dy, moved}` for several (step `Move Objects`). With `pin` it is each with `locked?` and `says?`, `{page, id, moved, locked?, says?}`. With `angle` or `orientation` it is `{page, id, turned}`. All three are the step `Size & Position` |
| `layer.add` | `{page, id, name}` |
| `layer.apply` | `{page, added, set, removed, shapes_deleted}`: the ids of the layers added and how many were changed and removed, with `locked` and `says` when a lock kept a shape; one undo step, named by `label` |
| `layer.assign` | `{page, shapes, layers, written}`; a call that changes no list is no undo step |
| `layer.delete` | `{page, removed, shapes_deleted}`, with `locked` and `says` when a lock kept a shape |
| `layer.list` | `{page, layers}`, each `{id, name, name_univ, visible, print, active, lock, snap, glue, color, transparency, shapes}`; `color` is `#rrggbb` or null, `shapes` counts group members too |
| `layer.set` | `{page, id, name, deactivated}`; a rename keeps the shapes on the layer, and a call that changes nothing is refused |
| `page.add` | `{id, name}` |
| `page.auto_size` | the page's setup, as `page.setup` gives it |
| `page.background` | the page's setup |
| `page.delete` | `{id, name, pages, unassigned}`: `unassigned` counts the pages that named it as their background |
| `page.duplicate` | `{id, name, from}` |
| `page.fit_to_drawing` | the page's setup with `fitted` true, `moved` `{x, y}` and `margins` `{left, right, top, bottom}`; on a page that shows no shape, `fitted` false and `says` |
| `page.move` | `{id, from, to, renamed}` |
| `page.orientation` | the page's setup |
| `page.paper` | the page's setup |
| `page.picture` | `{page: {id, name}, width, height, bytes, skipped, png}`, a query, as [A picture of a page for a program](#a-picture-of-a-page-for-a-program) says |
| `page.presets` | `{sizes, papers, scales, units}`: the Size gallery, the printer papers, the drawing scales and the twenty measurement units |
| `page.rename` | `{id, name}` |
| `page.ruler_grid` | what `page.ruler_grid_settings` gives, and `written`, the number of cells written |
| `page.ruler_grid_settings` | `{page, unit, units_per_inch, x, y}`; each axis is `{grid, grid_density, min_spacing, grid_origin, subdivisions, ruler_density, ruler_zero}` |
| `page.scale` | the page's setup |
| `page.setup` | `{page, name, background, back_page, width, height, orientation, size, drawing, paper, scale, units, auto_size, sheets}` |
| `page.size` | the page's setup |
| `page.type` | the page's setup and `unassigned` |
| `page.units` | the page's setup |
| `snap.at` | `{dx, dy, hits, marks, glue, holds, truncated, examined}` and the place or box after the snap; nothing is written |
| `snap.set` | the settings, as `snap.settings` gives them; no undo step |
| `snap.settings` | every option as a boolean, the six strengths, `isometric_angles` and `words`: the four settings words as the document holds them, null for one it lacks |

In `page.setup`, `width` and `height` are the page on paper. The other fields:

- `size` is the named size the page is in either way round, `{id, name}`, or null.
- `drawing` is `{width, height, units_per_inch}` in drawing units.
- `paper` is `{kind, name, assumed, width, height, orientation, orientation_set}`, one sheet as it is held.
- `scale` is `{preset, kind, family, paper, paper_unit, drawing, drawing_unit}`.
- `units` is `{code, name}`, and `name` is null for a unit the list does not hold.
- `sheets` is `{across, down}`, the sheets a print of the page takes.

## Page setup

The setup commands set a page's size, orientation, drawing scale, printer paper, measurement units and Auto Size. Every length
is in paper inches: the commands turn the page's cells, which are in drawing units, with the page's drawing scale. A command
with no `page` works on the first page that is not a background.

Each setup command is one undo step. One that would change nothing is no undo step and leaves the drawing saved. A call that
fails, for a page with no size, a number out of range or a cell under `GUARD`, changes nothing. Only the cells that read what
was written are worked out again.

### Size, paper and orientation

* The named sizes are held portrait, and choosing one gives the page that size in the orientation it has. A
  page wider than tall takes the size turned, and a square page is portrait. A custom size is taken as given, from 0.1 to
  10,000 inches each way.
  - By default the lower-left corner stays where it is, so no shape moves when the page changes size.
  - `origin_x` (to the right) and `origin_y` (up) move that corner by a signed offset, and the page carries its shapes and
    guides by the opposite amount.
  - `page.size` alone does not turn Auto Size off.
* A named size that is a paper of the table also sets `PaperKind` and `PrintPageOrientation`, so the page
  is one sheet. The paper codes are the Windows codes `PaperKind` holds. A custom size and a size with no paper (A0, A1 and
  the ARCH sizes) leave the paper alone. B4 (JIS) and B5 (JIS) print on paper codes 12 and 13.
  - The table of papers holds the Windows paper codes that have a size and are given taller than wide, and Ledger.
    `page.paper` takes each of them. The Print Setup tab of Page Setup lists codes 1 to 18 and the C, D and E
    sheets.
  - The gallery's families are **Standard** (Letter, Legal, Tabloid, Folio, Executive and Statement), **Metric (ISO)** (A0 to
    A6), **JIS** (B4 and B5), **ANSI Engineering** (A to E) and **ANSI Architectural** (9 by 12 in to 36 by 48 in).
  - Which sizes are offered, and their ids, are ours.
* A page whose sheet names no paper, or a paper the table has no size for, gets a paper by its size, and
  `paper.assumed` says so. No cell is written until the page grows. `PrintPageOrientation` 1 is upright and 2 sideways. Any other
  value holds the sheet the way the page's own size is.
  - The paper is the first of `page.presets`' `papers` whose size the page itself has, either way round, to 0.02 in. A page of
    A4's size is one sheet of A4.
  - A page with the size of no paper prints on US Letter. So does a page that is a whole number of Letter sheets, more than one,
    with its margins and at its print scale.
  - A page of an `.odg` or `.fodg` drawing names its paper already: the paper of its size on paper and, where its layout says
    none, the way it is held. A size that is no paper gives the way alone.
  - Auto Size, the page breaks, the Page Setup dialog and every print take the same paper. A page that grows by sheets, by
    Auto Size or by a layout that enlarges it, keeps that paper. The step that grows the page writes `PaperKind`, unless the
    paper is US Letter, and Undo takes it away with the size.
* `page.orientation` swaps `PageWidth` and `PageHeight` when the page is not that way already, and sets
  `PrintPageOrientation`. A landscape page whose paper is held upright is turned on its paper, which is a change though its size
  is right. The shapes stay where they are.

### Drawing scale

* A change of drawing scale keeps the page's size on paper, so `PageWidth` and `PageHeight` are worked out
  again. A Letter page at 1/4 in = 1 ft is 528 by 408 drawing units. The shapes' cells are not touched, so they print at
  another size. A table of an `.odg` is the exception: it is laid out for that size
  ([A table of an OpenDocument drawing](shapes.md#a-table-of-an-opendocument-drawing)).
  - A `paper_unit` or `drawing_unit` left out keeps the unit the page's `PageScale` or `DrawingScale` has. A page in
    millimetres given a scale that names no units stays in millimetres.
  - `PageScale` and `DrawingScale` are written with all their digits. A scale of the list is read back by its ratio as
    `scale.preset`.
  - A scale cell that is missing, 0, negative or not a number counts as 1 on its own, so the size a command gives is the size
    the renderer draws.
  - The two lengths are above 0 and at most a billion inches. The ratio is from 0.001 to 1,000,000 drawing units to a paper inch,
    and a page is at most 1,000,000 drawing units on a side.
* **The scale lists are ours.** **Architectural** has 11 entries, 3/32" to 1' 0" up to a paper length to 1' 0", written
  `3/32" = 1' 0"`. **Civil Engineering** has 11 (1" = 1", and 1" = 10' 0" to 100' 0"). **Metric** has 15 (1 : 1 to 1 : 1000, and
  10 : 1 to 50 : 1). **Mechanical Engineering** has 11 (1/32 : 1 to 10 : 1). A page at a ratio no entry holds, such as 1/16"
  = 1' 0", has no `scale.preset`, and the dialog shows its custom scale. A ratio of 1:1 given as a custom scale is
  `DrawingScaleType` 0.
* `DrawingSizeType` and `DrawingScaleType` are written as the labels they are, and nothing draws by them. A drop and
  a paste read `DrawingScaleType`: a page of type 0 has no scale to them.
  `DrawingSizeType` is 2 for a standard size, 5 metric, 6 ANSI engineering and 7 ANSI architectural; 3 for a custom size at 1:1
  and 4 on a scaled page. `DrawingScaleType` is the scale's family, 3 for custom. A page whose `DrawingResizeType` is 0 is first
  given the 1 or 2 its state comes to, so writing a label never turns Auto Size on or off.

### Measurement units

* A page measures in one of twenty units, listed here in the order of the Page Properties list. The first
  are Inches (`IN_F`), Feet and Inches (`F_I`), Yards (`YD`), Miles (`MI_F`), Inches (decimal) (`IN`), Feet (decimal) (`FT`),
  Miles (decimal) (`MI`), Millimeters (`MM`), Centimeters (`CM`), Meters (`M`) and Kilometers (`KM`). Then come Picas (`P`),
  Points (`PT`), Ciceros (`C`), Didots (`D`), Weeks (`EW`), Days (`ED`), Hours (`EH`), Minutes (`EM`) and Seconds (`ES`).
  - The fractional forms divide the grid in halves and the decimal forms in tenths.
  - The codes are ours, and provisional: Picas and Ciceros could be `P_PT` and `C_D`, which DiaCraft reads as the same
    lengths.
* The page's measurement units are the `U` of `DrawingScale`. The rulers count in them, the grid's ladder is
  theirs, and Size & Position, the status bar and the snap labels show lengths in them. `page.units` writes the `U` and keeps
  the number, so the drawing scale and every length are unchanged. A field that prints a page length is worked out again. A
  scale chosen with `page.scale` gives the page that scale's drawing unit.
* A drawing made in US units measures in fractional inches. The blank page, `file.new` in US units with no
  template and every US template hold `PageScale` and `DrawingScale` in `IN_F` where they are in inches. A drawing side in feet
  keeps feet.
  - A page added like another copies its units.
  - A metric drawing is unchanged, and a file that is opened keeps its own units.
  - So the grid of a US page shows eighths of an inch at 100% zoom, and its rulers count in eighths.
* On a fractional page, `page.scale` writes an inch or a mile in the fractional form. Choosing a listed scale
  keeps a US drawing in Inches, and `No scale` after 1/4" = 1' 0" brings it back to Inches. A page in decimal inches stays
  decimal. After a metric scale, a scale given in inches is written in decimal inches.
* **The page's spaces keep their length on paper** when the drawing scale changes, in the same step: the spaces and the shape
  sizes of a layout (`AvenueSizeX`, `BlockSizeX`) and the clearances of connectors (`LineToNodeX`, `LineToLineX`), across and
  up.
  - A number that the page holds is multiplied by what the scale changes, and keeps its unit. A cell with a formula of its own
    stays.
  - A cell that the page takes from a style, and a clearance that no sheet holds, get a value on the page. A layout's space that
    no sheet holds is counted on paper already.
* A page that DiaCraft makes holds its space between shapes (`AvenueSize`), its average shape size
  (`BlockSize`) and its two line spaces, across and up. The line spaces are connector to shape (`LineToNode`) and connector to
  connector (`LineToLine`). The tab Layout and Routing of Page Setup, `page.routing` and `page.set_routing` show them.
  - The usual block size and line spaces are 5, 2.5 and 2.5 mm on a metric page, and 0.25, 0.125 and 0.125 in on a US one.
  - Ten templates have values of their own: Basic Flowchart, Cross-Functional Flowchart, Audit Diagram, Data Flow Diagram,
    EPC Diagram, Data Flow Model, Enterprise Application, Organization Chart and its wizard, and Piping and Instrumentation
    Diagram.
  - Where a scaled page's space between shapes is the usual 7.5 mm or 0.375 in times the scale, the usual block size and line
    spaces are times the scale too.
  - A metric page holds all of them as cells. A US page writes a cell only where it differs from what a page without it reads.
    That is a block size of 0.25 in on paper (12 in on a page drawn 1 to 48) and a line space of 0.125 in of the drawing.
  - A page added like another copies its cells. A page added without `like`, and the design page that a background or a border
    makes, take the cells of the page beside it, and the usual ones of their units for those it does not have.
  - A drawing that is opened gets no cell.
* `page.units` moves the paper side of the scale between the two forms of the inch, or of the mile, with the
  units chosen. Its number never changes, and a paper side in any other unit is left as it is.
* The ruler of a page in fractional inches or miles counts in halves: eighths, sixteenths and their doublings. The
  ruler of a page in feet and inches counts in halves of its inches. Every other unit counts in 1, 2 and 5 times a power of ten.
  [The rulers' ticks and numbers](#the-rulers-ticks-and-numbers) says which.
* Provisional. A drawing inch is an elapsed day. A shape 14 inches wide on a page in Weeks is 2 weeks wide,
  and an inch is 24 hours, 1,440 minutes or 86,400 seconds. The rulers and the grid count through the same factor, and a field
  on such a page takes a unit of time (`3 days`) or a length.
* A length in feet and inches shows as whole feet and the inches left, to four places: `3 ft. 6 in.`,
  `-1 ft. 0.5 in.`. A plain number typed on such a page is feet. The rulers write inches, and the status bar and the snap labels
  decimal feet.
* The short names after a number are `in`, `ft`, `yd`, `mi`, `mm`, `cm`, `m`, `km` and `pt`. The pica,
  the cicero and the didot are `p`, `c` and `d`. The units of time are `ew.`, `ed.`, `eh.`, `em.` and `es.`.

### Auto Size

* Auto Size is on when `DrawingResizeType` is 1, when a page has no such cell, or when it is 0 and
  `DrawingSizeType` is 0 or absent. It is off when `DrawingResizeType` is 2 or any other number. A root's `No Formula` 0 is
  no value. Opening a drawing never changes a page. `page.auto_size` writes 1 or 2.
  - A master's window keeps the size of its page where the master says nothing, and its Update gives the master no cell.
* **What a page from another format says.** So that another program keeps the size of such a page too, it says
  `DrawingResizeType` 2, off:
  - A BPMN, XPDL, DOT, Mermaid, GraphML, Excalidraw or OpenDocument page says 2, and so does a page that
    `page.add` makes without `like`.
  - A draw.io page grows by itself, as draw.io's does.
  - A file that draws nothing opens as the drawing that `file.new` gives, and its page says what that drawing's page says.
  - A page of the legacy XML format says what the file says, and nothing where it says nothing.
  - A flat `.fodg` file has no place for the cell: with Auto Size on, it is not saved in its place.
* The page of an opened `.drawio` file grows by the page format of the file, `pageWidth` by
  `pageHeight`, edge to edge: the sheets have no margins. The row `User.drawio_paper` of the page sheet holds the format.
  - The format counts while the page has no `PaperKind` or the one the format is, at the page's print zoom, and turned when
    `PrintPageOrientation` says the other way. A printer paper that a person chooses is the sheet from then on.
  - A format that is a paper says `DrawingResizeType` 1, and another program then grows the page by the same sheets.
  - A format that is no paper says `DrawingResizeType` 2, so that another program keeps the page, and the row
    `User.drawio_auto_size` with the value 1 keeps Auto Size on here. The row counts while the page is a count of whole
    sheets, so a size set on purpose stays. Turning Auto Size off takes the row away; turning it on writes it again, and first
    makes a page of another size whole sheets.
  - The rows go through a `.vsdx`, `.diacraft` and `.odg` file. A `.drawio` file holds neither: its page format says it all.
  - A page with DiaCraft's mark of a drawing scale has no format row.
* With Auto Size on, a shape put or moved past the page's edge, or a connector routed past it, makes the page grow
  by whole sheets of its printer paper. A sheet is the paper, held as `PrintPageOrientation` says, less its two margins, over the print scale.
  - On each side the shape's box passes, the page gains `ceil(overshoot / sheet)` sheets. A box that only touches the edge does
    not make it grow.
  - A page with no `PrintPageOrientation` holds its sheet upright, also when the page is wider than high. One with another number
    than 1 or 2 holds it the way the page is. The first change writes `PrintPageOrientation` and `PaperKind` where the page
    said neither, US Letter too, so that another program takes the same sheet.
  - A page grows to at most 10,000 inches on paper and 1,000,000 drawing units on a side. A shape that would need more stays off
    the page, and the command succeeds.
  - `page.setup`'s `sheets` and `paper` give where the page breaks fall.
* A page with Auto Size on whose size is no count of whole sheets becomes one at the first edit that puts, moves,
  sizes, turns, deletes or cuts a shape or routes a connector, also when nothing passes an edge. It becomes one at once when
  Auto Size is turned on. A text, a look, data, opening, saving and Undo change nothing there.
  - Sheets are counted from the page's lower left corner, each as long as a sheet less its two margins. The page holds the sheets
    from the first that any shape stands on to the last, and at least one. Sheets that come or go at the left or the bottom carry
    the drawing.
  - It is part of the edit's one undo step.
* A size given to a page on purpose that is no count of whole sheets turns Auto Size off in the same step,
  writing `DrawingResizeType` 2: Page Setup, a drag of the page's edge and `page.size`.
* A growth on the left or the bottom moves the page's origin, so every top-level shape is carried by it, as a paste
  carries shapes. No route is made again, a glued end follows its shape, and the shape that made the page grow ends inside it.
  A shape whose pin is glued to a connection point of another, as the envelope on a message flow, stays glued and follows it.
  A connector whose two ends stand at one place draws the loop it drew, carried with its shapes.
  A page of more than 20,000 top-level shapes is not carried: it grows on the right and the top only.
  A drop grows the page before its joins, dates and splits, which take the place that the shape was carried to.
  - A place that a formula takes from another shape, as a joined pipe fitting's, keeps the formula, for it goes where that shape
    goes. A place that a formula takes from `PageWidth` or `PageHeight` keeps it too, and stands where the page then puts it.
  - A shape that goes along with a guide and has no `Connect` row, as one turned after it was glued, goes on doing so. The fixed
    place in its alignment cells is carried with it.
  - Any other place becomes the number of where the shape goes, as a drag writes it. That is so for a formula that would leave
    the shape behind, such as `Width*3`.
* Where Auto Size carries the drawing, out or back, `XRulerOrigin` and `YRulerOrigin` move by the same
  length in the same undo step, so the rulers and Size & Position give the shapes the numbers of before. The grid's origin moves
  with the zero where the two were one, and stays where it was not. An origin under `GUARD` stays. A sheet at the right or the top
  changes neither. An Undo gives all of it back, and the views go along with the drawing.
* The growth looks at the shapes the command named or made, and at the connectors it routed, and no others. A
  shape or a connector that was past the edge before is left, and turning Auto Size on grows nothing.
  - A connector counts by the box of its route as the command leaves it, line jumps included. Its text and its line ends do not
    count, as a shape counts by its frame.
  - A connector routed by the command is one it made, routed again or carried along as its shapes moved. A change of the
    reroute setting routes nothing.
  - The routed connectors are asked about once, after the last route of the edit, in the command's one undo step.
  - A connector too costly to draw in full is measured by the corners of its route. One whose route has more than 1,024 rows
    is measured by its frame, and so is each one past 102,400 such rows in one growth.
* With Auto Size on, a page loses the whole sheets at its right, top, left and bottom that hold nothing,
  when an edit takes something from a sheet. One sheet always stays.
  - An edit takes something from a sheet when it moves, resizes, turns, deletes or cuts a shape, or routes a connector again, and
    the shape or the connector then needs fewer sheets, counted from a side of the page. A drop and a move within a sheet take
    nothing, and the page is not looked at. On a page that grew from less than a sheet, a sheet it grew by for a shape counts too.
  - The box of any top-level shape and the route of any connector hold a sheet, measured as the growth measures them. A shape on
    a hidden layer does too. What is off the page holds none of its sheets.
  - A guide holds no sheet. Neither does a page-sized frame, which goes with the page.
  - How the page became large does not matter. A size set by hand and one read from a file shrink like one that grew.
  - Turning Auto Size on takes the sheets that hold nothing away at once, in that step, which is called **Auto Size Page**. A page of
    another size becomes whole sheets in it, one at least. Typing into a shape changes no page size.
  - Sheets that go at the left or the bottom move the origin back, and every top-level shape is carried as carries it.
    Where that cannot be, on a page of more than 20,000 shapes or for a pin under `GUARD`, only the right and the top lose sheets.
  - What is left is a count of whole sheets.
  - A width or a height under `GUARD` stays, and the other one changes.
  - A background page loses sheets by its own Auto Size only. A page of a background or border design keeps the size of the
    largest page that uses it.
* The sheets go once, at the end of the undo step and after any growth in it. So a shape dragged from one
  sheet to the next leaves the right page in one command.
  - In a batch the sheets go after the last command. A place that a command of the batch names is where the page had it when the
    batch began, moved by the growths after that.
  - A command answers with the places it wrote. When the drawing was carried back after that, `page.setup` and the shape queries
    say where things are.
* A look at a page asks the session's index of the page, which keeps a box for each run of 64 shapes. The first
  look reads every shape, and a later one only the runs an edit replaced.
* **Where it hooks.** The growth is part of the command's own undo step. The loss of empty sheets follows every edit, whatever its
  command. These commands grow the page:
  - `shape.drop`, a drop from a stencil file, and `data.create_shapes`, once, after the last shape it made;
  - `swimlane.create`, `swimlane.insert`, `swimlane.insert_phase`, `swimlane.resize`, `swimlane.orientation`,
    `swimlane.direction`, `swimlane.style` and the drops of the swimlane shapes, for the whole
    structure;
  - `shape.move`, `shape.move_by`, `shape.place`, `shape.align`, `shape.distribute`, `shape.resize`, `shape.size`,
    `shape.set_end`, `shape.set_length`, `shape.rotate` and `shape.flip`;
  - `edit.paste`, `edit.paste_external`, `shape.duplicate`, `shape.array`, `shape.transfer_page` (for the other page) and
    `connector.autoconnect`;
  - `shape.draw`, `shape.close`, `shape.vertex_move`, `shape.vertex_add`, `shape.vertex_delete`, `shape.segment_bend` and
    `shape.arc_eccentricity`;
  - `text.box`, `insert.picture`, `callout.insert`, `container.add`, `data_graphic.legend`, `garden.repeat`, `page.relayout`
    and `shape.run_action` for Restore Default Size;
  - `connector.add`, `connector.reconnect`, `connector.reset`, `connector.style`, `connector.line_jumps` and
    `connector.edit_path`.

  `shape.delete`, `edit.cut`, `shape.group`, `shape.ungroup`, `shape.pin`, `connector.reroute` and `connector.reverse_ends` do
  not, also where one of them routes a connector again. The answer does not say the page grew or lost a sheet: read `page.setup`.
  A change of the page that cannot be made, for a size or a pin under `GUARD` or a number out of range, is dropped, and the command
  goes on without it.
* A view of its own follows a drawing that Auto Size carried, out or back, so the shapes stay where they
  were on the screen. The engine says how far each page was carried (`Session::carried`), and the window moves every view of the
  page by as much after each command. An Undo or a Redo that takes a sheet back at the left or the bottom, or brings it again,
  does the same: each step of the history keeps how far the drawing was carried where it stands. A view that follows
  Fit shows the whole page. With no shape carried, the view stays.

### Fit to Drawing

* `page.fit_to_drawing` measures the box round every top-level shape the page shows: not a guide, not deleted,
  and not on hidden layers only.
  - A shape counts by the box round the paths it draws, a group by its members'. It counts by its frame's corners when it
    draws no path or the page's path budget is spent.
  - Line widths are in the box: each box grows by half the widest line the shape draws. A member of a group that draws none
    does not widen it: every outline `NoShow` or `NoLine`, or every layer of the member hidden.
  - Line ends, shadows, effects and text past the frame are not in the box.
* The page on paper is the box plus the page's four print margins, a quarter of an inch where the page holds
  none. The print zoom is not applied to the margins.
* The shapes are carried, not the page's origin. Every top-level shape moves together, guides, hidden shapes and
  shapes of locked layers included, as carries them. The grid's and the rulers' origins stay with the page. A page of
  more than 20,000 top-level shapes that needs carrying is refused in words.
* Fit to Drawing turns Auto Size off: `DrawingResizeType` is written 2 and `DrawingSizeType` 1.
* A page that shows no shape is left as it is, Auto Size included. The answer says so and there is no undo
  step. The ribbon's command puts the words in the status bar.
* Only the page's own shapes count. Its background page is neither measured nor touched, and a background page
  named by `page` is fitted to its own shapes.
* A box narrower or lower than 0.1 inch with its margins gives the least page. A page that would be more than
  10,000 inches on paper or 1,000,000 drawing units on a side is refused in words, and so is one whose size cells are under
  `GUARD`.

### The Page Setup dialog and the Design tab

* The dialog works on a draft and applies on OK. Cancel and Esc send nothing. OK sends what changed on the
  tabs in this order: `page.rename`, `page.type`, `page.background`, `page.size`, `page.orientation` (only when chosen in the
  dialog), `page.scale`, `page.units` and `page.paper`. It sends one `command.batch` labelled `Page Setup`, also where one
  thing changed.
  - **Shift+F5** opens it on Page Size, and does nothing while a text box is open.
  - It works on the page on view when it opened, or the one named. A refusal is told in the dialog, which stays open.
  - The Layout and Routing tab and the Alt Text tab work.
    The Print Setup tab's print zoom, sheets, margins, centring and grid are drawn quiet with the page's values.
* Apply stands between OK and Cancel. It is greyed while the draft would send nothing and for a page the dialog
  has not made. It sends what OK would, in one undo step of the same name, keeps the dialog open and reads the page again. So Apply and
  then OK with no further change are one undo step.
* The Custom size boxes show the page in the unit it measures in when that is a unit of paper. On a page of
  feet, yards or miles they show inches, and on a page of meters or kilometres millimetres. The text holds the unit (`210 mm`).
  - A plain number typed is of that unit, and a length typed with a unit is taken in it. OK sends `page.size` in inches.
  - The boxes are greyed unless Custom size is chosen. They show the size the choice gives the page.
  - Turning the orientation swaps the two typed sizes, and a typed length sets the orientation buttons.
* The orientation buttons are live under Pre-defined size and Custom size only. Under the other three choices
  they show the way the choice gives the page and send nothing.
* Choosing a family picks the smallest size listed in it (Letter, A5, B5 (JIS), A, Arch A), so the size box
  is never empty. DiaCraft's own Executive, Statement and A6 are passed over.
* **The Page Size tab.** Its choices send:
  - Let DiaCraft expand the page as needed: `page.auto_size {on: true}`;
  - Pre-defined size: `page.size {preset}`, from a family box over a size box;
  - Custom size: `page.size {width, height}`;
  - Same as printer paper size: `page.size` of the paper the draft holds;
  - Size to fit drawing contents: `page.fit_to_drawing`, sent after the scale and the units, and quiet on a page with no shape.

  A size chosen on a page that grows by itself sends `page.auto_size {on: false}` too. The size box writes each entry's name and
  its size with units, width first while the page is upright. The tab opens on the family that holds the page's size, on Custom
  size when none does, and on the first choice under Auto Size.
* **The Drawing Scale tab.** It has three choices: **No scale (1:1)**, **Pre-defined scale** with a family box over a scale box,
  and **Custom scale** with two lengths and their units.
  - Choosing a family puts its first scale in the scale box. OK sends nothing when the page has the scale chosen.
  - A page at a listed scale opens on its family and scale. A page with no scale or a custom one holds Metric's 1 : 1000.
  - While Pre-defined scale is chosen, the greyed custom boxes show its lengths. Cancel leaves an applied custom scale as it was.
  - The Page size boxes show the page's size in the drawing, in the units it will have after OK, greyed under No scale.
* **The Preview.** The Print Setup, Page Size and Drawing Scale tabs work out what OK's commands make of the page, and lay it on
  its sheets as printing does. `ui.inspect` reports the tab and the Preview (`pageSetupSize`, `pageSetupPreview`,
  `pageSetupScale`).
* The Measurement units list opens on the page's units. Until the person chooses there, it follows a
  scale chosen on the Drawing Scale tab. A choice is sent after the `page.scale`, so it wins, in the dialog's one undo step.
* **The Design tab.** Orientation and Size send `page.orientation` and `page.size` for the page on view, then put the whole page
  in view. Size lists the gallery by `group`, and its last row, Fit to Drawing, sends `page.fit_to_drawing`. Auto Size sends
  `page.auto_size` with the state the page is not in, and is pressed while `auto_size` is true.
* **Ctrl-drag of a page edge.** A Ctrl-drag of a page edge or corner with the Pointer Tool previews the paper size. On release
  it sends one `command.batch` of `page.auto_size {on: false}` and `page.size {width, height, origin_x, origin_y}`, as one
  undo step named `Change Page Dimensions`.
  - Escape or the window losing focus cancels it.
  - A press the drawing takes keeps it: a shape, a handle of the selection, an AutoConnect arrow, an open text box or Format
    Painter. So a Ctrl-drag that starts on a shape copies the shape, if Ctrl is still held at the release.
  - A refused size is said in the status bar.

## Pages

### Names

* A command that names a page refuses a name of more than 31 characters, counted as characters. That holds for
  `page.rename`, `page.add` and the copy `page.duplicate` makes, whose name is cut short to leave room for its number. The words
  are `a page name must be at most 31 characters`. Nothing is written and no undo step is made. The tab's box and Page Setup's
  Name box take at most 31 characters.
  - A name a file holds stays as it is, however long, up to the model's 255 characters. A save writes it back.
  - A rename of such a page to its own name is refused.
* No two pages of a drawing have one name, and no page is named "page" and digits. Names are compared without
  regard to case.
  - **The commands.** `page.add`, `page.rename`, the copy of `page.duplicate` and the renumbering of `page.move` refuse a name
    another page has. They also refuse `page` in any case followed by digits only (`page1`, `PAGE12`). `Page-1`, `Page 1`,
    `page1a` and `pages1` are other names. A page may be given its own name again, in another case too.
  - A renumbering that would give a page a name another page keeps is refused whole.
  - A page added with no name is `Page-N` for its `ID` N or the next free N. A background page is `VBackground-N`, and a copy
    its source's name and `-N`. Each is looked for among the names and universal names of the pages.
  - **The VSDX writers.** A page whose `Name` or `NameU` is "page" and digits, or repeats another page's, is given `Page-N` for
    the lowest free N, the same in both. The save says so in its warnings, by the page's place and the name it is given.
  - Every formula that names such a page by its old name or number is rewritten to name it by the name it is given, in shapes, masters, styles and
    sheets. Only the bytes between the brackets change, but that a cell of the page's own sheet is named in full
    (`Pages[Plan]!ThePage!PageWidth`). The cell keeps its value. A Save
    As then works out `PAGENAME()` and the fields that show a page's name; other fields keep the text the file held.
  - A link that names such a page follows it too: a `SubAddress` with no `Address` that names the page as plain text, and an
    `.odg` page link `#<page>` the drawing carries. The save's warning counts the links that followed.
  - After such a save, the drawing in the session takes the names the file holds.
  - **`page.rename` changes `Name` and leaves `NameU`.** A formula is kept with the `NameU` and shown with the `Name`,
    so it keeps the page and shows the name of its tab. So does a link
    ([links](clipboard.md#links)).
  - A formula of a file that names the page by a `Name` that is gone reads `#REF!`. A page DiaCraft makes has its
    first name as `NameU` too. A page of a file may have no `NameU`.
  - A plain save keeps a page row the file holds as it is. The first page of a name keeps it.
  - **The `.odg` and `.diacraft` writers** keep the names as they are, and readers keep the names a file holds. The `.odg`
    writer refuses in words two pages under one name.

### Which page a command works on

* A command that is not given a page works on the first page that is not a background, or the first page
  when every page is one. A file lists its background pages first, so the first page of the model is a background page in any
  drawing that has one.
  - `file.export` and the command line's `export` and `convert` draw page 1. `insert.picture`, `guide.list`,
    `text.field_choices` and `edit.paste` (when the source page is gone) take that page, as do the setup, layer, theme,
    container, relayout, swimlane and org chart commands.
  - A command about shapes that is not given a page works on the first page, in tab order, that holds all of them. A shape's
    `ID` is its page's own, so the search takes the page a person works on.
  - A command that names a page by its `ID` takes that page, a background page too.
  - `theme.variant` and `theme.preview` over every page say the theme of the first page that is not a background.
  - The round-trip tool's salted edit acts on the first shape of the first page that has one.
* A page's number counts the foreground pages first, in the order the file lists them, then the background
  pages, from 1. One function of the model gives that order, and every route that numbers pages or walks them asks it:
  - the page tabs and `Page N of M` in the status bar;
  - `document.inspect`, whose `pages` lists them in that order with `background` on each, and so `file.open` and `file.new`;
  - `--page N` of the command line's `export` and `convert`;
  - the search for the page that holds a shape, Find over every page, the Next and Previous of comments and the Hyperlinks
    dialog's page list.

  Numbering moves no page: the model keeps the file's order, and a save writes it. `PAGENUMBER()`, `PAGECOUNT()`, printing,
  the accessibility check and `page.move`'s `to` count the foreground pages only, in the same order.

### Adding, deleting, moving and copying pages

* **`page.add`.** It takes `name`, `like`, `after` and `background`, all optional.
  - `like` names a page whose whole page sheet the added page copies: size, orientation, scale, units, shadow offset, ruler and
    grid. When that page has a background page, the added page takes it too, in the same undo step.
  - Without `like` the added page takes the measure of the first page that is not a background, and its spaces.
    It takes nothing else of that page: no shadow, ruler, grid, background page or shape. So a program that adds a page to
    a metric drawing gets a metric page, and a shape dropped there is the size of the drawing's other shapes of its kind.
    - The measure is the units, the size, the orientation and the drawing scale with its family (`DrawingScaleType`). It is also
      the printer paper and the way the paper is held (`PaperKind`, `PrintPageOrientation`), as for a size chosen in Page Setup.
    - The size is the one the first page has, and it is fixed, with Auto Size off. A page that fits its size to its shapes or
      grows by itself gives a page that does neither. Where `DrawingSizeType` is 0 or 1, the added page takes that of the named size it is, else 3, or 4
      on a scaled page.
    - A drawing with no page that is not a background gives the default page: US Letter in landscape, one to one.
    - The window names the page on view in `like`, except where the view shows no page.
  - `after` names a page that is not a background, which the added page stands right after. Without it the
    page stands after the last page that is not a background. A background page, a missing page, and `after` with `background`
    are refused.
  - `background: true` makes a background page.
  - The undo step is `New Page`, or `Add background page`.
* `page.delete` takes a page out with its shapes. A drawing keeps one page that is not a background, so the
  last such page is refused. A page that named the deleted page as its background names none after it, and Undo puts them back.
  A later `page.add` may take the page's `ID` again.
* `page.move` puts a page at a place among the pages that are not backgrounds, counted from 0 as the tabs show
  them. A background page is refused, and every background keeps its place. With `renumber`, every such page with a default
  name (`Page-` and a number) is named for its place; a name a person gave is left. A move to the page's own place with
  nothing to rename is no undo step.
* A copy of a page is the page whole: its page cells (its layers, size and scale), its shapes with their ids,
  its connects and its background page. It has an `ID` one past the highest.
  - The copy takes the name an added page would take: `Page-5` when `Page-1` to `Page-4` exist. A copy of
    a background page is `Background-N`, for the number of background pages plus one or the next free number.
  - A background page copied along with its source, because its size follows the source's, is named `VBackground-N`.
  - A copy of a page that is not a background stands right after its source. A copy of a background page stands after the last
    background page.
  - The shapes are shared with the source until one of them is written to.
  - What belongs to the page's place in its package is left behind: its part, its relationship and its kept markup. The file
    the drawing is saved into gives the copy a part of its own.
  - A picture or object the page's part names is shared, not copied: the copy's part gets a row for every part its shapes name.
    A picture with no relationship is given a part of its own.
  - An object of the copy stays the one of the page it was copied from, also when that page is deleted. A `.diacraft` drawing
    keeps which object that is ([the file format](../diacraft-format.md), 3.7). In a `.diacraft` drawing that an earlier version
    saved, two different objects may fit the copy's shape. A save as a VSDX type then writes the shape with its picture and
    without its object, and says so.
  - A page deleted before a save and brought back by Undo leads to its own objects and pictures again, and so does its copy.
  - A drawing of 1,000 pages cannot have another, and says so.
* A command that changes the pages (`page.add`, `page.duplicate`, `page.rename`, `page.delete`, `page.move`,
  `page.type`, `page.background`) works out every cell whose formula names a page it gave another reading. That happens in the
  same undo step.
  - The formula kept is not rewritten: the sheet shows it with the names of the tabs. A cell that named a page that is gone reads `#REF!` with its last good value, and reads
    the page again when a page has the name.
  - A cell that reads the list (`PAGENAME()`, `PAGENUMBER()`, `PAGECOUNT()`, `BKGPAGENAME()`) is worked out after any such
    change. A rename alone works out `PAGENAME()` and `BKGPAGENAME()` only.
  - The work shares the evaluator's 20 million steps. A change it does not cover is refused in words.
* A command that renames, adds or takes away a master or a style works out every cell whose formula reads a
  name given another reading. That covers `Masters[..]!`, `Styles!..!`, a `USE` that `THEME` reads, and `MASTERNAME()` and
  `NAME()`. The formula's text is not rewritten, and a name that finds nothing reads `#REF!`. The work shares the evaluator's 20
  million steps, and a change it does not cover is refused in words.

### Background pages

* A page of Type Background is a page with `Background` on, and any page may name one background page of its
  own.
  - `page.add {background: true}` names the page `VBackground-N` and puts it before the first page that is not a background.
    It copies the setup of `like`, or without it takes the measure of the first page that is not a background. The tabs show
    the backgrounds after the other pages.
  - A page names only a background page, never itself and never a page that names it back. `page.background` refuses each in
    words.
  - `page.type` makes a page a background page or not. A page made foreground goes after every other page, and the pages that
    named it name none. The last foreground page cannot be made a background.
  - A foreground page draws over the shapes of its background, and the pointer meets only the page on view's shapes.
  - VSDX and `.diacraft` files hold the type, the assignment and the order. A VSDX file lists the background pages first, and
    every writer that makes the pages index puts the drawing in that order. A plain save into the opened file keeps the order
    the file has.
  - The window opens on the first page that is not a background, whatever the file names, and the writers set `TopPage` to it.
* An `.odg` or `.otg` save writes every background page, from Save As and from a save into the file.
  - Each background page is a master page of `styles.xml` that holds its shapes, on a page layout of its own size.
  - A page names its background's master page when the two are one size. A page of another size names a copy made for its
    size, the lower-left corners meeting. The drawing reads back with one background page.
  - A page that differs from its background only in margins or print orientation names that master page too.
  - The master page that a save makes for a background page names the drawing-page style of the master page the page was on, so the page keeps its fill.
  - A master page with no shapes whose pages all move to the background page gives it its name, its style and its child elements. Its own layer set stays behind.
  - Other programs do not paint a background page's own background page. DiaCraft keeps the chain in its document file.
  - A page design's shapes keep their size formulas in DiaCraft's data.
  - A program that drops DiaCraft's document file shows each master page with shapes as a background page of its own.
  - These are refused in words, with nothing written: a rename of a background page of the file, and background pages put in
    another order. So are a change to the master pages of a flat `.fodg` and a comment on a background page, whether the page
    is in the file already or not: a master page holds no comment. An annotation that another program put on a master page
    stays in the file.
  - A `BackPage` that names no background page is left out, and the save tells it.

### Pages from the window

* **A change of the page on view is an undo step, Go To Page** ([app.md](app.md)), whatever way a person
  takes: a tab, the All Pages list, the Drawing Explorer or a link. The page tabs' plus, Shift+F11, Duplicate Page and Delete
  Page stay one step each, which holds the page. A program's `page.select` makes no step.
  Ctrl+Page Down and Ctrl+Page Up (`page.select {to}`) turn to the next and the previous tab, and their step is Next Page or
  Previous Page.

* **The page tabs.** The plus, named `Insert Page (Shift+F11)`, sends `page.add {like}` with the page on view, then
  `page.select` of the added page, in one undo step, `New Page`. The tab menu sends:
  - Insert: Page Setup for a page the dialog has not made;
  - Delete: `page.delete`, quiet on the only foreground page; the status bar says how many pages lost a deleted background;
  - Rename: `page.rename`; Duplicate: `page.duplicate`, and the copy is shown;
  - Copy Page as Picture: `window.copyPagePicture` for the tab's page;
  - Page Setup...: `window.pageSetup` on Page Size; Reorder Pages...: `window.reorderPages`, with two foreground pages.

  A tab drag sends `page.move {id, to}`, and each Move Up or Move Down of Reorder Pages sends `page.move {id, to, renumber}`,
  with **Update page names** setting `renumber`. The background tabs come after the others, set apart by a gap and a line, and
  are not dragged.
* The tab menu's Insert opens Page Setup on Page Properties for a page it has not made. The draft has the setup of
  the tab's page, the name `Page-N` and that page's background page.
  - OK makes the page in one undo step, `Insert Page`, and shows it. It sends one `command.batch` of `page.add {name, like,
    after}`, with `page.background` and the other tabs' commands when needed.
  - The page stands right after that tab's page. On four pages, Page-1's Insert gives the tabs Page-1,
    Page-5, Page-2 and so on.
  - On a background tab, or with Type Background, `after` is left out and the page stands after the last of its kind.
  - Cancel makes no page and no undo step.
* **Shift+F11** adds a foreground page after the last foreground page, like the page on view and with its
  background page, and shows it. The selection plays no part, and it is one undo step, `New Page`. The window sends it as
  `window.insertPage`. It is quiet with no drawing open. With a background page on view, the page has no background page.
  - `Insert > New Page`, its `Blank Page` row and the tabs' plus do the same.
  - `Insert > New Page > Duplicate This Page` sends `page.duplicate` with the page on view and shows the copy.
* The Page Properties tab has the Name box, **Type** and **Background**.
  - Name takes at most 31 characters, and refuses another page's name or "page" and digits in words.
  - Type is Foreground or Background. Background is quiet, with a tooltip, for the only foreground page.
  - Background lists None and the drawing's background pages, but the page itself and those that have it as their own.
  - The **Measurement units** list is live.
* `Insert > New Page > Background Page...` opens Page Setup on Page Properties for a background page it has
  not made. The draft starts from the page on view's setup, with Type Background, Background None and the page on view's units.
  - Its name is `Background-N` for the first N no page is called by. The name offered stays whatever Type is switched to, and
    a typed name stays too.
  - The box `Open page in new window` is clear. With it ticked, OK makes the page and then does `New Window` of the View tab. The
    second window shows the added page, and the window the dialog was opened in keeps its own. With the most windows open the box is greyed, with the
    reason `New Window` gives. `pageSetupDraft.newWindow` reports the box.
  - OK sends `page.add {name, like, background}`, then `page.background` and the other tabs' changes, as one command or one
    `command.batch` labelled `Add background page`. The page is shown.
  - If a program changed the page on view while the dialog was open, OK also sends the setup commands that give the page what
    the dialog showed.
  - A refusal is told in the dialog, and Cancel and Esc make nothing.
  - `page.add` from a script never opens a dialog, and keeps the name `VBackground-N`. `window.pageSetup {new: "foreground"}`
    opens the same draft for a foreground page, named `Page-N`.

### The action tags of a page

A page's own sheet can hold action tags, as a shape can: small buttons that open menus of the page's `Actions` rows. They stand at
their `X` and `Y` from the page's lower left corner. [Action tags](shapes.md#action-tags) and [A page's own rows](shapes.md#a-pages-own-rows)
have the rules.

## A picture of a page for a program

`page.picture {page?, max_side?}` answers a page as a PNG in base64, with its size. A program that draws can look at what it
drew. No window is needed, and no file is written.

| Param | Meaning |
| --- | --- |
| `page` | The id of a page of the active document, as `document.inspect` lists it, a background page too. Left out, it is the first page that is not a background. |
| `max_side` | A whole number from 32 to 4,096, 1,024 when left out: the pixels of the picture's longer side. |

- **What it draws** is what `file.export` draws in a PNG of the page, on white paper: the page and its background. No selection,
  grid, ruler, guide, comment or window is in it, and a hidden layer is not drawn.
- **Sizes.** The picture keeps the proportions of the page. Each side is rounded up to a whole pixel, at least 1, and neither
  side is longer than `max_side`. A Letter portrait page at 1,024 is 792 by 1,024 pixels.
- **The answer** is `{page: {id, name}, width, height, bytes, skipped, png}`. `bytes` is the size of the PNG, and `skipped` is
  what was left out or drawn by a stand-in, as `file.export` lists it. `png` is standard base64 with padding and no line breaks.
- **It changes nothing:** no undo step, no unsaved mark, no journal line and no file. The page on view and the selection stay.
- **It reads the drawing in memory and the fonts.** It opens no file and no address, so it needs no folder granted. That holds
  for an address the drawing links to.
- **The picture goes to the program that asked** and nowhere else, and DiaCraft keeps no copy. What that program does with it is
  outside DiaCraft.
- **An MCP client** uses the tool `page_picture`, which hands over the picture itself
  ([MCP server](../mcp.md#the-picture-of-a-page)).

The limits:

- A PNG of more than 4 MiB (4,194,304 bytes) is not sent. The refusal gives its size and asks for a smaller `max_side`.
- The drawing of the page has 20 seconds, 10 of them for text. A page that needs more is refused in words, and no part of it is
  sent. The counts that end a very full page early in an export are told in `skipped`, as there.
- Refused in words, with nothing changed: no document open, an id that no page has, a page with no size, a value of the wrong
  kind or out of range, and a call inside `command.batch`.

## Snapping

Snapping is one function, `diacraft_engine::snap::snap`, which the commands and the window's drags both call, with the snap and
glue settings the document holds. Every length is in paper inches. The rules are ours unless a specification is named.

### The settings

* The snap options are the flags of the file's own words: `SnapSettings` (what a shape snaps to), `GlueSettings`
  (what a connector's end glues to), `SnapExtensions` (thirteen extension lines) and the boolean `DynamicGridEnabled`.
  - A file reads each option from its bit when the word is a whole number, and from `true`, `false`, `1` or `0`.
  - A change sets or clears that flag and nothing else of the word. Bits the table does not name, and the flag 32768, are kept
    as read.
  - A word the file lacks is made when one of its options changes; 65847 is `SnapSettings` at the defaults.
  - A word that is text and not a number is left alone, and a change to one of its options is refused.
  - A word in another application's namespace is neither read nor written.
  - A save that changes one option changes the text of that word and no other byte of the part. The windows part's copies are
    not touched: DiaCraft reads and writes the document's alone.
* **The switches.** The Snap and Glue switches (`snap` and `glue`) are DiaCraft's own, kept in DiaCraft's part of the file.
  A switch is written when it is off and taken out when both are on. The writer replaces only the data the reader read, and
  none of that fails a save. A part of another version reads as the defaults and is not changed.
* **The strengths are yours, not the drawing's.** No file holds them. A drawing of an older version that holds them opens with no
  word about them and saves as it did, and they are not read. See [Strength and order](#strength-and-order).
* A blank drawing is written with `SnapSettings` 65847, `GlueSettings` 9, `SnapExtensions` 34 and
  `DynamicGridEnabled` 1. A word, or a file, that gives none reads as these.
  - Documented: `SnapExtensions` 34 (centre axes and linear extension), and the rulers and the grid on.
  - From a count over the sample files, a statistic and not any one file's values: snap to guides, connection points and
    outlines on; snap to vertices and intersections on; glue to guides and connection points on; the dynamic grid on. Snap to
    handles, the alignment box and extensions are off, and so is glue to handles, vertices and geometry.
  - The switches are on.
* **`snap.set`.** It takes any of the thirty-one options as booleans, any of the six strengths as whole numbers from 0 to 999,
  and `isometric_angles`, at most ten numbers from -360 to 360.
  - The drawing is changed and no undo step is made. A strength changes no drawing: it is the
    session's, in every drawing it has, and never your saved setting.
  - Naming nothing, or what is already so, changes nothing.
  - A bad strength or angle list is refused in words that name it and the range.
  - It fails, with nothing changed, when an option's word is text, or when a switch changes and the file's DiaCraft data is of a
    version this build does not change.

### What a command snaps

* **The `snap` parameter.** `shape.drop`, `shape.move`, `shape.resize`, `shape.place`, `connector.add` and
  `connector.reconnect` take `snap`: `true`, or `{zoom, scaling, ...}`. `scaling` is the display's device pixels to a point, 1
  when left out. Left out, `false` or `null` is no snapping.
  - The answer then holds `snap`: `dx`, `dy`, `hits`, `holds` and `marks`.
  - A hit is `{target, axis, normal?, line, anchor, shape?, point?, span?, gap?}`. The target is one of `grid`, `ruler`,
    `guide`, `alignment`, `page_margin`, `spacing`, `connection_point`, `vertex`, `handle`, `outline`, `intersection` and `glue`.
  - `held` names the shapes the command leaves held to guides.
  - The document's Snap switch off makes `snap` do nothing.
  - A zoom is a number above 0. A zoom so small that a pull of 999 points is more inches than the largest number is refused in
    words.
*
  - A drop is dropped and then moved by the snap of its box, in the same undo step.
  - A move snaps the joint box of the shapes named by its three anchors on each axis (low edge, middle, high edge), the nearest
    of the strongest kind. At most 512 shapes move with `snap`; more is refused.
  - A resize snaps only the edges it moves. A turned or flipped shape snaps along its own axes, and one whose corners are no
    rectangle does not snap.
  - A connector end given as `{x, y}` snaps as a place. On a connection point it becomes glue to it, and on an outline glue to
    [that place of the edge](connectors.md#glue-to-the-edge-of-a-shape). A vertex glues the end of a
    line and of a connector, and so does the middle handle of a side. On a corner handle the end of a line stays free.
  - Because of the three anchors, two masters of different sizes aimed at one height can land up to the grid strength apart.
    Alt turns the snap off for the drop.
* A shape that is dragged, dropped, moved or placed is pulled to guides, to the handles and outlines of other
  shapes, and to lines, by the options of `SnapSettings` and the Snap switch.
  - A box has nine places: four corners, four middles and the centre. The connection points of the moving shapes are places
    too, at most 32.
  - All of them go to handles and guide points, the nine to the nearest point of an outline.
  - A dragged shape passes the connection points, vertices and crossings of other shapes. A line's end and a drawing tool's point
    still go to them.
  - A place pulls both axes and glues nothing. A resize pulls its moved edges to lines only.
  - A connector's end is pulled by `GlueSettings` and the Glue switch.
  - Only a shape's box, its connection points and the outlines its `Geometry` sections draw are places.
  - With the defaults, a placing reads the shapes near it.
* **An end at a line or a connector.** With `snap_geometry` on, the end of a line goes onto a line or a connector within
  the strength of Geometry, to the nearest place of its path. The tip says Snap to Geometry.
  - It is the end that the Line tool draws, and that of a line on the page that is dragged. The two ends of a dimension line and of an
    arc count too when they are dragged.
  - With `glue_geometry` off the end takes the place and is glued to nothing. When the other line moves later, the end stays where it is.
  - **With `glue_geometry` on, the end of a line and that of a connector are glued there**, as to the side of a rectangle, whatever is on
    under Snap to. The tip says Glue to Geometry.
  - **At an end and at a corner of the path it glues nothing.** The end that is let go there stays there, free.
  - An end is glued to no line that hangs on its own line, directly or through others, and to none whose layers allow no glue.
  - A path is an outline in the [order](#strength-and-order): a connection point, a vertex, a handle, a crossing or a guide point in
    reach goes before it, and of a path and an outline the nearer wins.
  - **With `snap_vertices` on, the ends and the corners of the path are vertices** within the strength of Points, and go before the path
    as those of a shape do, glue to the path too. The end is free there, and the tip says Snap to Vertex. The bends of a route are
    corners. An arc and a curve have their ends alone.
  - **They pull every end**, not that of the Line tool alone: the end of a connector, drawn or dragged, and both ends of an arc and of a
    Freeform or Pencil stroke that is one line. What a shape takes of a connector's end goes first, and so does glue to the path.
  - Where a line crosses an outline is no crossing for `intersections`.
  - The path of a connector is its route, and a line jump is no part of it. An arc and a curve count as they are drawn, and so does
    every other shape with two ends, as a dimension line. The members of a group count as for the snap to shapes.
  - A line that draws no line, one on a layer that is hidden or lets nothing snap to it, and a section with `NoSnap` 1 pull nothing.
    Nor does the line that the stroke goes on from.
  - With Glue to connection points on, a dragged end is glued to the line by that box.
    To the outline of a shape it goes by the boxes of Glue to alone.
  - To the path itself the boxes under Snap to pull no end of a connector and no point of another drawing tool. A dragged shape passes a
    line.
  - A program asks with `connector.reconnect` and `snap`, or with `snap.at` and a place, where `ids` name the line whose end it is. The
    place alone asks by the boxes under Snap to. With `connect` it asks by those under Glue to, and for the ends and the corners by
    `snap_vertices`. Neither that line nor one that hangs on it pulls the place.
  - **Cost.** The paths are read once for a page, as the box round a turned shape is, with the same budget. A question
    looks at the 512 lines nearest by their boxes. What is left out sets `truncated`.
* With `alignment_box` or `dynamic_grid` on, the edges and middles of the shapes within 2 inches, the nearest
  64, are lines. `dynamic_grid` adds the page margins and equal spacing to a neighbour within 4 inches. Each hit says how far
  the aid reaches (`span`) and the gap.
  - The lines are for shapes that are moved, resized or dropped. A corner or an end that is drawn or dragged meets none of them.
* With Snap and the dynamic grid on, a shape dropped from a stencil on an empty page takes the middle of the page, across and
  up and down, each direction by itself. It does so when its own middle is let go within the Extensions strength of it, 13 pixels at
  the start.
  - The page is empty while it holds no shape and no guide of its own. Shapes of its background page do not count.
  - In a direction that the middle takes, it wins over the grid, the ruler and the margins, and the answer has no hit and no mark
    for it. The other direction snaps as any drop does.
  - `shape.drop` with `snap` and the ghost of a drag from the Shapes window do so. A shape that is moved, a page-sized frame and a
    drop in the window of a group do not.
* A page with `InhibitSnap` 1 snaps to its ruler and grid only; a connection point still glues. `NoSnap` 1 on
  a `Geometry` section leaves its path out of the vertices, outlines and intersections. The members of a group are targets,
  unless Snap to member shapes is clear in the group's Behavior.

### Strength and order

* A target pulls from as many screen pixels as its kind's strength. The six strengths are your
  settings, not the drawing's, from 0 to 999. They hold in every drawing, in those that are open, and at the next start. In the
  window, OK of the Snap & Glue dialog keeps them ([`[snap]`](../architecture.md#the-persons-settings)). A program's `snap.set`
  changes them for its session alone, and `diacraft-cli` without a window has the defaults. A kept value that is no whole number
  from 0 to 999 falls back to its default:
  - `strength_ruler` 4 (ruler subdivisions), `strength_grid` 5, `strength_guides` 10;
  - `strength_points` 10 (connection points, vertices, handles), `strength_geometry` 8 (outlines, intersections);
  - `strength_extensions` 13: alignment, page margins, the middle of an empty page, equal spacing, equal sizes and the extension lines.

  A target pulls only when its distance on the screen is within its strength, so 0 pulls only what lies on it. A turn's match
  of another shape's angle keeps its 6 pixels. Where several pull, the kind that stands first wins over a nearer one that stands
  later. A place pulls both axes; a line pulls one.
  - **A dragged shape:** guide point, guide, handle, outline, alignment line, grid, ruler. Where a guide takes one axis, a handle
    in reach still gives the other its place, and without one the lines do. An outline gives nothing beside a guide.
  - **A line's end and a drawing tool's point:** connection point, vertex or extension point, handle, intersection,
    guide point, outline, guide, alignment or extension line, grid, ruler.
  - The hit of a handle beside a guide has an `axis` and a `line`, and no `at`.
* A strength is how far its kind reaches, never where it stands. A kind in reach wins over every kind after
  it, and a kind out of reach is left. A guide 1.6 pixels off wins over an alignment line however far Extensions is moved, and a
  guide 15 pixels off, with Guides at 30, over a handle 2 pixels off.

### The grid

* **The grid.** It is the one the reference application draws at 100% and 125% display scaling, as measured. Grid density 8, 4
  and 2 are Fine, Normal and Coarse; any other density but 0 reads as Normal.
  - An axis has a major pitch and a finest pitch, both values of the ladder of the page's drawing unit. The ladder is 1, 2 and 5
    times a power of ten for most units. For fractional inches it is halves under an inch and 3 in above it. For feet and
    inches it is 6 in, 3 in, 1 in and halves under a foot, and 2 ft above it.
  - The major is one unit while a unit is 28.8 to 288 points on the screen, else the nearest ladder value inside that range.
  - The finest is the smallest step that divides the major at least a threshold apart. The threshold is 9.40 points (Fine) at
    125% scaling and 9.744 at 100%, or 9.44 and 9.80 when the next coarser step is more than 2.25 times it. Normal is twice
    Fine, and Coarse is 38.4 at 125% and four times Fine's at 100%.
  - A fixed grid (density 0) is the origin plus multiples of the spacing, thinned where lines would be under 3.5 device pixels
    apart. A spacing of 0 draws, and snaps to, no line.
  - So a Letter page in decimal inches shows 0.1 in lines in majors of an inch at 100% zoom on a 125% display. A fractional-inch
    page shows eighths.
* **The lines drawn.** The window draws the lines under the shapes, on the page only, in view only. The majors are gray 218;
  the finer steps are 228, 233 and 240 by their place in the major. Each line is one device pixel wide, the same in the light and
  the dark theme.
* **Snapping to the grid.** A drag, a drawing tool and an arrow key snap to every line drawn, the finest too. The window sends
  `snap: {scaling}` with every snapping command, so the grid snapped to is the one drawn. The zoom is 96 points to the paper
  inch at 100%.

### Words of `snap`

* **The words.** `snap.at` and every snapping command tell the same `marks`: lines with the shapes they run to, equal gaps with
  their lengths, sizes and angles, each with a label.
  - `lock` (`shape.move`, `"x"` or `"y"`): the move keeps to that page axis to the bit, and the free axis snaps to everything
    a free move snaps to. A place on a line the box travels along pulls it.
  - `nudge: {tick}` (`shape.move`): one press of an arrow key. A guide, a ruler tick or a grid line stops
    it however far. Lines and places of other shapes and page margins do not. With nothing ahead it moves
    by `tick`.
  - `view: [x0, y0, x1, y1]` (any snapping command; `shape.resize` reads it): a width or height stops at that of a shape in view.
  - `guides_shown` (any snapping command, true or false): whether the guides show in the window that sends it. A window says it when its Guides box is not what the drawing keeps. A hidden guide
    pulls and holds nothing anew.
  - `keep: "proportions"` (`shape.resize`): a corner keeps the proportions; a side keeps the opposite side, and the other axis
    grows about its middle.
  - `radius` (`shape.rotate`): how far the pointer is from the pin, for the pull of another shape's angle and the handle's step.
  - `hovered` (`connector.reconnect` and `snap.at`): the shapes the pointer came near ([SNAP-EXT](#extension-lines)).
* **Refusals.** A word of another command, a drop sent `lock` for one, is refused in words that name the command's words. A
  `view` that is not four numbers, a `keep` other than `"proportions"`, a `nudge` with two directions or a `tick` of 0, and a
  turn with no `radius` are refused. A resize with `keep` whose proportions are a ratio of millions is refused.
* **`snap.at`.** It takes a place (`x`, `y`) or a box (`left`, `bottom`, `right`, `top`). The list `ids` names the shapes
  that move, which are never targets, and `connect` makes the place a connector's end. It also takes the commands' words:
  `edges` (the box is a resize), `keep`, `lock`, `nudge` (`{direction, tick}` with a box), `view` and `rotate` (`{angle, radius}` with one id). Its `holds` are the
  guides a box would be held to, each `{guide, axis, anchor, cell}`. It refuses `connect` beside a box, `edges`, `nudge`,
  `keep` and `rotate`.
* A shape turned by other than whole quarter turns lines up by the level and upright box round the paths it
  draws. A group uses its members' paths, and a picture its corners.
  - The page builds those boxes once, under a budget: 2 MiB of constructor text, 65,536 points, 262,144 path elements and 80
    million of spline work.
  - A shape the budget cannot pay for, one that draws no path and a group of more than 256 shapes keep the box round their
    corners. `snap.corner_boxes` counts them.
  - The handles of a turned shape stay those of its own box. `snap_handles` and `glue_handles` pull to each of them, also where it
    stands outside the box round the paths, as the corners of a turned ellipse do.
* One turned shape that `shape.move`, `shape.place` or `snap.at` snaps also lines up its own
  sides. They meet the like sides of shapes turned the same way or by quarter turns from it. A guide that is neither level nor
  upright pulls no shape, turned or not, and no shape is held by a drop or a move onto it.
  - A hit on such a line has no `axis` and a `normal`, the angle of the line's normal in degrees.
  - A `shape.resize` of a turned or flipped shape snaps in its own axes. So does one of a member of a turned or flipped group. The
    box it comes to is `snap.frame` (`centre`, `width`, `height`, `angle`).
  - No hold is written for a member of a group.
* A line mark runs from the nearest shape on one side of the box to the nearest on the other.
* **`truncated`.** It also says that a turned target was lined up by the box round its corners because the page budget ran out.

### Extension lines

* **SNAP-EXT.** With Snap and `snap_extensions` on, a drawing tool's place is pulled along lines that run out of the shapes the
  pointer came near, for the `ext_` options that are on.
  - **Sources.** A source is the segment the pointer came within the Extensions strength of, or a shape whose alignment box it
    was in or near. The last three stay; the oldest gives way first, and one whose line the pointer is on is kept.
    A connector, a guide, a shape that draws no line, a shape on a hidden or non-snapping layer and a moving shape are never
    sources. A line has no alignment box.
  - **Lines.** A source gives the sides and centre axes of its box, and the tangent where the pointer was nearest a curve. A
    segment runs on from its nearer end, and an arc runs on as its ellipse, with its centre. There are also the
    perpendiculars at the end and the middle, the level and upright lines through the end, and one line per isometric angle.
  - **Pull.** A tangent pulls from 2 pixels past where it touches. The place goes to the nearest point of a line
    in reach, or to its crossing with another extension, an alignment, a guide or (with `intersections`) an outline. Extension
    points rank with vertices and extension lines with alignments.
  - **Answer.** A hit has `target` `extension` or `extension_point` and `option`. A mark is `{mark: "extension", option, points,
    shape, hit}`, with a 60-pixel stub for each other line of the newest source.
  - **Cost.** A look reads the outlines of at most 16 shapes and weighs at most 4,096 pieces of them.

### Container rooms

* With Snap and the dynamic grid on, a box that is dropped, moved or sized is pulled to
  the room of the container it would join or is in: the innermost whose box holds its middle.
  - The room is the container's box less its heading's strip and its margin. Its four sides pull the box's matching sides, and
    its two middle lines the box's middles, from the Extensions strength.
  - A dashed line marks it across the room and ends at the room's sides, never on the heading or the border. The hit is
    `page_margin` and names the container in `shape`.
  - Of two lines in reach the nearer wins; at one distance the container's, and a guide outranks both.
  - Lists, lanes, phases, lane frames, locked containers, turned or flipped containers and ones too small for their heading give
    no room. A connector's end takes no room.
  - A page reads at most 2,048 containers; past that the answer says `truncated`.

### Cost

* The grid, the ruler and the guides cost arithmetic and one pass over the top-level shapes; a guide past the
  1,000th is counted and not read. The other shapes' targets use an index of every top-level shape of the page, and a
  query looks at most at 64 of them. A cap that is met sets `truncated`.
  - A gather visits at most 4,096 bucket entries, from the middle outward, so the shapes farthest from the pointer are the ones
    left. A query makes at most three gathers.
  - At most 4,096 target points and 16,384 pieces of outline are weighed, from at most 16 outlines and 64 pairs of them.
  - A `Connection` section of more than 256 rows, a `Geometry` section of more than 400 (at most 64 sections of a shape) and a
    guide's of more than 8 are skipped. Rows are counted over the shape, its master and the styles before any merge.
  - A query's `Geometry` rows come out of its 4,096 points, and its `Connection` rows out of 1,024. A shape the budget cannot pay
    for is a target by its box only.
  - A shape with more than 64 `Geometry` sections (a guide: 16) is not listed.
  - The outlines share one budget: 128 KiB of constructor text, 4,096 points, 16,384 path elements and 5 million multiplications
    of spline work.
  - A curve is flattened only when it is cheap: one past a million inches, out of reach, or estimated at more than 4,096 pieces
    is left out.

### Snapping in the window

* **Drags.** The window snaps nothing by itself. Its drags send their command with `snap: {zoom, scaling}`: a move is
  `shape.move`, a resize `shape.resize`, a drop `shape.drop`, a connector's free end `connector.add` or `connector.reconnect`.
  A drag ended without `snap` writes the pins, and a held shape is released. `ui.inspect`'s `lastSnap` keeps
  the last `snap`.
* **The preview.** It asks the same question first, through the functions the commands call, so it shows where the release
  lands.
  - The window keeps the page's snap read for the revision, so a pointer move costs one query.
  - Shift on a move is `lock`. A resize keeps a corner's proportions, and a side's with Shift. The rotation handle sends
    `shape.rotate` with `snap: {zoom, radius}`.
  - A drop snaps the box the drop will make at the pointer, with the master's connection points, and the drop is the ghost. A
    release before the reader has answered is sent without `snap`, where the ghost was.
  - An arrow key is `shape.move` with `snap: {nudge: {tick}}`, one tick of the ruler at the zoom. Shift with an arrow key is a
    plain move of one screen point. Past 512 shapes, an arrow key moves one tick without `snap`. While Scroll Lock is on, an
    arrow key sends nothing and [scrolls](window.md#scrolling).
  - Every snapping command is sent the window's `view`.
  - The page's index is built on a thread of the window's own, so the first frames of a drag on a big page go without `snap`.
    The command that sends the release finds that page ready. A drop makes it ready from the document as it is before the edit.
  - A length is sent rounded to a millionth of an inch.
  - The preview draws the engine's `marks`. A guide pulled to is lit across the drawing area. Another line is dashed from the
    dragged shape to the nearest shape on it. A place is a ring, an equal gap a double arrow with its length, and sizes and
    angles have labels.
* **The tip.** While a drag holds a point near something it can take, a small tip at the pointer names it.
  It shows while Show other ScreenTips is on, and it goes with the snap.
  - **Glue** says that letting go glues: Glue to Connection Point, Glue to Vertex, Glue to Handle and Glue to Geometry. A moved
    shape that a guide would hold says Glue to Guide.
  - **Snap** says that the point only takes the place: Snap to Vertex, Snap to Endpoint, Snap to Midpoint, Snap to Center, Snap
    to Geometry and Snap to Alignment Box.
  - The grid, the ruler, an extension line, a crossing, a matching gap and a handle where an end would stay free have no tip.
    Snap to Alignment Box shows with Alignment box ticked, not for the lines of the dynamic grid.
* **The keys.** **Alt** held turns snapping off for the drag. A drawing tool's end that is on a connection point still glues,
  and so does one on an edge or a corner whose box of Glue to is ticked.
  **Shift** holds a move to one axis and keeps a resize's proportions. Where the snap would break that, the move or resize goes
  without `snap`, and no hold is written.
  - A Ctrl copy-drag snaps its box as a move does, and sends the distance to `shape.duplicate`.
  - The Text tool's box and the Text Block tool's drags snap a place.
  - Past 512 shapes, a move goes without `snap`.
* **The Snap & Glue dialog.** The Visual Aids group's launcher and **Alt+F9** open it (`window.snapGlue {tab}`). It is the one
  place that holds the Snap and Glue switches.
  - **General** has four boxes at the top: Snap, Glue, Dynamic grid and Drawing aids
    ([the drawing tools](draw.md#the-drawing-tools-in-the-window)). Then come the lists of what a shape snaps to and what a
    connector's end glues to. An end pulled to an edge, a corner or a middle handle is glued there while its box under Glue to is
    ticked. Otherwise it stays there with no glue.
  - With Snap clear, Dynamic grid, Drawing aids and the Snap to list are gray and keep their ticks. With Glue clear, the Glue to
    list is gray in the same way, and the rest stays live.
  - Drawing aids is the person's, so OK sends `window.drawingAids` for it. `snap.settings` answers it in the window as
    `drawing_aids: {on, in_drawing: false}`.
  - **Advanced** has the thirteen extension lines and the box **Isometric angles (deg)**. Then **Snap strength** has six rows,
    each a slider from 0 to 30 pixels and a number box from 0 to 999. A box takes three digits, so 1000 typed is 100.
  - A box that is no whole number from 0 to 999 is outlined, and OK is refused in words that name the row. The dialog stays open
    and keeps what was typed.
  - Every box starts from `snap.settings`, and the strengths from your settings. OK sends one `snap.set` with what changed, and
    nothing when nothing did. It gives the session the strengths shown, and keeps a changed one in your settings. Cancel and
    Escape send and keep nothing, and Enter is OK while no control has the keyboard.
  - A refusal, such as an option whose word in the file is text, is said in the dialog, which stays open.
* **Visual Aids.** **Dynamic Grid** is the document's `dynamic_grid`; a press sends one `snap.set`.
  - **Connection Points** is a window setting (`view.connectionPoints`). On, the connection points of up to 300 shapes in view
    are marked; off, only while the Connector tool is on or an end is dragged. A section of more than 256 rows shows no points,
    and a frame marks at most 4,096.
  - An opened file takes it from its drawing window's `ShowConnectionPoints`, off where it has none. A blank drawing starts it
    off, with the grid, the rulers and the guides on.
  - The reference app starts it on, and with it off shows only the point under the pointer. DiaCraft differs on purpose, so that
    an empty page is clean and the Connector tool shows every place that it can join.
  - **Snap** and **Snap to Grid** are check boxes of DiaCraft's own. They read the document's `snap` and `grid` options, and a
    press sends one `snap.set` the other way. Snap to Grid is the dialog's Grid box alone, so ruler subdivisions still pull.
  - The status bar's Snap mark shows the same switch, and its click sends `snap.set {snap}`.
  - All are quiet with no drawing open.
* **The Glue switch in the window.** The window's pick of a connection point or a whole shape under a connector's end takes
  nothing with the Glue switch or `glue_connection_points` off. The end is then free and snapped as a free end.
  - Inside a shape, the whole of it is taken only with glue to connection points on.
  - At a corner a connector's end is glued to a point there with Shape vertices ticked. With that box clear it takes the whole of
    the shape by any other box under Glue to.

## Guides

* A guide is a page shape of `Type="Guide"` with one `Geometry` section holding an `InfiniteLine` row, an `Angle`,
  `Width` and `Height` 0, and `NonPrinting` and the three `ShapePermeable` cells 1. `guide.add` makes it level or upright, `Angle` 0 or a
  quarter turn, and `guide.move` with `angle` turns it to any angle.
  - The renderer leaves it out, and a page's extents do not count it. Routing does not take it for an obstacle.
  - A guide read from a file counts at any angle. It is level or upright when its line lies along an axis, within a thousandth of a
    radian. A save keeps its `Angle`, its size and its `InfiniteLine` row.
  - `guide.move` with `at` moves the pin of a level or an upright guide by the difference, and with `x` and `y` puts the pin of any
    other there. A guide's `Angle` is written to thirteen places.
* A guide point is a guide shape with `PinX` and `PinY` at the point, `Width`, `Height`, `Angle`, `LocPinX` and
  `LocPinY` 0, and no `Geometry` section. A `Guide` shape read from a file is a point when it has no `Geometry` section and its
  `Width` is 0; any other is a line. VSDX, `.diacraft` and `.odg` saves keep points. The renderer and the exports leave them out.
* A shape's centre, corners, side middles and moving connection points snap to a guide point on both axes,
  under the Guides option and strength. A guide point goes before a line guide, and before other shapes' handles and outlines.
  - With glue to guides on, a box that rests with its centre, a corner or a side middle on the point is held to it on both
    axes. Its two alignment cells are the point's own pins, `Sheet.<id>!PinX` and `Sheet.<id>!PinY`. Each has a `Connect` row, to `PinX` with
    `ToPart` 1 and to `PinY` with 2.
    With the upper left corner on the point these are `AlignLeft` and `AlignTop`, `PinX` is `AlignLeft+LocPinX` and `PinY` is `AlignTop-Height+LocPinY`.
  - It follows the point and is released as from a line guide.
* With the Glue switch and `glue_guides` on, a box that the snap pulls to a guide on an axis is held to it.
  `shape.drop`, `shape.move`, `shape.resize` and `shape.place` hold; `snap.at` only tells.
  - A shape is held when its own edge or middle on that axis is on the guide, within a millionth of an inch.
  - A connection point on the guide holds nothing.
  - It must be a top-level 2-D shape, not a guide, and with no `GUARD` on its pins or alignment cells.
  - A guide whose line misses its pin by more than a millionth of an inch holds nothing.
  - **What is written**, in the command's undo step: the glued alignment cell of the axis and part (`AlignLeft`, `AlignCenter`,
    `AlignRight`; `AlignBottom`, `AlignMiddle`, `AlignTop`) is `INTERSECTX` or `INTERSECTY` of the guide's pin and angle. At a
    crossing of two guides, the upright guide comes first in both cells.
  - The other axis's middle cell is the other function; the four other cells are `_MARKER(1)`.
  - `PinX` becomes `LocPinX+AlignLeft` or the like, and `PinY` follows its axis's cell.
  - **A turned shape** is held by the box that the snap aligns it by, and the fixed place is the middle of that box.
    Each pin is its cell plus a fixed length in drawing units, such as `AlignLeft+0.5 DL`. Another size and a further turn leave the
    pin, the lengths and the row as they are, so the held side may come to stand beside the guide. Where two guides cross, the
    upright one holds it alone, with one row. A guide point holds it on both axes.
  - **A flipped shape** that is not turned keeps its size in its pins, with the signs turned round on the axis of the flip: `PinX` is
    `AlignLeft-LocPinX+Width`, `AlignCenter-LocPinX+Width/2` or `AlignRight-LocPinX`, and `PinY` is the like. One that is turned too
    has the fixed lengths.
  - There is one `Connect` row for each glued cell: `FromPart` 1 to 6, `ToSheet` the guide, `ToCell` `Angle`, `ToPart` 4. Those to a
    guide point are.
  - **Following.** A write to a guide's `PinX`, `PinY` or `Angle` moves the shapes it holds, and their connectors are routed
    again. A turned guide carries its shapes to the foot of the line square to it.
  - A resize with `snap` keeps a hold whose edge stays on the guide. `shape.size` keeps the pin's formula.
  - On Auto Size growth, the guides carry the shapes held to them.
  - **Read and kept, never written:** the share form, and a shape with one guide cell and no row.
* With the Glue switch and `glue_guides` on, the end of a line or a connector let go on a level or an upright guide is
  held by it. The Line and Connector tools, a drag of an end, and `connector.add` and `connector.reconnect` with `snap` do so.
  `shape.draw` takes the guide by its `ID` (`begin: {guides: [7]}`).
  - **At the end or a corner of another line no guide holds it** while `snap_vertices` is on. It goes to that vertex and is free there,
    whatever draws it. When the guide moves, the line that it holds goes along and the end stays.
  - A line in a group stays free. A connector is routed again when its guide moves, and leaves the guide as it leaves a free place.
    Split by a shape, it stays held at its far end.
  - **What is written**, in the command's undo step: both cells of the end are `INTERSECTX` and `INTERSECTY` of the guide's pin and
    angle and of the place where the end stopped, square to the guide. There is one `Connect` row for each cell: `FromPart` 7 and 8
    for a begin, 10 and 11 for an end, `ToSheet` the guide, `ToCell` `Angle`, `ToPart` 4. The guide gains no connection point.
  - Where an upright and a level guide cross, the end is held by both, and each cell names both.
  - The end follows its guide, and the other end stays. It is free when it is let go elsewhere, when its one guide goes, and when the
    line is put in a group. Where two guides held it and one goes, the other holds it alone. A copy is free. A move of the line takes the end that is not held.
  - The answers say `{guides: [ids]}` for a held `begin` or `end`. A guide deleted with `shape.delete` takes no line along.
* On a guide that is neither level nor upright, the end of a line or a connector goes to the foot of the square line from where it was
  let go, within the Guides strength, and is glued there. A place, and a level or an upright guide, that takes the end goes before it.
  - The glue adds a connection point to the guide, and the end is glued to it as to any point: `FromPart` 9 or 12, `ToCell`
    `Connections.X<n>`, `ToPart` 100 and the point's number. It is the `AutoGen` 1 row, in one step with the glue.
  - `snap.at` with `connect` tells the same place.
  - The row's `Y` is `Height*0`. Its `X` is `Width` times the share of the width where the point stands. On a guide of width 0, as
    DiaCraft's own are, it is a plain length: the distance along the guide from its pin. The end keeps that distance as the guide moves
    and turns.
  - The row goes with the last end on it, in the same step, and Undo brings it back.
* The end of a line let go on a guide point is held by the point, under the switches. It goes along with the
  point in both directions, and the other end stays.
  - **What is written**, in the command's undo step: the X cell of the end is the point's own `PinX`, `Sheet.<id>!PinX`, and the Y cell its
    `PinY`. There is one `Connect` row for each cell: `FromPart` 7 and 8 for a begin, 10 and 11 for an end, `ToSheet` the point, `ToCell`
    `PinX` with `ToPart` 1 and `PinY` with 2. The point gains no connection point.
  - **The end of a connector is not held.** Let go on a guide point it lands there with plain numbers, and it stays when the point moves.
    One that an opened file glues to a guide point keeps the glue until that end is dragged.
  - It has its place in the order: a connection point, a vertex, a handle or a crossing that pulls the end goes before it.
    An outline, the path of another line and the line guides through it come after.
  - A vertex that stands on the point itself, as the end of another line that the point holds, leaves the end to the point. So several
    lines can end at one guide point.
  - In the window, with Glue to connection points on, an end that is dragged onto the path of a line is glued to that line,
    also beside a guide point.
  - `shape.draw` takes the point by its `ID`, alone. The answers say `{guides: [id]}`.
  - The end is let go as from a line guide, and stays where it is when the point goes.
  - A `Connect` row from the end to the point says that it is held, whichever part of the point the row of a file names.
* **A guide that a person places or drags snaps to the grid or to the ticks of the ruler.** With Snap on and Grid ticked
  under Snap to, it stands on the nearest line of the grid that is within the Grid strength of where it is let go. With Ruler subdivisions
  ticked it stands on the nearest tick that the ruler draws, within the Ruler strength. A line of the grid in reach goes first. Alt held
  turns both off.
  - It holds for a guide out of a ruler, for a level or an upright guide dragged later, and for a guide point, each direction by itself.
  - The guide and its tag show the place while the button is down.
  - Shapes and other guides pull no guide.
  - Several guides dragged together go by the distance of the one under the pointer. When that one is neither level nor upright, they
    go as far as the pointer.
  - The arrow keys, `guide.add` and `guide.move` put a guide where they say.
* **The guides of the background pages pull a shape on the page in front,** by the same box and strength as its own, along
  the whole chain of backgrounds. They are not seen there and hold nothing, so moving one later moves no shape. The arrow keys and Align
  pass them over, and the shapes of a background page pull nothing.
* A hidden guide, with the Guides box of View, Show clear, pulls what is dragged and holds nothing anew: no shape and
  no end. What it held before it was hidden stays held, goes with it, and is let go as ever.
* A shape dropped, moved or placed with `snap` is pulled to a line guide by each of its connection points,
  under the Guides option and strength.
  - A side or a middle wins over a point at one distance.
  - **It snaps and is not held.** The shape lands with the point on the guide, `PinX` or `PinY` is a number, there is no `Connect`
    row, and the shape stays when the guide moves. Only a side or the middle holds a shape.
  - A file may hold a shape by a point: the glued cell is then the guide's `INTERSECTX(...)` or `INTERSECTY(...)` less the
    point's place, `-Connections.X<n>`. The cell is kept as any formula, and the shape follows its guide. Any move of the shape
    releases it where it stands. A page that grows or gets smaller on the left or the bottom carries the shape with its guide,
    and it stays held.
  - A key press, a turned shape, a connector's end and a resize pull no point.
  - At most 1,000 guides times 32 points are weighed, once for each call.
* A guide cell is an alignment cell whose formula names a shape with `Sheet.<id>!`. After any edit, a shape
  whose `PinX`, `PinY`, `Angle`, `FlipX` or `FlipY` the edit wrote is judged:
  - **kept** while each pin still reads its axis's guide cell, also when a shape that was turned when it was held is turned further;
  - **let go by a turn**, when it was not turned when it was held: its rows go and its cells stay, so it still goes along with the
    guide. A turn back does not bring the rows back, and any move of the shape releases it;
  - **flipped**, it is written again as it stands when the part that was held is still on its guide, and else **released**;
  - **written again** where it is, when the part that is held is still on the guide's line, and the glued cell is the guide's
    function alone or holds the line's place;
  - else **released**.

  A released shape loses its rows, and each guide cell holds its value with no formula, so the shape does not move. So a move
  off the line releases; a nudge along the guide does not. Every copy of a held shape is released. Grouping a
  guide releases its shapes first. A guide that goes, by `shape.delete`, `edit.cut` or `guide.delete`, releases the shapes
  held to it where they are, in one walk of the page.
  - **Where two guides cross and one of them goes,** the other holds the shape or the end alone, where it is, as if it had been let go
    there on that guide. So does a guide that goes into a group. One Undo brings both holds back.
  - A shape that has no row, as one turned after it was held, is let go whole. So is a shape that the other guide would move.
* **`guide.delete`.** It takes one guide or several (`ids`) of one page. It refuses nothing for a shape held to a
  guide: the guide goes and the shapes stay where they are, released. One Undo brings the guides and the hold back. With `ids`
  the whole is refused if one is not a guide of the page.
* **`guide.move` with `ids`.** It moves several guides of one page by `dx` and `dy`. A point moves by both, a line
  across its own direction only, and a line that is neither level nor upright by both. The arrow keys send it with `keys: true`. A guide whose formula follows the others that move
  keeps it. One that the recalculation leaves off its place is written the place as a number, and so stops following, unless its
  lock holds the axis.
* **A locked guide.** `guide.move` with `ids`, `at` or `x` and `y` does not write an axis that the guide's `LockMoveX` or
  `LockMoveY` holds.
  - A move that the locks hold to nothing fails in the words of `shape.move`, and changes nothing.
  - Among several, the held guide stays, the others move, and the answer names it under `locked` with `says`.
  - A held guide keeps its formula. It moves with the guides it follows when they all move.
* **`guide.move` with `pin`, `angle` or `orientation`.** Size & Position sends these to a line guide, each one step `Size & Position`.
  - `pin` is `{x, y}` in inches, either left out, and writes plain numbers. Across the guide it moves it, and the shapes held to it
    go with it. Along the guide it moves nothing on the page. A guide that is neither level nor upright moves by both.
  - An axis that `LockMoveX` or `LockMoveY` holds is not written, and the answer says so. A cell whose formula follows
    other guides, as an inner guide of a distribution has, is refused.
  - `angle` is in degrees, counterclockwise from level, and turns the guide about its pin. `orientation` `horizontal` or `vertical`
    is 0 or 90 degrees. A guide that has the angle already is left. `rotated` writes nothing. It is a step all the same, but for a
    guide that is rotated already. `LockRotate` refuses a turn.
  - Shapes and line ends held to a guide that turns stay held. Each keeps the place where it was glued, and stands at the foot of the
    line from there square to the guide.
* **Guides in the window.** They show while the View tab's **Guides** box (`view.guides`) is on, a setting of the drawing's
  window kept by a save. A hidden guide is not drawn or taken hold of. It still pulls, and holds nothing anew.
  - A drag out of the top ruler adds a horizontal guide where it is let go, out of the left ruler a vertical one, on a line of the
    grid in reach. A drag let go over the ruler or outside the drawing area makes nothing.
  - A press on a guide where no shape is selects it, and its drag sends `guide.move` with the held shapes previewed. A locked
    guide stays where it is, and the status bar says why.
  - With guides selected alone, an arrow key sends one `guide.move` with `ids`, one tick of the ruler at the zoom, and Shift with it one
    screen point. A level or an upright line moves across its own direction only. A guide is not snapped by a key.
  - A key that moves nothing makes no step and says nothing.
  - With shapes and guides selected together, the keys move both by the same step in one `guide.move` with `shapes`, and no shape is snapped. A shape held to a moved guide goes with it once.
  - When no selected guide moves that way, as a level guide under Left, the keys move the shapes as they do without guides.
  - What the guides selected with shapes go along with is said once, in [Shapes and guides selected together](#shapes-and-guides-selected-together).
  - Delete on a selected guide sends `guide.delete`, with no prompt.
  - A drag from the corner where the rulers meet adds a guide point, drawn as a small cross. A click on the cross selects
    nothing, and Tab does not reach it. Select by Type with Guides selects every guide of the page.
  - Select All takes the guides with the shapes: those a click could select, so none on a hidden or a locked layer, and none with **Guides** cleared.
  - A drag with Ctrl held (Command on a Mac) moves a ruler's zero and makes no guide: from the top ruler the zero along x,
    from the left ruler the zero along y, from the corner both. Ctrl is read at the press. A dashed line in the guide's
    colour crosses the drawing area where the zero will go, with a tag that reads the place from the old zero. The zero goes
    where the pointer is let go: it is not snapped. Let go over a ruler or outside the drawing area, or
    pressing Escape, changes nothing, and so does a program that shows another page during the drag.
  - A double-click on the corner puts both zeros back at the page's lower left.
  - Each gesture is one `page.ruler_grid` with `grid_follows`, one undo step, Ruler & Grid. A page that is there
    already gets no step.
  - Another page on view lets the selected guides go, as it lets the shapes go.
  - With several guides selected, a drag of one moves all by the same offset, one `guide.move` with `ids`. Shapes selected with
    them stay.
  - Size & Position shows one selected line guide: X and Y (its pin), Angle and Orientation, and no size. A guide point shows X and
    Y, which move it. Several guides show quiet boxes.
  - **A guide that is neither level nor upright** is drawn across the drawing area through its pin. A click anywhere on the line
    selects it, and it shows no handle. A drag puts its pin where it is let go, after the snap of a place, and keeps its angle: one
    `guide.move` with `x` and `y`. Several guides move by one offset.
  - Selected alone or with others like it, it goes the arrow key's way by a step that depends on the zoom. The step is 1/60 inch from
    50 %, 1/88 from 75 %, 1/48 from 100 %, 3/176 from 150 %, 1/48 from 200 % and 1/960 from 400 %. Under 50 % it is 1/60. The step
    for a zoom between two of these is DiaCraft's choice.
  - Shape Data says how many guides are selected, and the status bar `Guide point at ...` for a point.

### Shapes and guides selected together

Select All and Select by Type leave shapes and guides selected together. This table says for each act whether the guides go along.

| Act | The guides go along | What happens |
|---|---|---|
| Delete | yes | One `shape.delete` of all of them, one undo step |
| Arrow keys | yes | One `guide.move` with `shapes`, one undo step |
| A drag of the shapes | yes | One `guide.move` with `shapes`. The drag does not snap to the guides it carries |
| Copy, Paste, Duplicate, a drag with Ctrl | yes | The copies hold a second guide or point beside the shapes, by the same step, on another page or drawing too |
| Cut | yes | The guides go with the shapes. A shape that stays is let go where it is |
| Format, Arrange, Group | no | The command takes the shapes, and none is refused for the guides |

- A drag moves an upright guide across only, a level one up and down only and any other guide both ways. A drag from a selected guide point on a selected shape moves everything selected.
- Size & Position shows no boxes while shapes and guides are selected together.
- The other forms on the system clipboard, a picture and text, say nothing of a guide.

The window decides this in one place, `crates/ui-egui/src/edit/drags/together.rs`.

## Ruler & Grid

`page.ruler_grid_settings` and `page.ruler_grid` are the **Ruler & Grid** dialog's commands. The dialog opens from the View tab's
Show launcher, or `Grid > Grid Settings...` in the blank drawing area's menu. They read and write the page's ten `Ruler & Grid`
cells, per axis: the grid's kind, minimum spacing and origin, and the rulers' subdivisions and zero. Every length is in paper
inches.

* Grid spacing Fine, Normal, Coarse and Fixed are `XGridDensity` 8, 4, 2 and 0. Subdivisions Fine, Normal and
  Coarse are `XRulerDensity` 32, 16 and 8; the rulers have no Fixed. A density is read as it is drawn: a grid's 0 is Fixed, 2
  Coarse, 8 Fine and any other Normal; a ruler's 32 is Fine, 8 Coarse and any other Normal. A cell the page lacks reads Fine and
  Fine and lengths of 0.
* A minimum spacing is 0 or more, and a fixed grid needs one above 0, checked on an axis the call names. An
  origin and a zero may be negative. Every length is within 1,000,000 drawing inches. An unknown word, a ruler of `fixed`, a
  length out of range, a missing page and a call that names no value are refused in words.
* Only a value that differs from what the page reads is written, within a billionth. A density is a plain
  number, and a length takes the page's drawing unit as its `U`. A call that asks for what the page reads is no undo step.
  Writing a length moves no shape. With `grid_follows`, an axis whose zero the call moves and whose grid origin it does not
  name takes the moved zero as origin too, if origin and zero were equal before (within a billionth). An origin that differs
  from the zero stays. Every call that changes something is the step Ruler &
  Grid.
* The dialog opens on the page on view, with a Horizontal and a Vertical column. A length shows in the page's
  drawing unit, and a number typed with no unit is in it. OK sends one `page.ruler_grid` with the fields that changed and nothing
  else. A bad length is refused in words with the dialog open. A changed ruler zero sends `grid_follows`, so an origin left as
  it is goes with it; an origin typed in the same dialog is what is written.

### The rulers' ticks and numbers

* A tick is drawn only where its ticks stand a whole number of screen pixels apart, give or take a fortieth
  of the distance. They are also at least 3 pixels apart at Fine, 6 at Normal and 12 at Coarse.
  - On a display scaled to 200% and more the least distance is twice as large, and from 300% three times.
  - In inches the ticks are binary parts of an inch. Where the finest part with room is not whole, a coarser one takes its place.
  - Fractional miles halve a mile, and feet and inches halve an inch. Past an inch, feet and inches tick at 3 and 6 in, then
    whole feet.
  - Where no step under the numbers is whole, such a ruler draws the finest that has room. Where that step does not divide the
    distance of the numbers, it draws the tick half way between two of them.
  - A typed zoom stays exactly what was typed, so 100% stays 100%. DiaCraft does not change it to make the ticks whole.
* Every other unit steps by 1, 2 and 5 times a power of ten.
  - Every step divides the distance of two numbers. Where no finer step is whole, the ruler draws the tick half way between them.
  - Where a finer step is drawn and none of its ticks falls half way, there is no tick half way.
* Numbers stand at whole units, or whole feet on a page in feet and inches: the first of 1, 2, 5, 10 and so on
  that is at least 30 pixels long.
  - A part of a unit has numbers only where a part is at least 192 points long, and then the finest part that long has them.
  - Inches and fractional miles halve. Feet and inches go 6, 3 and 1 in and then halves of an inch. Other units go 0.5, 0.2, 0.1
    and on. So an inch ruler numbers every half inch from 400% on.
  - At whole feet a number has no inches: `0'`, `2'`, `-20'`. At steps of inches it reads `0"`, `0' 3.5"` and `1' 0"`.
  - No number touches the next: zoomed out or where numbers are long, the ruler writes fewer.
* A tick at a number is as long as the ruler is thick. Between numbers, the length goes by its rank. No tick
  touches a number: the longest ends one point under the digits, and the others keep their shares of it, in these parts:

  | Step under the number | First | Second | Third | Fourth | Finer |
  |---|---|---|---|---|---|
  | Length | 11 | 9 | 6 | 4 | 2 |

  - The steps are counted down the ladder, such as 5, 2, 1 and 0.5 in decimal units, or halves in inches. A step that is not
    drawn counts too.
  - A tick has the length of the coarsest step that it falls on.
  - Where half of the number's step is no step of the ladder (500 mm, 5 ft), the tick half way is 11. The first drawn step under
    the number is then 9.
* An arrow key moves a shape until its left side, middle or right side comes to a tick of the ruler or a line
  of the grid, whichever is ticked under Snap to.
  - Up and down the top, the middle and the bottom count. The nearest of the three stops the press.
  - A guide stops it too. Other shapes, the page margins and the middle of the page do not, even nearer than one tick.
  - With neither ticked, or Snap off, it moves one tick: the smallest distance of two ticks the ruler draws. A guide, a vertex and
    a point move by one tick.
  - A drag with Ruler subdivisions ticked stops at every tick that the ruler draws, such as every 1/32 in at
    100% with Fine.

## Layers

Layers are per page: the rows of the `Layer` section of the page's sheet, numbered from 0. A shape's layers are the numbers in
its own `LayerMember` cell, joined by semicolons. A layer is named by its number or its name. Every command is one undo step,
and one that is refused changes nothing.

* **`layer.add`.** It writes a row with all eleven cells at the end of the page's table: `Visible` 1, `Print` 1, `Active` 0,
  `Lock` 0, `Snap` 1, `Glue` 1, `Color` 255, `ColorTrans` 0, `Status` 0, and the name as `Name` and `NameUniv`.
* A layer's name is its text trimmed at both ends. It is not empty, holds no control character, is at most 255
  characters and is not another layer's of the page. It is not one of the five names the OpenDocument format reserves:
  `layout`, `background`, `backgroundobjects`, `controls` and `measurelines`. `NameUniv` follows a rename when it was the name.
* `layer.set` refuses `active: true` on a locked layer, and locking an active layer makes it inactive,
  which the answer's `deactivated` says. A layer a file holds both locked and active is left until it is changed.
* A shape that arrives on a page brings its layers: a paste on another page, a paste from another drawing, a
  move or copy to a page's tab, and a drop of a master.
  - Two layers are the same when their universal names (`NameUniv`) are equal, in any letter case. Where one says none, or a
    table holds that universal name twice, the names decide. A page takes no two layers of one name, so the layer of the exact
    name always stands for the arriving one.
  - A layer the page lacks is made with the name, the universal name and every setting of the one it came from: visible, print,
    active, lock, snap, glue, colour and transparency. A locked layer is not made active.
  - A layer of the page that is locked takes no member. The shape is not on it, and the answer says so. A move or
    copy to a tab is refused instead.
  - A layer of the page that is hidden takes the shape, and the answer of a paste, a move or a copy says so: a shape on hidden
    layers alone is not shown.
  - A built-in master only names its layers, so a layer made for one takes the values that `layer.add` gives.
* A drop of a built-in master that names layers puts the shape on the page's layers of those names, in any
  case, making a layer the page lacks. A drop from a stencil file or the Document Stencil does the same for the dropped shape and
  for each member of a dropped group. Their layers are those that the master shape lists in the master's own layer table, by
  The drop
  writes each list, because a shape takes no `LayerMember` from its master. A locked layer, an invalid name and a full table
  are passed over, with words in the drop's `notes`. A shape that joins a named layer joins no active layer; one with no named
  layer to join does. No member of a dropped group joins an active layer.
* A shape added by `shape.drop`, `shape.draw`, `connector.add`, AutoConnect or `text.box` joins every active
  layer that is not locked. With none, it gets no `LayerMember` cell. A shape pasted, duplicated or made by a shape operation
  keeps its layers; one that arrives on another page takes that page's.
  - The shape AutoConnect makes joins them. Its connector, and one `connector.add` makes with a `context`, goes on the layer
    **Connector** instead and joins no active layer, unless **Connector** is locked (of
    [connectors](connectors.md)).
* A list is a set, written in rising order. `replace` makes the list these layers, `add` adds them and
  `remove` takes them out.
  - A locked layer takes no shape, and a shape on a locked layer is refused in words: unlock the layer first.
  - A shape's own `LayerMember` is the one read, never its master's. A shape with a master put on no layer gets an empty cell.
    The cell is not taken from the master anywhere: the drawing, the export, the print, the window's picks, formulas and
    `sheet.cell` go by the shape's own cell too, and a shape with none is on no layer.
  - Assigning a group keeps its members' lists, unless `preserve_members` is false, which writes the list on every member.
* A removal closes the numbers: the rows after it move up, and every `LayerMember` that changes is written
  again. It costs one walk of the page and a binary search per number. A shape on that layer alone is on no layer, or is
  deleted with `shapes: delete`; the window asks first. `unreferenced: true` removes every layer no shape is on.
  A formula that names a layer by its number follows the renumbering, and one that names a removed layer reads `#REF!`.
* `layer.apply` runs the removals (`delete`), then the changes (`set`), then the additions (`add`), then, with
  `unreferenced: true`, the removal of the layers no shape is on. Each entry is run as its own command, with its checks, and an
  entry names no page: the call's `page` is the one for all. All of it is one undo step, and a refusal undoes all of it; the words
  name the entry. It takes up to 4,096 entries of each, a page's layers, while a batch holds 256 commands.
* Every `LayerMember` text is read by one bounded reader under one budget:
  - a text longer than 16 KiB is read as on no layer;
  - a call reads at most 8 MiB of list text and 1,024 pieces of a list;
  - a page whose lists pass 8 MiB is refused in words, and a table of more than 4,096 layers too.

  The pointer, the snap, the layer commands, the selections by type, region and layer, and the shape operations' lock test all
  read through it. A shape is on the layers its own cell lists, and an instance with no list is on no layer.
* A shape is **hidden** when it lists layers and every one is hidden, **locked** when any is locked, **off
  paper** when none prints, and allows **no snap** or **no glue** when none does. A list that names no row is no list. The
  layer's colour goes over a shape on exactly that layer. The snap leaves out the shapes of a layer whose Snap box is clear.
* A command that changes the drawing refuses a shape it names that is on a locked layer, before it runs.
  The words name the shape and the layer: `shape 3 is on layer 1 ("Frozen"), which is locked: ...`. The registry asks this for
  every journaled command, and a batch with such a step is refused whole.
  - The shapes are those named by `ids`, `id`, `container`, `shapes`, `group`, `lane`, `phase`, `into_group`, `continue` and
    `list`.
  - Commands whose `id` is a page, a master or a stencil are not checked.
  - A call that only reads is no edit, so `shape.alt_text` with nothing to write answers.
  - A command asks the same of each shape it would write though the call does not name it. It asks before its first write, so
    that a refusal changes nothing, and its words name that shape and its layer.
  - The commands that ask so are `swimlane.style`, `orgchart.change_family`, the page design commands, the data commands, the
    shape data commands and the data graphic commands. So are the schedule charts, a space's Union, the changes of a list or a
    swimlane structure, a theme removal, and the garden and panel rules that follow an edit. `edit.copy` is refused too.
  - Some commands pass over a locked shape and say so, as the rules below tell it. `data.refresh` writes its linked shapes
    wherever they are.
  - `hyperlink.add` and `process.link_subprocess` pass over such a shape, change the others and list it in `skipped`. With every
    shape named on a locked layer, the call is refused.
  - `shape.ungroup` passes over a picture on such a layer and lists it in `skipped`. Any other shape it names on
    one refuses the call.
  - `shapedata.set` with `ids` passes over such a shape too, writes the others and lists it in `locked`
    ([several shapes](data.md#several-shapes-at-once)), and so does [`edit.paste_hyperlink`](clipboard.md#paste-as-hyperlink). With every shape named on a locked layer, and with `id`, the call is
    refused.
  - Two things are outside this rule: two lists that rebuild themselves and a carry of the whole page.
  - Each shape goes by its own list, so a group on no locked layer moves though a member is on one.
  - The opening a door makes in a wall or in a room is the wall's drawing following the door, and a lock of the wall's layer does
    not stop it. A door is dropped on such a wall, moved off it and deleted as on any other. The door itself goes by its own layers.
* A connector's end is glued anew to no shape whose layers all have `Glue` 0. `connector.add` and
  `connector.reconnect` refuse such an end in words that name the layer. A snapped end is not pulled to such a shape, and
  AutoConnect passes it over. Glue a drawing holds is kept when a layer's Glue box is turned off.
  * A locked layer whose Glue box is ticked takes a connector's end as an unlocked one does, with no message: glued to the whole
    shape, to a connection point, or to a point made on a line for the end. `callout.attach` ties a callout to a shape of such a
    layer too. `callout.insert` names the shape in `ids`, so it is refused.
* A command that edits a group through its members refuses a group with a member on a locked layer:
  `shape.format` and `text.format` of the group, `shape.resize` of it, and `layer.assign` with `preserve_members: false`. A
  move, a turn, a flip and the group's own text run.
* A connector on a locked layer keeps its route. Its glued ends follow by their formulas, and nothing
  routes it or changes its line jumps.
* A shape on a locked layer does not go with the shape it follows. A move that would carry a container
  member or a tied callout on a locked layer is refused in words, and so is a delete or cut that would take one. A group, a Bring
  to Front and a Bring Forward of a container are refused for such a member too. A member with `LockDelete` that a delete leaves on
  the page refuses nothing. Nor does a connector glued at both ends refuse a move, which writes no cell of it.
* A group that holds a shape on a locked layer, at any depth, is not deleted, cut or ungrouped. A
  container that holds one is not disbanded. A copy of such a group is made, and the copy's member is on the same layer.
* A container on a locked layer is left as it is: no shape joins or leaves it and it is not resized.
  The answer says so in `notes`. A command that would take a member out of it is refused in words, and a container command that
  changes nothing and passes one over fails.
* A theme writes no cell into a shape on a locked layer, nor into the master's shape that such a shape
  reads through. The answer's `locked` counts the shapes passed over, and a call that changes nothing and passed one over fails.
* A lock does not protect a Panel Directory or a Planting Key. These two lists are rebuilt by themselves
  after an edit that changes a part, also when the list is on a locked layer. A command that names the list is refused as for any
  other shape.
* A carry of the whole page is a change of the page, not an edit of a shape. Fit to Drawing and the growth
  of Auto Size carry the shapes on a locked layer with all the others, so the drawing keeps its place on the page.
* **The window.** A click, a rubber band, Select All and a click into a group pass over a shape on a locked layer or only on
  hidden layers, and Select All passes over such a guide too. The connector tool passes over a shape that allows no glue, and such a shape shows no AutoConnect arrows.
  - `Home > Editing > Layers` holds **Assign to Layer** (`window.assignLayer`) and **Layer Properties**
    (`window.layerProperties`). Each works on a draft. Its OK, and Apply of Layer Properties, make one undo step: Layer Properties
    sends one `layer.apply`, and Assign to Layer the layers it adds (`layer.apply`) with the assignments (`layer.assign`).
  - Layer Properties has the columns Name, #, Visible, Print, Active, Lock, Snap, Glue and Color, the buttons `New...`, Remove
    and `Rename...`, a colour row, Transparency, and Remove unreferenced layers. Ticking Lock clears Active.
  - Assign to Layer ticks a layer every selected shape is on, clears one none is on, and shows a dash for a mixed one.
  - `New...` opens the `New Layer` dialog over either. A name the engine refuses is said there, and it stays open.
* **Files.** A VSDX file saves the `Layer` section and `LayerMember` as cells, and `.diacraft` as the model. An `.odg` saves them
  as `draw:layer-set`, and the rest of each row in DiaCraft's document file.
  - The model writer declares the layers after LibreOffice's five, with `draw:display` from `Visible` and `Print` and
    `draw:protected` from `Lock`.
  - A drawing read from an `.odg` and saved in place declares a layer added in DiaCraft at the end of the document's layer set.
    A `styles.xml` with no `office:master-styles` is refused in words.
  - An added shape is written on the first of its layers when the set declares it, else on `layout` with its list carried. A
    shape of the file keeps its `draw:layer`, unless it was put on a layer the save declares, or its layer was renamed or removed.
  - A shape of an opened `.odg` is on the layer of its page that has the name of its `draw:layer`. The page's layers may be numbered another way than the drawing's one list.
  - A renamed layer is renamed in its own element of the layer set and in the `draw:layer` of its shapes. A removed layer leaves
    the set, and its shapes take the layer they have in the drawing, or `layout`. A layer that other kept markup still names stays. A
    page with a layer set of its own changes that set only. LibreOffice's five layers are never renamed or removed.
  - A layer whose `Visible`, `Print` or `Lock` changed has its attributes written on the first `draw:layer` of that name. Of two
    pages that changed a layer, the later decides.
  - A page with a layer set of its own has a changed flag written in that set.

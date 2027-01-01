---
id: floor-plans
title: Draw a floor plan, a site plan or a map
summary: Use the Building Plan and Map stencils: walls, doors, furniture, crime scenes, parking, roads, planting, ducts, pipes, security symbols and maps.
keywords: floor plan, building plan, office layout, wall, room, door, window, stairs, furniture, crime scene, site plan, landscape, garden, parking, road, metro, map, directional map, hvac, duct, plumbing, pipe, valve, plant layout, warehouse, security, camera, scale, classic, join walls, dimension, auto size
site: no
---
The Building Plan stencils hold the shapes of a building, its site and its services, drawn to scale. The Map stencils hold the shapes of a map. Each shape's right-click menu holds its own items.

## Open the stencils {#open}

1. In the Shapes window, choose **More Shapes**.
2. Choose **Maps and Floor Plans**, then **Building Plan** or **Map**.
3. Choose a stencil. It opens beside the others.

To see the shapes of a stencil first, choose its name in [All stencils and their shapes](topic:stencils-all#building-plan).

| For | Stencils such as |
|---|---|
| The building | walls, doors and windows, stairs and lifts, lights, switches and outlets, furniture, office equipment, cubicles, kitchen and bathroom fixtures, cabinets |
| A crime scene | three stencils with a reference point and evidence markers |
| The site | Parking and Roads, Vehicles, Site Accessories, Planting, Garden Accessories, Sport Fields and Recreation, Irrigation, Points of Interest |
| Services and plant | **HVAC Ductwork**, HVAC controls, **Plumbing**, **Pipes and Valves - Valves 1**, shop-floor machines, warehouse and storage equipment |
| Security | alarm, access control, annunciation and **Video Surveillance** |
| A map, under Map | Road Shapes, Metro Shapes, Landmark Shapes, Recreation Shapes, Transportation Shapes, Directional Map Shapes 3D |

The shapes of the older files are in stencils whose names end in **(Classic)**. Search for the old name with "2013", for example *Building Core 2013*, to find them.

## Shapes and scale {#scale}

Most Building Plan shapes stand for real objects. On a page with a drawing scale, such a shape keeps its real size: a door is 900 mm wide in the drawing. On a blank page, which has no scale, it keeps its size on paper instead, so that it stays readable.

- Most stencils are drawn at 1:100.
- Parking and Roads and Sport Fields are drawn at 1:500.
- The plan symbols, such as those of plumbing, piping, valves, HVAC equipment and alarms, have no drawing scale. Nor have the HVAC control shapes, the map pieces and the signs. They keep their size on paper on every plan, such as one at 1:50 or 1:100.

Text and line weights keep their size on paper. To give a page a scale, choose Design, then Page Setup, and set the drawing scale.

## Shape Data, menus and layers {#data}

Most shapes carry Shape Data that a plan's reports read, such as the kind of shape. Furniture and equipment also carry an asset number, a serial number, a department and a space. Right-click a shape and choose **Properties** to open its Shape Data.

A shape's menu can flip a sink, reverse the side a door opens to, show a stair's handrails or a duct's flow arrows, or choose a column's material. An item that DiaCraft does not do is grayed.

When you drop a shape, DiaCraft puts it on the layers of its kind, such as Building Envelope and Door. It makes those layers on the page if they are not there.

Stairs, lifts and the L-shaped countertop size themselves from their Shape Data. Change the flight run, the cab's width and depth, or the counter's length and depth to resize them.

## Walls, doors and windows {#walls}

Drag a wall's ends to where the wall should run. Where a wall's end meets another wall, at a corner or partway along it, the two walls join: their outlines become one. The length of the selected wall shows in the status bar and in the Size & Position window.

Drag a door, a window or an opening onto a wall or onto the side of a room. It turns to the wall, takes the wall's thickness and opens the wall across its width. Drag it along the wall to slide it, or off the wall to take it out.

It moves and turns with the wall or the room, also when you move, turn, flip or copy both.

- The sides of **Room**, **"L" Room** and **"T" Room** are walls, the inner ones too. To turn a door that opens the wrong way, right-click it and choose **Reverse In/Out Opening**. When you resize the room, the door stays in its wall and keeps its distance from one corner.
- Drag a yellow **Reposition Wall** handle of an "L" or a "T" Room to move a wall between its corners. The doors in the wall go with it.
- Switches, outlets and other wall fixtures dropped on a wall or on the side of a room turn to it. They sit against the side you dropped them on.
- **Flip Wall on Reference Line** puts the wall's thickness on the other side of the line between its ends.
- **Add a Dimension** puts a dimension line beside the wall that shows its length and follows it. Select the dimension and type a length, such as *4 m* or *3500 mm*: the wall takes it, and its start stays where it is.

## Spaces and reports {#spaces}

Drop a space inside a room, right-click it and choose **Auto Size**: the space fills the room its walls close. **Union** joins the space with the spaces it overlaps, **Subtract** takes their area out of it, and **Intersect** keeps only the area they share. The space keeps its Shape Data.

Door schedule, Window schedule, Space report, Asset report and Move report are not shapes. Drop one on a page to list the doors, windows, spaces or assets of that page in a table. See [Shape reports](topic:shape-reports).

## Crime scenes {#evidence}

A dropped evidence marker draws a line to the corner of the page where the coordinates begin. Its data hold the marker's distance and bearing from that place. The place stays put when you move the marker. **Hide Reference Line** hides the line and keeps the data.

To measure from somewhere else, drop a **Reference point** and drag the marker's handle onto it. The line joins the two, and both the line and the data follow the point when it moves. Drag the handle to an empty place, and its end moves along with the marker.

## Roads and metro lines {#roads}

Right-click a road or a metro line to make it **thin**, **standard** or **thick**. Choose **Custom** to drag a road's width handle.

The widths are multiples of a base width that the whole page shares. The first road you drop adds a **Road Width** row, or a **Metro Width** row, to the page's own Shape Data. Change that row, with nothing selected, and every road that follows it changes width.

Smart roads in Transportation Shapes take their width and color from their class. Choose Motorway, Dual Carriageway, Primary Route, Secondary Route or Narrow Road/Street from the menu. A smart junction's arms follow the classes you give its roads in its Shape Data.

## Parking, paths and signs {#parking}

A parking strip lays its stalls out from its **Stall width**, **Stall length** and **Stall angle**. Stretch the strip to add stalls: its text gives its size and how many stalls it holds.

**Tightly Enclose** shrinks the strip to its whole stalls. **Hide Text** and **Show Background** turn its label and its background off or on. Glue strips and stalls to guides to move them together.

The brick, cobblestone, concrete and grass patterns of Garden Accessories are fill patterns, not shapes. While the stencil is open, they are at the end of the **Pattern** list of Format Shape's Fill.

Points of Interest signs have a border, no border, or a marker that points to the place: choose from the menu. The pictograms are DiaCraft's own drawings.

## Ducts {#ducts}

A duct's width, depth and length in its Shape Data follow its size: drag its handles and the rows change with it.

Drag a duct so that one of its ends lands on the end of another duct. It turns into line with the other duct, takes its width and stays glued to it: move the first duct and the second follows. Move the second duct away to let go.

On a page with no scale, a duct that joins a bend takes the width at which the bend is drawn, so that the two fit. The bend keeps the width and depth in its Shape Data.

- **Show Duct Size** shows the duct's size beside it, with a diameter sign for a round duct. **Hide Duct Size** hides it.
- **Rectangular Duct** and **Circular Duct** switch the duct's kind.
- Registers, grilles, diffusers and the HVAC equipment are symbols: they do not turn or glue to a duct. Link them to a duct with a **Flexible duct**.

## Pipes, valves and security symbols {#pipes}

Pipes and most joints are lines. Drag an end onto a connection point of a pump, a boiler or a valve, and it stays glued there when the shape moves. Valves and fittings have connection points at their ends, which turn with the shape.

The letters at the corners of a security symbol come from its Shape Data. The mount type is at the top right, the technology at the bottom right and the function at the bottom left. Change the row and the letter changes. Type to add a label.

## Limits {#limits}

- Curved walls, curtain walls, window walls and cubicle panels do not join other walls or hold doors.
- A room does not join the walls it touches.
- **Convert to Walls**, **Add a Guide** and **Set Display Options** are grayed.
- A wall's justification is kept as data only: walls are drawn centered on the line between their ends.
- **Configure Road...**, **Configure Junction...** and **Change Line End...** are grayed.
- Dragging a handle that bends a road, moves a side road or moves a road's text does nothing.

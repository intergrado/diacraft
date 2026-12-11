---
id: connectors-and-line-jumps
title: Connector styles and line jumps
summary: Choose right-angle, straight or curved connectors for a page, and turn line jumps on or off where connectors cross.
keywords: connector, connectors, line jump, line jumps, jump, crossing, hop, right angle, straight, curved, routing, layout, glue, glue to a connector, glue to a line, connection point added
site: no
---
The [Connectors](ctl:ConnectorsGallery) menu is on the Design tab, in the Layout group. It sets how the connectors of the page you are looking at are drawn.

## Choose a connector style {#style}

Choose [Right-Angle](ctl:ConnectorRightAngle), [Straight Lines](ctl:ConnectorStraightLines) or [Curved Lines](ctl:ConnectorCurvedLines).

- With connectors selected, the style changes those connectors.
- With no connector selected, it becomes the page's style for new connectors. The menu marks the page's style.

## Route around shapes {#obstacles}

When DiaCraft routes one of its right-angle connectors directly on the page, not inside a group, it tries to go around other shapes marked as obstacles. The ends stay where they are glued. Moving only an obstacle does not change an existing route. To have DiaCraft try again, select the connector and choose **Reset Connector**; this replaces manually drawn bends too.

## Show line jumps {#jumps}

Where two connectors cross, one of them can jump over the other with a small arc, so that you can see they are not joined.

[Show Line Jumps](ctl:ConnectorShowLineJumps) is a check box of the page. It is ticked in a new drawing.

- Clear it to draw no jumps on the page.
- Tick it to draw them again, with the drawing's own choice of which connector jumps. A new drawing jumps horizontal lines.

Each change is one step that [Undo](key:Cmd+Z) takes back.

The same setting is **Add line jumps to** on the Layout and Routing tab of Page Setup. Show Line Jumps is clear when that list says None, and ticked for any other choice. On that tab you also choose which of two crossing connectors jumps, the shape of a jump and its size.

## Glue an end to another connector {#on-connector}

An end of a connector can be glued to another connector or to a line. Drag the end, or the end of the line the Connector tool is drawing, and let go on the other connector's line. A green mark shows the place before you let go. DiaCraft adds a connection point at the point of the line nearest to where you let go, and glues the end to it.

- If the other connector already has a connection point close by, the end is glued to that point and none is added.
- The glued end follows the other connector. When that connector moves, is routed again, is stretched or has its ends reversed, the point keeps its share of the line's length, and the glued connector is routed again with it.
- A connector is never glued to itself, or to a connector that is glued to it.
- Nothing is glued when Glue, or Glue to Connection points, is off in the Snap & Glue settings.

One step of [Undo](key:Cmd+Z) takes back the glue and the point it added.

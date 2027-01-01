---
id: connectors-and-line-jumps
title: Connector styles and line jumps
summary: Choose right-angle, straight or curved connectors for a page, and turn line jumps on or off where connectors cross.
keywords: connector, connectors, line jump, line jumps, jump, crossing, hop, right angle, straight, curved, routing, layout, glue, glue to a connector, glue to a line, connection point added
site: no
---
The [Connectors](ctl:ConnectorsGallery) menu is on the Design tab, in the Layout group. It sets how the connectors of the page you are looking at are drawn.

## Choose a connector style {#style}

Choose [Right Angle](ctl:ConnectorRightAngle), [Straight Lines](ctl:ConnectorStraightLines) or [Curved Lines](ctl:ConnectorCurvedLines).

- With connectors selected, the style changes those connectors.
- With no connector selected, it becomes the page's style. The connectors on the page that have no style of their own take it at once, in one step. New connectors take it too. The menu marks the page's style.
- A connector keeps its route then if you changed its path by hand, set it not to reroute freely, or put it on a locked layer.
- With a line selected that is no connector, such as one drawn with the Line tool, and no connector, the three are grayed.

## Route around shapes {#obstacles}

DiaCraft routes its right-angle and curved connectors that lie directly on the page, outside a group. Such a connector goes around other shapes marked as obstacles, and keeps its text clear of them. A label you moved on a curved connector stays where you put it.

DiaCraft routes a connector when you add it, restyle it, lay out the page or move a shape it is glued to. The ends stay where they are glued.

A shape close to a glued end is gone around too. Where room is short, the connector runs nearer to the shape. A shape that covers an end of the connector is not gone around.

A connector keeps half of the page's **Space between shapes** away from a shape it goes around, whatever **Connector to shape** is. **Connector to shape** sets the short straight piece where a connector leaves a shape. A new value changes no connector until something moves it.

When you drop or move a shape that is marked as an obstacle onto a connector, the connector goes around it, unless the drop splits the connector. When the shape moves away or is deleted, the connector straightens again. A basic shape is not an obstacle until you mark it as one, or glue a connector to it.

To have DiaCraft route a connector again, select it and choose [Reset Connector](ctl:ConnectorResetConnector). This replaces manually drawn bends too.

When you lay out the page as a flowchart, a right-angle or curved connector that passes a row of shapes runs beside the shape in its way. A straight connector stays one straight line.

## Show line jumps {#jumps}

Where two connectors cross, one of them can jump over the other with a small arc, so that you can see they are not joined.

Crossings that are close together share one long jump. No jump is drawn where the other connector ends right after the crossing.

DiaCraft updates the jumps when you move, paste, duplicate, group or ungroup connectors. Which of two crossing connectors jumps goes by **Add line jumps to**, also when one of them is inside a group.

[Show Line Jumps](ctl:ConnectorShowLineJumps) is a check box of the page. It is ticked in a new drawing. It is clear in a drawing made from a process model, a graph with places, an Excalidraw scene or an OpenDocument drawing of another program, because those show no jumps.

- Clear it to draw no jumps on the page.
- Tick it to draw them again, with the drawing's own choice of which connector jumps. A new drawing jumps horizontal lines.

Each change is one step that [Undo](cmd:edit.undo) takes back.

The same setting is **Add line jumps to** on the Layout and Routing tab of Page Setup. Show Line Jumps is clear when that list says None, and ticked for any other choice. On that tab you also choose which of two crossing connectors jumps, the shape of a jump and its size.

## Glue an end to another connector {#on-connector}

An end of a connector can be glued to another connector or to a line. Drag the end, or the end of the line the Connector tool is drawing, and let go on the other connector's line. A green mark shows the place before you let go.

DiaCraft adds a connection point at the point of the line nearest to where you let go, and glues the end to it.

- If the other connector already has a connection point close by, the end is glued to that point and none is added.
- The connector comes in from the side of the line that is nearer, and ends on the line.
- The connection point of a BPMN flow is half way along its line. A connector glued there, and the envelope of a message flow, stay on the line when the flow moves.
- The glued end follows the other connector. That connector may move, be routed again, be stretched or have its ends reversed. The point keeps its share of the line's length, and the glued connector is routed again with it.
- A connector is never glued to itself, or to a connector that is glued to it.
- Nothing is glued when Glue, or Glue to Connection points, is off in the Snap & Glue settings.

One step of [Undo](cmd:edit.undo) takes back the glue and the point it added.

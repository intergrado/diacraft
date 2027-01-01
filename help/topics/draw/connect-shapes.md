---
id: connect-shapes
title: Connect shapes
summary: Draw connectors with the Connector tool, glue their ends to shapes, change their style, reverse their ends and reset their route.
keywords: connect, connector, connector tool, join, link shapes, line between shapes, glue, arrow, flowchart, right angle, straight, curved, reverse ends, reroute, reset connector, barred circle, BPMN rules, ctrl+3, ctrl+alt+r
description: Join shapes in DiaCraft with the Connector tool: glue each end to a shape, choose right-angle, straight or curved connectors, and reverse their ends.
---
A connector is a line that joins two shapes and stays joined when they move: DiaCraft routes it again round the way. Connectors are how flowcharts, network diagrams and organization charts hold together.

## Draw a connector {#draw}

1. Choose [Connector](ctl:ConnectorTool) in Home, Tools.
2. Press on the first shape and drag to the second. The connection points of the shapes show. A green outline round a shape, or a green mark on one point, shows where the end will be glued.
3. Let go on the second shape.

The connector takes the page's style, and it is selected. The tool stays on, so you can draw the next connector at once. Choose [Pointer Tool](ctl:PointerTool) or press [Esc](key:Escape) when you are done.

To draw one kind of connector, first click a connector in the Shapes window, such as a UML association or a BPMN message flow, then choose the Connector tool. Every connector you draw is of that kind, with its line, ends and text, and the status bar says which one it is.

For example, click **Inheritance** in UML Class, choose [Connector](ctl:ConnectorTool) and drag from one class to another: the line has a hollow triangle at the class you drag to. To draw the plain connector again, press [Esc](key:Escape) or click an empty place in the Shapes window.

Where you let go decides how an end is glued:

- **Inside a shape, away from its points:** the connector follows the shape and picks its side, and takes another side when the shapes move.
- **On a connection point:** the end stays on that point.
- **On a container or a lane:** only its connection points take the end. Let go elsewhere on it, the end stays there, joined to nothing.
- **On a raised bed:** the end stays where you let go. A plant on the bed takes it.
- **On bare page:** the end stays where you let go, joined to nothing.
- **On another connector or a line:** see [Connector styles and line jumps](topic:connectors-and-line-jumps#on-connector).

To glue an end afterwards, select the connector and drag the end onto a shape. Each connector you draw or end you move is one step of Undo.

The View tab's AutoConnect arrows are a quicker way. Point at a shape, then click one of the four arrows round it to add a shape in that direction, joined to the first. That connector is like the tool's: it has 8 point text and goes on the layer **Connector**.

Between two BPMN shapes, the tool and the arrows draw a BPMN flow of the right kind: see [Join the steps of a process](topic:business-process-diagrams#flows). They draw none that BPMN forbids, and the status bar says why: see [Flows that BPMN does not allow](topic:business-process-diagrams#forbidden-flows).

## Label a connector {#label}

Select a connector and type. The label stands on one line over the middle of the connector, as wide as its words, and goes with the connector when a shape moves. Start a new line where you want the label to break: a label wider than the space between two shapes runs over them.

## Where a flow may not go {#forbidden}

BPMN does not allow every flow. A drag of an end onto a shape that it may not join shows a red outline round the shape and a barred circle at the pointer. The status bar says why. Let go there and nothing is made, and a connector's end that you moved goes back.

The strip of shapes of an AutoConnect arrow dims each shape that BPMN does not allow there. Point at one to read why. Click it, and the status bar says the same.

## Change the style {#style}

The arrow beside [Connector](ctl:ConnectorTool) sets the style of the connectors selected, and routes them again:

- [Right-Angle Connector](ctl:ConnectorToolRightAngle) goes round in straight lines that turn at right angles.
- [Straight Connector](ctl:ConnectorToolStraight) is one straight line from end to end.
- [Curved Connector](ctl:ConnectorToolCurved) is a smooth curve.

The same three are on a connector's right-click menu. To set the style for the new connectors of a page, use the Design tab: see [Connector styles and line jumps](topic:connectors-and-line-jumps).

## Reverse the ends {#reverse}

[Reverse Ends](ctl:ConnectorToolReverseEnds) swaps the begin and the end of each connector and line selected, so an arrow that pointed from A to B points from B to A. What each end is glued to swaps with it. It is grayed while what is selected holds no connector or line.

The same command is in Home, Arrange, Position, Rotate Shapes, and on a connector's right-click menu.

## Route it again {#reroute}

Right-click a connector for more:

- **Reset Connector** takes away the bends you dragged into it and routes it again.
- **Reroute** says when DiaCraft may give it a new path: **Reroute Freely**, **Reroute As Needed**, **Never Reroute** or **Reroute on Crossover**. The choice it has is marked.
- A connector that never reroutes keeps its bends: when a shape it is glued to moves, only its ends and the legs that touch them move. A curved one stays a curve through those points.
- Move the connector and the shapes it joins together, and the bends you dragged go with them.

To make connectors jump where they cross, see [Connector styles and line jumps](topic:connectors-and-line-jumps#jumps). To give a connector more places to join a shape, see [Choose a tool](topic:choose-a-tool#connection-point).

---
id: open-graph-files
title: Open a DOT, GraphML or Mermaid file
summary: Open a DOT graph, a GraphML file or a Mermaid flowchart, sequence diagram or class diagram as an editable drawing, and see what is approximated or left out.
keywords: dot, gv, graphviz, graphml, yed, mermaid, mmd, flowchart, sequence diagram, lifeline, message, class diagram, uml, graph, open, import, paste, nodes, edges, links, layout, cluster, subgraph, shape data
site: no
---
DiaCraft opens three kinds of graph and diagram file as a new drawing, on the desktop and in the browser. Each node becomes a shape you can edit, and each edge a connector glued to its shapes. The file stays as it was. For a business process, see [Open a BPMN or XPDL process model](topic:open-process-models).

## Open the file {#open}

1. Choose [Open](cmd:file.open).
2. On the desktop, choose the type in the list of types. In the browser, choose the file.
3. Read the card over the drawing. It counts what was approximated or left out.

DiaCraft tells the type by the end of the file's name. A file with another ending opens once you rename it.

| Type | List of types | Ends in |
|---|---|---|
| A DOT graph of Graphviz | **DOT graphs** | `.dot` or `.gv` |
| A GraphML file, such as one drawn in yEd | **GraphML graphs** | `.graphml` |
| A Mermaid flowchart, sequence diagram or class diagram | **Mermaid diagrams** | `.mmd` or `.mermaid` |

DiaCraft never opens a picture, a file or an address that a graph names.

## Where the shapes go {#layout}

A file that holds a layout keeps it: the place and size of each node and the path of each edge.

- **DOT:** a graph that Graphviz laid out keeps its page and the place of each edge's label too.
- **GraphML:** a file that gives every node a place keeps it, as yEd writes it.

A file with no layout is laid out when it opens. The page is fitted round it, with half an inch of white space on every side.

- **DOT:** in the direction the graph asks for (`rankdir`). The ranks stand at least `ranksep` apart, and farther where an edge's label needs the room.
- **GraphML:** down the page.
- **Mermaid:** the text holds no places. A flowchart is laid out in the direction it asks for. A sequence diagram has its participants from left to right and its messages from top to bottom. The result is not the picture another program draws.

When only some nodes of a DOT or GraphML file have a place, the whole graph is laid out again, and the card says so.

Lay a page out again at any time with [Re-Layout Page](cmd:page.relayout).

## DOT graphs {#dot}

| In the graph | In the drawing |
|---|---|
| Node shapes | Boxes, ellipses, circles and diamonds. Any other shape opens as the nearest of these, and the card counts it. |
| Labels | Text you can edit, with its font, size, color and alignment. A node with no label shows its name. |
| Colors and styles | Line, fill and text colors with their transparency, dashed, dotted and bold lines, and rounded corners. |
| Edges | Connectors with their arrowheads, line and label. An edge that names a side of a node, such as `a:n`, is glued to that side. |

- A `doublecircle`, or a box or an ellipse with `peripheries=2`, opens with both outlines.
- `\n` in a node's name starts a new line there.
- A character name of HTML 4.01 in a label, such as `&beta;` or `&copy;`, shows as that character. So does a number such as `&#946;`.
- Edges between the same two nodes run beside each other.
- A loop from a side back to it keeps its arrowhead. With no path in the file, its end moves to the next free side of the node, and the card counts it. With a path, it gets a second connection point beside the first.
- Record and HTML-like labels open as plain text, a line for each field or cell. An edge to a field of a record is glued to the whole shape.
- Clusters open without their frames. Their nodes are there, and the card names the clusters.
- One graph opens from a file. When there are more, the first opens and the card counts the others.

## GraphML files {#graphml}

| In the file | In the drawing |
|---|---|
| Nodes | Shapes with the outline, colors, line and text the file gives. A node with no label shows its name. |
| Edges | Connectors with their path, line, arrowheads and label. A path keeps its bends when you move a shape it joins. |
| Groups | [Containers](topic:containers) with the group's label as the heading and its nodes as members. A closed group opens with its members shown. |
| Data | [Shape Data](topic:shape-data) fields on the node's or the edge's shape, as text, numbers or yes and no. |

- An outline DiaCraft has no match for opens as a box or a similar shape, and the card counts it.
- A label written in HTML opens as plain text. Its character names, such as `&copy;`, show as their characters.
- A curved path opens with straight lines.
- A loop that starts and ends at one connection point gets a second point beside it. The second point keeps the arrowhead.
- A file with several graphs opens with a page for each.
- Pictures are not drawn.

## Mermaid diagrams {#mermaid}

The first line of the text says whether it is a flowchart, a sequence diagram or a class diagram.

### Flowcharts {#mermaid-flowcharts}

| In the text | In the drawing |
|---|---|
| Nodes | Flowchart shapes: boxes, decisions, circles, cylinders, documents and more, large enough for their labels. |
| Labels | Text you can edit. `<br>` and `\n` start a new line. Codes such as `#35;` and references such as `&lt;` become characters. |
| Links | Connectors with their arrowheads and labels, dotted, thick or invisible. |
| Classes and styles | Colors, line widths, dashes, and bold, italic and large text. |
| The accessible title and description | The [alt text](topic:page-setup#alt-text) of the page. |

Some things are read differently. The card counts each of them but the `\n`, and names the first few.

- A subgraph opens without its frame. Its nodes are there, and a link to the subgraph itself is not drawn.
- A shape DiaCraft does not have opens as a box or as the nearest shape.
- A cross at the end of a link opens as a slanted stroke.
- `\n` always starts a new line, so a label with a path such as `C:\new` breaks there.
- The simple tags that mark words, such as `<b>`, `<span>` and `<p>`, are left out and their text stays, without its bold, italics or other format.
- Other HTML tags and the names of icons stay in the label as text.
- Themes, settings, click actions, icons and pictures are left out.

### Sequence diagrams {#mermaid-sequence}

| In the text | In the drawing |
|---|---|
| Participants and actors | Lifelines, from left to right in the order the text first names them. An actor is an actor lifeline. |
| Messages | Messages of the UML Sequence stencil, from top to bottom, each with its arrow and its text above the line. |
| A message to its own sender | A self message. |
| `autonumber` | A number before the text of each message. |
| Activations and notes | Activation bars on the lifelines, and notes beside or over them. |
| `loop`, `opt` and `break` | Frames of the UML Sequence stencil round their messages, with the text in square brackets as the guard. |
| `alt`, `par` and `critical` | Frames too. With `else`, `and` or `option`, the frame is a list with one operand for each part. An `alt` is always a list. |
| `title` | A bold text over the drawing. |
| The accessible title and description | The [alt text](topic:page-setup#alt-text) of the page. |

Move a lifeline, and its messages and activation bars go with it. A frame does not hold the messages in it: move a frame, and they stay where they are. To add or remove a part of an `alt`, see [Show a choice in a sequence diagram](topic:uml-and-database#alternative).

Some things are read differently. The card counts each of them.

- Boxes and highlights (`rect`) are not drawn. What is in them is drawn.
- A participant that is created or destroyed has a lifeline from top to foot.
- A participant type other than an actor opens as a lifeline.
- Crosses and half arrowheads open as similar arrows.
- Themes, settings, links and menus are left out.
- In a very long diagram, an end more than 64 inches under the head is drawn in its place but not glued.

### Class diagrams {#mermaid-class}

| In the text | In the drawing |
|---|---|
| Classes | Classes, interfaces and enumerations of the UML Class stencil, with their attributes and operations as members. |
| `<<interface>>`, `<<enumeration>>` and other annotations | The shape of the class, or the words over its name. |
| `$` and `*` after a member | An underlined member for a static one, italic for an abstract one. |
| Relations | Inheritance, realization, composition, aggregation, association and dependency connectors, glued to the classes. |
| Labels and multiplicities | A label on the connector, and a text at each end that follows the line. |
| The accessible title and description | The [alt text](topic:page-setup#alt-text) of the page. |

General classes stand above special ones. You can edit each class as one dropped from the stencil.

Some things are read differently. The card counts each of them.

- A namespace opens without its frame. Its classes are there.
- Notes and styles are not drawn.
- A lollipop interface opens as an interface class.
- Click actions, links and settings are left out.

### Paste a diagram {#paste}

Copy the text of a diagram from an editor or a web page, and choose [Paste](ctl:PasteMenu). The shapes are one step you can undo. The paste's message tells what was read differently.

DiaCraft knows a diagram by how its text starts:

- **A flowchart** must start with `flowchart` or `graph`, with a direction such as `LR` or with nothing after it.
- **A sequence diagram** must start with `sequenceDiagram` alone on its line, and name a participant.
- **A class diagram** must start with `classDiagram` alone on its line, and name a class.

Settings and comments may stand before that line. Any other text pastes as text.

A Mermaid block copied from a Markdown page with the three backticks round it pastes as text. Copy only the lines between them. To paste a diagram's words as text, use [Paste Special](topic:copy-and-paste#paste-special) and choose the text.

## Save the drawing {#save}

Choose [Save As](cmd:file.save_as) to give the new drawing a file. DiaCraft saves no DOT, GraphML or Mermaid file. To write a page as a Mermaid flowchart, see [Export a drawing](topic:export-a-drawing#mermaid). For a DOT graph or a GraphML file, Save asks for a new file too, and the card says so first. The file you opened stays as it is.

## When a file is refused {#refused}

A file that is not of its type, or has a mistake in it, is refused in words. The drawing you had open stays, and nothing is pasted.

- For a DOT graph, a GraphML file or a Mermaid diagram, the message names the line of the mistake.
- A compressed GraphML file (`.graphmlz`) is refused. Save it as `.graphml` in the program that made it, and open that.
- DiaCraft opens Mermaid flowcharts, sequence diagrams and class diagrams. Another type, such as an entity relationship diagram, is refused by its name.

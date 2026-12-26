---
id: business-process-diagrams
title: Draw business process diagrams
summary: Draw EPC, fault tree, cause and effect, audit, TQM, value stream, house of quality and work flow diagrams with the Business Process stencils.
keywords: business process, bpmn, text annotation, note, attached event, boundary event, attach to activity, pool, lane, multi-instance, epc, fault tree, cause and effect, fishbone, ishikawa, audit, compliance, tqm, value stream, house of quality, qfd, work flow, drill-down, kanban, documentation, markdown, process properties, author, raci, responsible, accountable, resource
site: no
---
Twelve stencils in **More Shapes**, **Business**, **Business Process** hold the shapes of business process methods. The Drill-down Diagram Shapes stand in **Business**, **Drill-down Diagram**. Each stencil is closed in a new drawing: open it from **More Shapes**, or start from a template that opens it.

The **BPMN Diagram** template, under Flowchart, opens with one pool of one lane: see [Start a drawing from a template](topic:start-from-template).

To see each shape first, read [Business Process stencils](topic:stencils-business-process).

| Stencil | For |
|---|---|
| Compliance Shapes | risks, controls, assertions, inputs, outputs, reviewers and roles |
| EPC Diagram Shapes | event-driven process chains: events, functions and the AND, OR and XOR connectors |
| Fault Tree Analysis Shapes | the gates and events of a fault tree |
| Cause and Effect Diagram Shapes | a fishbone diagram: the effect, categories and causes |
| Audit Diagram Shapes | audit flowcharts, with checks, references and a title block |
| IT Service Management Shapes | people, desks, incidents, requests, changes and agreements of an IT service |
| Process Improvement Flowchart Shapes | flowchart steps that hold process improvement data |
| House of Quality Shapes | the matrices, labels and roof of a house of quality |
| TQM Diagram Shapes | total quality management charts, marks, lines and frames |
| Value Stream Map Shapes | the processes, inventory, arrows, kanban and timeline of a value stream map |
| Work Flow Diagram Shapes | the departments and people of a work flow diagram, each with its name below |
| Drill-down Diagram Shapes | the node of a drill-down diagram |

## Glue a cause to the line it feeds {#causes}

In a cause and effect diagram, each cause points at the line it feeds. A category points at the effect's spine, a primary cause at a category, and a secondary cause at a primary cause.

1. Drop **Effect** where the problem goes, and type the problem on it.
2. Drop a **Category** above or below the spine, with its arrowhead on the spine.
3. Drop causes the same way, each with its arrowhead on the line it feeds.

A cause whose arrowhead is glued to its line keeps its place along that line when the line moves. To glue it, drag the arrowhead onto the line and let go when the green mark shows. A script or a program glues it with the command `connector.reconnect`. Only the effect, the categories and the primary causes take a cause's arrowhead.

## Grow a house of quality {#house}

A house of quality grows by whole cells: a cell keeps its size, and the matrix gets more rows or columns.

- Drag a side handle of a matrix outward or inward. The matrix takes the number of rows or columns nearest the size you dragged to.
- Right-click the matrix and choose **Add Row**, **Subtract Row**, **Add Column** or **Subtract Column**.

Each change is one step that [Ctrl+Z](key:Cmd+Z) takes back. Drop **Ratings**, **Value** or **Correlations** in a cell, then right-click it to choose its kind.

## Change a shape from its menu {#menus}

Many of these shapes have items of their own on the right-click menu:

- **Off-page reference** has **Outgoing**, **Incoming**, **Circle** and **Arrow**, which change its outline.
- A tagged step or document has **Untagged**, which hides its tag.
- The small TQM marks have **White Fill**, which makes a filled mark hollow.
- Value stream arrows have **Change Arrowhead...**, which opens the line ends.
- **Properties** opens the shape's data.

An item that DiaCraft does not carry out is shown grayed.

A BPMN event has **Event Type** and **Trigger/Result** on the same menu. A trigger that a type does not offer comes back with a later type that offers it: see [Use the shape's menu](topic:shape-menu-and-data#menu).

## Join the steps of a process {#flows}

The Connector tool and the AutoConnect arrows draw a BPMN flow between two BPMN shapes. It is a sequence flow inside a pool, a message flow between two pools, and an association to a note or to data. The status bar says when it is not a sequence flow. To change the kind, right-click the flow.

## Put an event on the edge of a task {#attached-events}

An event on the edge of a task or a sub-process is attached to it. It moves with the activity and is saved as attached.

1. Drag an event, such as **Intermediate Event**, from the Shapes window onto the outline of a task or a sub-process. The side turns green.
2. Let go. The middle of the event sits on the side, and the status bar says what the event is attached to.
3. Drag the event along the outline to move it to another place or another side.
4. Drag it off the outline to take it off. The status bar says that it is no longer attached.
5. You can use the menu instead: right-click an event whose middle lies on an outline and choose **Attach to Activity**. **Detach from Activity** takes it off and leaves it where it is.

The side turns green only while **Glue** is on: see [Set what shapes snap and glue to](topic:snap-and-glue#general). The arrow keys take an event off in the same way as a drag.
## Flows that BPMN does not allow {#forbidden-flows}

BPMN does not allow every flow between every two shapes. DiaCraft does not draw one that breaks its rules, and leaves the drawing as it is. The status bar says what the rule is. It is the same when you move an end of a flow to another shape, reverse a flow, or choose another kind from its menu.

What to do instead, in three common cases:

| You want | Do this |
|---|---|
| A sequence flow from one pool to another | Draw a message flow: the Connector tool makes one between activities in two pools. A sequence flow stays inside one pool. |
| A flow out of an end event | For a message to another pool, set the event's result to **Message** on its right-click menu. Then draw a message flow from it. |
| A line from a task to data or to a note | Draw an association: the Connector tool makes one when an end is at data or at a text annotation. |

A shape that you drop on a flow splits it only when BPMN allows both parts. Otherwise the shape lands and the flow stays whole.

A flow that is in a drawing you open or paste stays as it is, also when BPMN does not allow it. A flow stays too when you move one of its shapes to another pool.

## Point a note at a shape {#note}

A BPMN **Text Annotation** points at a shape with a dotted line of its own. You need no Association for it.

1. Drop **Text Annotation** near the shape, and type the note.
2. Select the note. A yellow handle shows at the end of its dotted line.
3. Drag the handle onto the shape. The shape turns green, and the note is tied to it when you let go.

The note then moves with the shape, is copied with it and is deleted with it. To untie it, drag the handle to an empty place.

The right-click menu of the note has two items of its own:

- **Orientation** puts the bracket on the top, the bottom, the left or the right. **Automatic** turns it to the shape the note points at.
- **Resize with Text** makes the note as high as its words need. Choose it again to go back to the height you gave the note.

A note in an opened BPMN file keeps its Association and shows no dotted line until you drag its handle.

## Mark a pool as multi-instance {#multi-instance}

A BPMN pool can stand for several participants of one kind, such as all suppliers. Three upright bars at the bottom of its lane say so.

1. Right-click the title of a lane of the pool.
2. Choose **Multi-Instance**. The item is ticked, and the bars show at the bottom middle of the lane.

Choose the item again to take the bars away. The Shape Data window has the same choice, and an imported BPMN model sets it by itself. Each lane has its own mark. A lane too small for the bars shows none and keeps the choice.

**BPMN Attributes...** on the menu of the pool's frame opens the data of the pool. Right-click the pool's name to reach it.

## Describe the process {#process}

A page can say what its process is: a **Description**, a **Version** and an **Author**. DiaCraft keeps them with the page, in every file type, and a copy of the page takes them along.

To write them, open the card of the page:

- On the Process tab, in the BPMN group, choose [Process Properties](ctl:ProcessProperties).
- Or right-click the page's tab, then choose **Process Properties...**. The row is there for a BPMN page only.
- Or right-click an empty part of a BPMN page, then choose **Process Properties...** at the bottom of the menu.

The card holds the page's **Name**, **Version**, **Author** and **Description**. The description can have several lines: press [Enter](key:Enter) for a new one.

Choose **OK** to keep what you changed, the name of the page too, as one step of [Undo](cmd:edit.undo). A name that another page has is refused under its box, and the card stays open. **Cancel** and [Esc](key:Escape) change nothing.

With nothing selected, the [Shape Data Window](ctl:ShapeDataWindowShowHide) lists the same three values, and takes a new value there. A description of several lines shows its first line there, and you change it in the card or with **Edit Documentation...**. A program or a script sets the values with the command `bpmn.process_set`, and reads them with `bpmn.process`.

To show one of them in a shape's text:

1. Select the shape.
2. On the Insert tab, in the Text group, choose [Field](ctl:FieldInsert).
3. In **Category**, choose **Page Info**, and in **Field name** choose **Description**, **Version** or **Author**. A page with a BPMN shape on it lists all three.
4. Choose **OK**.

The field follows the value. See [Insert a field](topic:insert-field#insert).

## Write documentation {#documentation}

The **Documentation** of a BPMN shape, a flow, a lane or a page can hold more than plain words. DiaCraft keeps the text you type. A web page of the drawing shows it formatted, and a program that asks for the documentation gets it formatted too, by these marks:

| You type | To get |
|---|---|
| `**word**`, `*word*`, `~~word~~` | bold, italic and struck-through words |
| `# Title` | a heading; `##` is a smaller one |
| `- item` | an item of a list; two blanks before it make a list inside the list |
| `1. item` | an item of a numbered list |
| `[words](https://address)` | a link |
| `> words` | a quote |
| Words between two backticks, or four blanks before a line | code |

A table is a row of cells between bars, a row of dashes, then more rows. The line ends you type stay, and an empty line starts a new paragraph.

A backslash before a mark shows the mark: type `2\*3\*4` for 2\*3\*4. A picture shows its description only.

To write a documentation and see it formatted as you type:

1. Select the shape, flow or lane and open the [Shape Data Window](ctl:ShapeDataWindowShowHide). For the documentation of a page, select nothing.
2. Choose **Edit Documentation...** (**...**) at the end of the box of the documentation row.
3. Type in the box. The preview beside it, or below it in a narrow window, shows the text formatted.
4. Press [Ctrl+Enter](key:Ctrl+Enter) or choose **OK** to keep it, as one step of [Undo](cmd:edit.undo). [Enter](key:Enter) starts a new line. **Cancel** and [Esc](key:Escape) change nothing.

A text of several lines shows its first line in the Shape Data window, and you change it in this card. A link in the preview opens nothing: point to it to read its address. A very long text is shown as you typed it, with a note above the preview.

The **Process Properties** card shows the same preview beside its description.

To write the processes of a whole drawing as a web page or a PDF, see [Document a business process](topic:process-documentation).

## Say who does what {#who-does-what}

A drawing can hold a list of roles and entities, such as Clerk and Finance. A BPMN task or sub-process then names who has which part in it:

| Row of Shape Data | Who |
|---|---|
| Responsible | does the work |
| Accountable | answers for it |
| Consulted | is asked before it |
| Informed | is told when it is done |

### Keep the list {#resource-list}

Choose [Resources](ctl:Resources) on Process, BPMN. The card lists every role and entity with its kind and how many activities name it.

- Type a name in **New name**, choose its kind and press **Add**.
- Choose a row, then **Rename**, **Kind** or **Delete**. Each is one step that [Ctrl+Z](key:Cmd+Z) takes back.
- **Delete** of one that activities name asks first. **Remove** takes it out of those activities too.

A role or an entity that gets another name gets it on every activity too. The arrow keys move between the rows.

### Name who does what on activities {#activity-roles}

Right-click one or more tasks or sub-processes and choose **Resources...**. The card shows four lists, one for each row above.

- Tick a name to add it to that part, and clear the tick to take it away.
- A tick that the selected activities do not share shows as mixed. It stays as each activity had it unless you change it.
- The box **New name** adds a role to the list and ticks it nowhere.
- **OK** keeps what you changed as one step. **Cancel** and [Esc](key:Escape) change nothing.

Tab goes from list to list, the arrow keys move in a list and Space ticks.

The same tick lists open from the four rows in the Shape Data window, after a first name is set. The names show parted by semicolons. The last row, **Edit list...**, opens the list.

An activity pasted from another drawing keeps its names. A name the list lacks stands apart on both cards, with **Add to list**.

When a part has two or more names, give them in DiaCraft: another program may keep only one of them.

## Try a process out {#try-a-process-out}

DiaCraft can run the process you drew with made-up cases, and shows how long they take, where they wait and what they cost: see [Simulate a process](topic:process-simulation).

## Drill-down diagrams {#drill-down}

The Drill-down Diagram Shapes list one shape, **Pivot Node**. A node dropped on a page is one empty node. The diagram itself makes its other parts: the breakdown, the title, the information block and the connector. A program can drop them by their ids.

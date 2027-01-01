---
id: shape-menu-and-data
title: Use a shape's own menu and data
summary: Use a shape's menu, set its Shape Data, or add a ScreenTip that appears when you point to the shape.
keywords: decision, flowchart, shape data, properties, right-click, menu, status, cost, owner, metric, millimeters, millimetres, edit text, connector label
site: no
---
A shape can carry data of its own and commands of its own. The main shapes of the Basic Flowchart stencil, such as Process, Decision, Start/End and Subprocess, come with both. A shape of a drawing you open from a file can carry its own as well.

## Drop a flowchart shape

Drag **Decision** from the Basic Flowchart stencil onto the page. The size of Decision and of Process follows the units of the page:

- On a page measured in inches each is 1 inch wide and 0.75 inch high.
- On a page measured in millimeters each is 25 mm wide and 15 mm high.

The other shapes of the stencil drop at their millimeter size on every page. Each goes on the layer **Flowchart**; the two page references go on **Connector** too.

The units of a page are those of its drawing scale. A new drawing is measured in inches. To measure a page in millimeters, choose Design, Page Setup, or press [Shift+F5](key:Shift+F5). On the Drawing Scale tab, choose a metric scale or a custom scale in millimeters.

A shape you already have keeps its size, and so does a shape in an older drawing.

## Join the shapes

Drag with the [Connector Tool](ctl:ConnectorTool) from one shape to another. The connector it draws has 8 point text and goes on the layer **Connector**.

## Add a ScreenTip {#screen-tip}

1. Select one shape.
2. On Insert, choose [ScreenTip](ctl:ScreenTip).
3. Type or edit the text, then choose **OK**. To remove an existing tip, empty the box and choose **OK**. **Cancel** does not change the tip.
4. Rest the pointer on the shape to see its tip. The tip is not part of the drawing you print or export as a picture.

A tip can be read on a shape of a locked layer too. Over a group, you see the tip of the shape you point at, or the group's if that shape has none. A tip shows 12 lines at most; open [ScreenTip](ctl:ScreenTip) to read all of a longer one.

Shape tips follow **Show other ScreenTips** in File, Options, Advanced. If a shape's tip does not show, check that this box is ticked.

## Use the shape's menu {#menu}

Right-click a Decision, or select it and press [Shift+F10](key:Shift+F10) or the Menu key. Below the usual rows is **Properties**, which opens the Shape Data window. The rows **Set to Default Size** and **Resize with Text** are hidden on a new shape.

An Off-Page Reference also lists, above the usual rows, **Outgoing**, **Incoming**, **Circle** and **Arrow**: each changes its form, and the one in use is ticked. When you drop one, DiaCraft asks which page it leads to: see [Continue on another page](topic:add-hyperlinks#continue).

The shapes of BPMN Shapes list their kinds. A choice changes the figure, and the one in use is ticked.

- A Task lists its **Loop** and **Task Type** choices, a Gateway its **Gateway Type**, a message its **Initiating**, and a flow its kind.
- An event lists its **Event Type** and **Trigger/Result**.

- **Event Type** changes the rings. A start event has one thin ring, an intermediate event two, and an end event one thick ring. A non-interrupting event has dashed rings. A thrown event and an end event have a filled marker.
- **Trigger/Result** offers the triggers that the event's type allows. **TriggerOrResult** in the Shape Data window is the same choice: set it in either place, and the marker follows.
- A change of **Event Type** keeps a trigger that the new type offers; otherwise the trigger becomes **None**, and the status bar says why. A later change to a type that offers that trigger brings it back, unless you chose a trigger in between, **None** included.
- A flow can become a **Sequence Flow** (solid), a **Message Flow** (dashed) or an **Association** (dotted). A sequence flow then offers **Condition Type**, and an association **Direction**.
- A message is light while **Initiating** is ticked and dark when it is not.
- An expanded sub-process centers the markers along its bottom.

A Task, a Sub-Process and a Call Activity also list **Activity Type**, with **Task** and **Collapsed Sub-Process**. The choice turns the shape into that kind.

- A collapsed sub-process shows a boxed plus at the bottom and no task type marker. Its menu has **Ad-Hoc** and **Boundary** in place of **Task Type** and **Call**.
- A task has **Task Type** and **Call**, and no plus and no ad hoc tilde.
- The Shape Data window lists **SubProcessType** and **AdHoc** for a sub-process, and **TaskType** for a task.
- The shape keeps its task type and its ad hoc choice, so the marker comes back when you choose the other kind again.

A Task or Sub-Process also lists **Resources...**, which ticks who does it, who answers for it, who is asked before and who is told after. See [Say who does what](topic:business-process-diagrams#who-does-what).

The usual rows are Cut, Copy, Paste, Duplicate, a **Group** submenu, Container, **Hyperlink...**, **Add Comment**, **Edit Text**, Data and Format Shape.

- The **Group** submenu holds Group, Ungroup, Add to Group, Remove from Group and Convert to Group. **Convert to Group** works on pictures and shapes, but not on a group selected alone: see [Add pictures and SVG drawings](topic:pictures#convert).
- **Hyperlink...** opens the Hyperlinks dialog for the shape, where you type an address or choose a page and press OK.
- A shape that has links lists them by name instead, then **Edit Hyperlinks...**, which opens the dialog. Choosing a link follows it.
- **Add Comment** opens the Comments pane with a box for a comment on the shape.
- **Edit Text** opens the text of the shape you right-clicked, as [F2](key:F2) and a double-click do. Press [Esc](key:Escape) to finish.
- Edit Text is grayed when the shape's text is locked. A locked text does not open by F2, a double-click or typing either, and the status bar says why.

When the shapes you select include a connector and another shape, the menu ends with **Right-Angle Connector**, **Straight Connector**, **Curved Connector** and **Reset Connector**. The three styles change the connectors you selected, and Reset Connector takes them back to the route their style gives.

Right-click a connector alone to open its own menu. It has the rows of a shape's menu that a connector can use:

- Cut, Copy, Paste and Delete;
- the **Group** and **Container** submenus, **Hyperlink...** and **Add Comment**;
- **Edit Text**, the **Data** submenu and Format Shape;
- Bring to Front, Send to Back and the rows that set its routing.

**Edit Text** opens a box on the line where the connector's text is drawn, even when the connector has no text. Type, then press [Esc](key:Escape). It is grayed when the connector's text is locked. With a connector and another shape selected, Edit Text opens the text of the one you right-clicked.

### Commands of a shape from a file {#file-commands}

A shape of a drawing you open can bring commands of its own, such as a door that lists its widths. Choose one, and the shape changes in one step of Undo, called Shape Action. A command runs only when you choose it, never because you opened the drawing.

- An arrow at the right of a command means that it opens a submenu.
- While the menu is open, the underlined letter of a command chooses it.
- If a command cannot change everything it names, the status bar says what it left as it was.
- A command can change two sizes one after the other. The second change then reads what the first one made.
- A command can open a dialog or a pane, such as Page Setup or Format Shape. On a lane or a phase of a flowchart, a command can also add one before it.
- A command can follow a link or go to a page. It follows what a link you click follows: a web, FTP or mail address, or a page of this drawing. It opens no file and no program.
- A grayed command cannot be used. Point at it to read why. DiaCraft runs no macro and no add-on of a file.
- A shape on a locked layer keeps its menu, but its commands change nothing until you unlock the layer.

A page of a drawing you open can bring commands of its own. Right-click an empty part of the page to see them above the usual rows.

## Action tags {#action-tags}

A shape of a drawing you open can have small round buttons beside it, each with an "i". They are action tags. Press one to open its menu; its actions work as those of the shape's own menu do.

- A tag shows while the pointer is over its shape, while the shape is selected, or all the time, as the drawing says. Point at the button to read its tip.
- A tag's actions are in its menu and not in the shape's own right-click menu.
- A selection handle under the pointer takes a press before a tag, and a tag takes it before a shape.
- Buttons are not part of the drawing: they are not printed or exported, and Presentation Mode shows none.
- A shape on a hidden or locked layer shows none.

A page can have action tags of its own. They stand on the page, and their actions are in their own menus. By the drawing, one shows while the pointer is over the page, or always. One set to show only while selected never shows on a page.

With no shape selected, [Alt+Shift+F10](key:Alt+Shift+F10) opens a tag of the page. With **Show Action Tags on shapes** off, the page's actions stand in the menu of an empty part of the page.

Without a pointer, select the shape or move to it with [Tab](key:Tab), then press [Alt+Shift+F10](key:Alt+Shift+F10). With more than one tag, press it again after [Esc](key:Escape) for the next one.

To hide the buttons, clear **Show Action Tags on shapes** in File, Options, Advanced. Their actions then appear in the shape's own menu.

## Fill in the data {#data}

Select the Decision and open the [Shape Data Window](ctl:ShapeDataWindowShowHide), or choose Properties in its menu. The window lists seven fields:

| Field | What you type |
|---|---|
| Cost | an amount, such as `1250.50` |
| Process Number | a number |
| Owner | text |
| Function | text |
| Start Date | a date, such as `2026-03-04` |
| End Date | a date |
| Status | a choice from the list |

**Status** is a list: Not Started, In Progress, Completed, Deferred and Waiting on Input. Choose **(blank)** to leave it empty, or **New value...** to type another, which joins the list of that shape.

A long field name breaks onto more lines at the left of the window, three at most, and a name longer than that ends in an ellipsis. Point at the field's box to read the whole name and the field's prompt.

A new shape has empty fields. The data is kept when you save the drawing as a DiaCraft drawing, as a VSDX file or as an OpenDocument drawing.

With nothing selected, the window lists the data of the page itself. A BPMN page has its description, version and author there: see [Describe the process](topic:business-process-diagrams#process).

The documentation row of a BPMN shape, a flow, a lane or a page has a **...** button, **Edit Documentation...**: see [Write documentation](topic:business-process-diagrams#documentation).

## From the command line

A program can list a shape's menu and its submenus with [Shape Actions](cmd:shape.actions) and choose an item with [Run Shape Action](cmd:shape.run_action). A program's choice opens no window, no address and no page: the answer says what a person's choice would open. Shape Actions also answers the action tags of the shape, each with its rows and whether it shows.

[Set to Default Size](cmd:shape.restore_default_size) puts a shape back to the default size its stencil defines for it, as the shapes of Basic Flowchart do.

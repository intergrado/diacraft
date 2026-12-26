---
id: check-diagram
title: Check a diagram
summary: Check a drawing against rules, such as a connector that joins nothing or two shapes drawn over each other, and go through the issues the Issues pane lists.
keywords: check diagram, validate, validation, rules, rule set, issues, issues window, issues pane, ignore, ignore rule, show ignored issues, import rules, flowchart rule set, bpmn 2.0 rule set, bpmn rules, loose connector, overlapping shapes, process tab, diagram validation, delete connector, fix an issue, change to message flow, change to sequence flow, select all of them, create its page
description: Check a drawing against a set of rules, list the issues in the Issues pane, mend some with a button, ignore those you accept, and import rule sets.
---
A drawing can break rules that no one writes down: a connector that joins nothing, a step that no line reaches, two shapes drawn on top of each other. DiaCraft checks a drawing against a set of rules and lists each break as an **issue**. Nothing in the drawing changes until you choose to fix an issue.

## Check the drawing {#check}

On the Process tab, in the Diagram Validation group, choose [Check Diagram](ctl:DiagramCheckMenu). The check looks at every foreground page and lists the issues in the **Issues** pane, at the right of the drawing area.

The pane does not check again by itself: choose Check Diagram again after you change the drawing. Undo takes a check back, and the list returns to what it was.

When the drawing breaks none of its rules, a box says so and the pane stays closed.

A drawing that holds no rule set is checked against the **DiaCraft Rule Set**, which the check imports into it first.

## What the rules look for {#rules}

A drawing holds **rule sets**. Each rule set holds rules, and each rule has a category. DiaCraft ships four:

The **DiaCraft Rule Set** looks for two things:

- a connector that is not glued to a shape at one end or both: **Loose connector**;
- a shape that overlaps another shape on the same page: **Overlapping shapes**.

The **Flowchart Rule Set** looks for these:

- a connector not glued at both ends;
- a step with no connector in or no connector out;
- a page with no start shape or no end shape;
- a shape that nothing joins;
- a start or end shape with connectors both in and out;
- a decision with fewer than two ways out;
- a connector glued to a shape that is not a flowchart shape;
- a flowchart shape with no text;
- a shape in no swimlane of a cross-functional flowchart.

The **BPMN 2.0 Rule Set** checks that the shapes of a BPMN process are joined as BPMN 2.0 asks. Its 76 rules look for these:

- **Start and end events:** a process or an expanded sub-process that has a start event and no end event, or an end event and no start event. Also a start event that no sequence flow leaves or that one leads into, and an end event that no sequence flow reaches or that one leaves.
- **Intermediate events:** an event with a sequence flow too few or too many. Also an event that is attached to an activity, or is not, where its kind asks for the other.
- **Activities:** an activity with no sequence flow in or out where the process has a start or end event, and one that only a conditional flow leaves. Also a sequence flow at an activity for compensation.
- **Gateways:** a gateway that neither splits nor merges the flow, and a conditional flow out of a gateway. Also an event-based gateway that leads to something it cannot wait for, and a page where some exclusive gateways show their X and others do not.
- **Flows:** a flow with a loose end or with both ends on one shape, and a message flow that stays in one pool. Also a sequence flow between two pools or across the edge of an expanded sub-process.
- **Message flows at a shape that cannot take them:** into a send task or out of a receive task, for example. Also at an event whose trigger is not a message.
- **Data, associations and messages:** a data object or data store that no association links, and an association that links no data, message or note. Also a message with neither an association nor a place on a message flow.
- **Event and ad hoc sub-processes:** an event sub-process that a sequence flow touches or that does not hold exactly one start event it may start on. Also an ad hoc sub-process with no task or with a start or end event.

The **DiaCraft BPMN Rule Set** adds checks of DiaCraft's own. It looks for these:

- **Pages:** a page with no name, and two pages of one name.
- **Names:** two lanes or two phases of one name in a pool, and two pools of one name in the drawing. Also two activities, events or gateways of one name in a process.
- **Flows:** two flows of one kind from the same shape to the same shape.
- **Start events:** more than one start event with no trigger in a process.
- **Attached events:** an event of a kind that cannot be attached to its activity, such as a start event on a task.
- **Compensation:** a compensation event attached to an activity with no association to an activity for compensation in the same process. Also a compensation start event that does not start an event sub-process.
- **Link events:** a link event with no name, a sequence flow into a catching link event, and a sequence flow out of a throwing link event. Also a link event with no partner of its name in the same process, and two catching link events of one name.
- **Event sub-processes:** a sequence flow into or out of an expanded event sub-process.
- **Gateways:** a gateway that both merges and splits the flow, and a flow from an event-based gateway to an element that cannot wait for an event.
- **Sub-process pages:** a collapsed sub-process or call activity that leads to no page of the drawing, and a pool on a page that a sub-process of the drawing leads to. A link to another document is not an issue, and a page that only call activities lead to may hold pools.

Blanks at the ends of a name and capital letters make no difference: "Sales" and "sales" are one name. Every new lane has the same label, and so has every new phase and every new pool, so give each one a name of its own. Every shape that shares its name is listed, so you can choose which to change.

The Basic Flowchart and Cross-Functional Flowchart templates hold the Flowchart Rule Set already. The BPMN Diagram template and the finished BPMN processes hold both BPMN rule sets. Their drawings are checked against those two and not against the DiaCraft Rule Set, unless you import that too.

A BPMN drawing you make in any other way holds no BPMN rule set until you import one.

Two shapes overlap when both are at the top of the page, both have an area, and the area they share is larger than a hundredth of a square inch.

A group covers what its own outline and the outlines of its parts cover, so a BPMN task or a cube counts whole. The check follows the outlines. A shape that only has the other's box over it does not count.

These pairs are not counted:

- a shape inside a container, and the container;
- a callout and its shape;
- an event and the activity it is attached to;
- a shape glued by its pin to a point of another, and that shape;
- two parts of one group.

A BPMN Group takes no part, as it is drawn round or across other shapes.

## Go through the issues {#pane}

The **Issues** pane lists each issue with the **Rule** that raised it and its **Category**. Choose an issue to go to its page and select its shape. An issue of a page has no shape, and selects none.

- Right-click an issue to ignore it, ignore its rule, show the ignored issues, or arrange the list by rule, by category or by page.
- The line at the bottom of the pane says when the drawing was last checked and how many issues are listed and ignored. It writes the date and time as your system does.
- An issue whose shape has been deleted since the check stays on the list as it was, and choosing it selects nothing. An issue whose page has been deleted stays on the list, grayed. The next check takes both away.

You can open and close the pane with [Issues Window](ctl:IssuesWindow). The issues are saved with the drawing, so the pane shows them again when you open the file.

## Fix an issue {#fix}

Some issues have a button that mends them. Choose the issue, and its button shows under its row. A fix that changes the drawing is one step, and Undo takes it back.

- **Delete Connector** deletes a connector with a loose end, or with both ends on one shape.
- **Change to Message Flow** changes a sequence flow that joins two pools. It shows only where a message flow may join the two.
- **Change to Sequence Flow** changes a message flow that stays in one pool. It shows only where a sequence flow may join the two.
- **Select Both** selects the shape and every shape it overlaps, so that you can move them apart.
- **Select All of Them** selects the doubled things of one group. They are lanes, phases, pools or elements of one name, link events of one name, or flows between the same two shapes.
- **Edit Text** opens the text of a link event that has no name.
- **Create Its Page** makes a page for a collapsed sub-process that leads to none.

A button shows only while its fix still fits the drawing. Where the lock of a layer stops a change, a notice says so. The list does not change when you fix an issue: check the diagram again to see what is left.

## Ignore an issue or a rule {#ignore}

Use [Ignore This Issue](ctl:IgnoreThisIssueMenu) on the Process tab, or the right-click menu of the pane, for what you accept.

- **Ignore This Issue** hides one issue.
- **Ignore Rule** hides every issue of the issue's rule.
- **Show Ignored Issues** lists the ignored issues too, in a shaded row, with a column that says whether the issue or its rule is ignored.
- **Stop Ignoring This Issue** and **Stop Ignoring Rule** bring the issues back.

An issue you ignored stays ignored when you check again, and so does a rule. Each of these is one undo step. A lock on a layer never stops you from ignoring an issue, because ignoring changes no shape.

## Choose the rules {#rules-to-check}

Choose [Rules to Check](ctl:RulesToCheck) to see the rule sets of the drawing. A ticked rule set is checked. Untick one to leave it out; its issues leave the list and come back if you tick it again. The BPMN 2.0 Rule Set is listed there as **BPMN 2.0**, and the Flowchart Rule Set as **Flowchart**.

Choose [Import Rules From](ctl:RulesImportFrom) to put one of the four rule sets that DiaCraft ships into the drawing. It can also copy every rule set of another open drawing, or of a drawing you choose. A rule set that the drawing already holds under the same name is replaced, so importing twice leaves one.

Between the four rule sets and **From a Drawing...**, each other drawing you have open that holds rule sets has a row with the name on its tab. Choose it to copy all its rule sets as they are now, with changes you have not saved. That drawing is not changed.

For a drawing that is not open, choose **From a Drawing...** and pick the file. The drawing you pick does not open.

One Undo takes either import back. A drawing that holds no rule set, or rules that DiaCraft cannot read, gives a notice and changes nothing.

## What a file keeps {#files}

A `.vsdx` file may carry rule sets of its own: a BPMN 2.0 rule set, for example, or a company's. They are kept as they are, listed in Rules to Check, checked by their own rules and saved again with the file.

DiaCraft runs a rule when every function in its expressions is one it knows. When a rule set has a rule that DiaCraft cannot run, Rules to Check says so after its name, and the check leaves the issues of that rule in place.

A file can also hold rules that DiaCraft cannot read at all. DiaCraft keeps them in the file as they are. Check Diagram, the Issues pane and Rules to Check then say that the check did not use them.

Saving as a `.vsdx` drawing writes the rule sets, the issues and when the drawing was last checked into the file. A DiaCraft drawing and an OpenDocument drawing keep them too.

## What the check leaves out {#not-yet}

The check does not look for missing alt text. For that, see [Check a drawing's accessibility](topic:accessibility-check). It also does not offer a fix that glues a connector or moves a shape for you.

---
id: open-process-models
title: Open a BPMN or XPDL process model
summary: Open a BPMN 2.0 or XPDL process model of another program as an editable drawing, and see what the card says and what is left out.
keywords: bpmn, xpdl, process model, business process, workflow, import, open, interchange, modeler, pool, lane, task, event, gateway, sub-process, flow, layout, places, card, left out
site: no
---
DiaCraft opens a process model as a new drawing, on the desktop and in the browser. Steps, flows, pools and lanes become BPMN shapes and connectors that you can edit. The file stays as it was.

## Open the model {#open}

1. Choose [Open](cmd:file.open).
2. On the desktop, choose the type in the list of types. In the browser, choose the file.
3. Read the card over the drawing.

| Type | List of types | Ends in |
|---|---|---|
| A BPMN 2.0 process model | **BPMN process models** | `.bpmn` |
| An XPDL process model, version 1.0 to 2.2 | **XPDL process models** | `.xpdl` or `.xml` |

DiaCraft never opens a picture, a file or an address that a model names.

## What the model becomes {#shapes}

| In the model | In the drawing |
|---|---|
| Tasks, sub-processes and calls | The shapes of the BPMN stencil, with their type, loop and other markers in Shape Data. |
| Events and gateways | The event or gateway with its trigger or type. An event on the edge of an activity is attached to it and moves with it. |
| Pools and lanes | Pools whose lanes hold their shapes. Of lanes in lanes, the innermost are kept. |
| Data, groups and notes | Their BPMN shapes, with the text. |
| Flows and associations | The BPMN connectors, with their names and the mark of a default flow. |

The id, the documentation and other details of an element are in the [Shape Data](topic:shape-data) of its shape.

## Where the shapes go {#layout}

The shapes and lines stand where the file puts them. Each diagram of a BPMN model and each page of an XPDL model becomes a page with its name.

A model without places is laid out when it opens, and the card says so. The steps run from left to right in the order of the flows. With pools and lanes, each step stands in its own lane. Lay a page out again at any time with [Re-Layout Page](cmd:page.relayout).

A model can say how many of its units make an inch. When it says nothing, or a number that cannot be right, DiaCraft takes 96. The card names the number it used.

## BPMN models {#bpmn}

- A Message shape on a message flow and data on a sequence flow are glued to the middle of the flow and follow it. So is an association from a note to a flow.
- A sub-process that the diagram shows open, or draws together with its steps, holds its steps, its data, its notes and the flows between them. Move, copy or delete it, and they go with it.
- The file's colors, the places and the text sizes of its labels, who does each activity and its categories come in too. So does Shape Data that DiaCraft stored.
- A closed sub-process is linked to the page that shows its steps, when the model has one. So is a call activity whose process has a page. See [Add hyperlinks to shapes](topic:add-hyperlinks).
- Scenarios for a simulation come with the model. The card names them, and says which of their values are left out or stay unused. See [Simulate a process](topic:process-simulation#bpmn-files).
- The settings that the program which made the file keeps for itself are kept in the drawing, and a save writes them back. So are technical details that no shape shows, such as the date of a timer or the message an event waits for.
- A drawing handed on holds those settings and details too, and no page shows them: see [Before you hand a drawing on](topic:save-process-models#other-programs).

To write a model back, see [Save a drawing as a BPMN process model](topic:save-process-models).

## XPDL models {#xpdl}

XPDL is the Workflow Management Coalition's file format for process models. Programs write the places in it in different ways, so DiaCraft uses the way that fits the file.

- A shape with no place stands under the drawing, when other shapes on its page have one. A data symbol with no place is left out, with its lines, and the card counts both.
- A line whose points do not meet its shapes gets a new path.
- A line that does not say which shapes it joins is glued to those its path ends on.
- A sub-process opens with its steps when the file shows it open and the steps are inside it.

DiaCraft does not save XPDL files.

## What the card says {#card}

The card counts what was approximated or left out, and names the first few of each. For an XPDL model it also says:

- the version of the file, such as *The file was read as XPDL 2.1.*;
- which places were read in another way than the standard's;
- how many other programs saved places in the file. DiaCraft uses those of one.

## What is left out {#left-out}

- **The steps of a closed sub-process.** The card counts the sub-process.
- **Details for running a process.** Of an XPDL model, the card names the kinds that are left out, such as performers and data fields. Those of a BPMN model are kept in the drawing. The card counts a detail that DiaCraft cannot keep.
- **Settings of other programs.** The card counts them. Those of an XPDL model are its extended attributes, by name. Those of a BPMN model are left out only where no shape or page can hold them.
- **Colors and hidden elements of an XPDL model.** Its shapes have DiaCraft's own colors.
- **Choices without a gateway.** An XPDL step can choose between the lines that leave it. The card counts such steps.
- **Choreographies** of a BPMN model.

## When a model is refused {#refused}

A file that is no process model, or has a mistake in it, is refused in words. The drawing you had open stays.

So is a file that has a document type declaration or is larger than 16 MB. A file in UTF-8, UTF-16, Windows-1252 or ISO-8859-1 is read. One in another older encoding opens only when all its letters are plain ASCII: save it as UTF-8 first.

A drawing holds at most 5,000 shapes and 8,000 connectors of a model.

For other kinds of file, see [Open a DOT, GraphML or Mermaid file](topic:open-graph-files).

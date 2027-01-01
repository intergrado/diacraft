---
id: the-process-tab
title: The Process tab
summary: The Process tab gives steps their own pages, checks a drawing, simulates a BPMN process and documents it. Its workflow controls are grayed.
keywords: process tab, process, subprocess, sub-process, link to page, simulation, check diagram, validate, validation, rules, issues window, workflow, stage outline, process document, export to document, not available
description: The Process tab makes sub-process pages, checks a drawing, simulates a process and writes its document. Its grayed controls have ways round them.
---
The Process tab is for work on process diagrams across pages and files. These parts of it work:

- the Subprocess group: see [Sub-process pages](topic:sub-process-pages);
- the Diagram Validation group: see [Check a diagram](topic:check-diagram);
- the BPMN group: see [Describe the process](topic:business-process-diagrams#process);
- the Simulation group: see [Simulate a process](topic:process-simulation);
- **Process Document** and **Word** of the Export group: see [Document a business process](topic:process-documentation).

The other controls are grayed, and each tip says "Not available yet". This topic says what DiaCraft offers in their place. To draw a process, see [Draw business process diagrams](topic:business-process-diagrams) and [Cross-functional flowcharts](topic:cross-functional-flowcharts).

## Subprocess {#subprocess}

[Create New](ctl:SubprocessCreateNew), [Link to Existing](ctl:SubprocessLinkToExisting) and [Create from Selection](ctl:SubprocessCreateFromSelection) work with pages for steps. They give a step a page, link a shape to one, and move shapes out to one. See [Sub-process pages](topic:sub-process-pages).

## Diagram Validation {#validation}

[Check Diagram](ctl:DiagramCheckMenu) checks a diagram against the rules of its kind, such as a decision with one way out. It lists what breaks them in the Issues pane. [Ignore This Issue](ctl:IgnoreThisIssueMenu) hides an issue or a rule you accept, and [Issues Window](ctl:IssuesWindow) shows or hides the pane. See [Check a diagram](topic:check-diagram).

Whether a drawing can be read with a screen reader is a separate check: see [Check a drawing's accessibility](topic:accessibility-check).

## BPMN {#bpmn}

[Process Properties](ctl:ProcessProperties) opens a card with the page's name, version, author and description. See [Describe the process](topic:business-process-diagrams#process).

[Resources](ctl:Resources) opens the drawing's list of roles and entities. See [Say who does what](topic:business-process-diagrams#who-does-what).

## Simulation {#simulation}

[Simulation View](ctl:SimulationView) checks a BPMN process and runs it with made-up cases. [Run](ctl:SimulationRun) and [Stop](ctl:SimulationStop) begin and end a run, and [Results](ctl:SimulationResults) shows its tables below the drawing. See [Simulate a process](topic:process-simulation).

## Workflow {#workflow}

The workflow group's **Import**, **Export**, **Stage Outline** and **Create Workflow** are grayed. DiaCraft does not exchange a process with a workflow server.

## Export {#export}

[Process Document](ctl:ProcessDocument) writes the processes of a BPMN drawing as one web page or PDF, and [Word](ctl:ExportToWord) writes them as a Word document. See [Document a business process](topic:process-documentation#window). In a browser, **Word** is grayed.

To put the diagram alone in a document, export it as a picture: see [The View tab](topic:the-view-tab#export).

---
id: cross-functional-flowcharts
title: Cross-functional flowcharts
summary: Draw a flowchart in swimlanes: add lanes and separators, turn or mirror the structure, move lanes, set margins, turn labels and choose one of twelve styles.
keywords: cross-functional flowchart, swimlane, swimlanes, lanes, lane, phase, phases, separator, function, process, responsibility, orientation, direction, right to left, mirror, rotate lane label, margins, style
description: Draw a flowchart in swimlanes: add lanes and separators, turn or mirror the structure, move lanes, set their margins and labels and choose a style.
---
A cross-functional flowchart shows who does each step of a process. Each person or team has a lane, and phases cut across the lanes in time.

A shape you drop in a lane belongs to it and moves with it. While the page on view has such a structure, the Cross-Functional Flowchart tab shows at the right end of the tab row.

## Start one {#start}

- In the File view, choose **New**, then **Cross-Functional Flowchart**: its detail shows four variants under the picture. Choose one, then **Create**:
  - **Cross-Functional Flowchart**, marked when the detail opens: a page with a structure of two lanes and one phase, ready to name.
  - **Horizontal Cross-Functional Flowchart**: three lanes one under the next, with a sample flowchart of a support request.
  - **Shared Process Cross-Functional Flowchart**: three lanes, with a sample of a new product in which one step is shared by two lanes.
  - **Vertical Cross-Functional Flowchart**: four lanes side by side, with a sample of a purchase request.
- Each of the three samples has one separator and a flowchart of connected shapes. Type over their words, or delete them.
- Or drop **Swimlane** from the Cross-Functional Flowchart Shapes stencil on a page with no lanes: it makes a structure of one lane and one phase.
- On a structure, a dropped Swimlane adds a lane before or after the lane under it, and a dropped **Separator** splits the phase under it. While you hold a **Swimlane** over the structure, a bar shows where the lane will go in.

Type over a lane's label, **Function**, and a phase's label, **Phase**, to name them. Then drop your flowchart shapes in the lanes.

While you hold a **Separator** over a flowchart, a line shows where it will split the phase.

Was a `.vsdx` drawing saved by an earlier version of DiaCraft? Open it and save it once, and other programs know its flowchart with lanes again.

## Add lanes and separators {#insert}

Select a lane, then on the Cross-Functional Flowchart tab:

- [Swimlane](ctl:InsertSwimlane) adds a lane after it, or at the end when no lane is selected. The arrow of the button offers [Insert Swimlane Before](ctl:SwimlaneInsertBefore) and [Insert Swimlane After](ctl:SwimlaneInsertAfter). The new lane is as thick as the one beside it, and the lanes after it make room.
- [Separator](ctl:InsertSeparator) splits a phase in two, so that the lanes are divided in time. The new phase is the part before the line, and the old one stays behind it with its label. A structure with no phases gets two. The lanes keep their length.
- [Page](ctl:InsertPage) adds a page the size of the printer paper, ready for the next part of the process. Its structure has the same lanes, titles, thicknesses, style and direction, and one phase.

The lane or phase made is selected.

Click a phase's label to select it. Its line across the lanes takes no click: the click goes to the lane behind it.

Open a lane's own menu with a right click, or with [Shift+F10](key:Shift+F10) on a selected lane. It holds **Insert 'Swimlane' Before** and **Insert 'Swimlane' After**, in a group of their own after **Cut**, **Copy** and **Paste**. The menu of a lane or a phase also has **Swimlane**, with **Insert Separator** and **Rotate Lane Label**.

## What goes with a lane or a phase {#members}

A shape in a lane belongs to the lane, and to the phase it stands in. Move it to another lane or phase, and it takes the new ones. A connector glued to two shapes of one lane belongs to that lane too. A connector from one lane to another belongs to no one lane.

- **Move or copy a lane**, and its shapes and their connectors go with it. **Delete or cut a lane**, and what it holds goes too.
- **A phase holds no shape of its own.** Copy, delete or cut a phase, and only its separator goes: the shapes stay in their lanes. A deleted phase gives its shapes to the neighbor that takes its place.
- **Take a shape out** of its lane and phase without moving it: right-click it, choose **Container**, then **Remove from Container**. See [Containers](topic:containers#members).
- **A locked lane keeps its shapes.** Drag one out, and it moves but stays in the lane, and the status bar says so. No shape joins a locked lane. See [The lock](topic:containers#lock).

## Arrange the structure {#arrange}

- [Orientation](ctl:SwimlaneOrientation): [Horizontal](ctl:SwimlaneHorizontal) puts the lanes one under the next, [Vertical](ctl:SwimlaneVertical) side by side.
- [Direction](ctl:SwimlaneDirection): [Left to Right](ctl:SwimlaneLeftToRight), or [Right to Left](ctl:SwimlaneRightToLeft) for the mirror image. The way the structure runs is marked.
  - Right to Left puts the lane labels at the right end. The phases run from the right, and the shapes in the lanes move with them. Vertical lanes then run from the right, with the phase labels on the right side.
  - A title down the left side of the frame, or a pool's name strip, goes to the right side too. The frame moves by its width, so the lanes stay where they are.
  - If the lanes are horizontal and the page's connector routing has a direction, it changes too. Vertical lanes leave it as it is.
- [Margins](ctl:ContainerMargins): the room kept round the shapes in each lane, from nine lengths in the page's units. The length the structure has is marked.
- [Move Earlier](ctl:SwimlaneEarlier) and [Move Later](ctl:SwimlaneLater): move the lane selected one place along the lanes, with what it holds. You can also drag a lane by its label to another place. While you drag, a bar shows where the lane will land, and [Esc](key:Escape) leaves it where it was.

Drag the edge of a lane to make it thicker: the lanes after it make room. Resize the frame to make every lane longer.

Drag the line behind a phase to make it wider: the phases behind it move along with their shapes. Point at the line in the band above the lanes, or beside vertical lanes. The line at the end of the last phase makes the lanes longer.

Delete a phase, and its neighbor takes the place. The last separator stays: to remove the flowchart, delete its frame.

## Design {#design}

- [Rotate Lane Label](ctl:RotateLaneLabel) turns the words in the title strip of the lanes selected by a quarter, or back. The strip stays where it is.
- [Style](ctl:SwimlaneStyles) gives the structure one of twelve styles: with or without fill, with the title across the top or down the side. The structure's style is marked. See [Containers](topic:containers#swimlane-styles). A style is not applied when the frame, a lane or a phase is on a locked layer, and a message names the shape.

Each choice on the tab is one step, so [Ctrl+Z](key:Cmd+Z) takes it back.

A [theme](topic:themes#changes) colors the headings of the frame, the lanes and the phases, and all their edges. The style still says whether the ground of the lanes is filled. A lane or a heading you colored yourself keeps its color, also when it moves.

## What the tab works on {#selection}

The tab works on the lane, the phase or the structure selected, and on the page's first structure when nothing of one is selected. Move Earlier and Move Later need a lane selected. A lane on a locked layer cannot be moved or changed, and the tab says so.

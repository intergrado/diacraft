---
id: whats-new
title: What's New
summary: The release notes of DiaCraft 0.3.1 and of the versions before it.
keywords: what's new, new, release, release notes, changes, changelog, version, update, updated
unlisted: yes
site: no
---
These are the notes of DiaCraft 0.3.1 and of the releases before it. [All release notes](https://diacraft.dev/changelog) are on the website.

## New in 0.3.1 {#v0-3-1}

Drawing and editing now do what people know from other programs, also in many small things. F4 repeats what you did last. Windows stand side by side and have scroll bars, and a group opens in a window of its own.

One window holds several drawings, each in a tab. BPMN processes can be checked, simulated, documented and saved as `.bpmn` files. The whole window comes in ten languages. Drawings in `.odg`, .drawio and Excalidraw files open much as they look in the program that made them, and a save keeps that look.

Plumbing fittings, AutoCorrect, a hand-drawn button, tables in `.odg` files, six more picture types and a PDF of all pages are new. Many faults of 0.3.0 are fixed. A few things work differently on purpose.

### Drawing and editing {#v0-3-1-drawing-and-editing}

- **Repeat.** F4 does again what you last drew, typed, formatted or aligned. So do Ctrl+Y and the button beside Undo when there is nothing to redo. Moves are not repeated. With nothing selected, a repeated format goes to the shapes that you draw next.
- **Scroll bars.** Each window has one at the right and one beside the page tabs. Page Up, Page Down, Home and End scroll too. So do the arrow keys when nothing is selected.
- **Scroll Lock.** With it on, the arrow keys scroll the drawing, also with Shift. The selected shapes stay. This does not work on a Mac.
- **Dragging to an edge.** Hold what you drag at an edge of the drawing area, and the view scrolls. Esc ends the drag and takes you back.
- **Dragging shapes.** The shapes stay until you let go, and a pale copy goes with the pointer. A gray line stands for a connector to a shape that stays.
- **Windows side by side.** Arrange All and Cascade on the View tab show all open drawings at once. A click, a drag and a dropped shape work in each.
- **Boxes for each window.** Each window of a drawing has its own boxes for Ruler, Grid, Guides, Page Breaks and Connection Points on the View tab.
- **Selecting.** A click finds an arc, an ellipse and a rounded corner where they are drawn. It also finds a part of a group that stands far from the rest.
- **Very many shapes.** Select All takes every shape of a page, and you can then delete, move, copy or ungroup them all. Most other commands take 10,000 shapes or more. Before, 5,000 was the most. A click, Area Select and snapping reach every shape too.
- **Select by Type** selects by shape type, by role or by layer, one at a time. It also finds callouts and shapes on no layer. You can search the layers.
- **Drawing aids**, on at first, pull a line onto level, upright or a diagonal, and a rectangle or ellipse onto a square or circle. They also pull an end that you drag later. Snap & Glue turns them off. What you draw no longer snaps into line with shapes far from it.
- **An empty page.** The first shape goes to the middle when you drop it near there. Clear Dynamic Grid on the View tab to turn this off.
- **A tip at the pointer** says what a point that you drag snaps or glues to, such as Snap to Vertex or Glue to Connection Point.
- **Drawing tools.** With any of them, a click selects a shape. With Line, Arc or the Pencil, drag the corners of the selected path, or draw on from its ends.
- **Pencil.** It reshapes a freeform curve by its inner points, an ellipse by the ends of its axes and a connector by its middle leg. It changes the points of a shape inside a group too.
- **Walls and block arrows** have a handle in the middle of each long side for their thickness. Size & Position shows it as Height. Both ends stay in place.
- **Locked handles.** A thin line runs through each handle that a lock holds, also at the ends of a line.
- **Arcs and lines.** A drawn arc has a handle on its bow. With several lines selected, Size & Position changes their length, angle or height at once. An end that you draw or drag snaps to the ends and corners of other lines. A line can have a width of 0 pt, which is a hairline.
- **Shape operations** such as Union work on a single shape and on whole groups. Union and Subtract accept lines and connectors too, and remove them. A straight piece or a single arc that Trim makes is a line with two ends, which you can drag and glue. The last shape made is then selected.
- **Pictures in shape operations.** Union, Subtract and the others now treat a picture as a rectangle. DiaCraft asks first, because the picture is removed. Offset keeps it.
- **Gliding.** Shapes glide to their new places after Align, Distribute or a layout. Clear Enable transitions in File, Options, Advanced to turn this off.
- **Mini toolbar.** It shows at once when you select words with a drag, double-click or triple-click. File, Options, General turns this off. It now has text boxes and Auto Align.
- **Action tags.** A shape that has them shows small round buttons. Each opens a menu of its own, and the actions are no longer in the right-click menu. A page can have some too.
- **Menus that come with a drawing.** The items that a shape brings along can follow a link, go to a page, open a dialog or add a lane. Before, such items were gray. The items of a page are on the right-click menu of an empty place.
- **Behavior.** This dialog on the Developer tab sets what a double-click on a shape does and how a connector runs. It can make a shape a line or a box.
- **Paste as Hyperlink** links the selected shapes to a file that you copied in the file manager. With nothing selected, the page gets the link. No text box is made.
- **Paste after Cut** and the first paste on another page put the shapes where they were. If that is out of sight, they come to the middle of the view.
- **Drawing Explorer** has right-click menus with the main commands for the drawing, pages, shapes, layers, masters and patterns. A layer opens on the shapes that are on it.
- **Styles and protection.** In Drawing Explorer, you can add, change, rename, delete and apply styles. You can also protect the styles, background pages, shapes or masters of a drawing there.
- **Docking.** Drag the title of a pane to the left, right, top or bottom edge of the drawing. The Shapes window docks there too. DiaCraft remembers where they are.
- **Panes** can hide by themselves: a pane folds to a strip, and pointing at the strip opens it. Choose AutoHide in the menu of the pane. Drag the line between two panes to size them, or double-click it to make them equal again. A floating Size & Position pane is as high as its rows.
- **Panes outside the window.** Drag a pane or the Shapes window out, also to another screen. In the browser and on Linux with Wayland they stay inside.
- **Next page.** Ctrl+Page Down goes to the next page, and Ctrl+Page Up to the one before.
- **Layers** go with shapes that you paste, move or copy to another page ([issue 107](https://github.com/intergrado/diacraft/issues/107)). You can paste pictures on another page too.
- **Rulers.** Hold Ctrl (Command on a Mac) and drag from a ruler to move its zero ([issue 95](https://github.com/intergrado/diacraft/issues/95)). Dotted lines show the edges and the middle of a shape that you move.
- **Finer rulers.** The ticks can stand closer, and differ in length as on a wooden ruler. They are equally sharp at every zoom. A shape that you drag stops at them too.
- **Ruler numbers** never touch. They stand at whole units, and at parts of a unit only where there is room. In metric units they can stand closer, such as every 10 mm at 100%, not 20. In feet and inches they read like 0' 3".
- **A fixed grid** pulls a shape at every step of its spacing, even where DiaCraft draws fewer lines.
- **Pan & Zoom** shows the page as it is drawn ([issue 92](https://github.com/intergrado/diacraft/issues/92)). A slider beside it changes the zoom. Drag a side of the box to zoom. Drag beside the box to draw another one.
- **Zoom.** Page Width follows the window when its size changes, until you zoom. Plus and minus in the status bar go in even steps. Zoom with the mouse wheel in File, Options, Advanced lets the wheel zoom without Ctrl.

### Groups, guides and connectors {#v0-3-1-groups-guides-and-connectors}

- **A group in its own window.** Right-click the group, choose Group, then Open. What you draw, drop or paste there goes into the group.
- **Ungroup** also takes apart shapes from a stencil, containers and SVG, EMF or WMF pictures. It asks first when a shape would lose its link to the stencil. The parts stay where they are, and so does what is glued to them.
- **Parts of a stencil shape.** You can copy, cut and duplicate one part of a shape from a stencil. Remove from Group takes it out of the shape. Group and Convert to Group work on a part too, and the shape keeps its link to the stencil.
- **Align Shapes.** F8 lines shapes up in both directions at once. Tick a box, and a guide holds them: drag the guide, and they all move.
- **Guides** move with the arrow keys, and by numbers in Size & Position. You can type an angle there too. What is glued to the guide goes along. Shapes also snap to the guides of a background page.
- **Glue to guides.** The end of a line or a connector that you let go on a guide is glued to it. So is a turned or flipped shape. When you delete one of two guides that cross, the other still holds the shape.
- **Glue to edges.** Tick Shape geometry in Snap & Glue, and the end of a line or a connector stays where you let it go on an edge, another line or a connector. Shape vertices does this at corners, and Shape handles in the middle of a side. An AutoConnect arrow follows these boxes too. Before, the three boxes did nothing.
- **Containers.** The dashed line of Dynamic Grid runs across the room for the members. It no longer crosses the heading or the border.
- **Turned groups.** A shape in a turned or flipped group has handles of its own, and you can turn or flip it. Select it with other shapes, and one box sizes them all.
- **Auto Connect** is on the right-click menu of a shape. Choose Left, Right, Top or Bottom, as you would click the arrow on that side.
- **The right-click menu of a connector** also has Group, Container, Hyperlink, Add Comment, Data and Format Shape.
- **Deleting a shape between two others** leaves one connector that leads from the first to the last. Before, both connectors went.

### What works differently {#v0-3-1-what-works-differently}

- **Drawings open in tabs.** New, Open, a template and a dropped file each open a tab. DiaCraft asks no question first. A file you double-click opens in the window that is already open.
- **Don’t Save keeps a copy.** The desktop app keeps a drawing that you close without saving for seven days. You find it under File, Recover. A box in File, Options, Save turns this off.
- **AutoCorrect is on.** It corrects words as you type in a shape. Undo right after a correction brings back what you typed. You can turn each rule off in File, Options, Proofing.
- **Decimal mark.** Boxes show the mark of your computer’s region, such as 2,5 in Germany, also in an English window. You can still type 2.5 there.
- **Units that you type** stay. 2.54 cm in Size & Position remains 2.54 cm on a page in inches, also after a save. Before, it became 1 in. On a metric page, new shapes have metric units in other programs too.
- **Exported pictures.** With nothing selected, a PNG holds the box around the shapes, not the whole page. With shapes selected, it holds only those shapes. An SVG with nothing selected holds the whole page. An empty page gives no PNG.
- **An exported picture opens.** The desktop app opens it in your system’s program for pictures. A box in File, Options, Save turns this off.
- **An exported PDF** holds all pages, unless you choose others.
- **Hidden layers in an SVG.** An exported SVG holds the shapes of hidden layers, but does not show them. Delete those shapes first if nobody is to have them.
- **A dark window.** On Windows, macOS and in the browser, the window follows the light or dark look of your computer. You can choose one in File, Options, General.
- **Clicks.** A click inside a shape with no fill goes to what lies behind it. To select a group, click one of its shapes. To select a container with no fill, click its title or its outline.
- **Double-clicks.** A group that you made opens no text. Press F2 to write on it. A shape that is set to do nothing does nothing. Before, both opened their text. The second click can come half a second after the first.
- **Select All** takes the guides of the page too. Delete, Copy, a drag and the arrow keys then act on shapes and guides together. Align then goes by the shape in front. Before, it went by the one at the back.
- **Copying with Ctrl.** Ctrl (Command on a Mac) counts at the end of a drag, not the start. Press it on the way to copy, or release it to move.
- **Pasted words** go into each selected shape, in place of the words there. Before, they made a text box. Words from a word processor paste as words, not as a picture of them. Cells of a spreadsheet still paste as a picture, and the browser version still takes a picture first, except into a text that you edit.
- **Area Select and Lasso Select** stay on until you choose another tool. Drag a selected shape to move it. Esc clears the selection. Before, one drag ended them.
- **Arrow keys** move a shape until a side or its middle meets a ruler tick, grid line or guide. Choose which in Snap & Glue. Other shapes and page margins no longer stop it.
- **Guides** stop on grid lines and ruler ticks as you drag them. Hold Alt to put one between two lines. A hidden guide still pulls a shape, but no longer glues it.
- **Snap strengths.** The six strengths in Snap & Glue are now your own settings, for every drawing. Before, each drawing kept its own.
- **The Pencil** draws one line or one arc with each stroke, not several. Shift no longer changes what Arc and Freeform draw.
- **Subtract and Join.** Subtract makes a new shape with the words and format of the first one, but not its Shape Data. Join fills nothing while a path stays open.
- **Tab** goes from shape to shape on the page, and Enter selects the outlined shape ([issue 89](https://github.com/intergrado/diacraft/issues/89)). F6 goes to the panes.
- **Connectors.** When you drop an end inside a shape, the connector picks the side of the shape itself. New connectors have text of 8 points and are on the layer Connector. Their labels stay in one line and no longer break at the length of the connector. Align Left and Align Right leave them in the middle.
- **Connector styles.** With nothing selected, a style also changes the connectors on the page that have no style of their own. A style that you choose in Page Setup, such as Flowchart, does so too.
- **Connector sides.** A connector glued to a whole shape takes the sides of its style. Organization charts and flowcharts that run down use top and bottom, flowcharts that run across left and right. Shapes side by side are joined at the sides that face each other, by the shortest way.
- **Right-angle connectors** and curved ones turn close to one end, by the spacing of the page. Before, most turned half way. Except in flowcharts, BPMN diagrams and organization charts, longer horizontal and vertical ones between free places make a small step. Older ones change when they move.
- **Fewer bends.** Right-angle connectors to a free end, or between shapes that share little of a side, have one bend, not two. Flowcharts, BPMN and organization charts can keep two.
- **Connectors of a deleted shape.** One with words stays, with a loose end. So do dimension lines and lines that you drew. Cut now removes the others, as Delete does.
- **BPMN flows.** Between two BPMN shapes, the Connector tool draws the kind of flow that BPMN allows. It does not draw a flow that BPMN forbids, and says why. A flow between two activities stays straight as long as they are next to each other. Before, it made a small step.
- **Flowcharts with lanes.** A new one has two lanes and one phase. Drag the line behind a phase to change its width. When you delete a phase, its shapes stay.
- **Auto Size** removes empty sheets at the edges of a page. It adds a sheet for a connector that runs past an edge. When you turn it on, a page of another size becomes whole sheets of its paper.
- **Pages of another scale.** A shape drawn to scale keeps its real size on every page with a scale. A door is 900 mm wide at 1:50 and at 1:1000. A shape that you paste from a page with no scale onto a plan at 1:50 keeps its size on paper.
- **Plan symbols** for pipes, valves, plumbing, electricity, alarms and crime scenes keep their size on paper on every plan, such as one at 1:50 or 1:100. So do north arrows, title blocks, the blocks of a House of Quality, many symbols for circuits, and the symbols for welding and tolerances.
- **Inserted pictures** take the resolution of their file and come in at the middle of the window. One larger than the page keeps its size. Before, DiaCraft shrank it.
- **Pages that name no paper** print on the paper of their size, such as A4. Before, they printed on Letter.
- **Shapes that do not print.** A PDF and a picture of pixels, such as a PNG, leave out non-printing shapes and layers that do not print. An SVG keeps them.
- **Sizes in US drawings.** On a page in US units, nearly all built-in shapes come in their US sizes. A process is 1 by 0.75 inch.
- **Words under a theme** are dark or light, so that you can read them on the fill. This also holds for the parts of a UML class and the labels in a container. A color that you chose for the words stays. Other programs show the words of a `.vsdx` file in the same colors.
- **Radial gradients** from the middle of the top or of the bottom edge start at that edge, as in other programs. Before, DiaCraft drew the two the wrong way round.
- **3-D rotation.** A positive X Rotation brings the right side of a shape toward you. In 0.3.0 it brought the left side.
- **Undo** selects again what was selected before the step. Going to another page is a step too.
- **Enter** answers a question with its first button, such as Save, but not where that destroys something for good, for example when a file is replaced.
- **Ungroup.** A group with words or a figure of its own leaves them on the page as a shape. Before, they were lost.
- **Locked shapes.** Delete and Cut leave a locked shape on the page and show no message.
- **Guarded shapes.** A shape whose place is held by GUARD can be pasted and duplicated. You can move, size and turn it as far as the guard leaves it free.
- **Size & Position.** Pin Pos moves the shape and keeps X and Y. With several shapes selected, the boxes show the values of the one that you selected first. Before, a box was empty where the shapes differ.
- **Autolink After Refresh** is ticked at first. A refresh links its new rows to shapes by the rules of your last Link Data. With no rules, it leaves them unlinked. The drawing keeps your choice.
- **Downloads** are about a third larger. Each program now holds ten languages, typefaces for Japanese and Chinese, and more file types.
- **The browser version** loads a larger program. The first visit takes about half a second longer.

### Faults that could lose or overwrite your work {#v0-3-1-faults-that-could-lose-or-overwrite-your-work}

- **Closing during an export.** The window waits until the file is written. Before, closing right after an export or a CSV report lost the file.
- **A file changed by another program.** Save asks before it replaces such a file. It now asks also when the size and the time of the file are the same.
- **Drives that do not confirm a save.** The status bar says so, and DiaCraft keeps a recovery copy.
- **Large drawings.** A page of about 8,000 BPMN tasks can be saved as `.vsdx`, and one of about 5,000 as `.odg`. Before, the most were about 1,570 and 300.
- **Refused saves as `.odg`.** Many saves that DiaCraft refused now work, also with wide arrows on connection points. You can glue lines to shapes, flip a line with added points, put a group on a layer, choose another theme or restore a deleted page, and still save. If DiaCraft refuses one, it says in plain words what to do.
- **Charts, formulas and tables in `.odg` files.** You can copy one, flip it or bring it back with Undo, and still save. One that you delete is not left in a `.diacraft` or `.vsdx` file made from the drawing.
- **Comments in `.odg` files** stay on their shape when you delete, add or reorder other shapes. So do links to data and the issues of Check Diagram.
- **Connectors in `.odg` files.** A connector stays on its shape when you bring a shape to the front or send it to the back. In some files of other programs, a save moved it to another shape.
- **Layers in `.odg` files.** A layer that you rename on one page keeps its shapes when you open the file again.
- **Fields in `.odg` files.** A page number that you insert where a typed one stood stays a page number after a save. A date typed over stays as typed.
- **Words on pictures in `.odg` files.** You can type on a picture that the file holds in two forms, such as PNG and SVG, and still save.
- **Containers.** A container inside a lane or another container keeps its shapes when you move or copy it to another page.
- **Data graphics** stay on a shape that you cut, copy or move out of a group.
- **Long numbers** in a CSV file or a workbook keep every digit when you import them (contributed by Djelli96, [pull request 135](https://github.com/intergrado/diacraft/pull/135)).
- **The command line** does not write a result over the drawing that it read (contributed by Djelli96, [pull request 140](https://github.com/intergrado/diacraft/pull/140)). This applies to reports, process documents and lists of changes.
- **Delete file on a Mac.** On a network share with no Trash, DiaCraft asks before it deletes the file for good.
- **Prices in Shape Data.** In a region with a decimal comma, a price typed as 12,50 stays 12,50. Before, it became 1250. In other regions, DiaCraft refuses it. A sign such as £ gives the currency. Before, £5 became $5. An amount with no sign takes the currency of the field or of your region.
- **Names of people.** After you delete the last comment of a person, a save leaves out the name and the initials of that person.
- **Guides of another page.** A selected guide is let go when you go to another page. Before, Delete could remove a guide of that page.

### Several drawings {#v0-3-1-several-drawings}

- **Tabs.** Up to 20 drawings can be open ([issue 31](https://github.com/intergrado/diacraft/issues/31)). Each has its own Undo list, zoom and stencils. Drag a tab to move it. Close in the File view closes one drawing, and DiaCraft stays open.
- **Copy and paste** work from one drawing to another. An embedded document is copied whole.
- **Saving a large drawing** does not block the window. You can work in the other tabs meanwhile.
- **After a crash**, DiaCraft offers every open drawing that had changes. The browser version does this too. It keeps the copies in the storage of the browser. The copies also hold text that you are typing.

### Languages {#v0-3-1-languages}

- **The window** comes in German, French, Spanish, Brazilian Portuguese, Italian, Swedish, Danish, Japanese and Simplified Chinese. A refused save says why in the same language. Before, only parts were translated, and Japanese and Chinese were missing.
- **Help and the website** come in German, French, Spanish and Brazilian Portuguese.
- **Translated with AI.** All these texts were translated with AI. Help says how you can send a correction.
- **Japanese and Simplified Chinese** words show in the desktop app, also on a computer with no such font.
- **Spelling.** The Spanish of each American country and the German of Austria are checked with their own dictionary.

### BPMN {#v0-3-1-bpmn}

- **Templates.** Five finished processes are ready to change, such as Purchase Request and Leave Request. BPMN Diagram starts with a pool.
- **Attached events.** Drop an event on the edge of a task or a sub-process. It then moves with it.
- **Sub-process pages.** A step can have a page of its own ([issue 102](https://github.com/intergrado/diacraft/issues/102)). You can also move selected steps to a new page. A small square on the shape opens the page.
- **Who does what.** A drawing keeps a list of roles. Each activity names who is responsible, accountable, consulted and informed.
- **Descriptions.** Process Properties holds the version, the author and the description of a page. The documentation of a shape can have headings, lists, tables and links.
- **Notes and pools.** A Text Annotation points at a shape with its own line. A pool can be marked for several participants.
- **Names of BPMN tasks and events** stay level when you turn the shape. Change Shape keeps a name that you typed. Before, it was lost.
- **Checks.** Check Diagram has the 76 rules of the BPMN 2.0 Rule Set and 22 rules of DiaCraft. Some issues have a button that fixes them. You can import the rule sets of another drawing.
- **Simulation.** DiaCraft runs a process with made-up cases. Tables show the counts, the times, the waits, the costs and how busy people are. You can save them as a workbook, CSV or TSV.
- **Process document.** DiaCraft writes the processes of a drawing as one web page, PDF or Word document.
- **Saving.** Save As and Export write `.bpmn` files. The settings of other programs, technical details and simulation scenarios of a file go back into it. A card says what the file does not hold.
- **Opening.** Colors and roles of a `.bpmn` file show. Names stand where the file puts them, and no word is cut. An open sub-process lies behind its shapes. XPDL files open too, from version 1.0 to 2.2.

### Stencils and shapes {#v0-3-1-stencils-and-shapes}

- **Better shapes.** More than 500 built-in shapes have a new drawing. More than 600 now have a body. It hides what lies behind, and a click inside selects the shape. Connectors end on the shape, and its handles and words stand beside it. The label of the shape Form no longer falls apart into single letters.
- **Tiles.** The Shapes window shows the letters and marks of a shape, so that you can tell similar shapes apart.
- **True sizes.** In metric drawings, nineteen plan shapes drop at their true size, such as stairs, parking lanes and road junctions. A duct bend is as wide as its duct. A parking strip that you pull longer holds more stalls, not wider ones.
- **Corrected shapes.** The SI symbol says SI, Date Block 1 shows the day large, and Time Picker shows AM or PM. The words of crime-scene callouts clear their lines. On a metric page, a wireframe placeholder says its size in millimeters. The yellow handle of Label in Transmission Paths sizes its letters.
- **Hidden words.** The date of Date Block 2, the letters in the datum frames and the four outer words of Marketing mix show. Before, they were hidden.
- **Connection points** stand on the drawing of more shapes, such as UML packages and corner cabinets. If you delete one, other programs still keep lines on the other points.
- **Dimensions.** Extension Lines on the right-click menu hides one or both of these lines. Before, it changed nothing. A radius or a diameter measures from its center to its handle. Set As Page Default counts for all dimensions of the page. In feet and inches, a length shows fractions, such as 12'-3 1/2".
- **Baseline and multi-ordinate dimensions** can measure up to four lengths from one point. Drag the yellow handle in the middle past the end for the next one.
- **Level dimensions.** Horizontal and vertical dimensions, baselines and ordinates stay level or upright between points at different heights. Before, they leaned. An ordinate has one short leader, at its point.
- **Multi-Line, Multi-Arrow and 2D Multi-Line.** The rows on their right-click menu work: add a point, remove one, make a curve. Before, they were gray. Multi-Arrow drops as a filled arrow.
- **Signal lines.** Those of the stencils Instruments and Pipes and Valves - Pipes 1 have the marks that instrument diagrams use, such as two slashes for pneumatic and three for electric. Before, those of Instruments were plain lines.
- **Plumbing.** The stencil Drain, Waste and Vent Fittings has 20 parts and a template ([issue 40](https://github.com/intergrado/diacraft/issues/40)). Parts join and take the size of each other. An Inventory counts what to buy.
- **Finding shapes.** You can open a whole stencil from the search results. Help and the website show a picture of every shape ([issue 40](https://github.com/intergrado/diacraft/issues/40)).
- **Typing mistakes.** The search finds shapes and commands also when a word has one small mistake ([issue 109](https://github.com/intergrado/diacraft/issues/109)). The word needs at least five letters.
- **Editing masters.** You can edit a master of your stencil or of the drawing in a window of its own, like a page. When you close the window, DiaCraft asks whether to update the master and the shapes that use it. To start, right-click the master and choose Edit Master. Master Explorer on the Developer tab lists its parts.
- **Your own stencils.** New Stencil is at the foot of More Shapes. Drag shapes onto the stencil to make masters. With Ctrl held, the shapes stay on the page too. There you can rename, move, copy or delete masters, and change their search words and icons.
- **Document Stencil.** The Shapes window can show the masters of the drawing as a stencil, and you can change them there. Choose Show Document Stencil in More Shapes or in Drawing Explorer.
- **Your own patterns.** Make fill patterns, line patterns and line ends in Drawing Explorer, each in a window of its own. The lists for fills, dashes and line ends show them, and those of open stencils.
- **Stencil files.** You can use shapes that hold a picture ([issue 119](https://github.com/intergrado/diacraft/issues/119)). Their line patterns, fill patterns and line ends come with them. When you save the drawing, open it again and drop the same shape, the drawing keeps one copy of its master (with tests by Djelli96, [pull request 145](https://github.com/intergrado/diacraft/pull/145)).
- **Off-page references.** Drop one and choose a page. DiaCraft puts a linked partner there ([issue 88](https://github.com/intergrado/diacraft/issues/88)). A double-click goes from one to the other.
- **Connectors from a stencil.** Click one in the Shapes window. The Connector tool then draws this kind. On a page with curved connectors, those of organization charts and TQM diagrams are curved too. Before, they had corners.
- **Swimlanes.** A bar shows where a lane goes when you drag it ([issue 93](https://github.com/intergrado/diacraft/issues/93)). A connector between two shapes of a lane moves with the lane. A pool that you move or copy keeps the bends of its lines.
- **Containers.** Remove from Container takes a shape out and leaves it where it is. A shape that you place by numbers, align or distribute joins or leaves a container, as a dragged one does. So does a shape that you draw or insert inside one. The pieces of Fragment and Trim stay inside.
- **Rooms.** Doors and windows fit into the walls of the shapes Room, L Room and T Room, and move with them.
- **UML.** You can change the length of a lifeline and turn it into an actor. Interfaces turn to any side. The box of a note grows with its words.

### The hand-drawn look {#v0-3-1-the-hand-drawn-look}

- **A button.** Hand-Drawn on the Design tab draws the whole drawing as if by hand.
- **The same strokes.** Hand-drawn lines look as they do in other programs, stroke for stroke.
- **Excalidraw.** A scene with sketched lines or hatched fills keeps them when you open and save it.
- **Handwriting.** A program can show the labels of a page in a handwriting typeface.

### Export, pictures and Mermaid {#v0-3-1-export-pictures-and-mermaid}

- **Picture types.** Export also writes JPG, GIF, TIFF, BMP, EMF and WMF. SVG, EMF and WMF can be compressed. For a picture made of pixels, a card asks for the size, the resolution, the colors and the compression.
- **PDF.** Choose all pages, the page, the view, the selection or a range. Links work, and a contents list names the pages. The file can have tags for screen readers, or be PDF/A.
- **GIF and TIFF** pictures in a drawing are drawn ([issue 106](https://github.com/intergrado/diacraft/issues/106)), scanned fax pages too. DiaCraft shows the first frame or page.
- **Pictures shown small** are smooth in the window and in exports. Thin lines stay, and small letters can be read.
- **Many pictures.** An export or a print shows up to 1,024 SVG and WebP pictures. Before, those past 128 were gray boxes, as they still are in the window.
- **Arrowheads in SVG pictures** show. Raised and lowered letters stay in their line, and text written for browsers alone shows in its plain form.
- **Text in an SVG** stays on its line when another program moves it ([issue 111](https://github.com/intergrado/diacraft/issues/111); contributed by sribalan98, [pull request 121](https://github.com/intergrado/diacraft/pull/121)).
- **Text in a PDF, SVG or web page** can be selected, searched and copied in more cases.
- **Opening Mermaid.** Sequence diagrams ([issue 58](https://github.com/intergrado/diacraft/issues/58)) and class diagrams ([issue 59](https://github.com/intergrado/diacraft/issues/59)) become UML shapes. You can open a file or paste the text.
- **Mermaid flowcharts.** Cylinders stand upright, and labels show characters in place of HTML codes. Files open whose link text takes two lines or whose styles name several nodes.
- **Writing Mermaid.** Export writes a page as a Mermaid flowchart ([issue 60](https://github.com/intergrado/diacraft/issues/60)). Copy as Mermaid is on the right-click menu. Paste now comes before the rows of Copy as.

### Organization charts, data and reports {#v0-3-1-organization-charts-data-and-reports}

- **Export.** The people of a chart are saved as a workbook or a CSV file ([issue 103](https://github.com/intergrado/diacraft/issues/103)). Import reads the file back.
- **Pictures.** Multiple Pictures takes a folder of pictures ([issue 104](https://github.com/intergrado/diacraft/issues/104)). Each person gets the picture with their name.
- **Shape Data.** With several shapes selected, a value that you type goes to each shape that has the field.
- **Ask on drop.** DiaCraft asks for the values of such fields also when you duplicate, paste or repeat a shape, or copy it with Ctrl.
- **Data graphics.** Rules and colors take dates and percentages. A rule can compare with another field.
- **External Data.** You can move through the rows and select them with the keyboard.
- **Reports.** You can go on drawing while DiaCraft writes a CSV report.

### Text {#v0-3-1-text}

- **AutoCorrect** takes your own replacements and exceptions, for each language.
- **Double lines.** Underline and strikethrough can be double ([issue 94](https://github.com/intergrado/diacraft/issues/94)).
- **Subscript and superscript.** While you type, Ctrl+= lowers the selected characters, and Ctrl+Shift+= raises them. On a Mac, use Command in place of Ctrl.
- **More Symbols** shows every character of a font by Unicode block ([issue 105](https://github.com/intergrado/diacraft/issues/105)). It lists special characters by name, and the sixteen characters that you used last.
- **Find and Replace** can match character width and Kana type ([issue 91](https://github.com/intergrado/diacraft/issues/91)).
- **Text boxes.** Bold and other formats work while you type in a new text box.
- **Format Painter** also works in a text that you edit. Words that you drag over or click take the look of the words you selected. Before, it closed the text.
- **Fields.** Insert Field takes the place of the letters that you selected. Before, it stood in front of them. A field on a yes-or-no value shows it. Before, it was empty. A date from Shape Data shows no time.
- **Formatted words** that you paste from another program keep their font, size, color, alignment, indents, line spacing and tab stops, also in a text that you edit. On a Mac, Shift+Command+V pastes them plain there. Words that you copy from a label keep bullets, indents, tab stops, strikethrough and raised letters in a word processor.
- **End of a text.** What you type there in an opened drawing goes on with the last line, not a new one. An empty last line made with Enter stays.
- **Typing and the ribbon.** Choosing another ribbon tab no longer ends the typing in a shape, so a symbol or a field goes where the caret is.
- **Bullets.** With no hanging indent, the words start at the next tab stop. A text box that grows with its words leaves room for the indents of a list. A large bullet makes its line higher.
- **Fonts that your computer lacks.** Text in Segoe UI, Verdana, Albany and similar fonts takes a font of the same or nearly the same widths, if you have one.
- **Fonts of variable weight,** such as Noto Sans CJK on Fedora, show at their regular weight. Before, their letters were too thin.
- **File names in title blocks** stay when you move or resize the block, or replace a word in it. Before, the name went away until you chose Update Fields.

### The window {#v0-3-1-the-window}

- **Quick Access Toolbar.** You can add, remove and reorder its buttons ([issue 100](https://github.com/intergrado/diacraft/issues/100)). You can show it below the ribbon or hide it.
- **Undo several steps.** A list beside the Undo button shows the steps ([issue 101](https://github.com/intergrado/diacraft/issues/101)). Their names say what you did, such as Fill Color, Size Object or Align Left.
- **Options** has the color theme, AutoConnect, freeform precision and smoothing, the number of undo steps and Enter to end typing ([issue 98](https://github.com/intergrado/diacraft/issues/98)). It also has the name and the initials for your comments ([issue 99](https://github.com/intergrado/diacraft/issues/99)). Select shapes partially within area and the Developer tab are kept for the next start.
- **Formulas in boxes.** Type `=MAX(1 in, 2 cm)` in a box for a length. DiaCraft works it out once and keeps the number.
- **Recent Colors.** DiaCraft keeps the last ten colors with your settings. You find them in every drawing and after a restart.
- **Help.** A dialog stands beside the Help pane, not under it ([issue 29](https://github.com/intergrado/diacraft/issues/29)). The search takes British and American spelling.
- **Long menus** show an arrow where more rows follow.
- **Keys on a Mac.** Command+M puts the window into the Dock, and Control+Command+F shows it in full screen. Command+A, C, X, V and Z work in the boxes of the Save and Open windows.
- **Screen readers** say which shape is selected, which pane opens and what a dialog is called. On Linux, a faulty message from another program can no longer cut DiaCraft off from screen readers or fill its memory. In the export of a web page, they read the names of the two boxes for the pages.
- **The AppImage for Linux** can be updated with AppImageUpdate, starting with 0.3.1.
- **The Linux archive** (.tar.gz) holds the programs in a bin folder and their data in a share folder.
- **Less waiting on Linux.** Saving and exporting can be much faster on a computer that has been on for days. DiaCraft does not make the system join pieces of memory first.
- **FreeBSD 14.** DiaCraft can be built from its sources there. This is experimental, and there is no package (contributed by Djelli96, [pull request 144](https://github.com/intergrado/diacraft/pull/144)).

### Files of other programs {#v0-3-1-files-of-other-programs}

- **Tables in `.odg` files.** You can type in the cells, and a row grows with its words. Save writes your words into the table of the file. To change the fills or the lines of a table, ungroup it. Until then, the commands for them are grayed. Before, a table was only a picture or a box.
- **Text in `.odg` files.** In a drawing of another program, lines and paragraphs stand as far apart as in LibreOffice. Bullets have the same place and size. A save keeps their place. Words can run from top to bottom. Words that LibreOffice keeps on one line stay on one line, also in a drawing of an older version.
- **Words in shapes of `.odg` files** stand where LibreOffice puts them, and have the same alignment, size and color. So do the words of connectors: in the middle, at the top or at the bottom of the box round the line.
- **Shapes in `.odg` files** have the outline, place and size that the file gives them. Rounded corners stay round at every size, and turned shapes in a group stay turned. A group that LibreOffice saved again keeps its size and its angle.
- **Pictures in `.odg` files** open cropped and see-through, as the file says. A save keeps both.
- **See-through gradients in `.odg` files.** A gradient with one transparency for all its colors opens see-through, and a save writes it for other programs.
- **Gradients on turned or flipped shapes.** In `.odg` files they look as in LibreOffice. When you save, LibreOffice shows linear ones as DiaCraft does.
- **Gradients in old `.odg` files** have the angle that the older program gave them. A save keeps it.
- **More of an `.odg` file shows,** such as words on pictures, page numbers, hatched fills, sheared outlines and a highlight behind all words of a shape.
- **Embedded objects in `.odg` files.** A chart, a formula or a spreadsheet shows the picture that the file holds for it. Before, many were only a box. A `.diacraft` copy of the drawing shows the same pictures.
- **`.odg` files you open.** Line ends, arcs with arrowheads, dashes and the shaded sides of cubes look as in LibreOffice. An arrowhead points along its line, also where the last piece is shorter than the arrowhead.
- **`.odg` files you save.** LibreOffice shows arcs in groups, half-transparent words, tab stops, changed shadows, gradients with a hard edge and the gradients of a theme as DiaCraft does. An arrowhead keeps its size when you change the weight of its line. A right-angle connector keeps the route that you gave it.
- **Straight lines in `.odg` files.** A straight line of another program that you glue to shapes stays straight when you save, in other programs too.
- **Use Default in `.odg` files.** When you choose it for a fill or a line and save, other programs show the default too. Before, they could show the old color.
- **No theme in `.odg` files.** When you take the theme away and save, LibreOffice shows your colors. Before, shapes were blue there. A theme chosen later reaches every shape.
- **Fill patterns in `.odg` files.** A shape with a pattern from a stencil is no longer black in LibreOffice Draw.
- **Flat `.fodg` files** keep properties, headers, footers, shape data sets, linked data and rules.
- **`.vsdx` files.** Other programs show the rules and the issues of Check Diagram. They also recognize a flowchart with lanes. Open and save a drawing of an earlier version once for this.
- **Stencils saved as `.vssx`** open in other programs, and every master has a thumbnail there. Before, some were refused.
- **Masters.** When you change a master, its shapes take over text sizes, outlines and Shape Data. The next drop from the stencil has the look of the stencil.
- **Patterns of other programs.** A fill pattern repeats at its own size. Before, a shape could look empty. A line end of several shapes is no longer a plain arrow. Strokes in line patterns and line ends keep their own thickness.
- **Styles of shapes.** When a shape from a stencil has its own style, the line, fill and text of the style show. Before, the look of the stencil covered them.
- **Themes in `.vsdx` files.** A shape that you draw in another program takes the theme of the drawing.
- **DiaCraft’s own line ends** show in other programs. Before, such a line had no end there. In a drawing of an earlier version, choose the line end again.
- **`.vsdx` drawings changed elsewhere.** Labels on connectors stay whole when another program moves a shape. Calendars, door schedules and planting keys keep their parts together when it resizes them. Words on dark shapes can still be read when you open the drawing again. For the labels of an older drawing, use Save As once.
- **.drawio files you open.** Ten more shapes keep their outline, such as the cloud and the lifeline (contributed by foah, [pull request 115](https://github.com/intergrado/diacraft/pull/115)). Wide arrows and double lines are drawn, and follow their shapes. BPMN events, tasks and gateways keep their kind.
- **More .drawio shapes.** 46 others open with their outline too, such as logic gates. So do the walls, windows, doors and stairs of floor plans.
- **Connectors in .drawio files** run as the diagram draws them. Their ends meet the outlines of the shapes. Right-angle, entity-relation and isometric connectors keep their bends, and so do loops.
- **Labels in .drawio files** keep their place, heading sizes, indents, spacing and background color. The label of a process stands between its bars. That of a cylinder or a document stands clear of the lid or the wave where the file says so. A save leaves a formatted label as it was, unless you change it.
- **Words on connectors of opened files.** Words that you type on a connector of a .drawio, GraphML or BPMN file stand upright. Before, they could lie along the line. In a BPMN file, the line no longer runs through them.
- **Swimlanes, tables and containers in .drawio files** show their fill and round corners. A folded container opens in its place, and one sized by its contents goes round them. A lane without a title is still a lane after a save. Before, it became a box or a picture.
- **Fills in .drawio files.** Hatches and dots open as fill patterns, and a save keeps them. Dark shapes that DiaCraft does not have show an outline, not a black box.
- **Lines in .drawio files.** Filled diamonds open filled and in the right length. Line jumps open as line jumps, and a page with none has none. A save writes both.
- **.drawio files you save.** Library shapes keep their settings. A connector does not get more points with each save. A page prints on its own paper.
- **Landscape pages** of BPMN, GraphML and .drawio files name their paper. A copy saved as `.vsdx` no longer grows in another program at the first change.
- **Pictures with a scene.** Open a PNG or SVG picture that Excalidraw or DiaCraft exported with its scene inside, and edit its shapes again ([issue 64](https://github.com/intergrado/diacraft/issues/64); contributed by Djelli96, [pull request 143](https://github.com/intergrado/diacraft/pull/143)). The picture stays as it was.
- **Excalidraw scenes** open also when a value is empty or a reference is not complete. A card says what was left out.
- **The look of Excalidraw scenes.** Cropped pictures show, and so do SVG, WebP, GIF and BMP pictures. Code fonts, arrowheads and the labels of arrows look as they do there.
- **Line jumps in opened files.** BPMN models, Excalidraw scenes, GraphML files that place their nodes and `.odg` drawings of other programs show none until you tick Show Line Jumps.
- **Older XML drawings** that give no page size open at the size of a new page (contributed by Djelli96, [pull request 54](https://github.com/intergrado/diacraft/pull/54)).
- **Older encodings.** BPMN, GraphML, SVG, .drawio and older XML files in Windows-1252 or ISO-8859-1 open. So do drawings of LibreOffice 3.4.
- **DOT and GraphML.** A DOT group that is written in several places keeps its look. A DOT node with two outlines shows both. A GraphML hyperedge with two ends points the right way (contributed by Djelli96, pull requests [131](https://github.com/intergrado/diacraft/pull/131) and [133](https://github.com/intergrado/diacraft/pull/133)).
- **SVG pictures** that you turn into shapes keep the colors of their gradients (contributed by Djelli96, pull requests [122](https://github.com/intergrado/diacraft/pull/122) and [125](https://github.com/intergrado/diacraft/pull/125)). Their arrowheads become shapes too.

### Other fixes {#v0-3-1-other-fixes}

- **Themes** color more: cubes, ribbons, containers, callouts, flowcharts with lanes, pools, the cards of organization charts and the lines of electrical symbols. Technical symbols and icons keep square corners. Names on UML and BPMN shapes take the font of the theme. A shape that you colored keeps its color under a theme with gradients.
- **Round corners** work beside curves. Document, Delay, Display and External Data follow a theme with round corners, as do your shapes with arcs. .drawio and `.odg` files keep them.
- **A theme on a drawing that you opened** does not move its connectors. It also works when a connector is glued to a point that its shape does not have.
- **Change Shape** keeps the theme of the page. Before, the new shape had none.
- **Signs and map marks** look the same under every theme.
- **Timelines.** Milestones and intervals move with their timeline. When you drag one, it takes the date of its new place. You can choose the form of the dates.
- **Gantt charts.** A duration that you type moves the finish.
- **Dates** in fields, calendars and charts are in your own time zone.
- **Lines.** Arrowheads are at the two ends of a line, not at a gap. A label that you moved on a curved connector stays there. Reverse Ends leaves labels in place. Arrows and tree connectors turn over whole, and their handles still work. Double and triple lines with round ends are closed at their ends and round at their corners.
- **Curved connectors.** When you select one with other shapes, the blue line follows its curve. You can glue an end anywhere on the curve. Before, both followed straight lines. The label stands on the curve, half way along it.
- **Line patterns** of Custom Line Patterns begin and end with a dash or a dot, so a line reaches the shapes at its ends. The dash list and the tiles show how the patterns differ. Patterns with several strokes, such as heated pipes, do not turn into zigzags in other programs.
- **Pattern fill** shows its pattern on a white shape. The marks take a color of the theme. In a pattern from a stencil or a file, black takes the Background color, and white areas take the Foreground color. The brick, cobblestone, concrete and lawn patterns of Garden Accessories are no longer a plain fill.
- **Routes.** A connector leaves a connection point outward and not through the shape. Re-Layout Page keeps a connector on its connection point. You can flip a glued connector. Between shapes that touch or nearly touch, a connector goes round them.
- **Spacing on metric pages.** Auto Space and Re-Layout Page leave 7.5 mm on added pages and in .drawio and `.odg` files too. Before, it was 9.5 mm there.
- **Spacing on scaled pages.** Re-Layout Page and Auto Space leave the same room on paper at 1:50 as at 1:1, not a fiftieth. Spacing Options shows it at that scale.
- **Several connectors between two shapes** of an opened graph run beside each other all the way. After Re-Layout Page, those that pass other shapes do too.
- **Connectors and groups.** Connectors keep going round shapes after you group them. A connector made of several shapes does not get a second, filled line.
- **Line jumps.** Crossings close together share one jump. A jump with three to seven sides shows them. There is no jump where the other connector ends.
- **Line breaks.** Two lines stay two lines when the first one ends with a space that has another format than the words. Before, they stood on one line, for example after you made the words bold.
- **Links in `.odg` files.** When you add or remove line breaks inside a link and save, all its letters keep the link.
- **Pictures in `.vsdx` files.** When you put another picture in the place of one in a drawing that you opened, you can save the drawing. WMF pictures show in other programs. Before, a crossed box stood there.
- **`.vsdx` files for other programs.** An old `.vdx` drawing that you save as `.vsdx` opens in other programs too. Pictures, arrowheads, colored words and the boxes of an Excalidraw drawing show there. Before, many of these drawings did not open or looked different.
- **Old `.vdx` drawings** show pictures and connectors that were missing, for example computers and clouds. Line breaks and tabs in labels are in their place, and a hidden layer stays hidden. Lines that were loose are glued to their shapes and follow them.
- **Labels of mirrored shapes** are on the side where other programs show them.
- **Line ends** have the same size, place and direction as in other programs, on curved lines too. The curved sides of seven of them are no longer drawn straight.
- **Lines of text** end at the same words as in other programs. A larger space or line break at the end of a line makes the line taller, as it does there. Distributed text spreads its letters, not only its words.
- **Recovered drawings** have “(Recovered)” in their name only once, also when DiaCraft recovers them again.
- **Shadows.** The shadow of a dashed line is dashed. A see-through shadow has one shade.
- **Bevels** have clean corners on a shape with a line. Before, they looked folded, as small rounded corners still do, and on a star stood out of the shape. Round a picture with no fill, they show their edges too. In other programs, the light comes from the angle that you set.
- **Pictures turned in 3-D.** The clear parts of a picture stay clear. Before, a gray plate showed behind a round logo.
- **Lists.** The rows of a list box, a menu or a tree turn and flip with it. When you flip everything on a page, the rows of a locked list stay in it.
- **Trim** keeps both copies where two lines run along each other.
- **Printing.** Cancel stops a print that is saved as a PDF, and no file is written. Collated copies come out copy by copy, also with papers of different sizes.
- **The clipboard.** In the browser, Ctrl+Shift+V lines text up at the bottom and no longer pastes too. On Linux, Paste Special no longer misses that another program changed the clipboard.
- **Shapes pasted into a mail** or a document come as one picture. Before, the words of every shape could follow below it. Screen readers can read them as its description.
- **Locks.** Replace does not change locked text. A shape that is locked against moving stays on its page.
- **Groups.** A shape set to Reposition only keeps its size when you resize its group.
- **Dropped shapes** show their date, size or number at once, for example the Title/Date card.
- **Shapes dropped at a page edge** join others there too, such as a position in an organization chart or a valve on a pipe. Before, only the page grew.
- **Check Diagram** no longer says that a pool overlaps its own lanes.
- **Compare Drawings** and the check after a save list only real changes, not new numbers of the shapes in a master or the place of a background page. After a save as `.odg`, the check no longer reports bullets that you took off, added layers, formatted words of another program or an added connection point that you deleted.
- **Metafile pictures** show more bitmaps, colored boxes and soft shading.
- **Formulas.** The name of a page in a formula follows when you rename the page. `RAD` works for very large numbers. Formulas stay with their shape when you change the shape (contributed by Djelli96, pull requests [130](https://github.com/intergrado/diacraft/pull/130), [136](https://github.com/intergrado/diacraft/pull/136) and [138](https://github.com/intergrado/diacraft/pull/138)).
- **Optional hyphens** show only where a line breaks at them (contributed by Djelli96, [pull request 128](https://github.com/intergrado/diacraft/pull/128)).
- **Help search** in Turkish and Azerbaijani finds the dotted I in both spellings (contributed by Djelli96, [pull request 132](https://github.com/intergrado/diacraft/pull/132)).
- **File names in the browser.** A file with a long name keeps its type (contributed by Djelli96, pull requests [123](https://github.com/intergrado/diacraft/pull/123), [124](https://github.com/intergrado/diacraft/pull/124), [127](https://github.com/intergrado/diacraft/pull/127) and [137](https://github.com/intergrado/diacraft/pull/137)).
- **Faults in the browser.** If the program stops, a card says so and offers Reload.
- **Keys after a drag.** Delete, Ctrl+Z or an arrow key, pressed as soon as you let go, acts on what you dragged. Before, it could come too early.
- **Speed.** Moving a shape on a page of 5,000 BPMN tasks takes less than half a second. Before, it took several seconds.

### For programs {#v0-3-1-for-programs}

- **A picture of a page.** The MCP tool `page_picture` gives an agent a page as an image ([issue 108](https://github.com/intergrado/diacraft/issues/108)). It needs no window.
- **Several drawings.** A request can name an open drawing by its number. `window.openDrawing` opens a tab. `file.new` and `file.open` still replace the drawing in front.
- **Export.** `file.export` writes the new picture types and the PDF with all their choices.
- **BPMN.** `bpmn.graph` tells what process a page holds. `simulation.run` runs it.
- **The command line** has three more commands: `simulate`, `document` and `stencil-sheet`. `export` writes the new picture types with their choices, and a PDF of all pages or of some.
- **Fonts.** `convert` measures text in the fonts of your computer. So text boxes that grow with their words have the right size.
- **Tables.** `shape.members` lists the cells of a table with their rows and columns. `shape.set_text` writes in a cell.
- **Undo.** `edit.undo` and `edit.redo` take `steps`, and `edit.history` names the steps.
- **Templates.** `convert` recognizes an OpenDocument template when it writes a picture (contributed by Djelli96, [pull request 126](https://github.com/intergrado/diacraft/pull/126)).
- **Refusals.** `shape.set_text` does not change locked text.
- **Words of BPMN shapes.** `shape.set_text` writes them where typing puts them. Before, a name that you typed later covered them.
- **Rule names.** Two rules of the Flowchart Rule Set have new names: `UngluedConnector` and `TerminatorInMiddle`.

### Known issues {#v0-3-1-known-issues}

- **Tables and numbered lists in `.odg` files.** You cannot add rows or columns to a table. DiaCraft shows no numbers for a numbered list, but the file keeps the list.
- **Fields in tables of `.odg` files.** A field that you insert into a cell, such as a page number or a date, is saved as plain text. A `.diacraft` file keeps the field.
- **Page backgrounds in `.odg` files** of other programs are not drawn, but stay in the file. White words on a dark page cannot be read.
- **Large drawings.** An `.odg` file holds about 5,000 BPMN tasks, and some drawings of tens of thousands of other shapes do not fit either. From about 58,000 plain shapes, a drawing does not fit in a `.diacraft` file. Save such drawings as `.vsdx`.
- **Older drawings.** Shapes that are already in a drawing stay as they were. When you drop the same shape again, the new one is added beside it. Choose the theme again to color older cubes, containers and lanes.
- **Simulation** knows no shifts, holidays or priorities. It cannot run some shapes, such as tasks with several instances. The check names them.
- **BPMN files** hold only BPMN shapes. XPDL files open but cannot be saved.
- **Mermaid.** DiaCraft does not draw the boxes and highlights of a sequence diagram, or the notes and styles of a class diagram.
- **`.odg` files in LibreOffice.** Every page has the size of the first page. The words of a line run along the line. Some connectors take another route. The lines of a text that you wrote in DiaCraft stand a little farther apart.
- **`.odg` files in other programs.** Words whose color or size comes from a formula can look plain. In rare cases DiaCraft cannot write the colors, lines and fonts of a theme. The save says so. What stands behind a shape with a pattern from a stencil does not show between the marks.
- **`.odg` saves.** DiaCraft refuses to save a copy of a form control or a dimension line that is glued to a shape. Save the drawing as `.diacraft`.
- **Dense garden beds as `.odg`.** Use a `.diacraft` file for more than about 1,100 plants of the most detailed crop.
- **.drawio files.** A right-angle connector with an automatic bend does not follow its shapes there. Most library shapes open as rectangles, and are saved as they were.
- **Words in .drawio files.** Where the picture and the words of a label overlap, the picture covers the words.
- **Older objects in files.** An object that you deleted in an earlier version can still be in the file. A program can remove it with `document.remove_unshown_objects`.
- **Copy and paste between versions.** Shapes do not paste between 0.3.1 and an earlier DiaCraft. Use a file.
- **Excalidraw scenes.** A scene holds one page. If your drawing has more pages, save it as a `.diacraft` file too.
- **Languages.** The names of stencils and shapes are in English. So are the dates on a timeline.
- **DiaCraft’s own looks.** Shape effects, bevels, 3-D rotations, the hand-drawn look, and the icon sets and text styles of data graphics may change.
- **The browser version** writes no Word document and opens no folder of pictures. A dictionary file that you add stays until you close the page. You need a network connection to open a stencil for the first time.
- **Files that you double-click on Linux** open in a tab, but DiaCraft’s window can stay behind the file manager. Its button in the taskbar then asks for your attention.
- **Linux with Wayland.** Every pane stays in DiaCraft’s window. To move a pane out, start DiaCraft with `env -u WAYLAND_DISPLAY diacraft`.
- **The package for Intel Macs.** On a Mac with Apple silicon, take the package for Apple silicon. The package for Intel runs there too, but macOS says that it will not open in macOS 28.
- **The menu bar on a Mac** holds only the DiaCraft menu, in English, with no Window or Help menu, and Command+Comma opens no settings. Control+Command+Space shows no characters, so use Symbol on the Insert tab. All commands are in DiaCraft’s window.
- **Save As on a Mac with VoiceOver.** On macOS 26, Escape in the list of formats can hide the Save panel. Press Escape once more.
- **Other versions.** Until 1.0.0, DiaCraft does not promise that one version opens the files of another exactly.

## New in 0.3.0 {#v0-3-0}

Fixes more than 500 faults that a review of the program’s code found. Most `.vsdx` drawings can be saved as `.odg`, and large drawings save again.

The code and the documents are in order, and the libraries are up to date. The window has no new tools, and a few things work differently on purpose. If a program drives your DiaCraft window, read the second part and update.

### What works differently {#v0-3-0-what-works-differently}

- **.drawio containers.** A filled container, swimlane or table of a .drawio diagram is drawn behind the shapes it holds. Before, its fill covered them. The same goes for any shape that holds others or a picture, for pasted .drawio XML, and for what you save or export (contributed by foah, [pull request 116](https://github.com/intergrado/diacraft/pull/116)).
- **Printing on several sheets.** At 100 %, a page no larger than its paper prints on one sheet. A larger page prints on sheets that repeat a band as wide as the margins, which helps you tape them together. Empty sheets print too.
- **Print margins.** A new drawing has print margins of a quarter of an inch (6.35 mm). Auto Size grows a page by what one more sheet prints inside its margins, and a page fitted to a number of sheets fills the inside of theirs.
- **Freehand lines and Fit Curve.** The points of a new freehand line or Fit Curve result can differ from 0.2.8 by up to about 0.1 % of its size. Shapes already in your drawings do not change.
- **Very large glows, soft edges and inner shadows.** An effect that needs more than about 11 million pixels is left out of a picture, a PDF or a print. On paper that is about 125 square inches, where it was about 180.
- **Ctrl+Plus** zooms the drawing in on every system. On some it changed the size of the window’s controls.
- **The first picture in the browser** comes about half a second later, behind the start screen. The program the browser loads is about 1 MB larger, 33 MB before compression.

### If a program drives your window {#v0-3-0-if-a-program-drives-your-window}

- **Folders you give a program hold until its work is done.** This concerns you only if you let a program drive DiaCraft’s window with `--control`, and keep it to folders with `--automation-read-root` and `--automation-write-root`. If you use these options, update to 0.3.0.
- **What was wrong.** In 0.2.8 and earlier, some of the work such a program asked for was finished a moment later, and the folders were not checked then. This held for Compare Drawings, Quick Import, Refresh Data, an open that waits for a save, a recovery copy and Delete file.
- **What a program could do.** It could read a drawing or a data file outside its folders, write the results of a comparison there, discard a recovery copy, or move a file to the bin. Run Report also told it whether a file outside its folders exists.
- **What holds in 0.3.0.** DiaCraft checks the folders in all of these. Without `--control` no program can reach the window this way.
- **Network shares and devices.** A program that drives DiaCraft can no longer reach a network share or a device by an unusual form of a path.

### Faults that could lose or overwrite your work {#v0-3-0-faults-that-could-lose-or-overwrite-your-work}

- **Your own masters in other programs.** Other programs no longer leave out shapes made from your own masters or from the stencil Residential Electrical Clipart in a `.vsdx` file or stencil saved by DiaCraft. A drawing saved by an earlier version is mended when you open it in DiaCraft and save it again.
- **File dialogs.** A file dialog answers only the drawing it was opened for. If another drawing took its place meanwhile, Save As, Export, Print to PDF or Insert Picture could write the new drawing over the file you chose. Now nothing is written, and the window says so. A question about replacing a file goes away with its drawing.
- **CSV files.** Save Results of Compare Drawings, and a report name typed without `.csv`, ask before they replace a file.
- **A master open for editing.** With the window of a master in front, Delete file could put the drawing you were working on into the bin. Export and Print to PDF could write over its file. All three are refused.
- **A drawing that is gone.** A dialog about a drawing closes when a program puts another drawing in its place. Before, OK changed the new drawing. Don’t Save, answered for the old drawing, no longer counts for the new one.
- **Closing.** Closing DiaCraft, or leaving its page in the browser, asks about stencils you are editing that have unsaved changes. Opening a drawing or making a new one asks about each master open for editing that has changes.
- **Dialogs.** A dialog writes what you changed and nothing else. OK in Define Shape Data, Text, Colors or Layer Properties could also change values you had not touched. Enter on a button that Tab reached also pressed OK.
- **ShapeSheet rows.** A right click while you edited a cell opened the menu for that cell’s row, so Delete Row could delete the wrong row. The menu acts on the row under the pointer, and what you typed is kept.
- **Callouts and curves drawn by hand.** One that is glued to two shapes keeps its look. Re-Layout Page, Rotate Diagram and a new connector style for the page used to redraw it as a routed connector.
- **Large drawings.** A `.vsdx` drawing of more than about 45,000 shapes could be saved once after you opened it, and then no more. An `.odg` drawing of about 24,000 shapes could be changed and not saved. Both save now.
- **Gantt charts and timelines.** A pasted or duplicated one has parts of its own. Before, an edit of the first one could delete or move them.
- **Comments.** A comment you are typing stays when you press New Comment, Reply or Edit. It no longer goes into another drawing that you open.
- **Comments in `.odg` files.** When an `.odg` file holds a comment, one you add on a later page is kept. In 0.2.8 it was lost, the file’s XML was not well-formed, and the save said “1 comment is missing or differs”. A file that already lost one can be saved as `.diacraft` or `.vsdx` and used from there.
- **Undo.** A command that fails when the Undo list is full no longer drops the oldest step.
- **Settings and dictionaries.** Two browser tabs no longer undo each other’s settings. A custom dictionary refuses a word that starts with `#`, and says why. Before, the word was lost at the next start.
- **Copy and paste.** A paste still waiting when another drawing opens is dropped. Before, it went into the new drawing. A copy too large to be pasted again is refused at the copy.
- **Dense garden beds in `.odg` files.** From 85 plants of the most detailed crop, other programs saw rectangles for all plants. From about 52, a changed file could not be saved again. About 119 such plants, or a mixed bed of 450, now keep every outline.
- **Kept in the file.** The first save as `.vsdx` keeps a drawing’s custom properties. A change to one of two masters that share a part of the file leaves the other alone. A drawing with both kinds of comments can be saved as `.odg` again.
- **Pictures and objects.** A picture you move to another page stays in the `.vsdx` when its old page is deleted, and so does one that Undo brings back after a save. A copied page keeps its own embedded object.
- **Deleted objects.** An embedded or linked document or a control that you delete leaves the `.vsdx` file at the next save, with its picture. Undo still brings it back. Copying a page with a picture no longer keeps a deleted embedded object in a `.diacraft` or `.odg` file. A deleted frame’s picture leaves the `.odg` it is saved into.
- **Pages that Undo brings back.** A deleted page that Undo brings back after a save, and a copy of it, keep their own embedded documents, linked objects and pictures in the `.vsdx`. Before, a save could write such documents as their pictures, give a shape another shape’s, or refuse every later save, and said nothing.
- **Copies of a drawing.** A new shape no longer gets the number of a deleted one, which a formula may still name. This holds for a copy, a new drawing from a template and an imported drawing.

### Printing {#v0-3-0-printing}

- **The right paper.** A print goes on the paper the page is set to. On Linux and macOS, a printer with another default paper used to cut it. On Windows, Letter could come out as A4. A page set to A2, A6 or an envelope prints on that paper.
- **Windows.** DiaCraft makes the copies when a driver cannot, and very large pages print.
- **A page and paper held differently.** The Print view says when a landscape page goes on portrait paper, or the other way round.

### The window {#v0-3-0-the-window}

- **Selected shapes.** Commands and the arrow keys take up to 5,000 selected shapes. Each press of an arrow key counts, also when several come in one moment.
- **Sliders.** A drag of a slider in Format Shape is one undo step.
- **Data files.** The window goes on while DiaCraft reads a data file for an import, a refresh or an org chart, and Cancel stops it.
- **ShapeSheet scroll bars.** A click in the track of a scroll bar moves by a page.
- **Search.** The search for shapes finds about 130 shapes by words that did not find them, such as Room by “wall”. Options opens from the search in the title bar.
- **Move off Page Breaks** works from the ribbon. It was refused every time.
- **After you open another file,** your comments keep your name, and File → Info shows that file’s properties.
- **Stencils.** Quick Shapes follow a stencil you save under a new name. A stencil you closed does not open again with the drawing.
- **Shape icons.** About a thousand icons in the Shapes window show round lines as round, where they had corners. Sharp corners no longer have spikes.

### Shapes, connectors and formulas {#v0-3-0-shapes-connectors-and-formulas}

- **Shapes made of several parts.** 26 built-in shapes, such as the Cube, the Pyramid and the 3-D box, can be clicked and dragged by every part.
- **Parts of stencil shapes.** A part you delete from a grouped shape that came from a stencil, such as one side of the Cube, stays deleted, also after a save, Undo and Redo.
- **Locks.** The pen tools, Replace, linked data, data graphics, charts, dimensions, swimlanes, page designs and Delete Layer keep to the locks of shapes and layers.
- **Containers and groups.** Bring to Front on a container no longer hides what it holds. Shapes grouped inside a container stay in it. A shape locked against moving stays when its container moves.
- **Floor plans.** Doors, windows and dimensions stay with their walls when you turn, mirror, copy or align them together.
- **Lines.** A line keeps its glue in more edits, and stays where it was when its glued point is deleted. Reverse Ends keeps the form of the line and the place of its label. Two lines cannot be glued to each other in a ring.
- **Data graphics.** A graphic you change on a group no longer moves the graphic of a shape in it to another shape. Color by Value with a hundred colors or more no longer paints shapes black.
- **Stencils.** 63 shapes that drew nothing, a plain plate or a broken picture draw as they should.
- **Replace** in shape names checks each new name, and formulas and links that use the name follow it.
- **Shape operations.** Union and the others take more shapes at once, such as a pie of 300 slices. They cut paths that only touch where they touch.
- **Layouts.** Shapes that Re-Layout Page, Auto Space or Auto Align moves join and leave containers, and the containers resize for them, as when you move shapes yourself. A layout leaves a connector on a locked layer as it is. In a circle or in rings, Re-Layout Page keeps wide shapes apart.
- **Formulas.** Other references in a formula that holds degrees, minutes and seconds follow their shapes. `MAGNITUDE`, `ANG360`, `CEILING` and `FLOOR` give the right value for very large and very small numbers.
- **Lines in drawings from other programs.** When you move a shape, its lines stay on it. A straight line follows its ends.
- **Right-angle lines.** In any drawing, a right-angle line you add leaves each shape it joins outward instead of running through it. One the drawing already holds keeps its route until you move a shape it joins.
- **Routes.** A connector keeps its route when you move it together with the shapes it joins, and line jumps follow the lines. A connector straightens when the shape it went round goes.
- **Roads.** The width handle of a turned or flipped road changes its width.
- **Bold and Italic** hold for right-to-left words too.
- **Numbers.** Feet and inches never show 12 inches. A number format such as `.00` keeps the digits before the point. A number joined to a text has the decimal mark of the drawing’s language.

### Files {#v0-3-0-files}

- **Drawings with a scale in `.drawio` files.** A drawing with a drawing scale, such as a floor plan at 1:50, keeps its words, lines and arrowheads in proportion to its shapes when saved as `.drawio`. A scale beyond 1 to 1,000 is still written as none.
- **Drawings as `.odg`.** Most `.vsdx` drawings can be saved as `.odg`, where 0.2.8 refused nearly all that came from another program. The save notes name what the format cannot hold. In our last test, 1,835 of 1,838 public drawings of other types were saved as `.odg`, and nothing was lost without a word. The other three are very large.
- **The look of a `.vsdx` drawing saved as `.odg`.** Other programs show words where DiaCraft sets them, in the same font and size. Gradients, open lines, flat shapes and pictures look as in DiaCraft, and a drawing with a scale is on paper of its size.
- **Kept in an `.odg`.** The text of a shape and its formats come back whole. A fill you switch off stays off. A layer you rename or delete is renamed or deleted for other programs too. A drawing in inches opens in inches.
- **Themes in `.odg`.** A drawing with a theme saved as `.odg` shows its fills, lines and words in LibreOffice and other programs as in DiaCraft. So do words you change in an opened `.odg` drawing. Before, they took the other program’s default look. DiaCraft follows the theme when it opens the file again.
- **Words in an `.odg` drawing.** In a drawing that is an `.odg` already, the words of a shape you add keep their bold, color, size and font in other programs. Before, they were plain there. A paragraph with a link can be changed and saved, and the link stays on its words.
- **.drawio files you open.** Connectors meet their shapes at the right place. Label colors written as names or `rgb()` show, and titles of tables and turned swimlanes stand in their bars. A swimlane keeps the color of its header.
- **.drawio files you save.** A container no longer covers its shapes, and a hole stays a hole. A shape of several lines keeps all of them, and a slanted connector its slant. A picture that comes from a master is in the file, and a metric page keeps its size.
- **Tables, holes and loops of .drawio files.** A table shows the line below its title and the lines between its rows and columns. A shape with several holes keeps them, and words that the page hides stay hidden after a save. A connector from a shape to itself keeps its look when you open and save a file.
- **Kept in a .drawio file.** Tags, a layer’s data, the data of a connector label and hidden library shapes are kept when you open and save a file. Copy as .drawio Diagram keeps the order of the shapes.
- **`.odg` files you open and change.** A shape inside a link is a shape of the page. A change to a shape of the file reaches it, or a message names what is refused. The title and properties stay in a save as another type. Two pages with the same ID are told apart.
- **Connectors of `.odg` files you open.** A bent or curved connector is drawn without a filled area between its bends.
- **`.vsdx` files.** A picture you deleted leaves the file at the next save. A change of the title alone is saved as a change. Data sets keep the order of their parts, and a changed Snap & Glue setting keeps what else the file says there.
- **Dates in `.vsdx` files.** Organization chart cards that show a date keep it in other programs. Where a card’s date reads the clock, a saved `.vsdx` file holds the time of the save. Before, other programs could show 30 December 1899.
- **Words in a saved `.vsdx` file.** Other programs show them as you drew them. The words of organization chart cards, and words you typed over text of mixed formats, no longer come out in the wrong size, style or alignment.
- **`.drawio` and `.odg` drawings saved as `.vsdx`.** Other programs show the words of their shapes where they belong. Before, a label could slide to an edge or break into one letter on each line.
- **Compare Drawings** also lists changes beside the shapes: the title and properties, layers, default styles, Snap & Glue settings and data sets.
- **Imports.** A named or typed range of a very large worksheet opens. A code such as `#amp;` no longer cuts the title of a Mermaid subgraph. A GraphML file with very many namespaces no longer holds DiaCraft for minutes.

### Pictures, spelling and large drawings {#v0-3-0-pictures-spelling-and-large-drawings}

- **EMF and WMF pictures** show clipped and filled text, pattern brushes, the middle colors of gradients and parts of bitmaps where they belong. Text in Cyrillic, Greek, Japanese, Chinese and other alphabets reads correctly.
- **Pictures of a page.** A PDF, SVG or PNG of a page with much text, or with thousands of shapes under a theme, holds all of it. A picture’s Transparency is drawn.
- **Lines and fills.** Very long lines, dense hatches and gradients with a bad stop are drawn. They used to vanish or look flat.
- **Fills, dashes and gradients.** Boxes without a fill, and dashed lines, stay so under a theme. A gradient in a drawing without a theme shows its own colors instead of black.
- **Spelling.** The check no longer marks some correct German, Catalan, Dutch and Gujarati words, such as Dutch words with an apostrophe. A custom dictionary on your list is read, also when its folder holds many old word lists.
- **Large drawings are faster.** Linked data, data graphics, shapes made from rows, charts, calendars, floor plans, org charts and pages with many layers take far less time. The first edit after you open or save a large drawing no longer waits.
- **Memory.** Many shapes of one master take far less memory. A BPMN file of 5,000 tasks opens, where one of 2,000 was refused. The Undo list counts the pictures it holds, so it stays within its memory.
- **Exports.** Web page and presentation exports stop after ten minutes, as a print does, and say so.

### For programs {#v0-3-0-for-programs}

- **`shape.members`** lists the shapes inside a group, back to front, and says which of them are groups.
- **Network shares and device paths** are refused when a program names them, unless you granted a folder on that share.
- **No file dialog.** A program that asks for a picture or a stencil without naming a file is refused, and no dialog opens on your screen. Its OK of Save as Web Page opens no browser.
- **Batches.** A batch that fails also puts back the settings it changed. A step that writes a file is refused inside a batch.
- **Granted folders.** In a session kept to them, changed settings stay in memory, and your settings files are not written.
- **Wrong parameters.** A window command refuses a parameter of the wrong type, where six commands did their default. Synthetic input refuses a wrong button, place, count or text. An ID that names nothing is refused, where some commands answered without it.
- **`diacraft-cli convert` and `export`** say what the open of a .drawio or SVG file left out or drew plainly.
- **`stencil.open`** lists at most twenty warnings. Its `warning_count` counts them all.

### Code and documents {#v0-3-0-code-and-documents}

- **Libraries.** All are up to date, and no known security notice is open against them.
- **Moved files.** If you build DiaCraft or send changes, read “Moving code” in [docs/development.md](https://github.com/intergrado/diacraft/blob/main/docs/development.md) first: most files have moved. GitHub’s blame view skips the commit that only moves them.
- **Documents.** The help has 164 topics where it had 188, and the old addresses still open. The documents are about a third shorter.

### Known issues {#v0-3-0-known-issues}

- **Themes in `.odg`.** In rare cases DiaCraft cannot write a theme’s colors, lines and fonts into an `.odg`. The save tells you so. Other programs may then show older ones or none; DiaCraft shows the drawing as it is. A later theme does not change the shadows of such a file.
- **Some text formats in `.odg`.** Half-transparent words, and some words whose color or size comes from a formula, look plain in other programs. DiaCraft shows them right. The save tells you so.
- **Editing masters and stencils.** The controls for it in the Shapes window are grayed. Use the command line or the MCP server. The window for it is planned for 0.3.2.
- **Groups that draw nothing themselves,** such as a 3-D circle or shapes you grouped, are selected by a click anywhere in their selection box. That holds also where a shape behind them is visible. To select that shape, send the group to the back first. We plan to change this in 0.3.1.
- **Check Diagram** with the DiaCraft Rule Set can list the lanes and phases of a pool as “Overlapping shapes” though nothing is wrong. We plan to mend this in 0.3.1.
- **Checks in a saved `.vsdx`.** If you check a new drawing with Check Diagram and save it as `.vsdx`, other programs do not show the file’s rules and issues. They are still in the file, and DiaCraft shows them. A `.vsdx` file that came from another program keeps showing its own. We plan to change this in 0.3.1.
- **Deleted pictures and objects.** An `.odg` keeps a deleted table’s preview, pictures inside a deleted text and a deleted frame’s second picture that nothing shows. A file that an older version saved after a delete keeps what it left.
- **Embedded objects deleted from `.odg` drawings.** Such an object stays inside a `.diacraft`, `.vsdx` or recovery copy that you save before the `.odg`. If you later save that `.diacraft` as `.odg`, the object is in it again. To remove it for good, delete it and save the drawing as `.odg` directly. We plan to change this in 0.3.1.
- **`.odg` saves.** A step on an embedded object or a picture in a format DiaCraft does not draw, such as `.svm` or `.svg`, stops a save as `.odg`. Such steps are copying a page, pasting, duplicating, making a page a background page, Undo and Redo. Nothing is written; save as `.diacraft`, not `.vsdx`. We plan to change this in 0.3.1.
- **Refused saves in `.odg`.** The file stays whole. Undo a gradient on a hatched shape (patterns 2 to 24) after a reopen, or a Quick Style on a themed page in some other programs’ drawings. After typing on a nameless LibreOffice Draw group, only one save works: open the file again, or save as `.diacraft`. Planned for 0.3.1.
- **Large drawings.** Save can refuse a drawing that opened, from about 77,000 plain shapes as `.vsdx` and 58,000 as `.diacraft`, because it counts too much memory. Delete a page, or save the drawing in parts. We plan to mend the count in 0.3.1.
- **Large drawings as `.odg`.** Some drawings of about 12,000 shapes or more are refused. They save as `.vsdx` or `.diacraft`.
- **`.odg` files in LibreOffice.** It draws a glued connector on a route of its own, gives every page the size of the first, and sets the words of a line along the line.
- **`.odg` files in other programs.** A shape whose parts are only in its master is an empty box, and a guide holds nothing. A shape with round ends or round corners that you resize after a save as `.odg` is drawn stretched. DiaCraft opens the file as it was.
- **.drawio files you open.** A connector inside a lane can take a detour. On a page with a page scale other than 1, the text does not follow the scale. The lines of a table stay where they are when you move or take out a row or a cell.
- **.drawio files you save.** A label that does not wrap can wrap in the saved file. After a shape of that file is moved in its own editor, curved connectors and connectors with an automatic bend may need to be drawn again.
- **Dense garden beds as `.odg`.** An opened `.odg` file with more than about 134 plants of the most detailed crop cannot be saved as `.odg` again after a change. Use a `.diacraft` file.
- **Words in .drawio files.** Where a label’s picture and its words overlap, the picture covers the words, which should be on top. The usual label and icon styles lose nothing. A shape that lies over the words of its container covers them.
- **Diagrams converted from .drawio before.** One you saved as `.vsdx`, `.odg` or `.diacraft` keeps its old order. Open the .drawio file again, or set Group data to Behind.
- **Groups saved as `.drawio`.** A group made in DiaCraft whose own figure is hidden opens again with the figure behind its members.
- **Excalidraw scenes.** A scene holds one page. Save the drawing as a `.diacraft` file too when it has more.
- **Languages.** The rest of the window, the help and the command line are in English. Spanish of most American regions is checked with one Latin American dictionary, and Austrian German with German.
- **DiaCraft’s own looks.** Shape effects, bevels, 3-D rotations, the hand-drawn look, and the icon sets and text styles of data graphics may change. The hand-drawn look has no button: use the ShapeSheet or a command.
- **The browser version.** A dictionary file you add lasts for the visit. The first time you open a stencil other than the two built in needs a network connection. There are no recovery copies.
- **The package for Intel Macs.** On a Mac with Apple silicon, take the package for Apple silicon. The one for Intel runs there under Rosetta, but macOS says that it will not open in macOS 28.
- **Save As on a Mac with VoiceOver.** On macOS 26, Escape in the list of formats can hide the Save panel. Press Escape once more.
- **Screen readers on GNOME.** The new accessibility library was tried on KDE Plasma only.
- **Not tried.** No touch screen and no pen, but for one phone in the browser. No Intel Mac but for one, which passed five release candidates of 0.3.0 by hand.
- **Other versions.** Until 1.0.0, DiaCraft does not promise that one version opens the files of another exactly.
- **Dates on organization charts.** The Title/Date card shows no date in DiaCraft until its fields are updated, though other programs show one. To show the date, type Update Fields in the Search box of the title bar and choose the command. We plan to change this in 0.3.1.

## New in 0.2.8 {#v0-2-8}

Opens Mermaid, Graphviz DOT, GraphML and BPMN files and the legacy XML drawings, saves a page as an Excalidraw scene and exports slides, all ported from contributed pull requests. Connectors go round the shapes in their way. The main controls read in seven more languages, spelling is checked, and arranging gains Distribute, Auto Align, Array Shapes and more snap targets.

### Files from other programs {#v0-2-8-files-from-other-programs}

- **Mermaid flowcharts.** `.mmd` and `.mermaid` files open, and Mermaid text pastes, as drawings of DiaCraft’s flowchart shapes with glued connectors (contributed by Djelli96, [pull request 51](https://github.com/intergrado/diacraft/pull/51)).
- **Graphviz DOT.** `.dot` and `.gv` graphs open as editable drawings, with their labels, colors, arrowheads and compass points. A graph with a layout keeps it, and any other is laid out in the direction it asks for (contributed by Djelli96, [pull request 79](https://github.com/intergrado/diacraft/pull/79)).
- **GraphML.** `.graphml` files open with nodes as shapes, groups as containers, edges as connectors glued to their shapes, and data as Shape Data (contributed by Djelli96, [pull request 84](https://github.com/intergrado/diacraft/pull/84)).
- **BPMN 2.0.** `.bpmn` process models open with a page for each diagram, pools with their lanes, and glued connectors. A model with no diagram is laid out (contributed by Djelli96, [pull request 85](https://github.com/intergrado/diacraft/pull/85)).
- **Legacy XML drawings.** `.vdx`, `.vsx` and `.vtx` files open as new drawings and stencils, and DiaCraft says what it left out (contributed by Djelli96, [pull request 54](https://github.com/intergrado/diacraft/pull/54)).
- **Refusals in words.** A DOT, GraphML or BPMN file that DiaCraft cannot open says why, in place of calling the file damaged. A loop that leaves and returns at one point keeps its arrowhead.

### Excalidraw and presentations {#v0-2-8-excalidraw-and-presentations}

- **Excalidraw scenes.** Save As and Export write a page as an Excalidraw scene, alone or inside a PNG or SVG picture. Copy puts shapes or a page on the clipboard as Excalidraw. Rectangles, ellipses and diamonds stay shapes, connectors stay arrows glued to them, and labels stay on their shapes (contributed by Djelli96, [pull request 53](https://github.com/intergrado/diacraft/pull/53)).
- **Paste from Excalidraw.** Shapes copied in Excalidraw paste into a drawing as shapes, and Paste Special lists them as an Excalidraw Scene. A pasted GIF is kept as a picture.
- **Slides.** Export writes the pages as a `.pptx` presentation: one slide for each page, with the page’s name as its title (contributed by Djelli96, [pull request 80](https://github.com/intergrado/diacraft/pull/80)).

### Languages and spelling {#v0-2-8-languages-and-spelling}

- **Seven more languages.** The ribbon, the mini toolbar, the drawing’s right-click menus and parts of Options read in Brazilian Portuguese, Danish, French, German, Italian, Spanish or Swedish. Choose one in File → Options → Language, or with `diacraft --lang` for one start. The rest of the window stays English.
- **Spelling as you type.** A misspelled or repeated word is marked while you edit a shape’s text. Its right-click menu offers suggestions, Ignore All and Add to Dictionary.
- **The Spelling window.** Press F7 to go through the misspelled and repeated words of a drawing, with Ignore, Change, Add and Delete. Keep dictionaries of your own in File → Options → Proofing.
- **The language of text.** Review → Language, or the language on the status bar, sets the proofing language of text, shapes or the drawing. Choose your editing languages in Options → Language.
- **Dictionaries.** Every desktop download carries spelling dictionaries for 18 languages besides English. The browser version checks English, and takes a dictionary file of yours for the visit.

### Connectors {#v0-2-8-connectors}

- **Round the shapes in their way.** A right-angle or curved connector goes round other shapes, with its label kept clear. A shape dropped or moved onto a connector sends it round, and one moved away straightens it again, in the same undo step (contributed by Djelli96, [pull request 44](https://github.com/intergrado/diacraft/pull/44)).
- **Ends and curves.** A connector between shapes side by side ends on the outline of a diamond, a circle, a triangle or a BPMN gateway. A curved connector is one smooth curve, and a line with a hollow arrowhead stops at the head’s corner.
- **Glued ends.** An end glued to the whole of a shape takes its place at once when you let go of the other end or split the connector.
- **Splitting.** A shape dropped on a connector splits it only when the line passes near the shape’s middle. The shape goes onto the line, and both parts glue to it.

### Arranging and snapping {#v0-2-8-arranging-and-snapping}

- **Distribute.** Home → Arrange → Position has Distribute Horizontally, Distribute Vertically and More Distribute Options…, which space three or more shapes evenly in eight ways. An option adds guides that hold the spacing.
- **Auto Align and Auto Align & Space** line up connected shapes and space them one gap apart, chain by chain.
- **Array Shapes and Move Shapes** repeat the selected shapes in rows and columns, or move them or a copy by a distance and an angle.
- **The pin.** Point at a shape’s rotation handle to see its pin, and drag the pin to change the point the shape turns about. It snaps to the corners, the middles of the sides and the center.
- **Snapping.** Shapes snap to extension lines, isometric angle lines and more targets, and each snap strength sets how far its kind reaches. Inside a container, the dynamic grid lines shapes up with its margins and middles, and a connection point snaps to a guide and stays on it.
- **Live previews.** Rest the pointer on Align, Distribute, Auto Align, Auto Space, Quick Styles, Container, Callout or Re-Layout Page to see the result on the page before you choose.
- **Update Alignment Box** fits the box of a shape or a group to what it draws, without moving anything.

### The window {#v0-2-8-the-window}

- **The mini toolbar.** A right click on the drawing shows a toolbar of fonts, styles, alignment and order above the menu. A right click on text you are typing opens a menu and a toolbar for the words.
- **Drawing Explorer** lists each page’s shapes and layers, selects a shape, and renames pages, shapes, layers, masters and styles with F2.
- **Panes and windows.** Every task pane but Help floats over the drawing and docks again. View → New Window opens another view of the drawing as a tab, and Ctrl+F6 or Ctrl+Tab switches between them.
- **Touch.** One finger moves the page and two zoom it. Tap a shape for its handles, its mini toolbar and its text, and drag shapes from the Shapes window with a finger.
- **Behavior.** Developer → Behavior sets a shape’s handles, how it resizes, whether it splits connectors and prints, and how a group selects, takes dropped shapes and edits its text.
- **Formatting.** Format Shape’s Fill and Line sections fold, and a linear gradient has a Direction list. Home → Line’s Weight, Dashes and Arrows menus offer more choices.
- **Shapes and pages.** A shape’s own menu commands from a file run, in one undo step. Convert to Group turns an EMF or WMF picture into shapes you can edit. Page Setup has an Apply button, and a page tab’s Insert asks for the page’s setup first.

### For programs {#v0-2-8-for-programs}

- **The master editor and your own stencils** work from the command line and the MCP server. Make and edit stencils, add masters from shapes, copy and reorder them, and keep My Shapes. Edit a master, and every shape that uses it follows. Their window is planned for 0.3.2.
- **Spelling.** The command line and the MCP server check the spelling of a drawing or a text, correct words, keep custom dictionaries and add Hunspell dictionaries.

### Data, shapes and reports {#v0-2-8-data-shapes-and-reports}

- **Linked data.** Link Data, Quick Import and Autolink match texts without regard to letter case or blanks at the end. A `.vsdx` file keeps a data set’s link rules and Shape Data dates, and workbook dates of 1900 and of Chinese, Japanese, Korean and Thai formats come in as dates.
- **Reports and lists.** The Inventory report counts the shapes that come from a master and the connectors you draw. The Valve list shows a valve’s tag when it has no text, and the process lists sort by Displayed Text.
- **BPMN and org charts.** BPMN events, flows and messages look like their kind, and an activity’s markers stand in the usual order. An org chart card keeps a title of several lines when you change the chart’s style.
- **Formulas and links.** Formulas read names with spaces or points, a shape by its master’s name and ID, and rows by number, and follow a shape that changes its ID. A link to a page follows the page when it is renamed.
- **Finding shapes.** The Shapes window’s search lists the stencils you have open first and shows every match at once.

### Fixes {#v0-2-8-fixes}

- **.drawio files.** A file with thousands of BPMN library shapes opens, where 0.2.7 refused it, and a page of 2,000 opens in half the time and memory. A hidden shape or connector saved or copied as .drawio keeps its outline, fill, line and route.
- **Saving and opening.** `.vsdx` files keep their comments whole and the linked data DiaCraft has no field for. Save As keeps the data sets of a file whose second data list it could not read. An `.odg` drawing keeps a connector glued to another connector, also across rings of connectors.
- **Linked file names.** A linked text file whose name has a `#` after its last point, or a `#` and no point, keeps its name when a `.vsdx` drawing is saved and opened again.
- **Pattern pictures.** An `.odg` save writes the tiles of up to 256 fill patterns as pictures that other programs show. It stopped at 128, as it counted each pattern twice.
- **Nothing lost.** My Shapes and Favorites stay in their folder, or the browser’s storage, after you open a file. In the browser, a save the window gave up on cannot write an older drawing over a newer save of the same file. A recovery copy that cannot be read for a moment is kept for a later scan.
- **Crafted files.** Very long part names, many pictures, long chains of connectors and GraphML files of many namespaces no longer take memory or time without bound. Nor do comments parts, dictionary archives and large UTF-16 `.vdx` files.
- **Memory and folders.** An `.odg` drawing that would need more memory than is left is refused in words, as a `.vsdx` drawing is. With `--automation-read-root`, a program cannot open a stencil outside the folders you granted, even one you have open.
- **Imports.** A DOT file with a stray word after its graph opens, and a DOT font keeps its whole family name. A GraphML label in HTML starts each block on one new line. A `.vdx` page keeps its size, and the labels of connectors side by side on an imported loop no longer overlap.
- **Editing.** The Pencil draws on from either end of a line. Remove Theme keeps a shape’s line weight. Deleting a pool’s frame takes its free lanes with it. Changing a shape data set in Define changes the shapes that use it.
- **Shape operations.** Union, the other shape operations and the EMF picture of a copy no longer fail on a fill whose curve runs straight past its end and back. In the browser, such a fill could end the page.
- **Numbers and pictures.** `CEILING`, `FLOOR` and `TRUNC` give the right whole number for very large values. A PNG of a page on white paper has no pale last row or column.
- **Undo names.** The Undo list names Define Shape Data, Group, Apply Background, Lay Out Shapes, Apply Theme to Page and Size & Position 2-D as the ribbon does.
- **Spelling.** A shape with a long text and many misspelled words no longer slows the window while you type. A spelling check that fails, or a dictionary change that cannot be saved, says so.
- **File choosers.** A file chooser that fails says so, in place of looking as if you canceled. This holds in Open, Save, Export, Print, Insert Picture, Insert Link, Compare Drawings and Reports, and for stencil and dictionary files.
- **Dialogs and panes.** A refused field in Define Shape Data keeps the dialog and what you typed. Page Setup’s custom size follows the orientation of its boxes. In Refresh Conflicts, Delete All Listed Shapes and Keep All Listed Shapes act only on the shapes listed.

### Known issues {#v0-2-8-known-issues}

- **No window for masters and stencils yet.** Their controls in the Shapes window are grayed: use the command line or the MCP server. The window is planned for 0.3.2.
- **Languages.** The rest of the window, the help and the command line stay English. Spanish of most American regions is checked with one Latin American dictionary, and Austrian German with German.
- **Dictionaries in the browser.** A dictionary file you add lasts for the visit.
- **Excalidraw scenes.** A scene holds one page. Save the drawing as a `.diacraft` file too when it has more.
- **DiaCraft’s own looks.** Shape effects, bevels, 3-D rotations, the hand-drawn look, and the icon sets and text styles of data graphics are drawn by DiaCraft’s own rules, and may change.
- **No hand-drawn button yet.** Turn the sketch on in the ShapeSheet or with a command.
- **Stencils in the browser.** The first time you open a stencil other than the two built in needs a network connection. The browser version writes no recovery copies.
- **Link rules from 0.2.7.** A Never or Always link replace rule set in DiaCraft 0.2.7 has to be chosen once more.
- **Touch and pen.** Touch was tried by hand only in the browser version on a phone, where dragging and placing shapes worked. The desktop app’s touch and pen were not tried on a touch screen for this release.
- **Save As on a Mac with an accessibility tool.** If you open the Save As format list with VoiceOver or another accessibility tool and press Escape, the Save panel can disappear while it is still open. Press Escape once more to get DiaCraft back.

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

One window holds several drawings, each in a tab. BPMN processes can be checked, simulated, documented and saved as `.bpmn` files. The whole window comes in ten languages.

Plumbing fittings, AutoCorrect, a hand-drawn button, six more picture types and a PDF of all pages are new. Many faults of 0.3.0 are fixed. A few things work differently on purpose.

### What works differently {#v0-3-1-what-works-differently}

- **Drawings open in tabs.** New, Open, a template and a dropped file each open a tab. DiaCraft asks no question first. A file you double-click opens in the window that is already open.
- **Don’t Save keeps a copy.** The desktop app keeps a drawing that you close without saving for seven days. You find it under File, Recover. A box in File, Options, Save turns this off.
- **AutoCorrect is on.** It corrects words as you type in a shape. Undo right after a correction brings back what you typed. You can turn each rule off in File, Options, Proofing.
- **Exported pictures.** With nothing selected, a PNG holds the box around the shapes, not the whole page. With shapes selected, it holds only those shapes. An SVG with nothing selected holds the whole page.
- **An exported picture opens.** The desktop app opens it in your system’s program for pictures. A box in File, Options, Save turns this off.
- **An exported PDF** holds all pages, unless you choose others.
- **Hidden layers in an SVG.** An exported SVG holds the shapes of hidden layers, but does not show them. Delete those shapes first if nobody is to have them.
- **A dark window.** On Windows, macOS and in the browser, the window follows the light or dark look of your computer. You can choose one in File, Options, General.
- **Clicks.** A click inside a shape with no fill goes to what lies behind it. To select a group, click one of its shapes. To select a container with no fill, click its title or its outline.
- **Tab** goes from shape to shape on the page, and Enter selects the outlined shape ([issue 89](https://github.com/intergrado/diacraft/issues/89)). F6 goes to the panes.
- **Connectors.** When you drop an end inside a shape, the connector picks the side of the shape itself. New connectors have text of 8 points and are on the layer Connector.
- **Connector styles.** With nothing selected, a style also changes the connectors on the page that have no style of their own.
- **BPMN flows.** Between two BPMN shapes, the Connector tool draws the kind of flow that BPMN allows. It does not draw a flow that BPMN forbids, and says why.
- **Flowcharts with lanes.** A new one has two lanes and one phase. Drag the line behind a phase to change its width. When you delete a phase, its shapes stay.
- **Auto Size** removes empty sheets at the edges of a page. It adds a sheet for a connector that runs past an edge.
- **Pages of another scale.** Shapes keep their size on paper when you paste them on a page of a very different scale. This applies when the scales are more than eight times apart.
- **Sizes in US drawings.** Basic flowchart shapes, common arrows and swimlanes have sizes in inches. A process is 1 by 0.75 inch.
- **Words under a theme** are dark or light, so that you can read them on the fill. A color that you chose for the words stays.
- **3-D rotation.** A positive X Rotation brings the right side of a shape toward you. In 0.3.0 it brought the left side.
- **Undo** selects again what was selected before the step. Going to another page is a step too.
- **Locked shapes.** Delete and Cut leave a locked shape on the page and show no message.
- **Size & Position.** Pin Pos moves the shape and keeps X and Y.
- **The browser version** loads a larger program. The first visit takes about half a second longer.

### Faults that could lose or overwrite your work {#v0-3-1-faults-that-could-lose-or-overwrite-your-work}

- **Closing during an export.** The window waits until the file is written. Before, closing right after an export or a CSV report lost the file.
- **A file changed by another program.** Save asks before it replaces such a file. It now asks also when the size and the time of the file are the same.
- **Drives that do not confirm a save.** The status bar says so, and DiaCraft keeps a recovery copy.
- **Large drawings.** A page of about 8,000 BPMN tasks can be saved as `.vsdx`. Before, about 1,570 were the most. An `.odg` file holds more than five times as many tasks as before.
- **Charts, formulas and tables in `.odg` files.** You can copy one, flip it or bring it back with Undo, and still save. One that you delete is not left in a `.diacraft` or `.vsdx` file made from the drawing.
- **Comments in `.odg` files** stay on their shape when you delete, add or reorder other shapes. So do links to data and the issues of Check Diagram.
- **Containers.** A container inside a lane or another container keeps its shapes when you move or copy it to another page.
- **Data graphics** stay on a shape that you cut, copy or move out of a group.
- **Long numbers** in a CSV file or a workbook keep every digit when you import them (contributed by Djelli96, [pull request 135](https://github.com/intergrado/diacraft/pull/135)).
- **The command line** does not write a result over the drawing that it read (contributed by Djelli96, [pull request 140](https://github.com/intergrado/diacraft/pull/140)). This applies to reports, process documents and lists of changes.
- **Delete file on a Mac.** On a network share with no Trash, DiaCraft asks before it deletes the file for good.
- **Names of people.** After you delete the last comment of a person, a save leaves out the name and the initials of that person.

### Several drawings {#v0-3-1-several-drawings}

- **Tabs.** Up to 20 drawings can be open ([issue 31](https://github.com/intergrado/diacraft/issues/31)). Each has its own Undo list, zoom and stencils. Drag a tab to move it. Close in the File view closes one drawing, and DiaCraft stays open.
- **Copy and paste** work from one drawing to another. An embedded document is copied whole.
- **Saving a large drawing** does not block the window. You can work in the other tabs meanwhile.
- **After a crash**, DiaCraft offers every open drawing that had changes. The browser version does this too. It keeps the copies in the storage of the browser.

### Languages {#v0-3-1-languages}

- **The window** comes in German, French, Spanish, Brazilian Portuguese, Italian, Swedish, Danish, Japanese and Simplified Chinese. Before, only parts were translated, and Japanese and Chinese were missing.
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
- **Checks.** Check Diagram has the 76 rules of the BPMN 2.0 Rule Set and 22 rules of DiaCraft. Some issues have a button that fixes them. You can import the rule sets of another drawing.
- **Simulation.** DiaCraft runs a process with made-up cases. Tables show the counts, the times, the waits, the costs and how busy people are. You can save them as a workbook, CSV or TSV.
- **Process document.** DiaCraft writes the processes of a drawing as one web page, PDF or Word document.
- **Saving.** Save As and Export write `.bpmn` files. The settings of other programs, technical details and simulation scenarios of a file go back into it. A card says what the file does not hold.
- **Opening.** Colors, label places and roles of a `.bpmn` file show. XPDL files open too, from version 1.0 to 2.2.

### Stencils and shapes {#v0-3-1-stencils-and-shapes}

- **Better shapes.** More than 500 built-in shapes have a new drawing. More than 600 now have a body. It hides what lies behind, and a click inside selects the shape. Connectors end on the shape, for example at a pump or a cabinet.
- **Tiles.** The Shapes window shows the letters and marks of a shape, so that you can tell similar shapes apart.
- **Plumbing.** The stencil Drain, Waste and Vent Fittings has 20 parts and a template ([issue 40](https://github.com/intergrado/diacraft/issues/40)). Parts join and take the size of each other. An Inventory counts what to buy.
- **Finding shapes.** You can open a whole stencil from the search results. Help and the website show a picture of every shape ([issue 40](https://github.com/intergrado/diacraft/issues/40)).
- **Typing mistakes.** The search finds shapes and commands also when a word has one small mistake ([issue 109](https://github.com/intergrado/diacraft/issues/109)). The word needs at least five letters.
- **Stencil files.** You can use shapes that hold a picture ([issue 119](https://github.com/intergrado/diacraft/issues/119)). Their line patterns, fill patterns and line ends come with them.
- **Off-page references.** Drop one and choose a page. DiaCraft puts a linked partner there ([issue 88](https://github.com/intergrado/diacraft/issues/88)). A double-click goes from one to the other.
- **Connectors from a stencil.** Click one in the Shapes window. The Connector tool then draws this kind.
- **Swimlanes.** A bar shows where a lane goes when you drag it ([issue 93](https://github.com/intergrado/diacraft/issues/93)). A connector between two shapes of a lane moves with the lane.
- **Containers.** Remove from Container takes a shape out and leaves it where it is.
- **Rooms.** Doors and windows fit into the walls of the shapes Room, L Room and T Room, and move with them.
- **UML.** You can change the length of a lifeline and turn it into an actor. Interfaces turn to any side.

### Pages and drawing {#v0-3-1-pages-and-drawing}

- **Layers** go with shapes that you paste, move or copy to another page ([issue 107](https://github.com/intergrado/diacraft/issues/107)). You can paste pictures on another page too.
- **Rulers.** Hold Ctrl (Command on a Mac) and drag from a ruler to move its zero ([issue 95](https://github.com/intergrado/diacraft/issues/95)). Dotted lines show the edges and the middle of a shape that you move.
- **Pan & Zoom** shows the page as it is drawn ([issue 92](https://github.com/intergrado/diacraft/issues/92)). A slider beside it changes the zoom.
- **Pencil.** It changes the points of a shape inside a group too.
- **Guides** move with the arrow keys, and by numbers in Size & Position.

### The hand-drawn look {#v0-3-1-the-hand-drawn-look}

- **A button.** Hand-Drawn on the Design tab draws the whole drawing as if by hand.
- **Excalidraw.** A scene with sketched lines or hatched fills keeps them when you open and save it.
- **Handwriting.** A program can show the labels of a page in a handwriting typeface.

### Export, pictures and Mermaid {#v0-3-1-export-pictures-and-mermaid}

- **Picture types.** Export also writes JPG, GIF, TIFF, BMP, EMF and WMF. SVG, EMF and WMF can be compressed. For a picture made of pixels, a card asks for the size, the resolution, the colors and the compression.
- **PDF.** Choose all pages, the page, the view, the selection or a range. Links work, and a contents list names the pages. The file can have tags for screen readers, or be PDF/A.
- **GIF and TIFF** pictures in a drawing are drawn ([issue 106](https://github.com/intergrado/diacraft/issues/106)). DiaCraft shows the first frame or page.
- **Text in an SVG** stays on its line when another program moves it ([issue 111](https://github.com/intergrado/diacraft/issues/111); contributed by sribalan98, [pull request 121](https://github.com/intergrado/diacraft/pull/121)).
- **Text in a PDF, SVG or web page** can be selected, searched and copied in more cases.
- **Opening Mermaid.** Sequence diagrams ([issue 58](https://github.com/intergrado/diacraft/issues/58)) and class diagrams ([issue 59](https://github.com/intergrado/diacraft/issues/59)) become UML shapes. You can open a file or paste the text.
- **Writing Mermaid.** Export writes a page as a Mermaid flowchart ([issue 60](https://github.com/intergrado/diacraft/issues/60)). Copy as Mermaid is on the right-click menu.

### Organization charts, data and reports {#v0-3-1-organization-charts-data-and-reports}

- **Export.** The people of a chart are saved as a workbook or a CSV file ([issue 103](https://github.com/intergrado/diacraft/issues/103)). Import reads the file back.
- **Pictures.** Multiple Pictures takes a folder of pictures ([issue 104](https://github.com/intergrado/diacraft/issues/104)). Each person gets the picture with their name.
- **Shape Data.** With several shapes selected, a value that you type goes to each shape that has the field.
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

### The window {#v0-3-1-the-window}

- **Quick Access Toolbar.** You can add, remove and reorder its buttons ([issue 100](https://github.com/intergrado/diacraft/issues/100)). You can show it below the ribbon or hide it.
- **Undo several steps.** A list beside the Undo button shows the steps ([issue 101](https://github.com/intergrado/diacraft/issues/101)).
- **Options** has the color theme, AutoConnect, freeform smoothing and Enter to end typing ([issue 98](https://github.com/intergrado/diacraft/issues/98)). It also has the name and the initials for your comments ([issue 99](https://github.com/intergrado/diacraft/issues/99)).
- **Help.** A dialog stands beside the Help pane, not under it ([issue 29](https://github.com/intergrado/diacraft/issues/29)).
- **Long menus** show an arrow where more rows follow.
- **Screen readers** say which shape is selected and which pane opens.
- **The AppImage for Linux** can be updated with AppImageUpdate, starting with 0.3.1.

### Files of other programs {#v0-3-1-files-of-other-programs}

- **`.vsdx` files.** Other programs show the rules and the issues of Check Diagram. They also recognize a flowchart with lanes. Open and save a drawing of an earlier version once for this.
- **Masters.** When you change a master, its shapes take over text sizes, outlines and Shape Data.
- **`.odg` files you open.** Line ends, dashes, lists and the shaded sides of cubes look as in LibreOffice. Words that LibreOffice keeps on one line stay on one line.
- **`.odg` files you save.** LibreOffice shows arcs in groups, half-transparent words and changed shadows as DiaCraft does. A right-angle connector keeps the route that you gave it.
- **`.odg` saves.** Many saves that were refused now work. When DiaCraft refuses a save, it says in plain words what to do.
- **Flat `.fodg` files** keep properties, headers, footers, shape data sets, linked data and rules.
- **.drawio files you open.** Ten more shapes keep their outline, such as the cloud and the lifeline (contributed by foah, [pull request 115](https://github.com/intergrado/diacraft/pull/115)). Wide arrows and double lines are drawn, and follow their shapes. BPMN events, tasks and gateways keep their kind.
- **.drawio files you save.** Library shapes keep their settings. A connector does not get more points with each save. A page prints on its own paper.
- **Excalidraw scenes** open also when a value is empty or a reference is not complete. A card says what was left out.
- **Older XML drawings** that give no page size open at the size of a new page (contributed by Djelli96, [pull request 54](https://github.com/intergrado/diacraft/pull/54)).
- **DOT and GraphML.** A DOT group that is written in several places keeps its look. A GraphML hyperedge with two ends points the right way (contributed by Djelli96, pull requests [131](https://github.com/intergrado/diacraft/pull/131) and [133](https://github.com/intergrado/diacraft/pull/133)).
- **SVG pictures** that you turn into shapes keep the colors of their gradients (contributed by Djelli96, pull requests [122](https://github.com/intergrado/diacraft/pull/122) and [125](https://github.com/intergrado/diacraft/pull/125)).

### Other fixes {#v0-3-1-other-fixes}

- **Themes** color more: cubes, ribbons, containers, callouts, flowcharts with lanes, pools, the cards of organization charts and the lines of electrical symbols. Technical symbols and icons keep square corners. Names on UML and BPMN shapes take the font of the theme.
- **Signs and map marks** look the same under every theme.
- **Timelines.** Milestones and intervals move with their timeline. When you drag one, it takes the date of its new place. You can choose the form of the dates.
- **Gantt charts.** A duration that you type moves the finish.
- **Dates** in fields, calendars and charts are in your own time zone.
- **Lines.** Arrowheads are at the two ends of a line, not at a gap. A label that you moved on a curved connector stays there.
- **Line patterns** keep whole marks at ends and corners. The dash list shows how the patterns differ.
- **Routes.** A connector leaves a connection point outward and not through the shape. Re-Layout Page keeps a connector on its connection point. You can flip a glued connector.
- **Shadows.** The shadow of a dashed line is dashed. A see-through shadow has one shade.
- **Lists.** The rows of a list box, a menu or a tree turn and flip with it.
- **Trim** keeps both copies where two lines run along each other.
- **Locks.** Replace does not change locked text. A shape that is locked against moving stays on its page.
- **Groups.** A shape set to Reposition only keeps its size when you resize its group.
- **Dropped shapes** show their date, size or number at once, for example the Title/Date card.
- **Check Diagram** no longer says that a pool overlaps its own lanes.
- **Metafile pictures** show more bitmaps, colored boxes and soft shading.
- **Formulas.** The name of a page in a formula follows when you rename the page. `RAD` works for very large numbers. Formulas stay with their shape when you change the shape (contributed by Djelli96, pull requests [130](https://github.com/intergrado/diacraft/pull/130), [136](https://github.com/intergrado/diacraft/pull/136) and [138](https://github.com/intergrado/diacraft/pull/138)).
- **Optional hyphens** show only where a line breaks at them (contributed by Djelli96, [pull request 128](https://github.com/intergrado/diacraft/pull/128)).
- **Help search** in Turkish and Azerbaijani finds the dotted I in both spellings (contributed by Djelli96, [pull request 132](https://github.com/intergrado/diacraft/pull/132)).
- **File names in the browser.** A file with a long name keeps its type (contributed by Djelli96, pull requests [123](https://github.com/intergrado/diacraft/pull/123), [124](https://github.com/intergrado/diacraft/pull/124), [127](https://github.com/intergrado/diacraft/pull/127) and [137](https://github.com/intergrado/diacraft/pull/137)).
- **Faults in the browser.** If the program stops, a card says so and offers Reload.
- **Speed.** Moving a shape on a page of 5,000 BPMN tasks takes less than half a second. Before, it took several seconds.

### For programs {#v0-3-1-for-programs}

- **A picture of a page.** The MCP tool `page_picture` gives an agent a page as an image ([issue 108](https://github.com/intergrado/diacraft/issues/108)). It needs no window.
- **Several drawings.** A request can name an open drawing by its number. `window.openDrawing` opens a tab. `file.new` and `file.open` still replace the drawing in front.
- **Export.** `file.export` writes the new picture types and the PDF with all their choices.
- **BPMN.** `bpmn.graph` tells what process a page holds. `simulation.run` runs it.
- **The command line** has three more commands: `simulate`, `document` and `stencil-sheet`. `export` writes the new picture types with their choices, and a PDF of all pages or of some.
- **Undo.** `edit.undo` and `edit.redo` take `steps`, and `edit.history` names the steps.
- **Templates.** `convert` recognizes an OpenDocument template when it writes a picture (contributed by Djelli96, [pull request 126](https://github.com/intergrado/diacraft/pull/126)).
- **Refusals.** `shape.set_text` does not change locked text.
- **Rule names.** Two rules of the Flowchart Rule Set have new names: `UngluedConnector` and `TerminatorInMiddle`.

### Known issues {#v0-3-1-known-issues}

- **BPMN in `.odg` files.** An `.odg` file holds about 1,900 BPMN tasks. Save a larger drawing as `.vsdx`.
- **Large drawings.** From about 58,000 plain shapes, a drawing can be saved as `.vsdx` but not as `.diacraft`. Some drawings of about 12,000 shapes or more cannot be saved as `.odg`.
- **Older drawings.** Shapes that are already in a drawing stay as they were. When you drop the same shape again, the new one is added beside it. Choose the theme again to color older cubes, containers and lanes.
- **Simulation** knows no shifts, holidays or priorities. It cannot run some shapes, such as tasks with several instances. The check names them.
- **BPMN files** hold only BPMN shapes. XPDL files open but cannot be saved.
- **Mermaid.** DiaCraft does not draw the boxes and highlights of a sequence diagram, or the notes and styles of a class diagram.
- **Editing masters and stencils.** The controls for it in the Shapes window are grayed. Use the command line or the MCP server. The window for it is planned for 0.3.2.
- **`.odg` files in LibreOffice.** Every page has the size of the first page. The words of a line run along the line. Some connectors take another route.
- **`.odg` files in other programs.** Words whose color or size comes from a formula can look plain. In rare cases DiaCraft cannot write the colors, lines and fonts of a theme. The save says so.
- **`.odg` saves.** DiaCraft refuses to save a copy of a form control. Save the drawing as `.diacraft`.
- **Dense garden beds as `.odg`.** Use a `.diacraft` file for more than about 500 plants of the most detailed crop.
- **.drawio files.** A right-angle connector with an automatic bend does not follow its shapes there. Most library shapes open as rectangles, and are saved as they were.
- **Words in .drawio files.** Where the picture and the words of a label overlap, the picture covers the words.
- **Older objects in files.** An object that you deleted in an earlier version can still be in the file. A program can remove it with `document.remove_unshown_objects`.
- **Copy and paste between versions.** Shapes do not paste between 0.3.1 and an earlier DiaCraft. Use a file.
- **Excalidraw scenes.** A scene holds one page. If your drawing has more pages, save it as a `.diacraft` file too.
- **Languages.** The names of stencils and shapes are in English. So are the dates on a timeline.
- **DiaCraft’s own looks.** Shape effects, bevels, 3-D rotations, the hand-drawn look, and the icon sets and text styles of data graphics may change.
- **The browser version** writes no Word document and opens no folder of pictures. A dictionary file that you add stays until you close the page. You need a network connection to open a stencil for the first time.
- **Not tried by hand.** We did not try to double-click a file in Windows Explorer or a Linux file manager while DiaCraft is open. We did not try to update an AppImage.
- **The package for Intel Macs.** On a Mac with Apple silicon, take the package for Apple silicon. The package for Intel runs there too, but macOS says that it will not open in macOS 28.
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

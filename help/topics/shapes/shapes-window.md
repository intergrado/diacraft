---
id: shapes-window
title: Use the Shapes window
summary: Choose stencils, select and place shapes, keep Quick Shapes, and minimize or float the Shapes window.
keywords: shapes, stencil, stencils, master, masters, quick shapes, drag, insert, float, dock, minimize, minimise, more shapes, categories, folders, search, more results, stop search, no matches, embellishments, ornament, divider, workflow, department, work flow, 3-D
site: no
---
The Shapes window at the left of the drawing area holds your stencils. It has the heading **Shapes**, a search box, **More Shapes**, a title for each open stencil, and the shapes of one stencil as tiles. A tile shows only its shape; rest the pointer on it to see its name.

## Choose a stencil {#stencils}

- Click a title to show its shapes. The title on view is bold in a rounded border.
- Drag a title up or down to reorder the stencils, or use **Order** on the title's right-click menu.
- In **More Shapes**, point to a category and choose a built-in stencil to open it. A check mark means the stencil is open: choose it again to close it. See [Find a stencil in More Shapes](#more).
- A link in a help topic can open a stencil for you: [Open Pipes and Valves - Valves 1](stencil:valves-1). Help stays on this topic.
- Right-click a title and choose **Close** to close its stencil. Shapes you placed stay on the drawing. When the last stencil closes, **Quick Shapes** can still appear in the title list.
- For a stencil file, choose [Open Stencil](cmd:shapes.openStencil) in **More Shapes**.
- **My Shapes**, the first row of **More Shapes**, lists the stencils you keep for yourself. See [My Shapes](topic:my-shapes).
- Drag the line under the titles down to see more titles.

## When a stencil does not load {#browser}

In the browser version, most stencils come from a file that DiaCraft fetches the first time you open the stencil. Basic Shapes and Basic Flowchart do not. Nothing is sent with the request.

- The title appears at once, with **Loading…** where the tiles will be. There is nothing to drag until the file has come. The crop and electrical clip art stencils load the same way.
- If the file cannot be had, the title stays and one sentence says why, for example that the server answered 404. Choose [Try Again](cmd:shapes.retryStencil) to ask once more, or **Close** to take the stencil away.
- A search result, a Change Shape or a menu action that needs the file waits for it, and the status bar says that the stencil is loading. It is done when the file has come.
- A shape you dragged onto the page is then selected, and asks for its data if it asks on a drop. If the stencil fails, the status bar gives the reason and nothing changes.
- In the first moments the page also fetches the list of every stencil's shapes. A search made before it has come shows what it found, with **Searching the other stencils…** under it, and adds the rest by itself. If the list cannot be had, the reason stands there with **Try Again**.
- Basic Shapes, Basic Flowchart and the drawing itself keep working with no network. A stencil already fetched in this tab stays loaded.
- A drawing you open needs no stencil file: its shapes are drawn at once. The page then fetches its stencils in the background, one at a time and after anything you ask for.
- A crop or clip art stencil that the drawing lists shows **Loading…** until its file has come.
- A template waits for its stencils before it makes the drawing. See [Start a drawing from a template](topic:start-from-template#browser).

The desktop programs read the same files from the install folder and never wait.

## Find a stencil in More Shapes {#more}

**More Shapes** lists the categories of stencils in alphabetical order, such as **General** and **Flowchart**.

1. Choose **More Shapes**. In the minimized window, choose its icon. While a search is on, only the icon is there.
2. Point at a category to see its stencils. A folder inside a category opens the same way.
3. Choose a stencil. It opens if it is not open, and its shapes show. Choose it again to close it.
4. Choose more stencils. The menu stays open until you click outside it or press [Esc](key:Escape).

A check mark is on each open stencil. A dot is on each category and folder that holds an open stencil, however deep. A screen reader says both: a stencil's row is a check box, and a folder that holds an open stencil has open stencils in its name.

- While the menu stays open, its rows stay where they are. The next time it opens, the open stencils come first.
- A list with more rows than the window holds has an arrow at its edge: see [Long menus](topic:the-ribbon#long-menus).
- A stencil can be in more than one folder. **Arrow Shapes** is under **Flowchart** and under **Business**, **Business Process**, and both show the same stencil.
- Only categories and folders that hold a stencil are listed. A stencil file you opened is in the title list. It is in **More Shapes** only when it is a file of **My Shapes**.

With the keys, [F6](key:F6) goes into the Shapes window and [Tab](key:Tab) moves to **More Shapes**. [Enter](key:Enter) opens the menu, and the row you are on has a ring.

- [Down](key:Down) and [Up](key:Up) move between its rows. [Right](key:Right) opens a category or a folder, and [Left](key:Left) goes back.
- [Enter](key:Enter) or [Space](key:Space) opens or closes the stencil you are on and keeps the menu open. [Esc](key:Escape) closes the menu.

## See what a stencil holds {#catalogue}

[All stencils and their shapes](topic:stencils-all) names every built-in stencil, in the order of **More Shapes**. Choose a name to see the picture and the name of each shape in that stencil. **Open this stencil** then opens it in the Shapes window, and Help stays on the topic.

## Select and place shapes {#place}

A click selects a shape and places nothing. Hold Ctrl (Command on a Mac) and click to add or remove a shape; hold Shift and click to add one.

To put shapes on the page:

1. Drag a tile onto the page, and let it go where the shape should be. The tile you drag becomes the only one selected, even when you let it go elsewhere or press [Esc](key:Escape).
2. Or select up to 256 tiles and press [Ctrl+Enter](key:Cmd+Enter). The shapes go to the middle of the view in one undo step.

The first shape on an empty page goes to the middle of the page when you let it go near there: see [Snap, glue and other visual aids](topic:visual-aids#boxes).

To make a master by dragging a shape into a stencil, see [Drag shapes into a stencil](topic:edit-stencils#drag).

If a shape asks for data, enter its values and choose **OK**, or choose **Cancel** to keep its values as placed. When several shapes ask, their questions appear in selection order.

From the keyboard, [F6](key:F6) goes into the window, and pressed again it goes on to the task panes.

- [Tab](key:Tab) moves from the arrow at the top to the search box, **More Shapes**, the titles and the tiles. In search results, it goes from the box down the results: each **Open Stencil**, the tiles and each **More results...**. In the minimized window, it goes on from the tiles to each heading's button.
- Under a stencil that did not load, [Tab](key:Tab) goes to **Try Again** and then to **Close**.
- In the tiles, the arrow keys, [Home](key:Home), [End](key:End), [Page Up](key:PageUp) and [Page Down](key:PageDown) move between shapes.
- [Shift+Enter](key:Shift+Enter) selects or deselects the shape you are on, [Ctrl+A](key:Cmd+A) selects all, and [Esc](key:Escape) cancels. [Shift+F10](key:Shift+F10) opens a menu.

## Copy a shape from a stencil {#copy}

1. Click a tile, or select several tiles.
2. Choose [Copy](cmd:shapes.copy) on a tile's right-click menu, or press [Ctrl+C](key:Cmd+C).
3. Click the drawing where the shapes should go, and paste with [Ctrl+V](key:Cmd+V).

The paste puts on the page the shapes a drag of those tiles would make. The copy does not change the drawing. **Copy** on one of the selected tiles copies them all; on another tile it copies that one alone. A shape that runs a report places nothing on an empty page, so it cannot be copied.

## Help on a shape of a stencil {#help}

Right-click a tile and choose **Help**. The Help pane opens on this topic. When the shape names a help file of its own, the pane says which, and DiaCraft does not open it. The name stays in the drawing and in every file you save.

## Change the masters of a stencil {#masters}

On a stencil open for editing, and on the Document Stencil, you can change the masters from the window. Right-click a tile, or the empty part of the tiles.

- [Cut](cmd:master.cut), [Paste](cmd:master.paste) and [New Master...](cmd:master.new) are in the menu. **Paste** adds what you copied at the end and selects it.
- [Delete Master](cmd:master.delete) takes a master away. Where shapes of the drawing use it, DiaCraft asks first, and **OK** leaves them as plain shapes.
- [Rename Master](cmd:master.rename) opens a box over the tile. [Enter](key:Enter) keeps the name and [Esc](key:Escape) drops it. A name that is taken gets a number.
- **Edit Master** holds [Edit Master Shape](cmd:master.edit) and [Master Properties...](cmd:window.masterProperties). [Edit Icon Image...](cmd:window.iconEditor) opens the editor of the master's icon: see [Icons](topic:edit-masters#icons).
- With the keys in the tiles: [Delete](key:Delete) or [Backspace](key:Backspace) deletes the selected masters, [Ctrl+X](key:Cmd+X) cuts them, [Ctrl+V](key:Cmd+V) pastes and [F2](key:F2) renames the one you are on.
- [Ctrl+Z](key:Cmd+Z) and [Ctrl+Y](key:Cmd+Y) do nothing while the tiles of such a stencil have the keyboard. Click the drawing first, then undo.

On every other stencil these rows are grayed, and say why. DiaCraft's own stencils cannot be changed. A file is read only until you choose **Edit Stencil** on its title.

## Quick Shapes {#quick}

The shapes above the thin line in a stencil are its Quick Shapes. The **Quick Shapes** title gathers those of every open stencil.

- Right-click a tile and choose [Add to Quick Shapes](cmd:stencil.add_quick) or [Remove from Quick Shapes](cmd:stencil.remove_quick), or drag the tile across the line.
- A built-in stencil starts with its own Quick Shapes. A stencil file starts with none, and shows **Drop Quick Shapes here**.
- [Reset Stencil](cmd:stencil.reset) on the title's menu gives the stencil its first Quick Shapes again.

Your choice is kept in the drawing, not in the stencil file. A stencil file is known by its name and its folder.

## The Document Stencil {#document-stencil}

The drawing keeps the masters of the shapes it holds. To list them after Quick Shapes, choose **Show Document Stencil** in **More Shapes** or on the **Masters** folder of [Drawing Explorer](topic:drawing-explorer). On the Developer tab, **Document Stencil** is the same switch. Drag a master to the page to make another shape of it.

## Basic Shapes and the General stencils {#general}

**Basic Shapes** holds 58 figures, among them the 5-Point Star, the 6-Point Star, the Cross and the Up Ribbon. **Decorative Shapes** holds faces, ribbons, scrolls, waves, stars and other decorations.

**Blocks**, **Blocks Raised**, **Blocks With Perspective**, **Graph and Math Shapes** and **Venn Diagram Shapes** are under **General** in **More Shapes**. A new drawing keeps those five closed. On a page measured in millimeters, a shape that has a metric size drops at that size.

- Each region of a Venn set diagram is a shape of its own. Click it a second time to select it, and type its text.
- A shape in **Blocks With Perspective** has the Shape Data field **Depth**. Its sides run toward one point, and the depth sets how far they go.
- Some shapes keep a corner size, a bar width or that point in the ShapeSheet. Drag the shape's yellow handle where it shows one, or change the cell. See [Reshape a shape with its control handles](topic:control-handles).
- Some right-click items of these shapes are grayed and do nothing.

## Embellishments {#embellishments}

**Embellishments**, under General in **More Shapes**, holds 41 ornaments, including dividers, corner marks and small figures. A new drawing keeps it closed. Its default Quick Shapes are Copper Wake and Tide Spandrel.

1. Choose **More Shapes**, then **General**, then **Embellishments**. Or type `divider`, `ornament` or a name, such as Quill Comma or Harbor Spool, in the search box and press [Enter](key:Enter).
2. Drag an ornament onto the page.
3. Drag its handles to make it wider or taller. Its lines keep their thickness.

An ornament keeps its own colors. Change them as you change the fill and line of any shape. Some ornaments, such as Folio Seal, are groups: the color of the group changes all its parts, and a second click picks one part.

Nine designs drop as page-sized frames with space in the center for the drawing. Dune Keystone, Vellum Turn, Frost Panes and Ink Comb have a Thickness row in the ShapeSheet. Its X cell changes the depth of the border.

Paper Burr and Nacre Clasp drop at an angle. A DiaCraft drawing or a VSDX file keeps these groups at that angle. To save them in ODG, turn each group upright first.

## Workflow stencils {#workflow}

**Flowchart** in **More Shapes** also holds twelve stencils for workflows, closed in a new drawing:

- **Department**, **Work Flow Objects** and **Work Flow Steps** hold pictures of departments, things and steps. Each also has a **3-D** stencil of its own.
- **Workflow Actions**, **Workflow Conditions** and **Workflow Stages and Steps** hold the boxes of an automated workflow. The first two also come as **(Classic)** stencils.
- **Workflow Terminators (Classic)** holds a start and an end.

To use them:

1. Choose **More Shapes**, then **Flowchart**, then a stencil. Or type a shape's name in the search box and press [Enter](key:Enter).
2. Drag a shape onto the page.
3. Type to name it. A picture shows its name below itself, and the name stays level when you turn the shape. A box shows its name inside.
4. To move a picture's name, choose **Home**, **Tools**, [Text Block](ctl:TextBlockTool), then drag the name.

A stage, a step and a loop are containers: drop shapes inside them. A 3-D picture has no connection points; its stencil holds a connector.

## Search {#search}

Type in the box to narrow the stencil on view by name. Press [Enter](key:Enter), or choose **Start search** (the magnifier), to search every stencil.

- Stencils you have not opened are searched too, the crop stencils and **Residential Electrical Clipart** among them. `flower` finds the shapes of the **Flowers** stencil.
- Dragging a shape from the results does not open its stencil.

A shape is found by its own name and by its search words, which are other names for it. The shapes that come with DiaCraft also carry words for what their stencil is about. So `plumbing` finds the shapes of the **Plumbing** stencil, and `valve` finds the valves of every valve stencil.

The search matches whole words, and every word you type must be found. When nothing matches, a word of five letters or more may have one small mistake. The name of a stencil is not searched: a stencil file you opened is found only by its shapes' own names and search words.

While a search is on, its results take the place of **More Shapes**, the stencil titles and their tiles. They stand under a heading for each stencil: first the open stencils, then the others, each in alphabetical order. A heading shows its first four shapes, also in alphabetical order.

- Choose **Open Stencil** at the end of a heading, or on its right-click menu, to open the whole stencil. It joins your stencil titles and the search stays, so you can open another. A heading of a stencil that is open has no button. In a narrow window the button shows only its icon.
- Choose **More results...** under a heading to see all of its shapes.
- From the keyboard, [Tab](key:Tab) reaches **Open Stencil** and **More results...**, and [Enter](key:Enter) or [Space](key:Space) chooses it. [Shift+F10](key:Shift+F10) on **Open Stencil** opens the heading's menu.
- Drag a shape onto the page, as from any stencil.
- If nothing is found, the window says **No matches**. Try fewer words.
- A search lists at most 500 shapes. If more match, the places go first to shapes found by their own name or search words. The window says how many stencils with matches are not listed, and names up to three of them. Add a word to narrow the search.

While a search is on, a cross takes the magnifier's place: **Stop search**. It takes the results away, empties the box, and brings back **More Shapes**, the stencil titles and the stencil you had before. Emptying the box ends the search too. So does opening another stencil from the **More Shapes** icon of the minimized window.

Dragging a tile onto the page, or a shape on the page, gives the keyboard to the drawing. The search box keeps its words and results, and [Ctrl+Z](key:Cmd+Z) or [Delete](key:Delete) acts on the drawing with no click.

## Minimize, resize and float {#window}

- The arrow at the top minimizes the window to a strip of shapes you can still drag. The arrow at the top of the strip brings it back at the same width.
- During a search, the strip lists the results: a small button for each heading, then its shapes. Choose the button to open the window at that heading.
- Drag the edge of the window that lies at the drawing to make it larger or smaller.
- Drag the heading **Shapes** to an edge of the drawing area to dock the window at the left, the right, the top or the bottom. Let go anywhere else, or choose **Float Window** on a title's menu, to float it.
- Move a floating window by its heading and size it by its edges. Double-click its heading to dock it again.
- Right-click the heading for the window's menu, with the four sides and **AutoHide**. With the Shapes window or its strip focused, [Alt+Space](key:Alt+Space) opens it too. The task panes dock, hide and float the same way: see [Open and arrange the task panes](topic:task-panes#dock).
- Turn tile tips off in File, Options, Advanced, with **Show Shapes window ScreenTips**.

## Stencil editing in the window {#not-yet}

These rows are grayed and do nothing:

- **Paste Shortcut** on a tile's menu;
- **Properties...** on a title's menu;
- **Show Document Stencil** in **More Shapes**.

To make, edit and save a stencil here, see [Stencils in the Shapes window](topic:edit-stencils#window).

The stencil and master commands run from the command line and from agents: see [The Document Stencil and master names](topic:edit-stencils) and [My Shapes](topic:my-shapes).

---
id: copy-and-paste
title: Copy and paste shapes
summary: Copy, cut and paste shapes within a drawing, between drawings and windows, choose one format with Paste Special, paste a link, and copy a page as a picture.
keywords: copy, cut, paste, clipboard, duplicate, paste special, paste as hyperlink, hyperlink, link to a file, format, another drawing, another window, browser, diagram text, drawio, excalidraw, mermaid, flowchart text, XML, ctrl+c, ctrl+x, ctrl+v, copy page as picture, page tab, masters, layers
site: no
---
Copy or cut the shapes you select, and paste them where you want them: in the same drawing, in another drawing or in another DiaCraft window. A diagram or a scene copied in another editor as text pastes as shapes too.

## Copy and paste {#copy}

1. Select the shapes.
2. Choose [Copy](ctl:Copy) or [Cut](ctl:Cut).
3. Choose [Paste](ctl:PasteMenu).

With nothing selected, [Copy](ctl:Copy) copies every shape of the page you see. Cut needs a selection, and takes the connectors of the shapes off too, as Delete does.

You can copy one part of a shape from a stencil too, such as the picture box of an organization chart position: click the shape, then click the part.

What you paste is one shape of its own, with the size, the look and the protection the part had. [Cut](ctl:Cut) takes the part out as Delete does. When protection keeps the part, Cut only copies it.

Other programs then get a picture of those shapes and of the background page's, on white, not the whole sheet of paper. For the whole page, use [Copy Page as Picture](topic:copy-and-paste#page-picture).

While you edit a shape's text, the two buttons take the words you select instead: see [The text of a label](topic:paste-from-other-programs#label-text).

[Undo](cmd:edit.undo) after a cut or a delete gives the shapes back and selects them again, as [Undo selects after every step](topic:the-window#quick-access-toolbar). If you went to another page, DiaCraft shows the page of those shapes again.

A right click on a blank part of the page has Cut, Copy, Paste and **Paste Special...** too, after a **Grid** menu for the grid. See [Use the drawing grid and the rulers](topic:use-the-grid).

## Where a paste goes {#place}

- In the drawing the shapes came from, a paste of copied shapes puts them a step right and down. Each further paste goes a step right and down of the copies before. The step is 3 % of the longer side of the page.
- After Cut, the first paste on the same page puts the shapes back where they were. The next paste goes a step on.
- On another page of the drawing, a paste puts the shapes at the same place as on their own page. The next paste there goes a step on. Go back to the first page, and the steps begin again.
- Shapes from another drawing go the same way, to the place they had on their page.
- If none of that place shows, the shapes come to the middle of what you see.
- Select the original again before you paste, and the copy goes a step from the original, not two.
- Paste on the right-click menu puts the copies where you click.
- Click an empty part of the page, with nothing selected, and paste: the middle of the copies goes where you clicked. Selecting something, going to another page or the paste itself forgets the click.
- On another page of the drawing, shapes keep their pictures and their layers. A layer is found by its name and made if the page has none. A locked layer takes no new shape, and a hidden layer hides the shape put on it: DiaCraft says so.
- An object of another program goes along to another page with its document, and a linked one keeps its address. When DiaCraft does not know what a shape holds, it leaves the shape out, pastes the others and says so in the status bar.
- A shape that you drag onto a page's tab joins the container or lane it lands in, as a pasted shape does. A shape locked against moving does not move to another page: hold Ctrl (Command on a Mac) when you let go to copy it.
- A shape that has a data graphic keeps it when you cut, copy or move it, also from inside a group.

[Duplicate](ctl:PasteDuplicate), in the Paste menu, copies what is selected without the clipboard, a step right and down. It works while you type a shape's text too: DiaCraft keeps what you typed, closes the text and copies the shape. One [Undo](cmd:edit.undo) takes the copy away and opens the text again, so you can go on typing.

### On a page of another scale {#scale}

Shapes that you paste, or drag onto another page's tab, keep their size in the drawing when both pages have a drawing scale. When one page has no scale, they do so if the other's scale is from 8 : 1 to 1 : 8. Otherwise they keep their size and arrangement on paper.

For example, a rectangle of 2 by 1 inches from a page with no scale becomes 8 by 4 feet at 1/4" = 1' 0". See [Set a page's drawing scale](topic:drawing-scales#bring).

## Another drawing or window {#between}

In the desktop app, Copy and Cut put the shapes on the system clipboard. Paste in another drawing or DiaCraft window makes the same shapes, where they were on their first page.

- Glue between the copied shapes stays. An end glued to a shape you did not copy becomes a plain point.
- An object of another program comes with its whole document, not only the picture you see, and the status bar says so. A linked one comes with its address. When the documents pass 64 MiB, the other drawing gets their pictures, and the status bar says so. A control, and an object of an OpenDocument drawing, come as pictures.
- The masters, styles, colors, fonts and pictures the shapes use come with them. A master the drawing has already is used as it is.
- A shape joins the layer of the same name, which is made when the page has none. A locked layer takes no new shape.
- A formula that read a shape you did not copy holds its last value.
- Themes are not copied: a themed color follows the theme of the page you paste on.
- Steps of a process keep their [simulation values](topic:process-simulation#values). In another drawing they go to the scenario with the same name.
- They also keep the settings that another program had on them in a BPMN file. The copy that a web page can read holds none, since a setting may hold a password.

Cut takes the shapes off the page only once the system clipboard has them. If it does not take them, takes only their text, or has not answered within three seconds, the shapes stay and DiaCraft says why.

## In the browser {#web}

In the browser version, Copy and Cut put the shapes and their picture on the browser's clipboard. Paste takes the first of these that it finds: DiaCraft shapes, a picture, text.

A copy of shapes carries no plain text: the labels travel in DiaCraft's own form, and in the HTML as the description of its picture. A text box's Copy carries its text, with the formatting of the selected words as HTML.

- [Paste](key:Cmd+V) from the keyboard pastes without the browser asking. Shapes copied in another tab or in the desktop app are read from the browser's clipboard, and the browser may ask you first.
- [Paste](ctl:PasteMenu) on the ribbon or a menu always reads the browser's clipboard, and the browser may ask you first. If it refuses, DiaCraft says so, and the keyboard's Paste still works.
- Some browsers carry DiaCraft shapes only within the tab that copied them. Another tab then gets their picture.
- A page opened over plain HTTP, or a browser without the newer clipboard, gets the picture as HTML only. There the shapes paste only in the tab they came from.

## Where shapes stay {#limits}

- A desktop whose system clipboard DiaCraft cannot reach pastes shapes only into the drawing they came from.
- A selection larger than 64 MiB stays in the window that copied it. DiaCraft says so, and another window is told when it tries to paste it.
- A copy or a paste asked for over the control channel stays with the window's own copy, and puts no shapes on the system clipboard. The shapes still paste inside DiaCraft.
- Such a copy asks for the labels' text on the system clipboard. On a Wayland desktop without data-control, and with no recent key or click, that cannot set the system selection. Another program's text then stays there.

## Paste Special {#paste-special}

A program often puts a copy on the clipboard in several formats at once: a drawing as SVG and as PNG, a web page as HTML and as plain text. [Paste](ctl:PasteMenu) chooses one for you, as [Copy and paste with other programs](topic:paste-from-other-programs#from-other) says. Paste Special lists every format DiaCraft reads, and lets you choose one.

1. Copy something in another program, or in DiaCraft.
2. Choose [Paste Special...](ctl:PasteSpecialDialog) in the Paste menu. You can also right-click an empty part of the page, or a picture, and choose **Paste Special...**.
3. In the **As** list, choose a format. The **Result** line says what you get: shapes you can edit, a picture or a text box.
4. Choose **OK**.

The list shows the formats in the order Paste tries them, and selects the first: the one Paste would take. A format is listed once, however many names the clipboard gives it. The names are DiaCraft Shapes, SVG, Enhanced Metafile, Windows Metafile, PNG, Bitmap, BMP, TIFF, JPEG, GIF, HTML, Rich Text, Excalidraw Scene, Unformatted Unicode Text and Files.

A scene copied in Excalidraw is listed as **Excalidraw Scene**, which pastes its shapes, before **Unformatted Unicode Text**, which pastes its words.

What you paste goes where Paste would put it. It is one step of Undo, and it is selected afterwards. **Cancel**, or [Esc](key:Escape), changes nothing.

- If the format you chose is broken or too large, DiaCraft says why and pastes nothing. It never pastes another format in its place.
- If the clipboard changed after the dialog listed it, nothing is pasted. The dialog says so and lists what the clipboard holds now.
- If the clipboard holds nothing DiaCraft reads, the list is empty and **OK** stays unavailable.
- **Paste link** and **Display as icon** are always unavailable: DiaCraft does not link to another program's data or embed it as an object.

## Paste as Hyperlink {#paste-hyperlink}

[Paste as Hyperlink](ctl:PasteAsHyperlink), in the Paste menu, adds a link to what you copied. It makes no shape.

1. Copy one of these:
  - **A file:** in the file manager of your computer, copy the file. If you copy several, the link goes to the first.
  - **An address:** copy a web address (`http` or `https`), an FTP address, a mail address (`mailto:`) or a file address (`file:`). Copy one address and nothing else: two words or a line of text make no link.
  - **Shapes of a saved drawing:** the link goes to that drawing's file. The shapes are not pasted.
2. Select the shapes that need the link, or click an empty part of the page so that nothing is selected.
3. Choose **Paste as Hyperlink**.

Each selected shape gets the link, after the links it has. With nothing selected, the page gets it, and the status bar says so. See [Links of a page](topic:add-hyperlinks#page).

The link to a file or a drawing is its full path, and DiaCraft opens no file, not even when you click the link. To open the file, look for it in the file manager, or copy the address from the [Hyperlinks dialog](topic:add-hyperlinks#one).

- A shape on a locked layer gets no link. The status bar names it.
- Shapes copied from a drawing that was never saved name no file: DiaCraft says so and pastes nothing. Save the drawing, then copy the shapes again. The drawing's path goes only into DiaCraft's own form of the copy, never into its text, its pictures or its HTML.
- A file whose path is longer than 4,096 characters, or holds a line break or an invisible character, makes no link.

Each paste is one step of Undo. While the Paste menu is open, the command is unavailable when the clipboard holds no file, no text and no DiaCraft shapes.

Paste Special and Paste as Hyperlink work in the desktop app. In the browser version they are unavailable, since a web page cannot see which files you copied. Type the address in the [Hyperlinks dialog](topic:add-hyperlinks#one) instead.

A program's call over the control channel does not read the system clipboard. A program makes the same link with the `edit.paste_hyperlink` command.

## Diagram text {#diagram-text}

A diagram copied in draw.io pastes as shapes you can edit. DiaCraft reads the diagram's text in the encoded form such a copy writes, as plain XML, and in HTML that holds it.

- Each shape keeps its size, its label, its colors and its link. Groups stay groups, and connectors stay glued to the shapes they join.
- A copy made in the editor's desktop app pastes as shapes too, on every system. DiaCraft reads the shapes from the HTML the app puts on the clipboard, up to 16 MiB.
- Only the first page of a diagram of several pages is pasted, and DiaCraft says how many pages it left out.
- In the browser version, a paste whose shapes need a stencil that is not loaded shows a card while it loads, with **Cancel**. The shapes are then pasted where you asked. If a stencil cannot be loaded, its shapes paste as rectangles.
- What DiaCraft draws in another way is said in the same words as when such a diagram is opened as a file.
- Text that only looks like a diagram is pasted as text. A broken diagram, or one over 16 MiB or 50,000 shapes, is refused, and nothing is pasted.

The text of a Mermaid flowchart pastes as shapes too: see [Paste a flowchart](topic:open-graph-files#paste).

[Copy as draw.io Diagram](ctl:CanvasCopyDrawio), on the right-click menu of the shapes, puts the shapes you selected on the clipboard as diagram text. With none selected, it puts the page you see. Paste it in that editor. It holds:

- Rectangles, ellipses, diamonds, triangles, text boxes, groups and connectors, with their labels, colors, line widths, dashes, shadows, protection, connection points, links and glue. A locked aspect ratio is kept too.
- Pictures in PNG, JPEG, GIF, BMP, WebP and SVG. A text that is not in the middle of its shape keeps its place.
- The labels with their bold, italic, size, color, alignment and bullets, the shape data, the tooltip, and fields of data, page and file names as the editor's own placeholders.
- Only a shape's first link, and only a web or mail address. DiaCraft says how many links it left out.
- Any other outline as a shape drawn from its own path.
- A picture of another kind, or an outline too large to write, as a rectangle. A connector whose route is too long to write is made straight or shorter. DiaCraft says how many of each.

The clipboard then holds the diagram text, and Paste in DiaCraft makes the same shapes from it.

## Copy a page as a picture {#page-picture}

Right-click a page's tab and choose [Copy Page as Picture](cmd:window.copyPagePicture). It puts a picture of the whole page on the clipboard, for a word processor, a slide or an image editor.

- It copies the page of the tab you right-clicked. A background page can be copied too, and a page with no shapes gives a white page.
- The picture is the whole page on white paper, with its backgrounds behind it. It has no guides and no grid. It shows what the page shows: shapes on a hidden layer are left out, and shapes that do not print are drawn.
- Only the picture goes on the clipboard: SVG and PNG, with EMF and a bitmap on Windows, and PDF and TIFF on macOS. A paste in DiaCraft makes one picture shape the size of the page.
- The picture is at 96 pixels to the inch. A page past 16,384 pixels a side gets no bitmap, and the status bar says so. Its SVG and EMF are still copied.
- The drawing does not change, and there is no step to undo. The status bar says that the page was copied as a picture, with its name.

A program that drives DiaCraft runs the command on an open window. To write a page's picture to a file, use [Export](cmd:file.export).

## Copy to Excalidraw {#excalidraw}

[Copy as Excalidraw](ctl:CanvasCopyExcalidraw), on the right-click menu of the shapes, puts the selected shapes on the clipboard as an Excalidraw scene. [Copy Page as Excalidraw](ctl:CanvasCopyPageExcalidraw), on the right-click menu of empty paper, puts the whole page there. Paste in Excalidraw. See [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes) for what a scene keeps.

A scene copied in Excalidraw pastes in DiaCraft as shapes you can edit. Its notes say what was changed. A broken scene, or one over 64 MiB or 50,000 elements, is refused, and nothing is pasted.

## Copy to Mermaid {#mermaid}

[Copy as Mermaid](ctl:CanvasCopyMermaid), on the right-click menu of the shapes, puts the selected shapes on the clipboard as the text of a Mermaid flowchart. The connectors between them come too. [Copy Page as Mermaid](ctl:CanvasCopyPageMermaid), on the right-click menu of empty paper, puts the whole page there. Paste the text into a wiki or a note that draws Mermaid.

A message says what was left out or changed. A selection or a page with no shape that a flowchart can show is refused, and nothing is copied. See [Mermaid flowchart](topic:export-a-drawing#mermaid) for what the text keeps.

To copy shapes and text into other programs, and for what Paste reads from them, see [Copy and paste with other programs](topic:paste-from-other-programs).

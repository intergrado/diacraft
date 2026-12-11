---
id: copy-and-paste
title: Copy and paste shapes
summary: Copy shapes between drawings and windows with their styles and layers, and exchange drawings, pictures and text with other programs.
keywords: copy, cut, paste, clipboard, duplicate, shapes, another drawing, another window, labels, picture, image, PNG, SVG, EMF, metafile, PDF, text, HTML, files, screenshot, diagram, drawio, XML, browser, web app, tab
site: no
---
Copy or cut the shapes you select, and paste them where you want them: in the same drawing, in another drawing, or in another DiaCraft window.

## Copy and paste {#copy}

1. Select the shapes.
2. Choose [Copy](ctl:Copy) or [Cut](ctl:Cut).
3. Choose [Paste](ctl:PasteMenu).

With nothing selected, [Copy](ctl:Copy) copies every shape of the page you see. Cut needs a selection.

In the drawing the shapes came from, a paste puts the copies a step right and down, and each further paste a step right and down of the copies before. The step is 3 % of the page's width, at any drawing scale: 8.9 mm on an A4 landscape page. Paste on the right-click menu puts them where you click. Select the original again before you paste, and the copy goes a step from the original, not two. [Paste Duplicate](ctl:PasteDuplicate) copies what is selected without the clipboard, a step right and down.

To put a copy at a particular spot, click an empty part of the page and paste: with nothing selected, [Paste](key:Cmd+V) or Paste on the ribbon puts the middle of the copies where you clicked. Selecting something, or going to another page, forgets the click, and so does the paste that used it: the next paste goes a step right and down of the copy at the click.

A shape pasted just under a UML class, interface or enumeration, rather than inside it, does not join the list; one you drag or duplicate there does. A duplicate of a member or separator of the list goes into the list right after the one you duplicated.

A right click on a blank part of the page opens the page's short menu: Cut, Copy, **Paste**, **Paste Special...**, **Hyperlink...** and **Add Comment**. Copy takes the page's shapes when nothing is selected, and Hyperlink... needs one shape. Paste Special... lists the forms on the clipboard that DiaCraft reads ([Paste Special](topic:paste-special)).

## Another drawing or window {#between}

In the desktop app, Copy and Cut put the shapes on the system clipboard. Paste in another drawing or another DiaCraft window makes the same shapes, which you can edit, where they were on their first page:

- Glue between the copied shapes stays. An end glued to a shape you did not copy becomes a plain point.
- The masters, styles, colours, fonts and pictures the shapes use come with them. A master the drawing has already is used as it is.
- A shape joins the layer of the same name, which is made when the page has none. A locked layer takes no new shape.
- A formula that read a shape you did not copy holds its last value.

Themes are not copied: a themed colour follows the theme of the page you paste on.

In the desktop app, Cut takes the shapes off the page only once the system clipboard has them. If it does not take them, takes only their text, or has not answered within three seconds, the shapes stay on the page and DiaCraft says why.

## Other programs {#other}

In the desktop app, other programs get a picture of what you copied. The shapes' labels travel in the picture's HTML and in DiaCraft's own copy, not as plain text: a program that asks for text gets none from a copy of shapes, so it takes the picture. Shapes with no label have none in the HTML either. Copying from a text box you are editing puts its text on the system clipboard as plain text, as a text field's copy does everywhere.

- The picture holds only the shapes you copied, on a clear background, even when other shapes lie between or over them. A copy with nothing selected gives a picture of the whole page.
- The picture is of the shapes as they were when you copied them, whatever you change afterwards.
- It is offered as SVG, as PNG and as HTML; on Windows also as an EMF vector picture, just after the SVG, and as a bitmap, and on macOS also as PDF and TIFF. The program you paste into takes the form it knows best.
- The EMF picture holds two sets of drawing instructions, EMF+ and plain EMF, and a program draws the set it knows. In a program that reads EMF+, each line keeps its exact width, ends, corners and dashes, and a see-through fill stays see-through. Labels are text in both sets. In a program that reads only plain EMF, a see-through fill is drawn in solid pieces, each in its colour mixed with what lies under it, and a label that shows under it is drawn again over it, tinted (a label that opaque shapes hide stays hidden), so the picture is not see-through where it is pasted. There, too, a line with round ends and corners and no dashes stays a line, and any other line, a dashed one included, is the filled shape of the area it covers: when such a program breaks the picture into shapes, that line becomes a filled shape whose width, ends and dashes no longer change as a line's.
- A very large picture is left out in some forms, and DiaCraft names the forms it left out and why. When the EMF is left out, the status bar says "The EMF picture was left out:" and the reason. The shapes are still copied.

Paste takes what the system clipboard holds: shapes you copied before are not pasted in place of what you copied last in another program. If the system clipboard does not take a copy, or does not answer, or changes while DiaCraft reads it, DiaCraft says so.

## Paste from other programs {#from-other}

In the desktop app, Paste also puts on the page what you copied in another program. DiaCraft takes the first of these that the clipboard holds:

1. DiaCraft shapes.
2. An SVG drawing, as shapes you can edit, at its size. One that uses something DiaCraft cannot make into shapes, such as a picture, a filter or a mask, is passed over, and the next form on the clipboard is pasted, such as the picture beside it.
3. A vector picture: EMF or WMF, as a picture shape at its size. On Windows this includes the EMF picture that other programs put on the clipboard, which is pasted in place of the PNG beside it.
4. A bitmap: PNG, a Windows bitmap, BMP, TIFF or JPEG, as a picture shape at its size at 96 pixels to the inch, kept within the page.
5. HTML: the picture inside it, else a diagram its text holds (see [Diagram text](#diagram-text)), else its text in a text box. DiaCraft does not fetch a picture from the web or from a file the HTML names.
6. Rich text or plain text: a diagram the text holds, as shapes, else a text box with the text, without its formatting.
7. Files copied in a file manager: each picture among them, an SVG file as a picture too (SVG that a program offers pastes as shapes, as in 2). A paste does not open a drawing; when the files hold no picture, DiaCraft asks whether to open the first drawing. A file manager on macOS or Linux may put the names of the files there as text too, and then Paste makes a text box of them.

What you paste with the right-click menu goes where you click, as does a paste after a click on an empty part of the page; otherwise it goes to the middle of the page, a step further for each paste of the same thing. Each paste is one step of Undo.

DiaCraft refuses a format that is broken or too large, says why and pastes nothing, even if the clipboard holds the same thing in another form. The one exception is the EMF picture that Windows programs offer: when DiaCraft cannot read it, or it is too large, the next form on the clipboard is pasted instead, such as the PNG beside it. When no form on the clipboard can be pasted, DiaCraft says why for the first one it tried. A picture may be at most 64 MiB and 64 megapixels, a bitmap at most 40 megapixels, and text at most 100,000 characters. A list may name at most 64 files on this computer; network addresses are not read.

On Windows, an older Windows metafile that a program offers alone, without an EMF picture, is not read, and files copied in the file manager are read.

## Diagram text {#diagram-text}

A diagram copied in draw.io pastes as shapes you can edit. DiaCraft reads the diagram's text in the encoded form such a copy writes, as plain XML, and in HTML that holds it:

- Each shape keeps its size, its label, its colours and its link. Groups stay groups, and connectors stay glued to the shapes they join.
- A copy made in the editor's desktop app pastes as shapes too, on Windows as on the other systems: the app puts the diagram on the clipboard as HTML and as text, and DiaCraft reads its shapes from the HTML, up to 16 MiB.
- Only the first page of a diagram of several pages is pasted, and DiaCraft says how many pages it left out.
- What DiaCraft draws in another way is said in the same words as when such a diagram is opened as a file.
- Text that only looks like a diagram is pasted as text. A diagram that is broken, or larger than 16 MiB or 50,000 shapes, is refused, and nothing is pasted.

[Copy as draw.io Diagram](ctl:CanvasCopyDrawio), on the right-click menu of the shapes, puts the shapes you selected, or the page you see when none is selected, on the clipboard as diagram text. Paste it in that editor. It holds:

- Rectangles, ellipses, diamonds, triangles, text boxes, pictures (PNG, JPEG, GIF, BMP, WebP and SVG), groups and connectors, with their labels, colours, line widths, dashes, shadows, protection (a locked aspect ratio too), connection points, links and glue. A text that is not in the middle of its shape keeps its place.
- The labels with their formats (bold, italic, size, colour, alignment and bullets), the shape data, the tooltip, and fields of data, page and file names as the other editor's own placeholders. Only a shape's first link is copied, and only when it is a web or email address. DiaCraft says how many links it left out.
- Any other outline as a shape drawn from its own path.
- A picture of another kind, and an outline too large to write, as a rectangle. DiaCraft says how many.
- A connector with a route too long to write as a straight or shortened one. DiaCraft says how many.

Your shapes copy in DiaCraft is not changed, but the clipboard now holds the diagram text: Paste in DiaCraft makes the same shapes from it.

To paste another of the forms the clipboard holds, such as the picture instead of the shapes, use [Paste Special](topic:paste-special). To make a link to a copied address, or to the saved drawing you copied shapes from, use [Paste as Hyperlink](topic:paste-as-hyperlink).

## In the browser {#web}

In the web app, Copy and Cut put the shapes and their picture on the browser's clipboard, and Paste takes the first of DiaCraft shapes, a picture and text, in the order above. A copy of shapes carries no plain text: the labels travel in the HTML and in DiaCraft's own format, and a text box's Copy carries its text.

- [Paste](key:Cmd+V) from the keyboard pastes what the clipboard holds without the browser asking. Shapes copied in another tab or in the desktop app are read from the browser's clipboard, and the browser may ask you first.
- [Paste](ctl:PasteMenu) on the ribbon or a menu always reads the browser's clipboard, and the browser may ask you first. If it refuses, DiaCraft says so, and the keyboard's Paste still works.
- Some browsers carry DiaCraft shapes only within the tab that copied them: another tab then gets their picture.
- A page opened over plain HTTP, and a browser without the newer clipboard, get the picture and the labels as HTML only; there the shapes paste in the tab they came from.

## Copy a page as an editable scene {#excalidraw-page}

Right-click empty paper and choose **Copy Page as Excalidraw**. Paste into Excalidraw to edit the copied elements. This copies the entire page, not just a selection. It does not import scenes from the clipboard into DiaCraft. The original drawing stays unchanged.

## Where shapes stay {#limits}

- A desktop whose system clipboard DiaCraft cannot reach pastes shapes only into the drawing they came from.
- A selection with an embedded object, and one too large for the system clipboard (64 MiB), stay in the window that copied them. DiaCraft says so, and another window is told when it tries to paste them.
- A copy or paste asked for over the control channel stays with the window's own copy and does not put shapes on the system clipboard. The copy asks for the labels' text on the system clipboard; on a Wayland desktop without data-control, and with no recent key or click, that request cannot set the system selection, so another program's text stays there. The shapes still paste inside DiaCraft.

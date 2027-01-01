---
id: paste-from-other-programs
title: Copy and paste with other programs
summary: What Paste makes of what you copied elsewhere, what other programs get when you copy shapes, and how a label's words keep their formatting.
keywords: paste, copy, other programs, clipboard, picture, image, screenshot, SVG, EMF, WMF, PNG, JPEG, BMP, TIFF, GIF, PDF, HTML, rich text, RTF, text, formatting, excalidraw, scene, files, file manager, word processor, labels, limits
site: no
---
In the desktop app, Paste puts on the page what you copied in another program: a drawing, a picture, text or files. When you copy shapes, other programs get a picture of them. When you copy a label's words, a word processor gets their formatting.

## Paste from other programs {#from-other}

DiaCraft takes the first of these that the clipboard holds:

1. DiaCraft shapes.
2. An SVG drawing, as shapes you can edit, at its size. One that uses a picture, a filter, a mask or another thing DiaCraft cannot make into shapes is passed over, and the next format is pasted.
3. A vector picture, EMF or WMF, as a picture shape at its size. On Windows this is the EMF picture other programs offer, pasted in place of the PNG beside it.
4. A bitmap, PNG, a Windows bitmap, BMP, TIFF or JPEG, as a picture shape at 96 pixels to the inch, kept within the page. A GIF comes after them: it is kept as it is, and its first frame is drawn.
5. HTML: a diagram or a scene its text holds, else its text in a text box, with its formatting, else the picture inside it. DiaCraft fetches no picture the HTML names.
6. Rich text or plain text: a diagram or an Excalidraw scene the text holds, as shapes, else a text box with the text. Rich text keeps its formatting.
7. Files copied in a file manager: each picture among them, an SVG file as a picture too. A paste opens no drawing: when the files hold no picture, DiaCraft asks whether to open the first drawing.

With shapes selected, text goes into every one of them instead, in place of their words. Formatted words keep their look there too, with their bold and their color. A shape whose formatting is locked takes the words alone. A shape whose text is locked keeps it, and DiaCraft says which.

The menu of a shape writes into the shapes selected. The menu of empty paper makes a text box where you clicked. Paste Special does as Paste does, and its Unformatted Unicode Text gives the words alone.

Words that come with a picture of them, as from a word processor, are pasted as words. The cells of a spreadsheet stay a picture. A list arrives with its bullet or number and a tab, except a list copied in DiaCraft, which keeps its bullets.

A file manager on macOS or Linux may put the files' names there as text too, and then Paste makes a text box of them. For the diagram and scene texts, see [Diagram text](topic:copy-and-paste#diagram-text).

A paste from the right-click menu goes where you click, and so does a paste after a click on an empty part of the page. Otherwise it goes to the middle of the page, a step further for each paste of the same thing. Each paste is one step of Undo.

To paste another format, such as the picture instead of the shapes, use [Paste Special](topic:copy-and-paste#paste-special).

## Limits {#limits}

DiaCraft refuses a format that is broken or too large, says why and pastes nothing, even when the clipboard holds the same thing in another format.

The one exception is the EMF picture of Windows programs: when DiaCraft cannot read it, the next format is pasted instead. When no format can be pasted, DiaCraft says why for the first one it tried.

| What | At most |
|---|---|
| A picture | 64 MiB and 64 megapixels |
| A bitmap | 40 megapixels |
| Text | 100,000 characters |
| A scene | 64 MiB and 50,000 elements |
| A list of files | 64 files on this computer. Network addresses are not read. |

On Windows, an older Windows metafile that a program offers alone, without an EMF picture, is not read.

## Copy shapes to other programs {#other}

Other programs get a picture of the shapes you copied. A copy with nothing selected gives a picture of the shapes of the page you see and of its background page, on white: not the whole sheet of paper.

- The picture of a selection holds only the shapes you copied, on a clear background, even when other shapes lie between or over them. It shows them as they were when you copied them.
- Its bitmaps are as sharp as your screen: DiaCraft makes them at the screen's pixel density. The SVG, PDF and EMF pictures keep their true size.
- It is offered as SVG, PNG and HTML. Windows adds an EMF picture and a bitmap, and macOS adds PDF and TIFF. The program you paste into takes the format it knows best.
- The labels travel in DiaCraft's own copy, not as plain text. A program that asks for text gets none, so it takes the picture. In HTML, the labels are the description of the picture, which a screen reader reads.
- A very large picture is left out in some formats, and DiaCraft names them and says why. When the EMF is left out, the status bar says "The EMF picture was left out:" and the reason.

[Copy Page as Picture](cmd:window.copyPagePicture) puts the picture of a whole page there, with no shapes and no labels: see [Copy a page as a picture](topic:copy-and-paste#page-picture).

Paste takes what the system clipboard holds, so shapes you copied before are not pasted in place of what you copied last in another program. If the system clipboard does not take a copy, does not answer, or changes while DiaCraft reads it, DiaCraft says so.

### The EMF picture {#emf}

The EMF picture holds two sets of drawing instructions, EMF+ and plain EMF, and a program draws the set it knows. Labels are text in both.

- **EMF+:** each line keeps its exact width, ends, corners and dashes, and a see-through fill stays see-through.
- **Plain EMF:** a see-through fill is drawn in solid pieces, mixed with what lies under it. A label under such a fill is drawn again over it, tinted. The picture is not see-through where it is pasted.
- **Lines in plain EMF:** a line with round ends and corners and no dashes stays a line. Any other line is drawn as the filled area it covers. A program that breaks the picture into shapes makes it a filled shape.

## The text of a label {#label-text}

While you edit a shape's text, select some of it and choose [Copy](ctl:Copy) or [Cut](ctl:Cut). The text stays open, so you can go on typing. With no words selected, the two buttons are grayed.

DiaCraft puts the words on the clipboard with their formatting, and as plain text beside it. A word processor keeps the formatting, and a plain editor takes the words. The desktop app writes Rich Text Format and HTML. The browser version writes HTML, since browsers carry no rich text format.

- The formatting kept is each run's font, size, color, bold, italic, underline, strikethrough, letter case and raised or lowered letters. Each line keeps its alignment, reading direction, indents, spacing, tab stops and bullet.
- A bulleted line arrives as a list item, so the other program shows its own bullet and goes on with the list.
- Where a form has no way for a setting, it gets the nearest one. A web page does not show tab stops, and a word processor may show its own mark for your bullet.
- A field's value is copied when your selection covers its place.
- Where a label is only fields, there are no words to highlight. All of it is selected when you open it with F2 or a double click, and after Ctrl+A (Command+A on a Mac). Copy gives what the fields show, and Cut takes the fields out.
- Cut takes the words out of the text. Undo brings them back with the rest of that edit.
- For a very long selection, or one with very many formats, only the plain text is copied, and DiaCraft says why. The same goes where the system clipboard holds only one format.
- A text box you are drawing keeps the formatting too, before it is a shape. The other boxes you type in copy plain text.

Paste with the keyboard while a text is open, and the words come in at the caret with their formatting. The browser version does the same, from what that paste holds.

- On a Mac, Shift+Command+V pastes the words plain into an open text. With no text open, it opens Paste Special.
- On Windows and Linux, Ctrl+Shift+V lines the text up at the bottom, also while it is open, and pastes nothing.

The [Copy Text](cmd:text.copy) command is for a program that drives DiaCraft. It gives the characters named of a label as plain text, Rich Text Format and HTML. When none are named it gives the whole label with its fields. It changes nothing and puts nothing on the system clipboard.

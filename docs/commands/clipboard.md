# Clipboard and insert commands

<!-- generated: commands clipboard -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `edit.copy` | Copy | Home > Clipboard | `Cmd+C` | ids: array of whole numbers, optional, the shapes to copy (with everything inside them). Left out or empty, nothing is selected, and the copy is every shape of the page but its guides, with a picture of their box and the background pages' (a page with no shape to copy is refused); page: whole number, optional. The id of the page (default: the first page holding all the shapes, or with no shapes named the first page that is not a background) | edit |
| `edit.copy_drawio` | Copy as draw.io Diagram | Home > Clipboard |  | ids: array of whole numbers, optional, the shapes to copy (with everything inside them). Left out or empty, it is every shape of the page but its guides (a page with no shape to copy is refused); page: whole number, optional. The id of the page (default: the first page holding all the shapes, or with no shapes named the first page that is not a background). The answer's text is the shapes as the XML of another diagram editor's model, percent-encoded as that editor's own copy writes it, and xml is the same XML as it is. The window puts the text on the system clipboard, and the session's own copy is left as it was | edit |
| `edit.copy_excalidraw` | Copy as Excalidraw | Home > Clipboard |  | ids: array of whole numbers, the shapes to copy (with everything inside them, and the label shapes tied to them). With none the copy is refused, as nothing is selected; page: whole number, optional, the id of the page (default: the first page holding all the shapes). The answer's text is the shapes as the JSON of an Excalidraw clipboard, as the editor's own copy writes it, elements how many elements it holds, and notes what could not be kept, in sentences. The window puts the text on the system clipboard, and the session's own copy is left as it was | edit |
| `edit.copy_mermaid` | Copy as Mermaid | Home > Clipboard |  | ids: array of whole numbers, the shapes to copy, with everything inside them and what a container among them holds. The connectors between them come too. With none the copy is refused, as nothing is selected; page: whole number, optional, the id of the page (default: the first page holding all the shapes). The answer's text is the shapes as a Mermaid flowchart, nodes and links how many of each it holds, and notes what could not be kept, in sentences. A selection that gives no node is refused. The window puts the text on the system clipboard, and the session's own copy is left as it was | edit |
| `edit.copy_page_excalidraw` | Copy Page as Excalidraw | Home > Clipboard |  | page: whole number, optional, the id of the page to copy whole, as file.export writes it into an .excalidraw file (default: the first page that is not a background). A page with nothing to copy is refused. The answer is that of edit.copy_excalidraw | edit |
| `edit.copy_page_mermaid` | Copy Page as Mermaid | Home > Clipboard |  | page: whole number, optional, the id of the page to copy whole, as file.export writes it into a .mmd file (default: the first page that is not a background). A page that gives no node is refused. The answer is that of edit.copy_mermaid | edit |
| `edit.cut` | Cut | Home > Clipboard | `Cmd+X` | ids: array of whole numbers, the shapes to cut: copied with everything they hold, then deleted as shape.delete does, in one undo step, with the connectors that shape.delete takes (one with words of its own stays). What stays on the page for its locks, a locked member of a container or a locked item of a list among them, is not copied either: the clipboard holds what goes. A cut that removes nothing is no undo step and still copies every shape named. They are listed in the answer's locked, with says, the words of why. The answer's copied counts the shapes put on the clipboard, and its selected names the one shape to select after as shape.delete does, and quiet stands there, as shape.delete says it, when the window says nothing of what stayed. A cut of a flowchart's list of lanes that takes the frame along copies the frame with all it holds. When one shape is cut between two others, with one connector in and one out, one leads on, the one with words of its own, else the first, and the other goes (joined: its pairs as kept and gone). With words on both, both stay. A cut of a BPMN pool's frame removes what shape.delete removes of it and copies that. A cut of a member of a container with Lock Container on is refused as its delete is, with nothing copied; page: whole number, optional. The id of the page (default: the first page holding all the shapes); copy_only: true or false, optional (default false). True copies what the cut copies and takes nothing off the page (no undo step), for a window that copies first; keep_clipboard: true or false, optional (default false). True leaves the session's clipboard as it is, for that window cutting once the system clipboard has the copy (not with copy_only) | edit |
| `edit.paste` | Paste | Home > Clipboard | `Cmd+V` | page: whole number, optional. The id of the page to paste on (default: the page the shapes were copied from, else the first page that is not a background); x: number, optional. Inches from the page's left edge where the middle of the pasted shapes goes. Give x and y, or neither: the shapes then go a step, 3% of the page's longer side, right and down of where the last paste put them, when that paste was on the page they go to, and to their old place on another page, whatever stands there. With no paste yet, they go a step from where they were on the page they were copied from, or to their old place after a Cut whose shapes no longer stand there, and to their old place on another page or from another drawing. With `selected` exactly the shapes the copy was made of, the step is again from where they were; y: number, optional, inches from the page's bottom edge, see x; selected: array of whole numbers, optional. The shapes selected when the paste was asked, for a paste with no place. When they are exactly the shapes that were copied, on the page they were copied from, the copies go one step from those, not on from the paste before. Any other list, or none, changes nothing. The window sends its selection; label: text, optional. The name of the undo step (default Paste, and Paste Special gives its own) | edit |
| `edit.paste_external` | Paste Content | Home > Clipboard |  | page: whole number, optional, the id of the page to paste on (default: the first page that is not a background); x: number, optional, inches from the page's left edge where the middle of what is pasted goes. Give x and y, or neither: it then goes to the middle of the page. A further paste of the same content goes 3% of the page's longer side right and down of where the paste before put it; y: number, optional, inches from the page's bottom edge, see x; selected: array of whole numbers, optional, the shapes selected when the paste was asked. Text goes into each of them, in place of all their words and with its formats (a shape with LockFormat takes the words alone), and no shape is made. A shape whose text may not be changed keeps it, and the notes say why. A guide does not count. With x and y and no selected, text makes a text box there. The window sends its selection, but not for a paste at a right click on empty paper; label: text, optional. The name of the undo step (default Paste, and Paste Special gives its own) | edit |
| `edit.paste_hyperlink` | Paste as Hyperlink | Home > Clipboard |  | address: text, the link's address, as hyperlink.set takes one (a web, FTP or mail address, a file or a path). The window gives the path of the first file copied in the file manager, the address the clipboard's text is, or the file of the drawing the shapes on it were copied from. Nothing is opened, and no file is looked at; description: text, optional, the link's description (default: the address); ids: array of whole numbers, optional, the shapes of one page that get the link, each after the links it has. Without ids the link is the page's own, a row of the Hyperlink section of the page's sheet; page: whole number, optional. The id of the page (default: the first page with all the shapes, and without ids the first page that is not a background). No shape is made. Answers {page, on, ids, added}: on is page or shapes, ids the shapes that got the link, and link, for a page, the name of the row, as hyperlink.list with the page and no id lists it. A shape on a locked layer gets none and is listed in locked, with says, the words of why. A call of only such shapes is refused in those words. One undo step | edit |
| `hyperlink.add` | Insert Hyperlinks | Insert > Links |  | ids: array of whole numbers, the shapes, each given the links (a shape named twice gains them once); links: array of objects, the links to add, at least one. Each is added as a row of every shape's Hyperlink section after the rows it has, which are kept as they are (named Row_1, Row_2 and so on, past the names the shape has). A link gives what hyperlink.set takes for a link it adds: description, address, sub_address, extra_info, frame, new_window, default (a link added as the default clears the default of the shape's other links) and invisible, and no name. A link needs an address or a sub-address, a shape holds at most 256 links, and one call adds at most 65536 links and 64 MiB of text in all; page: whole number, optional. The id of the page (default: the first page with all the shapes). A shape on a locked layer is passed over and listed in skipped, and with every shape named on one the call is refused. One undo step, Insert Hyperlinks. Answers {page, ids, added, skipped: [{id, why}]}: the shapes that gained the links and the rows made in all | edit |
| `hyperlink.follow` | Follow Hyperlink | Insert > Links |  | id: whole number, the shape, or with page and no id a link of the page itself; link: text, optional, the name of one of its links (default: the link marked default, else the first that is not invisible); page: whole number, optional. The id of the page (default: the first page with the shape). Says where the link goes and does not go there, the window shows the page or shape and opens the web address. Only web, FTP and mail addresses and the links of this drawing are followed, and a file or another program is refused in words. The answer holds the row's extra_info, which the window reads for the zoom of a link of this drawing, and a shape's name that its page does not hold is answered as the page, with a note | query |
| `hyperlink.list` | List Hyperlinks | Insert > Links |  | id: whole number, the shape, or with page and no id the links of the page itself, whose answer has a null id; page: whole number, optional, the id of the page (default: the first page with the shape) | query |
| `hyperlink.set` | Hyperlinks | Insert > Links |  | id: whole number, the shape, or with page and no id the page's own list; links: array of objects, the shape's whole list of hyperlinks, each a row of its Hyperlink section (an empty list takes them all away). A link that gives name keeps that row (the cells it gives change and the others stay). A link with no name is added as a row after the others (named Row_1, Row_2 and so on), and a row the list leaves out is taken away. A link gives description (text, the name its right-click menu lists) and address (text, a web http or https, FTP or mailto address or a file, empty for a link in this drawing). Its sub_address is a text: in this drawing a page's name or a shape as &lt;page name>/&lt;shape name> or &lt;page name>/Sheet.&lt;id>, and on a web address the fragment. It also gives extra_info (text), frame (text), new_window (true or false) and default (true or false, at most one link is the default and a click follows it). Its invisible (true or false) leaves the link out of the right-click menu. A link needs an address or a sub-address. At most 256 links are taken, and 4096 characters of each text; page: whole number, optional. The id of the page (default: the first page with the shape); label: text, optional, the name of the undo step (default Hyperlinks, and the window's Hyperlinks dialog gives Insert Hyperlinks) | edit |
| `insert.picture` | Pictures | Insert > Illustrations |  | path: text, the picture file: a PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, EMZ, WMZ, SVG or SVGZ, told by its bytes and not by its name. It is at most 64 MiB and 64 megapixels, as is what an EMZ or a WMZ inflates to, and an SVG (and what an SVGZ inflates to) at most 16 MiB. A GIF is drawn with its first frame and a TIFF with its first page. A TIFF or a BMP that DiaCraft does not draw, and such an SVG, are kept and shown as a placeholder, and the answer's note says so. A BMP whose every pixel is see-through is kept and shows nothing, and the note says it has no visible pixels; x: number, optional. Inches from the page's left edge to the picture's middle (default: the middle of the page, with y); y: number, optional, inches from the page's bottom edge to the picture's middle; width: number, optional, more than 0. The picture's width in inches. By default it is the size its file states: its pixels by the resolution of a JPEG, a PNG, a TIFF or a BMP, each way for itself, at 96 to the inch for one that states none. A picture larger than the page keeps that size. It keeps its proportions when only one of width and height is given; height: number, optional, more than 0. The picture's height in inches; page: whole number, optional, the id of the page (default: the first page that is not a background). The picture is a Foreign shape holding the file's bytes as they are (the same bytes held once however many shapes show them), on the active layers, in front, and is one undo step. The pictures of a drawing hold at most 512 MiB between them | edit |
| `shape.duplicate` | Duplicate | Home > Clipboard | `Cmd+D` | ids: array of whole numbers, the shapes to duplicate (with everything inside them). They are copied and pasted on the same page at once, the clipboard left as it is; dx: number, optional, inches to the right of the originals (default 3% of the page's longer side); dy: number, optional. Inches up from the originals (default 3% of the page's longer side down); into_group: whole number, optional, the id of the group the copies were let go over by a Ctrl drag (the window sends it). The copies with IsDropSource 1 become its members when its IsDropTarget reads 1, as Add to Group adds them. A duplicate with no into_group joins nothing; page: whole number, optional, the id of the page (default: the first page holding all the shapes); zoom: number, optional. The screen's points to a paper inch (default 96, which is 100%), for what is measured on the screen, such as how deep the band below a classifier list is | edit |
| `shape.transfer_page` | Move Shapes to Page | Home > Clipboard |  | ids: array of whole numbers, the shapes to transfer, each with everything inside it, a container's members, and the callouts and data graphics tied to it; page: whole number, optional. The id of the source page (default: first page holding all shapes); to: whole number, the id of another page; copy: true or false, optional, keep the originals (default false). The shapes keep their place on paper as one, the middle of their pins following the ratio of the two pages' drawing scales. Up to a ratio of eight their sizes and distances stay in drawing units. Beyond it they keep their size and arrangement on paper, as a paste does. The other page grows when it has Auto Size on and a shape is past its edge. A move is refused when a lock keeps one of the shapes. It is one undo step, and the clipboard is not changed | edit |
| `text.copy` | Copy Text | Home > Clipboard |  | id: whole number, the shape whose label text is copied; page: whole number, optional, the id of the page (default: the first page holding the shape); start: whole number, optional. The first character copied, counted as shape.set_text counts them (give start and end, or neither for the whole text); end: whole number, optional, one past the last character copied, see start. The answer's text is the plain text. Its rtf is the same runs as Rich Text Format and its html an HTML fragment, each of the two null when there is nothing to copy or it was left out (notes says why). The window puts them on the system clipboard, and neither the drawing nor the session's own copy is changed. Words another program hid are in none of these. They are listed in hidden, each with its place, when the text or the range holds any | query |
| `text.field_choices` | Field Choices | Insert > Text |  | id: whole number, optional, a shape. The Shape Data and User-defined Cells categories list its rows, and Page Info lists, after the page's own fields, the rows of the page's Shape Data, which on a BPMN page always hold the Description, Version and Author of its process; page: whole number, optional, the id of the page (default: the first page with the shape, else the first page that is not a background) | query |
| `text.field_sample` | Field Sample | Insert > Text |  | id: whole number, the shape; category: text, as for text.insert_field; field: text, optional; formula: text, optional; format: text, optional; page: whole number, optional, the id of the page (default: the first page with the shape). Says what the field would show, as shown, and changes nothing | query |
| `text.insert` | Insert Text | Insert > Text |  | id: whole number, the shape; text: text, the characters to put in (a symbol, say); at: whole number, optional, the character they go before, from 0, not counting the shape's fields (default: the end); to: whole number, optional, only with at and not before it, the characters from at up to it are replaced; font: text, optional, the face of what is put in, given to the cell each character reads (Font, AsianFont or ComplexScriptFont) and to no other text, at most 256 stretches of one script; page: whole number, optional. The id of the page (default: the first page with the shape). The runs and fields of the text are kept, as shape.set_text keeps them for a range, a locked text refuses a replacement, and nothing to put and no new face is no undo step | edit |
| `text.insert_field` | Field | Insert > Text |  | id: whole number, the shape; category: text, one of custom, date_time, document, geometry, object, page, shape_data and user_cell (the dialog's Custom Formula, Date/Time, Document Info, Geometry, Object Info, Page Info, Shape Data and User-defined Cells). The fields of each are listed by text.field_choices; field: text, the field of the category, not given for custom. It is creation, current, last_edit or print of date_time, page_number of page, width of geometry and so on, and for shape_data and user_cell the name of one of the shape's rows. For page it is also prop.&lt;row>, a row of the page's Shape Data, whose field shows ThePage!Prop.&lt;row> and, for the Description, Version and Author of a process, makes the rows that the page lacks; formula: text, only for custom. The ShapeSheet formula whose result the field shows, a page in it by the name of its tab first, as sheet.set_cell reads it; format: text, optional, the picture that turns the value into text. The default is a text @, a number esc(0), a date and time {<211>}, a length esc(7), an angle esc(12), and a shape data row's own when it holds a picture. It is never none, as an empty picture shows nothing, and a blank one is none given. FIELDPICTURE(n) is the text a format code stands for; at: whole number, optional, the character of the shape's text the field goes before, from 0, not counting its fields (default: the end); to: whole number, optional, only with at and not before it, the characters from at up to it are replaced by the field, which takes the format of the first letter it replaces; page: whole number, optional. The id of the page (default: the first page with the shape). The field is a fld of the text and a row of the shape's Field section, shows what its formula gives through its format, and is one undo step | edit |
| `text.update_fields` | Update Fields | Insert > Text |  | id: whole number, optional, a shape: only its fields are worked out again; page: whole number, optional, the id of a page: only the fields of its shapes (default: every page's). The text of each field is worked out again from its row, with the clock and the file's name, and what changed is put in as one undo step. A field of a master's text that a shape shows, holding no text of its own, is worked out on that shape and kept in the shape's own row, and no text is written into the shape. A field is also updated by itself when its shape is moved or sized and when a page is added, renamed, taken away, copied or moved | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `edit.copy` | `{page, copied}`: copies of the shapes, and everything inside them, on the session's clipboard. With no `ids`, or an empty list, every shape of the page but its guides is copied, and the pictures are of the box of those shapes and the background pages'. A page with no shape to copy is refused, and the clipboard is left as it is. The document is not changed, and the call is no undo step |
| `edit.copy_drawio` | `{page, copied, cells, bytes, text, xml}`: the shapes as the cells of one draw.io model. Its `notes` (words) say what was written only in part. `xml` is the model's XML, and `text` the same percent-encoded, as draw.io's own Copy writes it. The drawing and the session's copy are not changed, and the call is no undo step. The session stops taking its copy for what the system clipboard holds |
| `edit.copy_excalidraw` | `{page, copied, elements, bytes, text, written, notes}`: the shapes, with the label shapes tied to them, as the JSON of an Excalidraw clipboard, as that editor's own copy writes it. `notes` says in sentences what could not be kept. With no `ids` it is refused, because nothing is selected. The drawing and the session's copy are not changed, and the call is no undo step |
| `edit.copy_mermaid` | `{page, copied, nodes, links, bytes, text, written, notes}`: the shapes named, what is inside them and the connectors between them, as Mermaid flowchart text. `notes` says in sentences what could not be kept. A selection's copy holds no page title and description. A call with no `ids`, so with nothing selected, is refused, and so is a selection that gives no node. The drawing and the session's copy stay as they are, with no undo step |
| `edit.copy_page_excalidraw` | The answer of `edit.copy_excalidraw`, for every shape of the page but its guides, with the background pages it shows, as `file.export` writes it into an `.excalidraw` file. A page with nothing to copy is refused |
| `edit.copy_page_mermaid` | The answer of `edit.copy_mermaid` for the whole page without its background pages: the text that `file.export` writes into a `.mmd` file. `copied` counts the nodes, subgraphs and links. A page that gives no node is refused |
| `edit.cut` | `{page, cut}`: copy, then delete the shapes as [Delete](shapes.md) does, in one undo step; with the connectors that Delete takes, and a shape between two others has one lead on (`joined`). With `copy_only` it copies and takes nothing off (`{page, copied}`), and with `keep_clipboard` it leaves the clipboard as it is. The locks and what goes with a shape: [Cut](#cut) |
| `edit.paste` | `{page, ids, created}`: the clipboard's shapes on the page, with `ID`s of their own, on top. `ids` are the shapes pasted, not their members, and `created` counts members too. Where they land. Shapes read from another drawing bring what they use. `notes` (words) say what was left out or stayed behind, such as a layer that took no shape, simulation values with no place and settings of other programs. Not enabled while the clipboard is empty |
| `edit.paste_external` | `{page, ids, created}`, and `notes` (words) for what was left out: what a window read from another program (a picture, text, or the pictures of a list of files) on the page, as one undo step. Text pasted while shapes are selected goes into each, with their `ids` and `created` 0. Enabled only after the session received it. A list with no picture changes nothing, and is no undo step |
| `edit.paste_hyperlink` | `{page, on, ids, added, link?, locked?, says?}`: one link to the address, on each shape of `ids` or, with none, on the page itself. `on` is `shapes` or `page`, and `link` the name of the row made on the page. `locked` lists the shapes left out, and `says` why. One undo step, "Paste as Hyperlink". No shape is made |
| `hyperlink.add` | `{page, ids, added, skipped: [{id, why}]}`: the links added to every shape named, after the links each has, which are kept. A `sub_address` that names a page is written as a reference to it. One undo step, "Insert Hyperlinks" |
| `hyperlink.follow` | A query: `{page, id, link, new_window, kind, ...}`, with `target_page` and `target_shape` for a link of this drawing, and `url` for a web or mail address. `id` is null for a link of the page itself. It goes nowhere itself |
| `hyperlink.list` | A query: `{page, id, links}`, `id` null for the links of the page itself. Each link is `{name, description, address, sub_address, extra_info, frame, new_window, default, invisible, sort_key, kind, menu, menu_label}`. Its `kind` is where it goes (`page`, `shape`, `web`, `mail`, or what is refused). Its `menu` is its place in the shape's right-click menu from 0 (`null` for an invisible link), and `menu_label` what the menu calls it |
| `hyperlink.set` | `{page, id, links}`: the list the shape has after the call, or with no `id` the page itself, as `hyperlink.list` gives it. An empty list takes them all away. A `sub_address` that names a page of this drawing, with no `address`, is written as a reference to the page. The undo step is named by `label`, by default Hyperlinks |
| `insert.picture` | `{page, id, format, compressed?, width, height, drawn, shared, bytes, note?, notes?}`: a Foreign shape (rectangle geometry, with `ForeignType`, `ImgWidth`, `ImgHeight`, `ImgOffsetX` and `ImgOffsetY` from the picture) on the active layers, in front, selected ([Pictures](#pictures)). The default page is the first that is not a background |
| `shape.duplicate` | `{page, ids, created}`, and `notes` as `edit.paste` has them: copy and paste on the same page in one step. The copies go `dx` right and `dy` up from the originals, in paper inches, by default 3 % of the page's longer side right and down. The clipboard is not used. With `into_group` the copies join the group they were let go over by a Ctrl drag. A copy of a classifier list's item joins the list |
| `shape.transfer_page` | `{page, ids, created}`, and `notes` as `edit.paste` has them (`page` is `to`): moves the shapes to page `to`, or with `copy` copies them there, as one undo step, **Move Shapes to Page** or **Copy Shapes to Page**. The clipboard is not used. What it takes and refuses: [Moving shapes to another page](#moving-shapes-to-another-page) |
| `text.copy` | A query: `{page, id, start, end, text, rtf, html, notes, hidden?}`, the characters `start..end` of the shape's text, counted as `text.format` counts them (both or neither: the whole text by default). `rtf` is all ASCII, and `html` a fragment. Both are `null` with nothing to copy, and when they were left out, as `notes` says. `hidden` lists the words another program hid as `{at, text}`, `at` the shown characters before them. Nothing is changed |
| `text.field_choices` | A query: `{page, categories, formats}`, the dialog's eight categories, each with its fields `{id, label, formula, type, format}`, and the date, number and text formats the Data Format list offers |
| `text.field_sample` | A query: the answer of `text.insert_field` for the field as it would be made, `shown` being what it would show. Nothing changes |
| `text.insert` | `{page, id}`: the characters put in before character `at` (from 0, not counting fields; the end of the text when `at` is left out). With `to` they stand in place of the characters from `at` up to `to`. The runs and fields of the text are kept, and the characters take the face `font` when one is given ([Symbols](#symbols)). The characters are those the shape shows, its master's when it holds no text |
| `text.insert_field` | `{page, id, ix, at, category, field, formula, format, type, shown}`: a `fld` in the text at character `at`, and a row in the shape's `Field` section |
| `text.update_fields` | `{updated, examined, skipped}`: the text of each field worked out again from its row. A field of a master's text that a shape shows is worked out on the shape and kept in the shape's own row, and no text is written into the shape |

## The session's copy

### Copy and paste

`edit.copy` takes the shapes named, each with everything inside it, in the order of the drawing; as many shapes as a
page holds, members counted. A shape named with a group it is in is left to the group.

**The clipboard is the session's, one for a document.** A drawing made or opened starts with none, and an undo leaves it. Its own
copy is pasted within one document; shapes of another drawing come through the shapes format (to 3).

* **Masters.** It also holds the masters the shapes use, so that a paste after an undo that took a master away (a dropped shape's,
  with the drop) puts it back. Otherwise **a paste uses the document's masters by `ID` and never makes a second copy of one.**
  * The document's master with the same `ID` and the same `BaseID` is that master, also when it was changed after the copy. Its name
    stands for a missing `BaseID`.
  * Where that one is gone, finds the document's master, as for a stencil's.
  * A master put back comes with the styles, colours, faces and pictures it had at the copy, as a master of another drawing does.
    A master the drawing still has stays as it is, with each change made in it after the copy. A style the drawing
    still has stays as it is, and the master put back uses it.
* **Styles, colours and faces.** A paste after an undo also gives back those the copied shapes hold of their own. What the drawing
  still holds stays as it is: a style by its `ID`, a colour by its number, a face by its name.
* **IDs.** A paste gives every shape in the copy, members included, an `ID` of its own, in the order of the copy (above
  every `ID` on the page and every one the session has given there).
* **Order.** It puts the copies **on top** of the drawing order, in their order.
* **Glue.** It makes a `Connect` row between the copies where there was one between the shapes. A connector copied with the shapes
  it is glued to is glued to the copies, by `PAR(PNT(...))` and by `_WALKGLUE` alike.
* **A connector copied without a shape it is glued to has that end a plain point where it was**, and no row, as the delete rule
  leaves the end of a connector whose shape is deleted.
* **Formulas and names.** A formula in a copy that names a copied shape names its copy. A name that ends in the
  shape's `ID` ends in the copy's: `Process.4` copied to 9 is `Process.9`. A copy of a shape that holds its master's name alone
  takes it where no shape of the page holds it.
* `UniqueID` is not copied, because it names one shape. Text, runs, fields, formats, style links, `Data1` to `Data3`, `OriginalID`
  and every cell copy as they are.
* **A member of a group** is copied alone, as a shape of the page. Its cells are carried out of its groups when it is pasted,
  so it draws as it did.
  * A part of a grouped stencil shape takes its cells from a master, and is copied as [its own shape](#a-part-of-a-masters-shape).
  * A connector in a flipped group is copied as any other, and is mirrored as say.
* **Pictures.** A picture belongs to its page: the `Rel` in `ForeignData` is an id in the page part's relationships. A paste of
  this drawing's copy on another page keeps the picture's part once and leaves the id behind, and the saved file gives the page a
  relationship of its own, as a move to another page's tab does. A linked picture that the shape's own markup names, as an
  `.odg`'s is, keeps its link. Shapes from another drawing bring their pictures.
* **Embedded objects, controls and links go to another page** with a paste, and with a move or a copy to the page's tab.
  * The object's document, its picture and its type go along. The file holds the document once, however many shapes show it.
  * The page gets a relationship to the document. A shape of the page that names the same document from an earlier paste shares its
    relationship, and a relationship of the file that no shape names stays as it is.
  * A linked object or a linked picture keeps its address. DiaCraft reads no file and fetches nothing for it.
  * An ActiveX control goes along as bytes, and DiaCraft never runs it.
  * An object that the shape holds only as markup of the file goes along the same way.
* **What cannot leave its page** is a relationship that DiaCraft does not know, or one whose document the drawing does not hold.
  * **A paste leaves such a shape out and pastes the others.** The answer's `notes` say how many shapes it left out and what they
    hold, and so does the status bar. A group is left out whole. A connector glued to a shape left out has a free end there.
  * A paste of which nothing can go is refused, with the same reasons.
  * **A move to another page's tab is refused whole**, because the shape would be lost. A copy there leaves the shape out.
  * The words name what holds the shape: an object of another program, a control, a picture, or data that DiaCraft does not know.
* **Layers.** On the page they came from, the copies keep their lists, locked layers included. On another page they
  are put on that page's layers. A locked layer of the page takes none of them, and the answer's
  `notes` says so. A hidden layer of the page takes them, and `notes` says that too.
* **Moving the copy.** The cells that move a copy are written as a drag writes them: a formula in `PinX` becomes the number. None is
  written for a copy that lands where it was.
  - **A guarded cell of the place stays as it is,** with its formula and its `GUARD`: the pin, the ends of a line, the angle and the
    flips, on the shape or on its master. The copy moves by the cells that are free. So a shape whose `PinX` is guarded is pasted
    beside its original only up or down, and one with both guarded lies on it.
  - A guarded place that reads the page, such as `GUARD(ThePage!PageWidth*0.5)`, is worked out for the page of the copy.

### A part of a master's shape

A member that takes its cells from the master of its group (`MasterShape` and no `Master`), such as the picture box of
an organization chart position or a bar of a chart, is copied as one shape with no master. `edit.copy`, `edit.cut`,
`shape.duplicate`, a Ctrl-drag, `shape.transfer_page`, Add Master and the pictures of the copy all take it so.

* The shape holds what the master gave the part, as Add Master writes it: the cells, sections and rows, the text with its fields, the
  shape data and the picture. Its protection cells come too, so a shape pasted from a locked part is locked the same way. The paste
  brings no master with it.
* The copy is made on a copy of the drawing. `edit.copy` leaves the drawing as it was.
* A formula that names a shape of the part's instance that is not copied (`Sheet.5!Width`) holds the value it has. A formula between
  parts copied together names their copies.
* Several parts of one group, and parts beside whole shapes, are each copied as they are. A part that is a group comes with all that
  is in it.
* A part that holds a group whose members only the master holds is refused (`it is copied with its group`), because a copy would be
  without them.
* A Cut takes a part off the page as Delete does, and leaves the marker. A part that its
  protection, or `LockGroup` of its group, keeps is copied and stays, and the answer lists it under `locked`.

### Text pasted into shapes

Text that another program put on the clipboard (plain text, rich text, the text of HTML) goes into every shape
selected, in place of all their words, as one undo step named Paste, or Paste Special when asked there. No shape is made, and each
keeps its `ID`, place, size and look and stays selected.

* The words go where typing on the shape puts them: a connector's label, a group's own words or the member its `IsTextEditTarget`
  names, a container's or a list's heading, a selected cell of a table.
* A shape whose text may not be changed keeps it: a locked text or layer, a table selected as a whole, an item of a data graphic. The
  others take the words, and the answer's `notes` say which stayed and why. When none is left, the paste is refused in those words.
* A guide does not count. With nothing selected, or only guides, the text makes a text box.
* The right-click menu of a shape writes into the selected shapes. The menu of empty paper makes a text box at the click, also
  while shapes are selected.
* **Formatted words keep their look**: each shape that takes them shows their bold, their color and the rest, in
  the same undo step. A shape with `LockFormat` takes the words without them. Unformatted Unicode Text of Paste Special gives the
  words alone.
* Words that every shape shows already, in that look, change nothing, and are no undo step. The same words with other formats alone
  are a step.
* A shape that shows some of the words by a field keeps the field where the words are plain. Formatted words are written over it as
  characters, in the same step: a format is of characters.

### Where a paste goes

`edit.paste` with no `x` and `y` puts the copies a step **right and down of where the last paste put them, when
that paste was on the same page**. The step, and what it steps from, are the reference application's.

* **On another page than the last paste the copies go to the old place**, where the originals were, whatever stands there and
  however often that page was pasted on before. So a change of the page begins the steps anew.
* The first paste goes a step from the originals when the page is the one they were copied from. On another page, and for shapes
  of another drawing, it is where the originals were. In the window it comes into the view when that place is out of sight
  (below).
* **After a Cut the first paste goes back to the old place.** This holds on the page the shapes were cut from, while none of the
  copied shapes stands there. The next paste there goes a step on from that place.
* **Where no part of the copies would be in the view, the window puts them in the middle of it**.
  * It holds for every paste that would go to the old place. That is the first after a Cut on the page the shapes were cut from,
    one on another page than the paste before, and the first of shapes copied in another drawing. The paste is asked by Ctrl+V,
    by Paste on the ribbon or by Paste Special's OK.
  * The middle of the box round the copies goes to the middle of the drawing area, and the next paste there steps on from it.
  * The place that counts is where the paste would put them, after a change.
  * A copy that is pasted on its own page first, or on the page of the last paste, steps on.
  * The view is the window's. `edit.paste` without `x` and `y` knows none, and a program's `clipboard.paste` gives its own place
    or none.
* **When the Cut made the page bigger, the window puts the first paste on that page in the middle of the view**.
  That is so on a page with Auto Size on that the Cut made whole sheets, wider or higher than before. A page
  that lost an empty sheet keeps the old place. A program's paste without a place does too.
* **On a page of another drawing scale** the shapes follow the range of eight as a drop does.
  Within the range, as between two pages that both have a scale, they keep their size and place in drawing units. Beyond it they
  keep their size and place on paper: the steps and the places of this rule are then counted from the scaled copies.
* **Only the last paste counts, with its page.** Pastes one after the other on the page of the originals are one, two, three steps
  from them. After a paste at a place (a click's, a right click's, a program's `x` and `y`) the next one on that page steps from
  it, and one on another page goes to the old place.
* **A paste after a Cut stands on the page that is left.** Where a page with Auto Size on has lost the sheet the originals stood
  on, the copies go back by whole sheets, to the same place on a sheet that is there. Where that
  is past the page's other edge, they go back as far as the edge they passed.
* **With the originals selected, a paste with no place goes one step from them, not on from the paste before.**
  * `edit.paste` takes `selected`, the shapes selected when the paste was asked.
  * When they are exactly the shapes that were copied (in any order), on the page they were copied from, the copies go one step
    from those, `(step, -step)`, and the paste still counts for the one after.
  * The shapes the copy was asked for are the originals, before a container's contents were added.
  * Any other selection, none, or an empty or missing `selected` keeps the rules above. The copies of the last paste, selected,
    give the step on from them.
  * A list of more ids than a page holds shapes is no selection of the originals.
  * The window sends its selection (`clipboard.paste`, Ctrl+V and the ribbon's Paste). A request over the control channel gives
    `selected` itself.
* A paste at a place is not stepped.
* **The step is 3 % of the longer side of the page, in drawing units**, right and down alike: of `PageWidth` or `PageHeight`,
  whichever is larger.
  * That is 8.91 mm on an A4 page, lying or upright, 12.6 mm on A3, and 89.1 mm on A4 at 1 mm : 10 mm, so 3 % of the paper's
    longer side at any scale.
  * It is read when the command runs, so a page that Auto Size has made longer steps further.
  * A side that is no positive number does not count. A page with neither steps as one of 8.5 by 11 in on paper.
* With `x` and `y`, the middle of the box that holds the copies lands there.
* `shape.duplicate` offsets by `dx` and `dy`: a step right and down by default, a value given on one axis winning on that axis. It
  leaves the clipboard, and the count of pastes, alone, so a window that selects the copies steps them on by repeating it.
* A duplicate of an item of a classifier list joins that list right after its source, wherever its step puts it.

### Simulation values of a copy

**A cut or copied step keeps its values in the simulation.** `edit.paste` gives each shape it makes, members of
groups and pools included, the values that the shape it copies had in each [scenario](diagrams.md#simulation), those of the roles
on it too:

* A scenario is found by its name, letter case ignored. The values go after its last entry, under the pasted shapes' numbers. Each time
  is written with its unit, so it keeps its meaning in a scenario that counts in another unit.
* A resource is found by its name too. No scenario and no resource is made.
* A need whose resource the drawing lacks is left out. An "any" need loses only that alternative, and goes when none is left.
* `notes` says what was left out, one line for each scenario and each resource. A scenario's line is "The simulation values of 3
  shapes were left out: this drawing has no scenario named Two clerks." A resource's line is "The need for Finance was left out:
  this drawing has no resource named Finance."
* Values that cannot be read, past a limit or of a newer version, are left out with one note. The shapes are pasted.
* The shapes and their values are one undo step.
* A paste into a master's window takes no values, with no note. A shape dropped into a stencil takes none either.

The copy holds the values as they were when it was made, so a cut and a paste lose none. In another drawing they come through the
shapes format (`diacraft-format.md`, 9.4).

### Settings of other programs in a copy

**A cut or copied step keeps what another program had on it in a BPMN file.** `edit.paste` gives the drawing the settings that the
shapes it makes name, members of groups and pools included, in the same drawing or in another:

* A drawing that lacks the settings gets them. One that has the same settings under the same name is not given them again. Other
  settings under that name get a name of their own, and the pasted shapes follow.
* The settings of a page and of the whole drawing do not come: a selection has no page.
* A shape whose settings cannot come loses its mention of them, and `notes` says how many shapes did. The words are "The settings
  of another program on 1 shape did not come along." or "The settings of other programs on 3 shapes did not come along." This
  happens to a copy
  that came through a web page's format, to settings past a limit, and in a drawing whose data is of a newer version.
* The copy that a web page can read holds none of these settings, because a setting may hold a password. The text, the HTML and the
  pictures of a copy hold none either.
* A paste into a master's window takes no settings, with no note.
* The shapes and their settings are one undo step.

`shape.duplicate`, the copies of an array and a copy of a page keep the settings with their shapes' rows alone, because the shapes
stay in the drawing.

### Formulas in a copy

In the formula of a cell of a copy, each `Sheet.<id>!` whose `<id>` is the `ID` of a shape copied becomes
`Sheet.<new>!`. The rest of the formula is kept character for character.

* **The references are the ones the formula parser reads**, before a cell (`Sheet.4!Width`) and before a call (`Sheet.4!SheetRef()`)
  alike. A name that ends in `Sheet.<id>` (`Data Sheet.2!Width`) is a name, and is kept. A formula that does not parse is kept as
  it is.
* **So is each `<stem>.<id>!` that reads a shape copied which has no name of its own.** That is an instance of a master, read by
  the stem of its master's `NameU` (else `Name`), a point and its `ID`: `Disc.7!`. The qualifier is read as the calculation reads
  it, so `Big disc.v2.7!` and `'Big disc.v2.7'!` are told alike. It becomes `Sheet.<new>!`, because the copy has an `ID` of its own
  and the text would read the original (a duplicate, a paste, Move to Page with a copy).
* A reference by name (`Process!Width`, a peer by `NameU`) is kept, and goes on naming what it named.
* A `Sheet.<id>` after another qualifier (`Pages[Site-2]!Sheet.9!EndY`) is on another page, and is kept.
* Text in a string or a quoted name is not a reference.
* **A reference to a shape not copied** stays with the original **on the page the shapes were copied from**. **On another page it
  would reach the shape of that page with that `ID`**, so there a cell of a copy whose formula names a shape not copied is made the
  constant of its cached value. That holds as for the end of a connector whose shape was not copied: the glue formula of a
  connector with no `Connect` row, a `BegTrigger`, a `Width` of `Sheet.5!Width*0.5`.
  * **The ties of a `Relationships` cell are read one by one**: those to shapes not copied are taken out, and those between shapes
    copied stay. So a container that stood in another holds its members on the other page.
* **What making a cell its value does**, the same for an ungroup where it makes a cell its value:
  * the formula is taken away, and **the cached error (`E`) with it**. A constant reports none; kept, it would be reported for
    ever, and on the end of a connector it would make [the rerouting of a connector](connectors.md) skip the connector;
  * the value, unit and the rest of the cell are kept;
  * **a `GUARD`ed cell loses its guard with its formula**: it is a plain constant, as after a drag;
  * **a cell with a formula and no cached value** (malformed) is left as it is, formula and all, because an empty cell would read as
    0 and draw differently.
* A reference by name is kept on another page too, where it names a peer of that name if there is one.
* **A member copied alone** (copy, cut or duplicate, pasted on any page) **leaves its groups. A formula of it, or of anything in it,
  that names one of them is made the constant of its cached value too, on the same page as well.** The group may be taken apart or
  deleted, and a name of it would be a `#REF!` that is saved.

### Routes after a paste

After a paste, a group or an ungroup, **no route is made again, and no end is placed by the rule for an end glued to a
shape**.

* The line jumps are made again in the same step. That takes the jumps out of the route a
  connector has and puts the right ones in, so its corners stay.
* The shapes were carried together, and every cell that holds a place with them, so the ends are where they were.
* The rows of a route are in the connector's own frame, which does not change. So a connector of a file keeps its own route, and
  the place its own application chose for a `_WALKGLUE` end.
* **An end that stands beside the point it is glued to stays where it is too.** Another program leaves the ends of a connector where
  they were when it moves a shape, and it rounds them. An end whose formula works out to the same place on the page as before the
  edit keeps the place it had there, and it stays glued: it goes to its point with the next move of the shape. The same rule is
  for a shape that is put into a group or taken out of one, and for a group that is fitted to its members. An end whose point is elsewhere on the page after the edit goes to it.
* What is worked out afterwards is the cells written, the pose cells of the shapes whose parent changed and the cells of theirs
  that call `PAR`, `LOC` and the like, with what reads them. A cell nothing changed keeps the value the file saved.
* So a copy of a connector DiaCraft routed that lands in another frame keeps the legs it drew with on the page: it draws where it did. That is a member copied out of a turned group, and its legs are slanted if its group was turned.

### Cut

`edit.cut` copies, then deletes the shapes as [Delete](shapes.md) does, in one undo step, with the connectors Delete takes.

* **Its two halves.** With `copy_only` true it copies what the cut copies and takes nothing off: `{page, copied}`, and no undo
  step. With `keep_clipboard` true the clipboard is left as it is. A window with a system clipboard calls the first, then the
  second. The two are not given together.
* **What is copied.** What is taken off, so what stays is not on the clipboard. With nothing kept, that is every shape named with all it
  holds. A cut that removes nothing still copies every shape named. `copied` counts what the clipboard holds.
  A shape's callouts and data graphics are copied too, and a graphic inside a group comes with its shape.
* **What is taken off.**
  * The shapes `shape.delete` keeps for their locks are not removed. They are listed under `locked`, with `says`, and with `quiet` where
    all of them stayed for `LockDelete`, when the window says nothing of them.
  * What `shape.delete` takes in their place is cut. That is the free shapes of a container that goes, and the free items of a list that a locked item (or a locked shape in one of its lanes) keeps. It is also the free shapes of a kept container or list.
  * A flowchart's frame that a list of lanes takes with it is copied and cut with all it holds.
  * A BPMN pool cut by its frame keeps on the page what `shape.delete` keeps of it (its locked lanes with all they hold, and each
    locked shape of a lane that goes) and copies the rest.
* `selected` names the one shape to select afterwards, as `shape.delete` does.
* **A cut that removes nothing** is no undo step, and still answers Ok, because it copies.
* Where Lock Container refuses the delete of a shape it would take off, the cut is refused whole, in the same words with "cut" for
  "deleted", before anything is copied.
* The desktop window puts the copy on the system clipboard too, in the shapes format with its pictures and no plain text.

## Copy, cut and paste in the window

Guides selected with shapes go with them through Copy, Cut, Paste and Duplicate
([Shapes and guides selected together](page.md#shapes-and-guides-selected-together)). A paste places by the box of the shapes.

The window's `clipboard.copy`, `clipboard.cut`, `clipboard.paste` (`x`, `y`), `clipboard.duplicate` (`dx`, `dy`), `arrange.group`
and `arrange.ungroup` name the selection and the page on view. They send `edit.copy`, `edit.cut`, `edit.paste`, `shape.duplicate`,
`shape.group` and `shape.ungroup`. They are listed by `engine.commands`, and each is one undo step (a copy is none).

They cannot run:

* while a text box is open (copy, cut and paste: its text has its own keys);
* while nothing is selected (Copy then takes the page on view, and cannot run only on a page with no shape);
* while the session's clipboard is empty (Paste, in a window with no system clipboard of its own and for the control channel);
* with nothing selected, a group selected by itself, or shapes in different groups (Group), or with nothing selected that
  Ungroup takes apart (Ungroup).

The word of the refusal is the tooltip.

**Where they are.** Paste, Cut and Copy are the Home tab's Clipboard group. Paste is a split button: the face pastes, and the
arrow lists Paste, Paste Special... (the Paste Special dialog), Paste as Hyperlink and
Duplicate. Paste as Hyperlink links to the file copied in the file manager, to the address the clipboard's text is, or to the saved
drawing that copied shapes came from.
Group and Ungroup are in the Arrange group's Group menu.

**The menu of a right click.** A right click on the page selects the shape under it, if it is not selected (what a click there
selects is in [the hit rules](shapes.md)). It opens a menu of Cut, Copy, Paste, Duplicate, a Group submenu, Container,
Hyperlink..., Add Comment, Connection Points, Data, Format Shape and Edit Alt Text... The Group submenu has Group, Ungroup, Open with the
group's name, Add to Group, Remove from Group and Convert to Group.

* A lane's or a phase's menu has those rows too, with Swimlane after Group and no Connection Points submenu.
* A right click on no shape opens the short menu of Grid, Cut, Copy, Paste, Paste Special..., Hyperlink... and Add Comment.
* A picture's menu also has Paste Special... after Paste.
* Add to Group and Remove from Group work as the Shapes page says for [adding](shapes.md) and for
  [removing](shapes.md), and Convert to Group as it says for [converting](shapes.md). Each is grey where it has nothing to act on. Format Painter works.

### What is selected afterwards

What is selected afterwards is what the command made: the shapes **pasted** or **duplicated**, the **group**
after Group, the **members** after Ungroup, and nothing after a cut.

* **Where a paste lands.** A paste from the ribbon or a key sends no `x` and `y`, so it steps: 3 % of the
  page's longer side right and down of the paste before, or of the originals for the first.
  * The first paste after a Cut, the first on another page and the first of another drawing's shapes go to the old place. Where
    that is out of the view, the window sends the middle of the view as `x` and `y`.
* **After a click on empty paper** it keeps that place. A Pointer Tool press on empty paper of the page on view that ends as a
  click, with no drag, keeps its place. A Paste with nothing selected (Ctrl+V, Paste on the ribbon, Paste Special's OK) sends it
  as `x` and `y`, so that the middle of the copies lands there.
* The window forgets the place once a shape or a guide is selected, when another page is on view, when the drawing is replaced,
  once a paste has used it, and at a click off the paper. A drag, a pointer move, a scroll and a zoom keep it.
* A press of Paste while an earlier one still waits for the system clipboard steps as usual, and so does a program's own
  `clipboard.paste`.
* **A paste from the context menu sends `x` and `y` of the right click**: the middle of the copies' joint box goes there.
* A duplicate sends no offset.
* The clipboard is the session's: kept through undo, and cleared by another drawing made or opened. In the desktop app a
  paste takes what the system clipboard holds.

### Copy and Cut while a text box is open

**While a text box is open, Home > Copy and Home > Cut act on its text**, as the reference application reads them.

* With characters selected in the box they do what Ctrl+C and Ctrl+X do there, also in a box that has no shape until
  its text is sent. A label of fields alone, all of it selected, is copied and cut.
* The box stays open. A copy keeps the selection, and a cut takes the characters out in the box's own step of Undo.
* With a caret and nothing selected, both are greyed.
* Their KeyTips, their rows of the Search box and a program's `clipboard.copy` and `clipboard.cut` do the same with a selection.
  With a caret, a program's call is refused in words: "no text is selected in the open text box". Nothing is copied or cut, and the
  box stays open.
* Paste, Paste Special, Paste as Hyperlink and Copy as draw.io Diagram stay greyed while a box is open.

**Duplicate is live while a shape's box is open**, as in the reference application. The Paste menu's Duplicate, Ctrl+D with the
shape's box holding the keyboard (another text field keeps the key) and a program's `clipboard.duplicate` end the edit first.
What was typed is sent as its own step (**Set Text**), and then the shape selected is duplicated (**Duplicate**).

* One Undo takes the copy away and selects what was selected. It **opens the text editor again** on the shape that was edited (a
  member of the group, where the group sends its text to one), with the caret at the end of its text.
* The window remembers this for the last 16 such steps, whether other steps were made and undone after one or not. A drawing
  replaced forgets them.
* **Every command that changes the drawing and ends a text edit opens the editor again on its Undo**, a person's or a
  program's, a turn run by KeyTips too. Undo and Redo open none, nor does the Undo of Go To Page.
* **The order commands, both flips and both quarter turns keep the editor open**, chosen with the mouse or sent by a program,
  on the shape whose text is edited. What was typed is sent first (**Set Text**), the command makes its own step, and the
  editor stands open with the caret and the selected characters where they were. Bring to Front, Bring Forward, Send to Back
  and Send Backward are live while a text is edited, and greyed where no other shape stands beside it.

### Cut, and a drag that copies

* **A cut asks Lock Container what a delete asks, of every shape that goes, including the ones that a container
  which goes holds.** A member of a container that has Lock Container on is not cut, nor is anything selected with it. This holds
  for `edit.cut` with `keep_clipboard` or `copy_only` too, so the window's Ctrl+X is refused before the system clipboard is
  written.
  * The refusal reads "shape 1 is a member of the locked container 3, so it cannot be cut: unlock the container first".
  * The page, the undo history and the clipboard stay as they were, and the selection is kept, with those words in the status
    bar.
  * The locked container itself is cut with what it holds. A cut that the locks leave nothing to remove asks nothing and copies as
    before.
* A cut sends the shapes selected to the clipboard and no more. It takes off the page what a delete of them takes: the
  connectors glued to them too, but one with words of its own stays at its free end, and between two others one
  leads on. One undo step puts it all back.
* A drag of shapes **let go with Ctrl (or Command) held** copies. The originals stay, and the release sends
  `shape.duplicate` with the drag's distance, not `shape.move`. The `dx` and `dy` are taken after the snap, Shift and Alt a move
  would take, and the copies are selected.
  * **The key counts as it stands at the release.** Ctrl pressed on the way makes a copy, and Ctrl let go before the button makes a
    move. How the drag began does not matter.
  * The drag shows the shapes following the pointer, and the pointer is the copy cursor while the key is held. The cursor, the
    preview and the window state's `drag.copy` follow the key at once, with the pointer at rest too.
  * The landing is worked out again when the key changes, because a copy can snap to its originals and no move lock holds it.
  * A press with Ctrl on a shape that is not selected, and Ctrl let go on the way, moves that shape alone and selects it.
  * A Ctrl-click with no drag keeps its meaning: the shape joins the selection or leaves it, done when the button comes up.
  * A drag that ends where it began copies nothing. Ctrl on the page away from a shape is still a marquee that adds.

## Moving shapes to another page

`shape.transfer_page` takes the shapes from `page`, by default the first page holding them all.

Dragging selected shapes onto another page's tab previews that page after a short rest. Dropping there runs
`shape.transfer_page {page, to, ids, copy?}` as one undo step, which shows that page, without writing either clipboard. The shapes' IDs on the other page
are returned in drawing order and selected there. Move the pointer back over the drawing before releasing to finish an ordinary
move. Ctrl held when the button comes up copies instead, so the key can be pressed or let go over the tab.

* **What stays together.** The transfer keeps each shape's anchor at its paper position, and keeps glue and shape comments within
  the moved selection. A connector not moved stays on its page, with a free end if its target moved.
* **What goes with a shape.** A transfer takes what a copy and a cut take. A container goes with its members. A shape goes with the callouts tied to it and the data graphics that show it. A list of lanes goes with its frame. A connector goes with its labels that are shapes of their own.
* **Containers and lists** of the page the shapes go to take them in as they take pasted shapes. A shape that lands in a container becomes its member, and one in a lane of a flowchart is its lane's. Create from Selection moves shapes to its page the same way but puts each in its lanes by tie, not by its place.
* **Between pages of different drawing scales** a transfer follows the range of eight as a paste does.
  - Within the range, as between two pages that both have a scale, the shapes are as big in drawing units on the other page as on
    the first. They keep their place on paper as one: the middle of their pins follows the ratio, and every shape goes with it.
  - Beyond the range they keep their size and arrangement on paper, about that middle, with the cells a paste writes.
  - A size that cannot be written is left as it is, and the answer says so in `notes`.
* **Layers** come with the shapes, made on the other page where it has none. A layer of the page
  that stands for one of theirs and is locked refuses the transfer.
* **Refusals.** A move is refused, with nothing changed, when a lock keeps one of the shapes or any shape that goes with them (a
  locked layer, Lock Container), in words that say "moved". So is a move of a shape that holds what
  [cannot leave its page](#copy-and-paste). A copy leaves such a shape out, and its answer says so in `notes`.
* **A move lock holds a move.** A move of a shape whose `LockMoveX` or `LockMoveY` is on, or of a shape that goes with it, is refused
  with nothing changed, in words that name the shape. A shape inside a group goes with its group. A copy
  (`copy`) passes the lock and keeps it.
* It is also refused, in words, for `to` equal to `page` or no page, and for a pin that would land past the coordinate limit.
* A page `to` with Auto Size on grows to take the shapes in, in the same undo step.
* A component takes a tag number no other shape holds, which a move has left free.
* A moved off-page reference stays in its pair, and a copied one is in none.
* A copied UML Node, Artifact, Deployment Spec or Component takes the other page's next number of its kind. A moved one keeps its name.

## The system clipboard

### Text on the system clipboard

Egui carries one family at a time on the system clipboard, text or an image; the last asked for wins.

* **Plain text goes there only when the copy is text**: a text field's own Copy and Cut, and a copy the control channel makes.
  That copy puts text alone and no shapes there when the window can set the system clipboard. Where the desktop's own clipboard
  cannot, the window asks the toolkit for it.
* A copy of selected label text puts its rich form beside the plain text.
* **A copy that holds shapes offers no plain text.** What its labels give is **the text of the labels**: one shape to a line, the
  members of a group after it, in the order of the selection. It travels in the HTML and in the shapes' own format.
* **A label is the text the shape shows**: its own `Text`, and when it holds none its master's, with the results
  its fields show and no blank at either end.
  * A shape that holds an empty `Text` of its own shows none and adds no line. So does a shape with no text of its own and none
    from a master, and a shape whose layers are all hidden.
  * Text that `HideText` hides is still the shape's text, and is copied with the rest.
* **Limits.** At most 2,000 shapes and 100,000 characters of labels go into a copy, within 1,000,000 characters and parts of text
  read. Shapes share the text of their master, so what they show is not bounded by what the file holds.
* In a window with no system clipboard of its own (a test), a copy puts the labels' text through egui. Shapes with no text put
  nothing there, and leave what another program put.
* The desktop app puts the shapes there and makes up no text for shapes with none. The copy's pictures go beside
  the shapes.
* **Every text field's Copy and Cut put its text on the system clipboard, and Paste takes text from it**, through eframe's
  `clipboard` feature. The one exception is Copy and Cut of selected characters in the open text box of a shape, which hand the
  system clipboard their rich form too.
* In the browser build too **a copy that holds shapes offers no plain text**. Only a copy that is text, as from a
  text box being edited, offers it.

### Shapes on the system clipboard

In a window with a host for the system clipboard (the desktop app), **Copy and Cut** put one item there at the
end of the frame. It holds:

* the shapes, in the shapes format, under `DiaCraft Shapes` on Windows, `app.diacraft.shapes` on macOS and
  `application/x-diacraft-shapes` on X11 and Wayland;
* the same bytes as the browser's custom format of that type with its map (`diacraft-format.md`, 9.1), when they are at most
  32 MiB;
* the copy's pictures, the EMF among them on Windows as `CF_ENHMETAFILE` after `image/svg+xml`.

**No plain text.** A copy that holds shapes or a picture offers none. The labels travel in the shapes' format, and in the HTML as the
description of its picture.
Plain text comes only with a copy of text alone.

* **A copy too large for the format** goes as a marker of itself. The status bar says the
  shapes stay in this DiaCraft.
* **A put the system cannot take at once** goes on and is waited for without holding the window. Until it ends nothing else is
  claimed, and a paste takes the session's copy where what is on its way holds its shapes. Anything else on its way (the
  characters of a label, a page's picture, the text of Copy as draw.io Diagram or as Excalidraw) is not the session's copy, so a
  paste then reads the system clipboard, after the put.
* Only a definite failure gives the labels to egui's clipboard, and only while no later copy was made. A text field's copy gives
  up a put still waiting.
* **Paste** (the ribbon, the menu, the key) reads the system clipboard without holding the window. It asks only for the
  clipboard's word where it still holds the session's copy, and pastes when the answer comes. Presses meanwhile
  paste with the same answer. A later copy or cut, or another drawing, drops the waiting paste.
* What the system clipboard does not give in time, and that it holds no shapes, are said in the status bar.
* **A Cut** copies first (`edit.cut` with `copy_only`) and takes the shapes off the page (`edit.cut` with `keep_clipboard`), in one
  undo step named Cut. It takes them off only when the host says the system clipboard took them in the shapes format, within 3
  seconds, while they are as they were, in the same drawing, with no later copy, open text box or drag.
* A refusal, a copy that went as text only or cannot leave this program, a later copy or no answer in time leaves them and the
  selection on the page. The status bar says why, and nothing is undone to put them back.
* **The control channel** (its requests, and the input it hands the window) copies, cuts and pastes the session's copy at once. It
  reads nothing of the system clipboard and puts no shapes there.
* **The keys.** On the desktop the window takes the clipboard keys itself, with eframe's `clipboard_shortcuts` off, because a
  clipboard that holds shapes and no text would raise no paste of the toolkit's. Copy and Cut, and every key in a text box, are
  asked of egui as its own events. A paste on the drawing is the window's, and the repeat of a held key does nothing.

### DiaCraft's own clipboard library

In the desktop app a Copy or a Cut of shapes hands DiaCraft's own system clipboard library one **item**. The item
holds the shapes, the pictures and the labels' text, or the text alone for a copy the control
channel made.

* **An item's formats.** An item holds at most 16 formats, 64 MiB each and 128 MiB together. A format that is promised is made
  once: when a program asks for it on X11, and when the item is written elsewhere.
* Windows' `CF_DIBV5` is a standard format of its own (number 17), never a registered name, and no other system has it.
* **Deadlines.** On X11 one request of a paster, a `MULTIPLE` one too, has one budget of 3 s for making what it asks for. Every
  wait for the X server or the Wayland compositor ends by the time of the request that makes it: 3 s for a read, 5 s for a write
  or for opening the clipboard.
  * A server or compositor that has not answered by then gives `the system clipboard did not answer in time`.
  * While a Wayland compositor still holds a read, the next one gives `the system clipboard has not answered an earlier request`.
* On Windows the clipboard is emptied only by the first format that can be put there. A copy of which nothing can be written
  leaves what the clipboard held.
* The window waits 100 ms at most. A write still under way goes on and is polled.
* **When the system refuses.** Where the system refuses the write, or has no client, the window asks the toolkit to put the
  labels' text on the system clipboard as. GNOME's Wayland compositor has no data-control protocol, so it has no
  client.
  * That is a request, not confirmed ownership: the toolkit does not report that the selection took it.
  * A copy the control channel made has no input serial. On a Wayland display without data-control the request cannot set the
    system selection, so another program's selection stays, and the session's copy is the one that pastes.
  * Elsewhere the copy sets the selection as any copy does. The text goes one way or the other, never both.
* Every text field's own Copy, Cut and Paste use the toolkit's clipboard. The browser build has a clipboard of its own.
* The library reads other programs' formats with a cap on their bytes and a deadline. A paste reads the shapes format and the
  browser's custom format of it, and no other.

## The pictures of a copy

### What a picture shows

**A picture is of the copy as it was taken.** A copy keeps a view of the drawing that shares what the drawing
holds:

* for shapes named, a page of those shapes alone with the page's sheet (its scale and layers), the masters, styles, themes,
  colours and faces;
* for a copy with nothing selected, and for Copy Page as Picture, the page and its backgrounds.

No shape the copy does not hold is on the view, so none shows, however it lies between or over the others. A picture asked for
after the drawing changed is the same picture. A member of a group copied alone is carried out of its groups on the view, as a
paste carries it. A copy read from another drawing has no picture.

* **A picture of shapes** is the box of what they draw: strokes, line ends, shadows, text and pictures, cut to their clips. It has a pixel of margin on each side, in whole pixels at 96 to the inch, and is transparent around them.
* **A picture of a copy with nothing selected** is the box of what the shapes of the page and of its backgrounds draw. It is measured as
  for shapes, with guides and the paper left out. It is **on white**, the parts that hang off the page included. Its bitmap has thin lines
  as a page's has.
* **A picture of a page** (Copy Page as Picture) is the page on white paper, as `file.export` writes it, but with the shapes that do not
  print. The clipboard's pictures draw them, and a PNG or a PDF of an export leaves them out (in
  [File commands](file.md)). Its bitmap has thin lines at the drawing's own coordinates, as the export's PNG, and is not snapped to pixels.
* PNG, SVG, PDF and EMF cover the same box.
* **Pixels to the inch.** A window makes the bitmaps of its copy, with nothing selected or of shapes, at the density of the screen it
  stands on: 96 times its pixels to a point, held to 48 to 768. The command line, the control channel, MCP and Copy Page as Picture keep
  96. The PNG, the `CF_DIBV5` and the TIFF say their density, and the HTML gives the size in CSS pixels, 96 to the inch. The SVG, the PDF
  and the EMF keep their true size.
* **The EMF** is in twips, on a reference device of 96 pixels to the inch. So its frame is the true size, whatever the screen's density.
  A shape 2 in by 1 in measures 2 in by 1 in. The text of a run above 12 pt is the exception.
* It is **EMF+ Dual**: EMF+ records beside the GDI records, which a program that reads EMF+ draws instead of them.
* Its GDI records hold:
  * text as text where a GDI font can say it (a run above 12 pt in units of a whole number of twips, and each text record's box
    the cell of its own letters in device pixels). A letter that is not one glyph of its own, such as one the face
    builds from its letter and accent, is a filled outline, and the letters beside it are text;
  * a see-through fill as opaque pieces mixed over what lies under it;
  * a gradient as bands;
  * a round solid line as GDI's own shape output drawn by its LOGPEN, never a path painted for its stroke;
  * every other line, a dashed one included, as its filled outline in one polygon record.

**Bounds.**

* A bitmap is at most 16,384 pixels a side and 16,000,000 pixels, at the density it is made at, refused before it is made: a large copy
  on a dense screen may have no bitmap. What is left out is said, and the vector pictures stay.
* A PDF or an EMF is at most 200 inches a side. An EMF is also within what DiaCraft's own reader may spend on it, and within the EMF writer's caps:
  * 64 MiB and 1,000,000 records;
  * 4,000,000 points in its GDI records, and 4,000,000 in what a reader of its EMF+ records reads;
  * 31 nested clips, holding at most 125,000 points.

  Each is refused whole in its own words.
* Shapes lie within 40,000 inches of the page's corner.
* The pictures of one write of the clipboard take 2 seconds at most in all.
* A picture the renderer cannot finish (its time or its counts) is refused, never given in part. Shapes that draw nothing give
  none.

### The formats offered

After the shapes and the browser's custom format of them, an item offers the pictures, each made when it is asked
for.

| System | Formats, in order |
|---|---|
| Windows | `image/svg+xml`, `CF_ENHMETAFILE` (the EMF of the copy), `PNG`, `CF_DIBV5`, `HTML Format` |
| macOS | PDF (`com.adobe.pdf`), SVG (`public.svg-image`), PNG, TIFF (`public.tiff`), HTML |
| X11 and Wayland | `image/svg+xml`, `image/png`, `text/html` |

* The `CF_DIBV5` is a `BITMAPV5HEADER`, 32-bit `BI_BITFIELDS` with straight alpha, bottom-up, sRGB, its clear pixels clear white.
  The TIFF is LZW with straight alpha.
* **A copy that holds shapes or a picture offers no plain text.** Plain text comes only with a copy of text alone.
* **Size.** Each picture format is at most 64 MiB on Windows and 16 MiB elsewhere, counted in its own bytes. A PNG or a TIFF is not
  held to the bytes of the bitmap it is made from, which a `CF_DIBV5` holds as they are.
* **The HTML holds the picture and nothing else**: the PNG as a data URI, its size in CSS pixels (CF_HTML with its byte offsets on
  Windows, and one zero byte after the document, which no offset counts). The labels are the picture's description, its `alt`, one
  line each. So a program that takes HTML pastes the picture alone, and a screen reader reads the words. Labels that do not fit
  under the cap beside the picture leave the description empty. With no bitmap, or where the PNG as base64 does not fit, there is
  no HTML.
* A bitmap past its pixels is not offered, and the status bar says so. A picture format that fails when it is written is left off:
  the status bar names it and the reason, and the shapes are still copied or cut.
* The control channel's copies put no picture.

### A copy with nothing selected

**A Copy with nothing selected copies the page on view**: every shape of it but its guides, in the shapes format.
It carries the labels and the pictures. A picture is the box of the shapes of the page and of its backgrounds, on white. A paste
into a drawing makes the page's own shapes only. On a page with no shape of its own to copy, even one that shows a background, Copy
cannot run. Cut and Duplicate take only what is selected. A Copy while text of a label in the window is selected stays the label's.

### Copy Page as Picture

**Copy Page as Picture** is the window command **`window.copyPagePicture`** {`page`?}, labelled "Copy Page as
Picture", with no default key. It is also **Copy Page as Picture** on a page tab's menu after Duplicate, which names the tab's
page.

* It puts the pictures of the whole page on the system clipboard **alone**, whatever is selected: no shapes format and no web form
  of it, no labels and no plain text.
* The page is the one named, else the page on view. Any page runs, a background page and a page with no shape of its own too.
  It needs a drawing and a window with a system clipboard; a window with none says so in words.
* **The picture** is the page on white paper with its backgrounds behind it (the page view), as `file.export` draws that
  page. It has the page's size and orientation, 96 pixels to the inch for bitmaps and true size for the vector formats, no guides
  and no grid. It draws what the screen shows: a shape on a hidden layer is left out, and one that does not print is drawn. An
  empty page is a white page.
* **The item** is the with the shapes and labels left out:
  * Windows: `image/svg+xml`, `CF_ENHMETAFILE`, `PNG`, `CF_DIBV5`, `HTML Format`;
  * macOS: PDF, SVG, PNG, TIFF, HTML;
  * X11 and Wayland: `image/svg+xml`, `image/png`, `text/html`.
* The HTML holds the PNG alone, and with no bitmap there is none.
* The bounds on the picture hold. A page of 200 by 100 in has no PNG, no `CF_DIBV5` and no HTML, and the status
  bar says the picture is not offered as a bitmap. Its SVG and EMF are offered.
* In the browser build the item is written as the browser takes it: `image/svg+xml` where it accepts it, `image/png`,
  `text/html`.
* In the browser, a page or a copy with words drawn in the handwriting face waits for that face before its item is written.
  A copy made meanwhile takes its place, and a cut takes its shapes off only
  after the wait.
* **The SVG carries `data-diacraft-picture="page"` on its root element**, which DiaCraft's own paste passes over.
  A paste into DiaCraft takes the EMF or the PNG and makes one picture shape the page's size, and not the shapes.
* The call changes nothing in the drawing and is no undo step. It keeps the session's own copy and bumps the copy count, so that
  the next paste reads the system clipboard, which does not hold that copy.
* The status bar says "Copied page <name> as a picture", then what was left out. With nothing taken it says why.
* **There is no engine twin.** The command line, the control channel and the MCP server write no picture to a system clipboard. A
  program that wants a page's picture uses `file.export` with the page. The control channel runs the window command on a running
  window as it runs the others.

### The EMF of a copy

**The EMF of a copy carries EMF+ records beside its GDI records** (EMF+ Dual), in the form of the reference
application's own copies, so that a program that reads EMF+ keeps every line's exact look. The reference application's Ungroup
reads only the GDI records, so a line that needs a geometric pen is its filled outline there, and the EMF+ records
keep its real pen.

Each item's EMF+ records go in `EMR_COMMENT` records just before its GDI records. A program that reads EMF+ draws them and passes
over the GDI records. One that does not draws the GDI records, which are the whole picture; with the option off, the file is those
records alone, byte for byte.

* **The start and the end** are the reference application's:
  * the EMF+ header alone (Dual, always at **96 dots to the inch**);
  * the prologue;
  * a comment that sets the page unit, the pixel offset and a clip of the picture's frame, and ends in `GetDC`;
  * a first GetDC section that only resets the clip;
  * at the end, a comment that resets the clip to an infinite region and ends the EMF+ records.

  PowerPoint and the reference application size an EMF+ picture by 96 divided by its `LogicalDpi`. A fixed 96 pastes a picture or
  a label at its true size at every display scale, and because nothing is measured in it, the picture keeps its size.
* **Each item is in a frame.** Its comment opens with `Save`, the text hint, anti-aliasing (`0x0009`), the interpolation mode and
  its world transform. The next comment closes it (two world transforms and `Restore`). An item's points and widths are in
  **inches**, or in EMUs when its pen is dashed, mapped to the reference device's pixels by that transform.
* **A fill** is a path and `FillPath` of its own colour; a see-through one is blended once in its own colour.
  * A fill by odd crossings, and a convex one, keep their path.
  * Any other non-zero fill is written as the path library's union of it, which odd crossings fill alike, because an EMF+ path has
    no fill rule.
* **A line** is its path drawn by one pen of its width (not rounded). The pen has the line's own start and end caps (left out when
  both are flat), its join, its mitre limit, a dash offset of 0 and its colour with its alpha. A mitre is `MiterClipped`, which
  bevels past the limit as DiaCraft draws it. The pen flags are the reference application's: `0x8E` round, `0x98` flat with a
  mitre.
* **A dashed line** with butt or round caps, no offset (or a whole number of patterns) and a width of at least a pixel is its own path. Its pen holds DiaCraft's dash pattern in widths of the pen (`LineStyleCustom`, `0x1B8` flat, `0x1EE` round).
  * Under round caps each mark's entry is the mark plus a width, and each gap's the gap minus a width, because the players draw the
    round dash cap inside the entry. So DiaCraft's line pattern 2 writes 8 and 4 under both caps, and a gap not longer than the width keeps figures.
  * Any other dashed line is its dashes, as figures of one path. A line cut to the picture is its dashes too.
* **Text stays GDI, in GetDC sections**, as the reference application writes its own. There is no EMF+ text, and both kinds of
  program draw each label once.
* Pictures, gradients, a non-zero fill the union cannot make, and a path past 7,277 points are GDI only, in such sections too.
* **A section** is an item with a frame in the identity. It saves, resets the clip, and sets the units, the origin, the text
  alignment and the clips in force again, because a program that reads EMF+ passed over them. Without that, a section's picture
  lands 15 times too far and too large.
* **A clip** is an EMF+ `Save` and `SetClipPath` (its path in pixels) before its GDI clip, and `Restore` before its GDI restore,
  the item open closed first. A clip whose path passes 7,277 points makes every item under it GDI only. A Dual file holds at most
  31 clips in force, and past it is refused in the words "the EMF picture would nest more than 31 clips".
* DiaCraft's own reader reads every Dual file the writer gives as its EMF+ half, never its fallback.
* **A run of text above 12 pt is written in units of d twips**, d a whole number. The reference application's Ungroup reads no font
  height above 240 logical units, which are 12 pt in twips, so a label above 12 pt would come out of it as 12 pt.
  * The run's font, reference point and advances are in units of d twips, between two viewport extent records. Its font is made
    again after each change of the map, so every other record stays in twips.
  * The size is exact for every whole point size from 13 to 240 pt, and every half point size from 12.5 to 120 pt. Other sizes
    miss by at most 0.35 pt up to 180 pt, and 2.5 pt up to 1,200 pt.
  * Above 1,200 pt the text is written in twips, and still reads 12 pt after that Ungroup.
* **Each text record's `Bounds` is the cell of its own letters in device pixels**, whatever the run's units:
  * along the baseline, from the reference point over the record's advances;
  * across it, from the face's ascent above the baseline to its descent below;
  * turned with the text, from the floor to the ceiling of its corners in pixels, not clamped to the picture.

  The reference application's Ungroup places the text by this field, which other programs ignore. The reference point, the text
  alignment and every other byte are as for any run. After that Ungroup a label still stands about half an em right of where the
  picture drew it, as the reference application's own labels do.

### Lines in the GDI records

**A line or outline in the EMF of a copy is a GDI shape record, never a path painted for its stroke.** A program
that turns a metafile into shapes may keep every `EMR_FILLPATH` and silently drop every `EMR_STROKEPATH` and
`EMR_STROKEANDFILLPATH`, so the writer writes none of those two.

* A closed filled-and-outlined figure of straight lines is one `EMR_POLYGON16`, with the brush and the pen selected. Curved or
  multi-figure fills keep `EMR_FILLPATH` and then an outline record per figure.
* A line or open outline is `EMR_POLYLINE16` (`EMR_POLYLINE` when a point needs 32 bits), and a curve `EMR_POLYBEZIER16`.
* A shape painted for its pen alone selects `NULL_BRUSH` first.
* Only a round solid line keeps a pen, a LOGPEN. Every other line is its filled outline.

**In the GDI records of a copy's EMF, a line that needs a geometric pen is its filled outline.** The reference
application's Ungroup reads only the GDI records of a Dual EMF, and drops every shape drawn there with `EMR_EXTCREATEPEN`. Its own
dashed line is a fill of its dashes' outlines, which comes through its Ungroup as one filled shape.

So an opaque line of one colour with a flat or square cap, a mitre or bevel join, or any dash pattern (whatever its caps) is
written as the area it covers:

* the line's path, or all its dashes laid out as lays them, as the open figures of one path;
* stroked by the renderer's own stroker, by the line's width, caps, join and mitre limit, within a quarter of a twip;
* made free of overlaps by the path library's union under the non-zero rule, within the budget of the unions: 4,096 path
  elements read by one, 2,000 unions and 400,000 elements in one picture. Past it, or when the library refuses, the stroke is
  written as it is;
* flattened within a quarter of a twip and rounded to whole twips;
* in **fixed bytes**: no repeated point and none on the straight line through its neighbours, each figure from its point of least
  y (then x), outer edges clockwise and holes counterclockwise, the figures in the order of their first points.

It is **one record**: `EMR_POLYGON16` for one figure, `EMR_POLYPOLYGON16` for more (`EMR_POLYGON` and `EMR_POLYPOLYGON` past 16
bits). It has `WINDING`, a solid brush of the line's colour and the stock `NULL_PEN`, a live pen deleted first. Past 16,000 points
it is a path bracket of all its figures filled by `EMR_FILLPATH`, because a hole written apart from its outer edge would be filled.

* A line whose caps and join are all round, and that has no dashes, keeps its LOGPEN (`EMR_CREATEPEN`) and its points records. A
  fill held for it keeps the one `EMR_POLYGON16` of the two. Any other line under a fill is two shapes, the fill and then the
  outline.
* Under a round or square cap, a dot of a solid line is written 2 twips long about its middle, along its direction, in a points
  record and in an outline alike. A dot is an open figure that has a length and whose points all round to one twip. A closed
  figure and a figure of no length are kept as they are.
* No `EMR_EXTCREATEPEN` and no `EMR_SETMITERLIMIT` is ever written.
* A see-through or gradient line is the same outline, filled as a see-through fill or a gradient is.
* A dashed line's dashes count 4 points each before the outline is made, and the line's path points too. Past the points left
  the picture is refused in the words "the EMF picture would hold more than 4,000,000 points".
* The outline as written is what a see-through fill above it is cut over.
* A restore, and a GetDC section, select `NULL_PEN` and `NULL_BRUSH` again when they are needed. A restore brings back the objects
  selected at its save, and a program that reads EMF+ starts a section in its own state.
* **The cost.** Once a program breaks the picture into shapes, such a line is a filled shape, not a line, so its width, caps and
  dashes do not edit as a line's. The reference application's own dashed copy is the same. The EMF+ records keep the real pen,
  so a program that reads EMF+ draws the line itself.

**A dashed line in the EMF of a copy is its dashes**, laid out as the renderer lays them out for the PNG: the
pattern, its offset, and an odd pattern repeated as SVG repeats it. The dashes become one filled outline.

* Each figure's dashes are in the order they lie along it. A dash that runs through a closed figure's start is one joined piece
  there.
* No pen of the EMF's own dash style is written, because some programs draw such a pen solid.
* A fill under a dashed line is written alone, then the dashes.
* A line of more than 20,000 marks and gaps, the most the renderer draws, is laid out only where it crosses the picture, its dashes
  kept in step. With more than that inside the picture it is drawn solid. So a line that starts far outside the picture, or has very
  short dashes, costs no more than the picture holds.
* Under a round or square cap, a mark shorter than 2 twips (a dot) is written 2 twips long, and the gap after it as much shorter,
  so its ends round to two points and every program draws its cap. Under a flat cap the pattern is kept.
* These are the GDI records. The EMF+ records beside them give most dashed lines one pen of DiaCraft's pattern instead.

### See-through fills in the EMF

**A see-through fill in the EMF of a copy is opaque pieces, each its colour mixed over what lies under it.** Some
programs draw nothing of a clipped `EMR_ALPHABLEND`, so a see-through fill written that way shows only its outline.

* The writer keeps what it has drawn in drawing order: fills, lines, opaque gradients, pictures, and the clips they were drawn
  under.
* It cuts a see-through fill from the top down with the path library's intersections and differences: one piece over each opaque
  thing under it that it covers, and one over the paper, mixed over white. A page's paper is drawn first, so over a page it is
  mixed over the paper. A thing whose outline does not meet the fill's, neither holding the other, costs no boolean, though
  their boxes overlap.
* Each piece is filled with the colour laid over what is under it, source over destination. Each channel is
  (a × c + (255 − a) × under) / 255, rounded to the nearest.
* A fill over another see-through fill is mixed over the first's own mixed colour.
* Over an opaque gradient a piece is the gradient of the colour laid over each stop. A see-through gradient is its bands, each cut
  the same way. Its own bands meet edge to edge and never overlap, so no band is cut over another of them.
* Text under a see-through fill is drawn again over it, clipped to it, in its colour with the fill's laid over, so a label under a
  see-through shape stays legible.
* A picture has no one colour to mix over: the piece over a picture alone keeps the clip and blended pixel.
* **Caps.** 64 pieces to a fill; 2,000 booleans and 400,000 path elements read by them in one picture; 4,096 elements in one
  boolean; 250,000 elements and letters kept of what was drawn; 4,096 runs of text drawn again. Past one, or when the path
  library refuses, a fill is one piece of its colour over white, and the picture is never refused for it.

**Known limits.** The size and place of labels after the reference application's Ungroup were measured on byte variants of
DiaCraft's copies (12.05 to 200 pt, the place at 12 pt). The place above 24 pt is not measured, and text above 200 pt is not
tested.

## The browser build's clipboard

**The browser build's Copy and Cut** hand the page the shapes and the pictures as X11 and Wayland have them,
in the browser's types:

* the shapes, as the web custom format `web application/x-diacraft-shapes` (the desktop's map and numbered format are the
  browser's own business and are left out);
* `image/svg+xml`, `image/png` and `text/html`.

**A copy that holds shapes offers no plain text**: its labels travel in the HTML and in DiaCraft's own format. Plain text is
offered only when the copy is text, as from a text box being edited.

* **The events.** The web runner runs the frame inside the browser's `copy` and `cut` events. The page sets the event's HTML,
  which every browser writes, over plain HTTP too.
* In the same user action it writes one item through the asynchronous Clipboard API, holding each type
  `ClipboardItem.supports` accepts (the three sure types, HTML and PNG, where a browser cannot say). That item takes the event's
  place where the browser lets it.
* **The HTML carries the copy's mark**: `data-diacraft-copy`, sixteen hexadecimal digits on the first `div` of the fragment. A
  copy with no HTML gets one that holds the mark alone.
* The shapes count as put there when the custom format was written, or when the marked HTML was. So a Cut takes them off once
  either is there, and a browser with no custom formats still pastes them in the tab that copied them.
* A Copy from the ribbon or a menu has no event: the item alone is written, within the click's user activation. A refusal leaves
  a Cut's shapes on the page.
* A part the browser does not take is not offered and not said. One whose write failed is said it.

**The browser build's Paste** reads in the order over the browser's MIME names: DiaCraft's shapes,
SVG, PNG and the other pictures, HTML, rich text, plain text. Each is held within its cap before it is copied into the program. A
web custom format of another type, and files named by their paths, are not read.

* **The keyboard's Paste** is the browser's `paste` event. The page takes its plain text, HTML and picture files while the drawing
  has the keys. The event goes no further, so egui never pastes it again.
* While a text field has the keys, its paste stays the field's. The page keeps the event's data for the open text of a shape.
* With the window's own published copy there by its mark, the window's copy is pasted.
* With another copy's mark, nothing readable, or a browser that already lets the page read its clipboard, the custom format is
  read through the asynchronous API (the browser may ask the person first). The event's data is taken when that gives no shapes
  or is refused.
* Otherwise the event's data is taken.
* **The ribbon's and the menus' Paste** read the asynchronous API alone. A refusal is said in words ("the browser did not let
  DiaCraft read it"), and a browser without one pastes the window's own copy.
* One paste reads one clipboard: the event's data and the asynchronous read are never both pasted.

## Text copy

`text.copy` gives what a copy of selected label text offers: the plain text, Rich Text Format made from the `Character` and
`Paragraph` rows of the runs the range covers, and an HTML fragment of the same runs. The window's text box puts these offers on
the system clipboard.

* **What is copied.** The characters of the text the shape shows (its own, or its master's), and **the value a field
  shows when the selection covers its place**. That is a field between two characters selected, and a field at the very start or
  end of the text when the selection reaches that end.
  * A range with no characters offers nothing.
  * `text.copy` with no range is the whole text, fields with their values, also where the text is fields alone and has no
    characters for a range to name.
  * A control character other than a line feed and a tab, and U+2029, which draw nothing, are left out.
* **What the rich offers keep.** The cells are read as the renderer and the ribbon's controls read them.
  * Of each run: font, size, colour, bold and italic. Underline and line through, each single or double. The letter case (all
    capitals, initial capitals, small capitals) and raised or lowered letters.
  * Of each paragraph: alignment, reading direction, indents and space before and after. Line spacing, tab stops and bullet.
  * Of the block: the default tab distance.
  * A paragraph has the format in force where its line feed stands.
  * `HorzAlign` 0 of a right-to-left paragraph is its right, and 2 its left. Its indents mirror the same way.
  * A bulleted paragraph is an item of a list, so that the other program shows its own mark and goes on with the list. A list ends
    at a paragraph with no bullet. A mark of the person's own (`BulletStr`) goes with it.
  * A mark takes the face (`BulletFont`), size (`BulletFontSize`), colour and, for the other six marks, character of the table
    as the drawing shows it.
  * The plain text holds the stored characters, with no marks.
* **Budgets.** For a selection of more than 100,000 characters, one that uses more than 4,096 `Character` rows,
  `Paragraph` rows or `Tabs` rows, or an offer past 8 MiB, the plain text stands alone, and `notes` says why.
* **Rich Text Format.**
  * A header with `\ansi\ansicpg1252\deff0\uc1`, a font table and a colour table.
  * Where a paragraph is bulleted, a list table and a list override table (`\listtable`, `\listoverridetable`). There is one
    list for each mark with its face, size, colour and indents.
  * `\deftab` where the default tab distance is not half an inch.
  * Then each paragraph: `\pard\plain`, `\rtlpar` where it reads right to left, and `\ql`, `\qc`, `\qr`, `\qj` or `\qd`.
  * After them, only the words that are not the default ones:
    * indents `\li`, `\ri` and `\fi` (and `\lin`, `\rin` right to left), and space `\sb` and `\sa`;
    * line spacing `\sl` with `\slmult1` (a multiple of the font's line, 120 percent being one line) or `\slmult0` (an exact
      height);
    * tab stops `\tx`, after `\tqc`, `\tqr` or `\tqdec`.
  * A bulleted paragraph also has `\ls` and `\ilvl0`, and a `\listtext` group of the mark before it.
  * One group for each run: `\f`, `\fs` in half-points, `\cf`, then `\b`, `\i`, `\ul`, `\uldb`, `\strike`, `\striked1`, `\caps`,
    `\scaps`, `\super` or `\sub`.
  * **Initial capitals** have no word, so the letters are written as they show.
  * `\par` between paragraphs, none after the last.
  * Every character past ASCII is `\uN?`, two for a character past the basic plane. `\`, `{` and `}` are escaped, a tab is `\tab`
    and a break inside a paragraph `\line`.
  * A font's name is held to 128 characters, and loses its control characters and `;`.
* **HTML.** A `p` for each paragraph (`dir="rtl"` where it reads right to left) and a `span` for each run, with inline
  styles alone, and `br` for a break and for an empty paragraph.
  * Indents, space and line spacing are `margin`, `text-indent` and `line-height`; tab stops are `tab-stops`, which word processors
    read and browsers do not, with `tab-size` where the default distance is not half an inch.
  * A run's line through, capitals and small capitals are `text-decoration`, `text-transform` and `font-variant`; a raised or
    lowered run is inside `sup` or `sub`. Where the line under and the line through differ in being double, the line through has a
    `span` of its own.
  * Bulleted paragraphs are `li` in a `ul`, with `list-style-type` `disc`, `circle` or `square` for the first three marks, and the
    mark's characters for every other. A browser shows those; some word processors show their own mark instead. The list begins
    again where the mark, its size or the direction changes.
  * A list item has the paragraph's space, its indent at the start of the lines (a quarter inch where it has none) and the face,
    size and colour of its mark. CSS adds adjacent spaces as the larger one, where the drawing adds them.
  * A paragraph with a tab, two spaces together, or a space at an end of a line inside the copy is a `pre`. DiaCraft's own paste
    reads HTML before rich text. It keeps white space in a `pre`, and in an item of a list with DiaCraft's own mark whose style says
    `white-space:pre-wrap`. In a list of another program a run of spaces is one.
  * A single space at the start or end of the whole copy only sets `white-space:pre-wrap`. That paste trims the two ends, and many
    programs show a `pre` as a block of code.
  * All text is escaped. A font's name keeps its letters, digits, spaces, `-`, `_` and `.` only.
* **For the window**, the same core takes the page, the shape, what the text box holds and has not sent, and the range in the
  characters of the text as edited, and returns the three offers.

**What the window writes.** Copy and Cut of selected characters in the open text box put one item on the system
clipboard. That covers the keys, the browser's own copy and cut, and Home > Copy and Cut.

* On a desktop the item is Rich Text Format, the HTML of the same runs and the plain text:
  * Rich Text Format under `Rich Text Format` on Windows, `public.rtf` on macOS and `text/rtf` on X11 and Wayland. **On Windows it
    ends with a NUL.**
  * HTML under `HTML Format` on Windows, with its header of byte offsets, `public.html` on macOS and `text/html` on X11
    and Wayland, as a document that says it is UTF-8.
* In the web app, which has no type for rich text, the item is HTML with the plain text.
* The characters are those of the box as it stands, with what was typed and not sent. A character the drawing drops is not among
  them, and a selection of nothing the drawing stores writes nothing.
* The box works as for any edit. A cut takes the characters out of the box, and the change goes to the drawing with the rest of
  the edit, as one step of Undo. A copy sends nothing.
* **A box that has no shape until its text is sent** offers the same forms, read on a copy of the drawing in which the shape is
  made. The drawing itself is not changed: no shape, no undo step and no `ID` used. Where that copy cannot be made, the plain text
  alone is copied.
* **A label of fields alone** holds no characters in the box. All of it is selected as the box opens and after Select All, until a
  click in the text, a caret key or typing. Copy then gives the values the fields show, in every form, and Cut takes the fields out
  of the shape's text at once, in one step of Undo, and leaves the box open. Fields that show nothing are neither copied nor cut.
* A paste on the drawing after such a copy takes what the system clipboard holds, not shapes copied before.
* Where the system clipboard does not take the item, or the window has none of its own, the plain text goes through the toolkit.
  Nothing says that the formatting was left out.
* Past one of the budgets the item holds the plain text alone, and the status bar says why.
* The Font box, the ShapeSheet's cells and every other text field copy plain text alone.

## Pasting from another drawing or program

### Shapes between drawings

The copy in the shapes format (its bytes: `diacraft-format.md`, section 9) holds:

* the shapes copied, with everything inside them;
* the `Connect` rows between two of them (an end glued to a shape left behind is a plain point);
* the masters they are instances of, and the pattern masters their formulas name by `USE()`;
* the styles those reach, and the colour table entries and face names their cells name;
* the page's size and scale cells, with the type of its scale, and the rows of the layers they are on. A paste reads the scale from
  them;
* their pictures, a picture shown by several shapes once;
* the documents of the embedded objects among them, each once, and the addresses of linked objects and linked pictures;
* the values that they have in the drawing's simulation, with the names of the resources they need.

Nothing else of the drawing goes: no other shape, master, style, layer or picture, no comment, theme or document setting, and no
other part of the package. No relationship or format data that names the drawing's file goes either, `.odg` style names and held values among them.
Two things of an `.odg` do go with a shape: the hyperlink round it, and the
links, bookmarks and reference marks among its words. A
copy past 64 MiB, and one of more than 20,000 parts, such as different pictures, cannot be written and stays with its session. So
does one with an object that has no picture and whose document the drawing does not hold. At most 50,000 shapes.

* **Documents past 64 MiB stay behind.** Another drawing then gets the pictures of the objects, and the status bar says so.
* **An ActiveX control goes as its picture.** Its bytes stay in the drawing.
* **An object of an `.odg` goes as its picture.** So does one that the shape holds only as markup of the file, without the object.
* **A web page gets no document and no address.** The copy that a web page can read holds the picture of each object. Shapes with a
  linked picture, or with an object that has no picture, are not offered to a web page.

A paste of shapes from another drawing brings what they use, in the same undo step.

* **Masters** by [the match of masters](stencils.md): the drawing's own master that is the same is used. Else the master is added under a free
  `ID`, with its styles, colours, faces and pictures. A pattern master named only by `USE()` is the drawing's master of that name,
  in any letter case, when it has one. A `USE` that finds no master of the drawing adds the copy's
  master, even beside a master of the same name or `BaseID`. A master that was changed in either drawing is another master, so it
  comes in beside the drawing's, and the pasted shapes look as they did.
* **Styles** by name and definition, **colours** by colour and **faces** by name, each added where the drawing lacks it.
* **Layers**. A shape joins the drawing's layer that stands for its own, made with its settings when
  there is none. A locked layer takes no member.
* **Embedded objects.** A document the drawing holds already with the same picture is used. Another is added under a name no part
  has, with the picture that stands for it. The answer's `notes` and the status bar say once for a paste that the whole document
  came along, and not only its picture. A linked object and a linked picture keep their address. A drawing in any format takes
  them: a `.vsdx`, an `.odg` and a `.diacraft` hold the document.
* **Pictures.** One the drawing holds already is used. Another is added under a part name no picture has, within
  A picture past the pixel cap refuses the paste.
* A formula that names a shape not copied, by `ID` or by name, or names `Pages[..]`, `Masters[..]` or `Styles!`, is the
  constant of its cached value.
  * A copied shape with no name of its own, read by its master (`Boxy.1!Width`), is a shape copied. The formula reads its copy, as
    in the same drawing.
* **Simulation values** by scenario name and resource name.
* Themes are not copied: themed cells read the page's theme.
* A refused paste changes nothing.

**A system paste takes what the system clipboard holds.**

* The session's copy stands in for it only when it is that very copy: the shapes the window put there and the clipboard took, or
  the shapes last read from it, with no copy or other drawing after them. The same shapes found there again are then pasted from
  the session, a step on.
* Other shapes replace the session's copy and are pasted.
* Something that is not shapes, and an empty clipboard, paste nothing.
* A clipboard that does not give what it holds is said, and nothing is pasted.
* Only where there is no system clipboard to ask is the session's copy pasted.
* Shapes that cannot be read (damaged, cut short, larger than the format allows, or of a later version) are refused in words, and
  neither the drawing nor the session's copy changes.

Between two drawings open in one window a copy goes in the shapes format too, and the newest copy is the one pasted.

### Another program's data

**What another program's data becomes.**

| Data | What it becomes |
|---|---|
| SVG | Editable shapes |
| A diagram's XML, as text or in HTML | Editable shapes |
| A scene's JSON, as text or in HTML | Editable shapes |
| A Mermaid flowchart, sequence diagram or class diagram, as text or in HTML | Editable shapes |
| EMF, WMF, PNG, JPEG, BMP and GIF | A picture of the bytes as they are, judged by the bytes as Insert, Pictures judges them. A GIF keeps its bytes, and its first frame is drawn |
| A device-independent bitmap, and a TIFF | A picture of a PNG made from their pixels |
| HTML | Its text with its formats, else the first picture inside it |
| RTF and plain text | A text box of the text, rich text with its formats |
| A list of files | Its pictures. A drawing is offered, never opened by the paste |

A command with the content received, `edit.paste_external {page, x, y}`, puts it on the page. It is enabled only after a window
has received something. Another answer of the system clipboard, or another drawing, takes it away. The session's own shapes copy
is not changed, and is not taken for what the system clipboard holds.

**Refusal.**

* A format that is broken, over its budget or past a limit is refused in words, and the paste ends: no lower format takes its
  place.
* A format that holds nothing to paste lets the next one be tried. That is white space, HTML with only a link to a picture
  elsewhere, or rich text in a code page not read. When none gives anything, the window says why.
* **A format that cannot be pasted in the form a paste makes of it is passed over**: an SVG with content that has no editable
  form, alone or inside HTML. The next format is tried, and its words are said only when no format is pasted.
* **The Windows metafile handle** (`CF_ENHMETAFILE`, read as the EMF it holds) **is passed over alike when it cannot be pasted.** That is when the handle cannot be read, when its EMF is larger than the 64 MiB a picture may have, or when the check of the EMF refuses it. The next format is tried, such as the PNG a program offers beside it. Its words are said only when no
  format is pasted.
* An EMF or WMF under a registered or MIME name is refused as above.
* Of several passed over, the first one's words are said, before the note of a format this build does not read.
* A refusal or a superseded read changes neither the drawing, the selection nor the history.
* **Nothing is fetched, and nothing pasted is run.**

**Caps**, read before anything is decoded:

| Data | Cap |
|---|---|
| SVG, HTML and RTF | 16 MiB. HTML whose text is taken: 4 MiB, but HTML whose text is a diagram's XML or a scene's JSON: 16 MiB |
| Plain text | 800,008 bytes and 100,000 characters. Text that is a diagram's XML: 16 MiB. Text that is a scene's JSON: 64 MiB |
| Pictures | 64 MiB and 64 megapixels; a bitmap 40 megapixels and 16,384 a side |
| A list of files | 1 MiB and 64 files, with 128 MiB of pictures between them, a compressed one counted unpacked |

**Text** is decoded by its byte order mark (UTF-16), or as UTF-8. CR LF and CR become LF. The NUL that ends a
Windows text, and other characters a label cannot hold, are left out.

**Windows' HTML Format** is read by its header's byte offsets, each checked against the bytes there are, and in
order. The fragment must be UTF-8. The paste is the text as it reads, by the bounded reader of draw.io's labels, which reads
every character name of HTML; a `script`, a `style` and the head are left out. Its formats are read.

* Where there is no text, the paste is the first `img` whose address is a `data:` address of a picture in base64.
* Beside text that picture is left out, and the paste says so.
* The HTML of DiaCraft's copy of shapes holds a picture of them and their labels: a paste takes the picture.

**Rich text** gives its characters and its line and cell breaks: `\par`, `\line`, `\tab`, `\uN` with its fallback,
`\'hh` in Windows-1252, the quotes, dashes and bullet, and its formats.

* Font and colour tables are read; style, information, picture, object, header, footer, note, field-instruction and `\*`
  destinations are left out. So are hidden words (`\v`) and deleted ones (`\deleted`).
* At most 256 groups deep.
* A byte above ASCII in another code page or character set is not guessed: the rich text holds nothing, and the plain text beside
  it is taken.

**Files** of this computer only: a `file:` address with no host or `localhost`, and a `DROPFILES` path from a
drive or the root. Network paths and other schemes are counted, and never resolved.

* Pictures, SVG and SVGZ files among them, are read within the budgets of Insert, Pictures. An SVG, TIFF or BMP that is not
  drawn is said.
* Other files are counted.
* A drawing (by its extension, every type File, Open takes) is named. When no picture is there, the window asks whether to open
  the first drawing. Open puts it in a tab of its own, and the drawings that are open stay open.

**Bitmaps and TIFF** are decoded to straight RGBA and kept as PNG.

* A bitmap's alpha is its header's alpha mask (CF_DIBV5). It is opaque without one, and where the mask's bits are clear
  everywhere.
* Masks repeated after a later header are passed when the bytes there are those masks. A version 5 header's colour profile that
  stands between the header (or its colour table) and the rows is passed, the rows then following it.
* A TIFF is decoded by the reader the page draws with, its first page alone. It takes these forms:
  * gray of 1, 2, 4, 8 or 16 bits and RGB of 8 or 16, uncompressed or compressed with LZW, PackBits or Deflate. Alpha may stand
    beside 8 or 16 bits, and premultiplied alpha is divided out;
  * colors from a palette of 1, 2, 4 or 8 bits;
  * black and white with fax compression: Modified Huffman, Group 3 in one dimension and Group 4;
  * gray, RGB and YCbCr of 8 bits with JPEG compression, in strips or tiles.

  Another form is kept as it is and drawn as a placeholder.

**Place.** At the place asked, the middle of what is pasted goes there. With none, it goes to the middle of the
page. A further paste of the same content with no place goes a step right and down of where the paste before
put it.

* **A text box is as large as its words**. The words are measured as they are drawn, after the box has its text and
  their formats, so another face, bold and larger letters count.
  * It is as wide as its longest line and as high as its lines, with the margins of the text block. It is never narrower or lower
    than one letter with them. An empty line at the end counts as a line. Blanks at the end of a line take no room.
  * It is at most 8 in wide, or four fifths of the page's width where that is less, and 1 in on a page too narrow for that. A
    longer line breaks there. It is at most four fifths of the page's height.
  * The size is on paper, whatever the drawing scale, and it is written as plain numbers. The box does not grow with words typed
    later.
  * Words that cannot be measured get a guessed box, from the number of their letters.
* Several pictures of a list step by it each.
* It is one undo step. A paste that adds nothing is no step.

**The order** of the formats tried, after DiaCraft's own:

1. SVG;
2. EMF;
3. WMF;
4. PNG;
5. a device-independent bitmap (Windows' `CF_DIB` or `CF_DIBV5`, the one listed first);
6. BMP;
7. TIFF;
8. JPEG;
9. GIF (`image/gif` on Linux and Windows; below the other pictures, because a GIF holds at most 256 colours);
10. HTML;
11. rich text;
12. plain text;
13. a list of files.

* **The program that copied says by its order whether words or a picture are pasted**. Only HTML, rich text and
  pictures count, in the order in which the clipboard lists them. A picture is any picture format listed, also one that is not
  read.
  * Where HTML or rich text that holds words is listed before the first picture, its words are asked for first and pasted.
    Else the order above holds, so a clipboard that lists a picture first gives a picture, as the cells of a spreadsheet do.
    Plain text decides nothing.
  * HTML that holds only a picture, or a link to one, holds no words, and the next format of the list is looked at. HTML that
    holds a diagram or a scene keeps the order above.
  * Where both hold words, the rich text gives them. A broken rich text gives way to the HTML beside it.
  * A browser lists pasted files after the text formats, so it gives no order of the program that copied: there a picture that
    is there counts as listed first.
* **A list of files that holds a picture file is tried before the plain text and the pictures**, so that the picture a person
  copied from a file manager is the one pasted. A list that holds no picture file keeps the place above, and the names beside it
  paste as text.
* Only the format taken is read.
* **On Windows the metafile handle `CF_ENHMETAFILE` is read as the EMF it holds.** Its size is asked first, so that more than
  64 MiB is never read; its bytes are copied, and the handle is left the system's. It is read after an EMF under a registered or
  MIME name and before WMF and PNG. So a picture copied in another Windows program pastes as its vector EMF, and not as the PNG
  listed before it.
* The old metafile handle (`CF_METAFILEPICT`) is not read, and is named only when it is offered alone.
* An EMF or WMF under a registered name is read as its bytes.

**The formats of pasted words.** The words of rich text and of HTML keep their formats, in a text box and in the
shapes selected. Plain text, and
Unformatted Unicode Text of Paste Special, give words alone.

* **Where.** With nothing selected, a text box as large as the words in their formats. A shape selected keeps its
  size.
* **Of the letters:** face, size, colour, bold, italic, underline and line through, each single or double, letter case (all
  capitals, small capitals, and initial capitals from HTML), raised and lowered letters. A face the computer lacks keeps its
  name. What the source does not name, and a colour it leaves automatic, is that of the place.
* **Of the paragraphs:** alignment, reading direction, the three indents, the space before and after, the line spacing, and the
  tab stops. A stop in rich text is `\tx` after `\tqc`, `\tqr` or `\tqdec`; in HTML it is the `tab-stops` of a word processor.
  HTML gives only the space that it says, not a browser's default.
* **Lists.** The sign of a bulleted or numbered item is words of the paragraph, with a tab after it, and the paragraph's `Bullet`
  is 0. A sign of a symbol face is the mark it draws, or a round dot.
* **DiaCraft's own copy** is the exception. Its rich text and its HTML carry a mark of its own (`\*\diacraftmark`, and
  `data-diacraft-list`), with which a list is read back as the bullets it was.
* **Left out**, with one note: a picture or an address among the words. A link gives its words. A table gives a paragraph for each
  row and a tab between cells.
* **Where a picture among the words was**, one blank stands, so that the words beside it do not run together. None is added beside
  a blank or a line end that is there, or at the start or the end of the text.
* **Limits.** Past 1,024 stretches of formats the words come plain, and a note says so. The caps on bytes, characters and depth
  stay.

**Words pasted into the open text.** The box takes the plain words. They then take their formats
 as part of the edit, with no undo step of their own.

* The desktop app reads the system clipboard for the formats.
* The browser version reads what the page's paste event holds: its HTML, rich text and plain text. It reads no picture and no file
  beside the words, and asks the clipboard nothing.
* Words that are not those the box took are another copy's, and stay plain.
* **Shift+Command+V on a Mac** pastes the plain words into an open text, read as Unformatted Unicode Text of Paste Special reads
  them. With no text open, the keys are Paste Special's.
* **Ctrl+Shift+V on Windows and Linux** is Align Text Bottom, also in an open text, and pastes nothing. The browser version drops
  the paste that its page raises for those keys.

**One snapshot.** The clipboard's change count is taken before the formats are listed, and compared after the
one taken. So other data under the same names counts as a change. A change refuses the read. The whole read ends within 3 s.

* Windows and macOS keep the count.
* On X11 it counts the changes of the clipboard's owner that the XFIXES extension tells of, one owner claiming it again too.
* On Wayland it counts the selections that the compositor tells of.
* Where a system tells nothing, the names listed are compared, and each paste reads the clipboard afresh.

**SVG data becomes shapes**, groups and text, taken as a copy of another drawing's. A copied
SVG *file* is a picture.

* The middle of their box goes at the place asked, or at the middle of the page. They have their size on paper (96 CSS pixels to
  the inch), on a page of any drawing scale, in one undo step.
* An SVG inside HTML is pasted the same way.
* Bytes that are no SVG, and an SVG that draws nothing, let the next format be tried.
* **What diagram programs write is read.** A `switch` with web content (`foreignObject`) and a fall-back beside it is drawn by the
  fall-back; web content with nothing to fall back to has no shapes. A font name the grammar does not take (`3of9`, `A&B`) is read
  up to its first comma.
* **Raised and lowered letters** stay in their text as superscripts and subscripts. Such a run is 0.5 to 0.8 of the size of the
  text round it. By its `dy` and its `baseline-shift` it stands 0.05 to 0.35 of that size below the line, or 0.2 to 0.65 above.
* A `dy` that comes back to the line stays in the text, and so does a move to the side of less than half a letter's size. A move
  of 0.15 of that size or more to the right puts a space into the text, unless one stands there. An `x`, a `y` or a longer move
  starts a label of its own. Other letters off their line are drawn on it, and that is said.
* **A dashed line** takes the pattern of DiaCraft's nearest to its marks and gaps in line widths, by its cap. A list that repeats
  a shorter one counts as the shorter one. A metafile's dashes, on Convert to Group, are chosen the same way.
* **A clip path is dropped only where it changes nothing.** Its one rectangle, and the rectangle of each clip path its own
  `clip-path` leads to (8 at most), must hold all that the element paints, the tips of its mitred corners among it. A rectangle of
  no or negative size holds nothing.
* An inner `svg`'s `width` or `height` of `auto` is the whole of what holds it. A copy of an `svg` stands at the `svg`'s own `x`
  and `y`, after the `use`'s.
* **Line markers, such as arrowheads, become shapes** (SVG 2, 13.7). Each mark stands at its vertex, turned and scaled as the SVG
  says, and is grouped with its line. It takes its look from its `marker` and that one's parents, and `context-fill` and
  `context-stroke` are the line's paint. Where that paint is a linear gradient, a mark has the one colour of the gradient at its vertex.
  * A marker that is missing, empty or `none` draws nothing. A marker that leads back to itself stops there.
  * A mark is cut to its tile unless its marker has `overflow="visible"`. One wholly outside the tile is left out. One that reaches
    far past it is drawn whole, and that is said.
  * Marks count against the reader's budgets, and more than 16 markers inside one another end the paste.
  * A mark is a shape, not a line end of DiaCraft's, so it is not changed as one.
* **Content with no editable mapping passes the SVG over**: pictures, filters, masks, clips, patterns,
  outside references and the other kinds the reader names. The next format is tried, so that the EMF, WMF or PNG a program offers
  beside it is pasted as a picture. The reader's words are said only when nothing is pasted.
* **What the reader refuses as broken or too large ends the paste** with the reader's words, and no picture beside it is taken.
  That is broken XML, a value that does not read, or a budget passed: 16 MiB, 400,000 XML items, 64 levels, 20,000 elements,
  10,000 shapes, 100,000 path segments and characters of text.
* What it draws differently is said.
* **A linear gradient keeps its colours where the SVG has them**, as far as a shape's own gradient reaches: from side to side, and
  not into the corners of a slanted one. Where a slanted gradient still changes colour there, as one from corner to
  corner does, its colours move closer together until the first and the last fit, and that is said. A level or upright one that
  is longer than the shape is cut at its sides. At a hard change of colour on the edge of a shape, the shape has the colour of
  its own side.
* **An SVG whose root element carries `data-diacraft-picture="page"`** (the SVG of Copy Page as Picture) **is passed
  over** the same way. It is looked for in the root's start tag, within the first 4 KiB. The EMF, PNG or other picture beside it
  is pasted, and the words say it is a picture of a page.

### A scene from Excalidraw

* **What is claimed as a scene.** Text whose root object has the type `excalidraw`, `excalidraw/clipboard` or
  `excalidraw-api/clipboard`, as plain text or as the text of HTML. The scene reader's sniff looks at no more than that. Any other
  text, JSON or not, is the text it is.
  * A scene pastes the shapes of its first page as a copy of another drawing's shapes.
  * A label is a shape of its own that follows its owner, pictures come with their shapes, and the reader's notes are the paste's.
  * The page colour is not pasted.
  * Paste Special lists a scene's text as **Excalidraw Scene** before the text, and **Unformatted Unicode Text** then pastes the
    words.
* **Refusal.** A claimed text that the reader will not read is refused, and the paste ends there: it is never pasted
  as the JSON it was. A scene with no shapes is nothing to paste.
* **Budgets.** At most 64 MiB of text (the reader's own cap), no more elements than a copy holds shapes (50,000),
  and the memory of a brief read.

### A diagram from draw.io

**What is claimed as a diagram.** Text whose first characters are a model's root, in one of three forms:

* percent-encoded as a URI component, as draw.io's own Copy writes it: `%3CmxGraphModel` or `%3Cmxfile` followed by an escape,
  either case of the hexadecimal digits, after white space;
* the XML itself: a root `mxGraphModel`, `mxfile` or `diagram`, after a declaration, comments and white space;
* HTML whose text, as it reads, is either (the HTML a browser makes of the selected text, and HTML whose text is a whole model),
  or an HTML item that is the model itself.

Plain text and HTML are checked where a paste reads them in its order, and nothing else is claimed. Another
root, a library of shapes, an SVG and prose that names the root are the text they are, and HTML of another program is HTML.

* The model is read by the draw.io reader and finished as an opened file is (worked out, the
  connectors with no waypoint routed).
* Its `pageScale` is a drawing scale only when the model has DiaCraft's mark `diacraftScaled="1"`, as Copy as draw.io Diagram
  writes it. A copy from draw.io has no mark, so it pastes as from a page with no scale.
* It is taken as a copy of its **first page** in the shapes format, so that it pastes as another drawing's shapes do. It gets fresh ids, and labels, sizes, groups, links and glue as the reader makes them. It goes at the place asked or the middle of the page, in one undo step.
* The reader's notes are the paste's (`notes`), and a file of several pages names how many were left out.
* **On Windows** a copy in draw.io's desktop app (observed in version 32.7 on Windows 11) offers its formats in this order. First
  comes `HTML Format` (CF_HTML), whose fragment's `<span>` holds the model percent-encoded. Then come `CF_UNICODETEXT` with the
  same text, Chromium's internal formats, and `CF_LOCALE`, `CF_TEXT` and `CF_OEMTEXT`. The HTML comes first in the order, so its text is claimed and the diagram's shapes are pasted, never a
  text box of the encoded markup. The plain text beside it is not read.
* On macOS (`public.html` and `public.utf8-plain-text`) and Linux (`text/html` and `text/plain;charset=utf-8`) the same pair is
  **assumed**, not observed.
* HTML whose text only mentions the root in a sentence is the text it is.

**Refusal.** A claimed text the reader will not read is refused, with the reader's class word and words, which hold
none of the text, and the paste ends: it is never pasted as the text it was. That is XML that does not parse, a
document type, a `%` escape that is broken or cuts a character, or a budget passed. A model the reader finds is no drawing after
all is the text it is. A model with no shapes is nothing to paste, and that is said.

**Budgets.**

* At most 16 MiB of diagram text; the window reads text up to that. Text that is no diagram keeps the 800,008 bytes
  and 100,000 characters.
* HTML whose text, as its first 64 KiB read, claims a model is read up to the 16 MiB of an HTML item, where other HTML's text is
  taken only up to 4 MiB. So a large copy of draw.io's desktop app is not refused as HTML.
* The `%` decoding is one pass, whose output is never longer than its input.
* The reader's caps on XML depth (64), and its other caps.
* At most 50,000 cells a page (the most a copy holds), 32 MiB for a decoded page and 64 MiB for all the pages.
* Eight steps of the reader's work a byte of text, and at least a million.
* A model of at most a quarter of an opened file's memory (256 MiB), and of what a brief read may take.
* The finish after the library swap runs in that same room, as an open's finish runs in its own. A paste whose finish does not fit
  is refused in the words an open gives, and adds nothing.
* **In the browser**, a diagram with a library shape whose stencil file is not here waits for it. The file is asked for and nothing
  is made. The window keeps the bytes of the one format and the place of the paste, behind a card ("Loading 1 stencil for the
  pasted diagram…") with Cancel. It pastes once, where it was asked, when every file is ready or failed. A shape whose stencil
  could not be had stays a rectangle, as in an open. A newer paste, another drawing or Cancel ends the wait. The desktop, the
  command line and MCP read the files inside the paste and never wait.
* In the first moments of a visit a diagram, and shapes copied from another drawing, wait in the same way for the list of the
  stencils' shapes. If it cannot be had, nothing is pasted and the status bar says why.

## Copy as draw.io Diagram

**Copy as draw.io Diagram** (`edit.copy_drawio`; the window's `clipboard.copyDrawio`) maps the shapes to cells
by the mapping of a shape that **Copy and Save share**, so that the reader reads them back as the same shapes. One px is 0.01 inch,
y down from the page's top edge.

* **A copy of a page with a drawing scale** keeps the proportion of the words, lines and line ends to the shapes: each is written
  times the scale, as a save writes it. The model then has the scale and DiaCraft's mark
  (`pageScale` and `diacraftScaled="1"`), and a paste in DiaCraft gives the sizes back. The copy of a page with no drawing
  scale, as an opened draw.io page is, has neither, and no size of it is multiplied.
* **A shape** is a vertex of its unturned box, with `rotation` (the negative of its turn on the page, its groups' with its own)
  and its flips on the page.
* **Its outline.** Its shown `Geometry` sections name its outline:
  * one `Ellipse` row filling the box: `ellipse`;
  * the box's corners: a rectangle (`rounded=1` with `absoluteArcSize` for a `Rounding`);
  * the middles of the sides: `rhombus`;
  * (0, 0), (1, ½), (0, 1) from the top left: `triangle`;
  * no section: `text`.
* **Any other outline, and a shape of several shown sections, is an inline stencil** of the path DiaCraft draws. It is a
  rectangle, counted in a note, only where a stencil cannot hold it. Filled figures that share area are one path, so a hole is
  a hole in draw.io too.
* **A lane** with its heading at the top or at the left is a `swimlane` with that heading.
* A shape DiaCraft read from a draw.io library goes back to the library's name while its outline is still the box it stands in
  for, turned by `direction` where the file turned it so.
* A two-dimensional shape whose frame has no width or no height and whose lines run outside it is a vertex of the box of what it
  draws, with the path as a stencil. A one-dimensional one follows the edge rule below.
* Every vertex has `points`: its connection points as shares of its box, to four decimals, and `[]` for none.
* **The look.** Fill (`fillColor` or `none`, `fillOpacity`, a two-colour gradient in four directions), line (`strokeColor` or
  `none`, `strokeWidth` in px, `dashed` with `dashPattern` in line widths, `strokeOpacity`), shadow (`shadow=1`) and protection
  are written **each as DiaCraft draws it**. The fill of a dark stand-in, which DiaCraft does not draw, is written back.
  Protection is `locked`, `movable=0`, …, and `aspect=fixed`.
* A cell whose value is the theme's marker `Themed` is the theme's answer, and the root style's cell where the
  theme gives none, as the picture reads it. A shape of a themed page reads its fill, line, shadow and effects so from the `Theme`
  style. So a Basic Flowchart shape is written filled and lined in its theme's colours, and a theme's shadow, gradient or effect
  is written or counted as any other is.
* `whiteSpace=wrap`, and the label, its text keys and its shape data, tooltip and link, a `UserObject` holding them. A copy carries
  its runs, data and tooltip as the file does. It differs only in page links, which a copy, naming no page, does not write.
* The copy's notes say how many links it did not write, a page link, a second link and a `file` link among them. They count the
  connectors written with a straight or shortened route. They also count the one-dimensional groups with
  a glued end that were written as lines, without their members.
* **A picture** (PNG, JPEG, GIF, BMP, WebP, SVG), the shape's own or the one it takes from its master, is `shape=image`, with its bytes as a short data address in the style (Base64,
  SVG percent-encoded), stretched to the box. A picture of another kind, or one too large, is a rectangle, counted.
* **A group** is a vertex `group` (or of its own outline) holding its members, measured from its top left. One that draws its
  figure or its words over a member is a `group` with one more cell after its members, the front cell, which holds them.
  A one-dimensional group glued at neither end is a group like any other, and a glued one is an edge
  without its members.
* **A one-dimensional shape is an edge** when it is glued, or when it draws one line of straight legs that does not close on
  itself. A glued one that draws several lines keeps one, and the note counts it. A path with no line is `strokeColor=none`.
  * Its path's first and last points are its `sourcePoint` and `targetPoint`, and the others its waypoints (a line jump's two
    sides one leg, a curved route's control points).
  * Its glue to shapes of the copy is `source` and `target`, and glue to a connection point `exitX`/`exitY` (`entryX`/`entryY`)
    with no perimeter.
  * A route DiaCraft keeps at right angles is `orthogonalEdgeStyle`, by its `ShapeRouteStyle`, unless
    a leg of it is slanted. A curved one is `curved=1`, with `orthogonalEdgeStyle` where it follows its shapes in draw.io. Every
    other route is `none`. `rounded` is written too.
  * Its arrows are the reader's arrow table backwards, with `startSize`/`endSize`.
* Any other one-dimensional shape is a vertex of its path's box, with the path as a stencil. Its label reads as it does on the
  page, and a level one is spaced in the cell to lie where DiaCraft has it.
* Copy then Paste in DiaCraft gives the same shapes, sizes, labels, places, groups, links, outlines and glue.
* Copy writes a selection's model (one layer, no `mxfile`) with the cell writer of a file, so a hidden shape and a connector
  label's place are written too.

**The writer** writes only the cells it is given, as the reader reads them.

* Every attribute value is escaped: `&`, `<`, `>`, `"`, and line feed, return and tab as references. Characters XML cannot hold
  are left out.
* Every number is finite, and rounded to a hundredth of a px. Sizes on paper of a page that enlarges its drawing have five
  decimals.
* A style's keys hold no `;` or `=`, and its values no `;`; a value keeps its `=`.
* At most the model's most shapes on a page, and the XML and its encoding each at most 16 MiB, checked before the text is held.
  Past either, the copy is refused in words.
* `edit.copy_drawio` is refused for an empty page, past 50,000 shapes, past 16 MiB of XML or text, and for a shape with more
  than 320,000 rows of shape data, its master's with its own.
* The writer of whole files beside it writes pages, layers, data and cells, within the file reader's own caps. Copy's model of
  cells is written with their wrappers by the same writer.

**Known limit.** Whether draw.io takes the text of a copy is not observed.

## Paste Special

**Paste Special** is the window command **`window.pasteSpecial`** {`format`?, `x`?, `y`?, `close`?}.

* **Where it is.** Home › Clipboard › Paste › **Paste Special...**; the right-click menu of an empty part of the page and of a
  picture (not a plain shape's, a group's or a connector's); and **Ctrl+Alt+V**, as in the reference application.
* **On a Mac the key is Shift+Command+V**, the Mac's own "paste as", which is what Paste Special does. Control+Command+V is
  reserved on the Mac, and Option+Command+V applies a style there. With a text open, the key pastes the plain words instead.
* **It runs** with a drawing open, no text box open, and a system clipboard that lists its formats (the desktop app). It is quiet
  in the web app, in a window with no system clipboard of its own, and **for a program's call over the control channel**. That
  call reads nothing of the system clipboard, and so never opens the dialog.

**The dialog.** Without `format` it opens the dialog, titled Paste Special.

* **The As list** holds the formats the clipboard holds that DiaCraft reads, one entry for each kind. Several system names of one
  kind are one entry: `CF_DIB` and `CF_DIBV5` are one **Bitmap**, and `CF_UNICODETEXT` and `CF_TEXT` one **Unformatted Unicode
  Text**.
* The entries are in the order after DiaCraft Shapes, with **Excalidraw Scene** before the text that holds one.
  The first is selected. A plain Paste may take words that stand further down, where the program that copied lists
  them before its picture. A format listed that holds nothing, such as empty text, is still listed, and its read
  says so.
* The names are DiaCraft Shapes, SVG, Enhanced Metafile, Windows Metafile, PNG, Bitmap, BMP, TIFF, JPEG, GIF, HTML, Rich Text,
  Excalidraw Scene, Unformatted Unicode Text and Files.
* A **Result** line says what the entry makes.
* **Paste** (chosen) and **Paste link**, and a **Display as icon** box. The last two are shown and always quiet: DiaCraft links to
  no other program's data and makes no embedded object.
* **Listing.** The list is read on the clipboard's own thread. It reads no format but the few bytes of a web page's custom format
  map, to see whether it holds DiaCraft shapes, and the text, to see whether it is a scene. The Paste menu's list, which asks for
  no paste, reads no text.
* A clipboard with nothing DiaCraft reads lists nothing, and says so in words, with OK quiet. The item cannot be quiet for it,
  because what the clipboard holds is known only once it is asked. One that cannot be read says why.
* **OK** (or Enter, or a double click on an entry) runs `window.pasteSpecial {format}`. The selected format alone is read, by the
  reader a plain Paste uses for it. It is pasted where a plain Paste puts it, as one undo step, with what it made selected:
  For DiaCraft shapes, for the rest, and at the right click when the page's menu opened it.
* A refusal of that format, or a format that holds nothing, is said in the dialog, which stays open. **No other format takes its
  place.**
* The clipboard must be as it was listed (the snapshot, before the read and after it). Otherwise nothing is pasted,
  and the dialog says the clipboard changed and lists it again.
* **Cancel** and Escape close it and change nothing. A read its OK started is given up.

**With `format`** (`shapes`, `svg`, `emf`, `wmf`, `png`, `bitmap`, `bmp`, `tiff`, `jpeg`, `gif`, `html`, `rtf`, `excalidraw`,
`text` or `files`) and no dialog open, the format is read as the clipboard holds it at that moment. It is pasted at `x` and `y` if
given, with no dialog, and what it ends with is said in the status bar.

**The window state's `pasteSpecial`** is the dialog, `null` when closed: its `phase` (`listing`, `listed`, `unlisted` or
`reading`), the `formats` and their `names`, the one `selected`, its `result` and what it `said`.

## Paste as Hyperlink

### The file a copy came from

**A copy names the file of the drawing it came from.** `edit.copy` and `edit.cut` of a drawing that has a file
record its absolute path, as the session holds it for Save; making it absolute reads no file and follows no link. The session's
copy writes it into the shapes format's meta block (version 4; `diacraft-format.md` 9.3).

* A drawing never saved records none, and nor does the browser build, which has no file paths.
* **The path goes only under DiaCraft's own format names** (`DiaCraft Shapes`, `app.diacraft.shapes`,
  `application/x-diacraft-shapes`). The copy in the web custom format map has none, for privacy: any web page a person pastes into
  reads that map. The text, HTML, SVG, PNG, PDF, TIFF and bitmap of the copy never hold it.
* A path of more than 4,096 characters, or with a NUL, is not recorded.
* A reader checks the path's length against the bytes of the meta block. It refuses, in words, a length past them, bytes that are
  not UTF-8, a NUL and more than 4,096 characters. It never opens or resolves the path.
* **Version 4 alone is read.** A lower version is refused as one DiaCraft does not know, and a version past 4 in words that a later
  DiaCraft copied the shapes.
* A copy read from another window keeps the path it names.

### The command

**Paste as Hyperlink** is the window command **`window.pasteAsHyperlink`**: Home › Clipboard
› Paste › **Paste as Hyperlink**. It has no key, no right-click row and no parameters.

* **It adds one link and makes no shape.**
  * **With shapes selected** each gets the link, after the links it has, and they stay selected.
  * **With nothing selected** the link is the page's own, a row of the `Hyperlink` section of the page on view.
    A page shows no mark of its links, so the status bar says that the page has it and where to see it.
  * **In [the window of a group](window.md#the-window-of-a-group)** the members selected get the link. With nothing selected the link is
    the page's own too, and a view of the page comes to the front.
* It lists the system clipboard's formats and reads one, on the clipboard's own thread, as Paste Special does: **DiaCraft shapes
  first**, as a plain Paste takes them first, else a **list of files**, else the **plain text**. A file manager puts the names of the
  files beside the list as text, so the list comes before the text.
* **A file copied in the system's file manager** gives a link to that file. Of several the first gives the one link.
  * The address is the file's full path as the system writes it: `C:\Plans\my plan #1.txt`, `/Users/ann/my plan #1.txt` or
    `/home/ann/my plan #1.txt`. A blank, `#`, `%` and a letter outside ASCII stay as they are, with no percent sequence.
  * On macOS a file that the file manager names by reference (`file:///.file/id=...`) is read by its path. When the file is gone, it
    has none and gives no link.
  * A path of a network share (`\\server\share\plan.txt`) is taken too. A line of the list that is a web, FTP, mail or `file` address gives
    that address.
  * **No file is opened or looked at**, and none need be there. Only the list is read.
* **Shapes that name a file** give a link to that file, the drawing they were copied from. The shapes are not pasted.
* **Text that is one address** gives a link to it. One address is, with the blanks at its ends trimmed, an `http`, `https`, `ftp`,
  `mailto` or `file` address of at most 4,096 characters, with no blank, control character or invisible mark in it. A web or FTP
  address names a host, and a `file` address a path.
* The link's description is its address, and it has **no sub-address**.
* **It is the engine command `edit.paste_hyperlink`** {`address`, `description`?, `ids`?, `page`?}, one undo step labelled "Paste as
  Hyperlink". With `ids` the link goes on those shapes, and without on the page.
  * A shape on a locked layer is left out, listed in `locked` and named under `says`, which the status bar shows. A call of only such
    shapes is refused in words and changes nothing. No cell of the `Protection` section bars a link, as for `hyperlink.add`.
  * An address of more than 4,096 characters, or with a line break, another control character or an invisible mark, is refused in
    words. Nothing is taken out of it, because the rest would be the path of another file.
  * A shape or a page that holds 256 links takes no more.
* **It refuses in words, changing nothing**: shapes that name no file (copied from a drawing never saved, or in a browser), text that
  is not one address, and anything else. A list that names no file a link can go to is refused too.
* **When it is quiet**: with no drawing; with a text box open; and with no system clipboard whose formats can be listed. It is quiet for a program's call over the control channel too, which reads nothing of the system clipboard. A program calls `edit.paste_hyperlink` with the address.
* **In the browser version the item is always quiet.** A web page gets no paths of the files on the clipboard, and it cannot see what the
  clipboard holds before a paste. There an address is typed into the Hyperlinks dialog.
* **While the Paste menu is open** the window lists the clipboard's formats, reading no content. The item is quiet until the list
  comes, and when the clipboard holds no DiaCraft shapes, no list of files and no text.
* Text that is not an address, and shapes that name no file, are known only once read, which the command does. A read when a menu
  opens would read the clipboard with no paste asked for. On macOS, a read of the pasteboard's content that a person did not ask
  for may raise the system's privacy prompt.

## Shape ids and names

### The name of a master's instance

**The first instance of a master on a page is named by the master's name alone** ("Rectangle", "Class", "Member"),
and a later one `<name>.<ID>` ("Rectangle.2"). A built-in master that took a number because another master held its name
(`Rectangle.1`) names its instances by its own name ("Rectangle").

* The rule is per page. A shape holds the name only when its `Name` is exactly that name, at any depth of the page, letter case
  counted.
* A `<name>.<ID>` name never holds it. So a first instance that is renamed or deleted frees the name, and an `ID` is still never
  given again.
* **What it names.**
  * Every drop: `shape.drop`, a drag, a program, and the shapes a drop makes, such as a classifier's items and a connector
    master's line.
  * `edit.paste` and `shape.duplicate`. A copy of a shape that holds its master's name alone takes it where no shape of the page
    it lands on holds it, else `<name>.<ID>` with the copy's `ID`. A name that ends in the source's `ID` ends in the copy's, and a
    name the person gave is kept.
  * `shape.change`. A name given by itself (the old master's alone, or `<name>.<ID>` with no `IsCustomName` 1) becomes the other
    master's by the rule, the shape itself not counted. The shape takes an `ID` of its own.
* `NameU` is written equal to `Name`, and no `IsCustomName` is written.
* A master with an empty name gives "Shape", and a name is cut at 200 characters before it is compared.
* The shapes one command names are named in the order it makes them, each seeing the names given before it.
* **Opening a drawing renames nothing.** The connector tool's shape stays `Connector.<ID>`, and formulas reach shapes by
  `Sheet.<ID>`, so no formula changes.
* The page's names are kept chunk by chunk with the page's index, so a drop reads only the chunks that may hold the name.
* A `.drawio` file keeps no name of a two-dimensional shape.

### IDs

A shape or connector a command makes gets an `ID` above every `ID` the session has given on the page. It is also above every `ID` in the page as it stands, and above every `ID` in the file the drawing was read from or last saved to. That is a **high-water mark** per page.

* An `ID` that has been a shape's is therefore not given again in the session, though the shape was deleted or its drop undone.
  A formula that named it does not come to name another shape. The writer does not meet a shape where the file had a picture or
  a `Data1`, which it cannot write.
* Another drawing (`file.new`, `file.open`) starts the mark again.
* **A save keeps the mark too.** The baseline it replaces held the highest `ID` of the file the drawing was read from, and that
  goes into the mark first. So a shape of the file deleted before the save does not give its `ID` back to the next copy, drop or
  group; a `Sheet.<id>!` the delete left dangling would name it.
* The writer tells a shape by its `ID`, its `Type` and its master together. A shape that has the `ID` of one taken out but is
  another thing is one removed and one added in the saved file, and not the old element edited.

## The Insert tab

Insert, Illustrations, **Pictures**; Insert, Links, **Link**; Insert, Text, **Field**, **Symbol** and **ScreenTip**.

* A picture is a Foreign shape.
* A link is a row of the shape's `Hyperlink` section, or of the page's.
* A field is a `fld` of the shape's text and a row of its `Field` section.
* A symbol is characters put into the text.
* The ScreenTip is the shape's `Comment` cell ([shapes.md](shapes.md)).

Every command is one undo step, and one that is refused changes nothing.

## Pictures

### Formats

The file's bytes are judged, never its name.

* PNG, JPEG, GIF, BMP and TIFF are bitmaps (`ForeignType` `Bitmap`).
* EMF and WMF are metafiles (`EnhMetaFile`). A WMF is typed `image/x-emf`, as the sample drawings hold theirs.
* **A compressed metafile (`.emz` or `.wmz`) is its metafile.** A gzip stream whose start inflates to an EMF or a WMF is inflated,
  never past **64 MiB**, the cap of a plain picture, so what Export writes is taken back. The drawing holds the
  plain bytes. The answer says `format` `emf` or `wmf` and `compressed: true`. A stream that is damaged, cut short or larger is
  refused in words. A gzip stream of anything else but an SVG is refused.
* **An SVG, and an SVGZ that holds one, is a picture too**.
* **A GIF is drawn with its first frame, and a TIFF with its first page.** A GIF's frame lies on a clear canvas of the size of the
  file's screen, and its transparent colour is clear.
* **A BMP of run lengths** (`BI_RLE8`, `BI_RLE4`) is drawn. A pixel that its data does not write takes the first color of the
  palette, and a run past the end of a row is cut.
* **A TIFF or a BMP that DiaCraft does not draw** is held and drawn as a placeholder. The answer's `note` says so, and the window
  puts it in the status bar. Such a TIFF has CMYK or CIE Lab colors, or YCbCr colors without JPEG
  compression. It can hold its colors in separate planes, or samples that are not whole numbers. It can use the old JPEG
  compression or the two dimensions of Group 3, or JPEG pieces much larger than its page. Such a BMP holds a JPEG or a PNG, or
  is one of run lengths stored from the top.
* Any other bytes are refused in words.
* The bytes are copied as they are. The engine decodes a TIFF's only to say whether it is drawn, and reads the headers of a BMP for it; an SVGZ's, an EMZ's and a WMZ's are inflated.

### What a metafile picture leaves out

An EMF, EMF+ or WMF picture is drawn without these:

* hatch, texture and pattern brushes;
* some EMF+ and WMF records, a WMF's `META_TEXTOUT` and `META_PATBLT` among them;
* a WMF's bitmaps whose colors come from a palette, or from a device in other than 1, 24 or 32 bits;
* a WMF's text in the Johab character set (code page 1361), or in a character set that names no code page;
* TIFF pictures inside it of a form that DiaCraft does not draw.

A linear gradient is drawn without its vertical blend factors.

A path gradient is drawn by its boundary: the colours run from the middle to the colour of each point, and focus scales are kept.
Three uses do not follow the boundary:

* a line drawn with the gradient has its first colour;
* Convert to Group makes a radial gradient;
* an EMF copy holds a picture for each fill, so a metafile whose shadings would pass 2 million pixels has radial gradients there.

A boundary of more than 256 points is drawn with 256 of them, and the picture says so.

A StarView metafile (`.svm`, the picture of an object in an `.odg`) is drawn without these:

* wallpapers, a text laid out in a rectangle, the lines of a text's decoration and a mask painted in one colour;
* what is painted with exclusive or (raster operations 1 and 4);
* everything, for its old form (`SVGDI`), which shows as a placeholder.

A gradient whose colours are both see-through, over shapes that lie on each other, can show the lower shape through the upper one, and
the picture says so.

### SVG pictures

`insert.picture` takes an SVG, told by its bytes: XML text whose root is `svg`, or a gzip stream whose
inflated bytes are such text (an SVGZ). The text is UTF-8, UTF-16 with its byte order mark, or one of the other encodings of
[Encodings of XML files](file.md#encodings-of-xml-files).

* It is a Foreign shape with `ForeignType` `Bitmap`, holding the SVG's bytes unchanged (an SVGZ's inflated bytes) as media typed
  `image/svg+xml`. That is the form the draw.io, `.odg` and VSDX readers give an SVG picture.
* So it shows through its PNG stand-in, drawn at the insertion within a second, and saves as an SVG picture is
  saved.
* The answer says `format: "svg"`, `compressed: true` for an SVGZ, and `drawn: false` with a `note` when it shows as a
  placeholder.

**Size and place.** The picture's size is the SVG's on paper, as DiaCraft's SVG reader takes it. That is 96 CSS pixels to the inch, absolute units as written, and the root's `width` and `height`; else a `viewBox` alone; and with none of them, what it draws from the top left. One the reader does not draw takes its root's stated size the same way, and 300 by 150 pixels where it states none.
It is then placed as every picture is.

**Refusals and placeholders.**

* **Refused in words, with nothing made:**
  * an SVG of more than **16 MiB** (the SVG reader's cap, judged by the file's length before it is read);
  * an SVGZ of more than 64 MiB, one that inflates past 16 MiB (the inflation stops there), or one whose gzip stream is broken;
  * bytes whose root is not `svg`;
  * XML the reader will not read: broken, a document type with declarations, too much or too deep. A document type that names only the
    root, or has an empty list of declarations, is read. One that declares entities, as some drawing programs write it, is refused in
    words that say so;
  * a root of a size of 0, or one past use.
* **Held and shown as a placeholder** (`drawn: false`, the `note` naming why):
  * an SVG with content the reader has no form for (pictures, filters, masks, clips, patterns, outside references and the
    others);
  * one past another of the reader's budgets;
  * one with a value it cannot read below the root;
  * one that draws nothing (an empty picture);
  * one whose drawing takes more than a second.
* Nothing an SVG names is fetched or run.

### A dropped, opened or copied picture file

A file dropped on the window or the browser page **whose bytes are a picture `insert.picture` takes** is placed
on the page in view as a picture, selected, in one undo step. It asks nothing about unsaved changes.

* In the browser its middle goes to the point the drop was let go, held to the page. On the desktop, which gives the program no
  point, it goes to the middle of the part of the page the window shows.
* A file that `file.open` opens as a drawing (`.diacraft`, `.odg`, a draw.io diagram, a VSDX type) opens. Any other file is
  refused in `file.open`'s words.
* Every file of a drop of several is taken in turn, eight at most in a browser. A drawing among them opens in its turn.
* With no drawing open, a drop is an open.
* A file the system hands over (a double-click in the file manager, a file named on the command line, the macOS open event) is an
  open, and never a drop.
* **An SVG or a PNG that holds a draw.io diagram is a drawing**, and opens as one.
* The engine tells which a file is by its first bytes, and an SVG or a PNG also by the reader's own answer from the whole file. A
  file past the cap of a diagram file (256 MiB) is not looked into, and is a picture. One whose deciding passes a budget opens,
  and the open refuses it in its words.

`file.open` of an SVG or an SVGZ that is no draw.io diagram **starts a drawing**, as `file.new` makes one with no
template. The drawing holds the SVG as one picture, placed as `insert.picture` with no params places it.

* It is an import, as [the File page](file.md) says: no file and no bytes, clean, nothing to undo, named by the file's stem with
  `.svg` or `.svgz` taken off, and `file.save` refused until it has a file.
* The result's `file` is `{variant: "svg", kind: "drawing", form: "plain" | "compressed", new_from_import: true, bytes, pages: 1,
  warnings, warning_count, skipped_count: 0, diacraft: {state: "absent"}}`.
* What refuses, the open refuses in the same words, and the open drawing stays.
* `diacraft-cli convert` and `export`, and the MCP server, open such a file the same way.

A file list on the clipboard gives its pictures as Insert, Pictures takes them, SVG and SVGZ files among
them. SVG **data** a program puts on the clipboard becomes editable shapes.

**Which paths make an SVG picture.** Insert, Pictures, a dropped file, File, Open and a copied SVG file make an SVG picture,
as do the draw.io, `.odg` and VSDX readers. SVG data a program
puts on the clipboard becomes editable shapes, and Convert to Group turns an SVG or a metafile picture into
shapes.

### A bitmap with no visible pixels

The fourth byte of a 32-bit BMP pixel is alpha, so a BMP whose every pixel has alpha 0 draws nothing. It is
kept as its bytes are, and the person is told:

* `insert.picture` answers `drawn: true` with the `note` "the picture has no visible pixels: every pixel of it is see-through, so
  it shows nothing, and it is kept as it is".
* A paste of a BMP file (the BMP kind, or a file of a file list) adds the same words to its notes.
* `file.open` of a VSDX package, an `.odg` or a `.diacraft` file adds the sentence "N pictures have no visible pixels and show
  nothing: every pixel is see-through" to its `warnings`. It counts the shapes of the drawing's pages that show such a picture,
  their own or their master's, each shape once.
* The open of a draw.io or Excalidraw file adds the note `picture_no_visible_pixels` to `imported`, with the same words.

A pasted device-independent bitmap keeps its own rule: one whose alpha is 0 everywhere is opaque. Other formats are not looked at.

### Size and budgets

A bitmap is as big as its pixels at the resolution its file states, each way for itself, and a metafile as its
frame. The resolution is read from:

* a JPEG's JFIF segment, in pixels per inch or per centimetre, and for a way it states none, its Exif segment (tags 282 and 283,
  in the unit of tag 296, inches without it);
* a PNG's `pHYs` chunk, in pixels per metre;
* a TIFF's first directory, the same tags;
* a BMP's pixels per metre.

A way that states no resolution is 96 pixels to the inch: a ratio alone, a resolution of 0 or less, and a GIF. A size past the
largest shape (1,000,000 in) is 96 pixels to the inch both ways. A turn mark (tag 274) changes nothing: the picture stands as it is
stored, as in the reference app. A bitmap on the clipboard, with no file, is 96 pixels to the inch whatever it states. On a position
of an organization chart, the picture keeps the box of the position and the proportions of its pixels.

A picture larger than the page keeps its size. A `width` or a `height` alone keeps the proportions of that size. It goes at the
middle of the page unless `x` and `y` are given. On a page with a drawing scale, the size is on paper, and one that would pass the
largest shape there is 96 pixels to the inch both ways. A page whose Auto Size is on grows to take the picture in.

The readers' budgets:

* a file of more than **64 MiB**, or a picture of more than **64 megapixels**, is refused in words before the file is read, where
  its size says so;
* a drawing holds at most **512 MiB** of pictures (the VSDX reader's cap).

The same bytes are one picture, held once however many shapes show them. A picture has no connection points. **It costs one walk
of the pages** to sum what the drawing holds, at most 2,000,000 shapes.

### SVG and WebP pictures, and TIFF ones in `.odg`

A picture can be an SVG or a WebP: a draw.io drawing's, or a file's. The renderer draws neither of them from its own bytes. It
draws a TIFF's first page itself, so a TIFF needs a PNG beside it only in an `.odg` file.

**The PNG that stands for one.** For each SVG or WebP picture the drawing holds a PNG beside the model. The
window, the exports and the writers of `.odg` and VSDX files use it. A TIFF has such a PNG only when an `.odg` file gave it one,
or while a save writes an `.odg`.

* It is a cache, and never content. Two drawings are equal whatever it holds, and the drawing's memory room counts its bytes
  (at most 65,536 PNGs, of 512 MiB together).
* A `.diacraft` file stores a PNG that a file held. It does not store one that DiaCraft drew.
* A WebP's PNG holds its decoded pixels at their own size, at most 64 megapixels. A TIFF's holds the pixels of its first page at
  their own size, read as the page draws them.
* An SVG's PNG is the SVG as DiaCraft's SVG reader takes it, within that reader's budgets. It is drawn at its frame's size on
  paper, 150 pixels to the inch, the longer side at most 4,096 pixels and each side at least 1, on a transparent ground. A drawing
  of nothing is a transparent PNG.
* What cannot be drawn is a placeholder, a pale box with a cross.

**When it is drawn.**

* An open, a paste and a copy of masters from a stencil draw at most 128 pictures, 16 megapixels and 8 MiB of originals, at most a
  second for each picture and two seconds in all. A picture past that shows the renderer's placeholder in the window.
* An export and a print first draw every missing PNG of what they write, within the bounds of a save below. A process document and a
  drawing saved inside a picture do the same. What is still left out, past 1,024 pictures or a minute, shows the placeholder, and
  the answer's `skipped` names it `PictureUndecoded`.
* A copy and a cut put a picture on the clipboard. They draw only the missing PNGs of the shapes they take, and of their masters.
  A copy of a page and its picture draw those of the page and its backgrounds.
* These copies draw within the bounds of an open, so that nobody waits. What those bounds leave is a box in the picture.
* The PNGs drawn for writing and copying are not an edit. The drawing does not change and does not turn unsaved.
* A picture whose drawing runs out of its time has no PNG, so a later call draws it. A picture that cannot be read keeps the
  placeholder as its PNG and is not tried again.
* A save of an `.odg` or a VSDX file draws again every PNG that DiaCraft made, at the size the frame has then (the largest frame of
  the pictures that share one). A save of an `.odg` draws the PNG of a TIFF too. A save does so within 1,024 pictures, 64 megapixels, 256 MiB, ten seconds for each and a minute in
  all.
* A PNG that a file held is written again as it is.
* A picture a save cannot draw (one its time cut short among them) gets a placeholder. The answer's `warnings` say so once for each picture. They name the first shape that shows it, and how many more do. For an `.odg` file the words are "the picture of {shape} could not be drawn for an .odg file: a placeholder stands beside its SVG". For a VSDX file they are "the picture of {shape} could not be drawn for a VSDX file: its SVG rides as DiaCraft's own data". They say WebP where it is one, and TIFF for an `.odg` file.
* Nothing is refused for it.

**`.odg` and `.otg`.** The frame holds two images: the original first (`Pictures/image`*n*`.svg` as
`image/svg+xml`, `.webp` as `image/webp` or `.tif` as `image/tiff`, its bytes unchanged), and the PNG second, so that a program that
does not draw the original's format draws the PNG.

* A flat drawing holds both inline.
* On open, a frame's picture is its first image of a format DiaCraft holds, judged by its bytes, SVG, WebP and TIFF among them. A
  PNG right after one of these three is its PNG, and a save with no edit writes the entries as they were.
* A frame of another program that holds the PNG first reads as the PNG, with the SVG kept behind it.

**The six VSDX types.** The shape's picture part is the PNG (`ForeignType` `Bitmap`, `CompressionType` `PNG`), so
every program that reads the file shows the picture.

* A TIFF is none of this: the shape's picture part is the TIFF itself, and no PNG stands for it. Its `CompressionType` is
  `TIFF`, without which other programs show an empty frame.
* The original rides as a part of DiaCraft's own, `/diacraft/blob<n>.svg` or `.webp`, with an item of DiaCraft's solution part
  that names the page or master, the shape and the PNG part.
* DiaCraft reads the picture back as the original.
* A file that lost DiaCraft's part, or that another program changed, reads as the PNG.
* **Another program's SVG or WebP part** that an `image` relationship leads to is the shape's picture, on a page and on a master,
  declared by an `Override` or by the `Default` of its extension. It shows through its PNG. A save into that
  file leaves the part and its relationship as they are. A save from the model writes the PNG, with the original as above.

### Pictures on a master

**A save as VSDX keeps a picture on a master.** A master part that the save makes has a row to a part for
each picture its shapes show, and each shape's `ForeignData` names its row.

* This holds for every master of a drawing that came from no VSDX file: a drawing made here, an `.odg`, a `.drawio` or a `.diacraft` drawing. It holds for a stencil written from one too, and for a master added to a drawing opened from a VSDX file, as a paste or a drop from a stencil adds one.
* A picture that several shapes show is one part.
* An SVG or WebP picture follows.
* The instances show their master's picture.
* A picture put on a master that the file already holds is saved too, also in the place of another picture.

## Links

### A link's row and its target


* **Rows.** A link added is the row `Row_<n>` for the least `n` from 1 that no row has, a row of the master that was taken off
  included.
* **A set is the shape's whole list.** A row it names is kept and the cells it gives change. A row it leaves out is taken away. A
  link with no name is a row of its own.
* At most one link is the default, and a link needs an address or a sub-address.
* **A link with no address goes to this drawing.** Its sub-address is a page's name, or a shape as `<page name>/<shape name>` or
  `<page name>/Sheet.<id>`.
* **A sub-address that names a page is written as a reference.** The `SubAddress` cell holds the formula
  `Pages[<NameU of the page>]!ThePage!PAGENAME()`, with `&"/<shape>"` after it for a shape, and the text as its value. So a rename
  of the page changes the text `hyperlink.list` answers, in the drawing and in a saved file.
  * A draw.io file's link to a page opens as the same reference.
  * The page's name stands without quotes, and in quotes only where the brackets cannot hold it as it is.
  * The cell stays text for a link with an address (the sub-address is then a fragment), for text that names no page of the
    drawing, and for text with a blank at its ends.
  * A row a call does not change keeps its cell, formula or text. A row that gains or loses its address has its sub-address
    written again.
  * A formula of a person's own stays through that, and through a rename or a change of a shape: it follows by itself what it
    names. Only a cell with no formula, a text constant or the reference above is written anew. `GUARD` round one of these still
    refuses the write.
  * A page taken away, or a copy of the shape in a drawing with no such page, makes the formula an error. The saved text stands,
    and the link is listed as `missing`.
  * The `.odg` format and the export to a web page take the text.
* **Limits.** At most 256 links, 4,096 characters of each text, 4,096 rows of a section read and 8 MiB of text for a call. A larger
  section is refused in words.

A link of this drawing whose `ExtraInfo` is `zoom=<n>`, `n` a whole number from 10 to 400, shows its page at `n`
percent when followed, with the shape it names, if any, in the middle of the view.

* Any other `ExtraInfo` is kept and ignored.
* `hyperlink.follow` answers the row's `extra_info`, and the window reads it.
* The Hyperlink dialog writes `zoom=<percent>`. Its Default Zoom writes no `ExtraInfo`.

A link of this drawing that names a page and, after a slash, a shape the page does not hold **shows the page**.

* `hyperlink.follow` answers `kind` `page`, with a `note` that says the page has no shape of that name, and the window says it in
  the status bar.
* `hyperlink.list` still calls such a link `missing`, and an export to a web page writes no link for it.
* A page that is not in the drawing is refused in words.

### Links added to several shapes

`hyperlink.add` gives the same links to several shapes in **one undo step, "Insert Hyperlinks"**, and
**adds**. Each shape keeps the links it has, as they are and first, and gains each link given as a row after them, named as
Names one. The reference application's Hyperlinks dialog with several shapes selected does the same.

* A link added as the default clears the `Default` of the shape's other rows (one link is the default).
* **A shape on a locked layer is passed over**, and listed in `skipped` with the lock's words: it is not edited.
  With every shape named on one, the call is refused in those words.
* No cell of the `Protection` section bars a link, so the locked layer is the one lock that skips a shape.
* A shape named twice gains the links once.
* **Refused whole**, with nothing changed:
  * no link, or a link that gives a `name` (an added link is a row of its own);
  * a link with no address and no sub-address, or text a link may not hold;
  * two defaults;
  * a shape not on the page, or a shape that would hold more than 256 links (the words name it).
* **Its budget is counted before any shape is read**: at most 65,536 rows and 64 MiB of text over all the shapes (the links given,
  once for each). Each shape's links are read one shape at a time, keeping only their names and defaults.

### The links of a page

**A page can hold links of its own**, rows of the `Hyperlink` section of the page's own sheet. Paste as Hyperlink with
nothing selected adds one, and so does a file of another program.

* `hyperlink.list`, `hyperlink.set` and `hyperlink.follow` with a `page` and no `id` work on them by the rules of a shape's links: the names
  of the rows, the default link, the limits, the reference to a page and what a click follows. Their answer has a null `id`.
* **In the window**, with nothing selected:
  * A right click on an empty part of a page that has links lists them by name, and then **Edit Hyperlinks...**, as a shape's menu does.
  * **Link** and Cmd+K open the Hyperlinks dialog on the page's list, where a link is changed or taken away. Its OK is one undo step.
  * On a page with no link, **Hyperlink...** and Link are quiet.
* **A background page has links of its own.** The menu of the page in front of it does not list them.
* A page made like another takes its setup and none of its links. A copy of a page has them.
* **Files.** A `.vsdx`, an `.odg` and a `.diacraft` hold them, and a `.vdx` is read with them. A `.drawio` has no place for one, and its save says how
  many were left out (in [File](file.md)). A web page lists those it can hold, and a published PDF counts them as left out.

### Following a link

A click follows **web (`http`, `https`), FTP (`ftp`, `ftps`) and mail (`mailto`) addresses
and the links of this drawing, and nothing else.** A file, a path, `javascript:` or another program's scheme is refused in words,
because a drawing from anywhere must not start a program. This holds however the link was made: a click on the link of a copied file
says where it goes and opens nothing.

* **What is handed to the browser is written again from what was checked.**
  * Every percent sequence must decode: a lone `%`, or bytes that are no text, refuse the address.
  * A control character or an invisible mark, in the address or in what its sequences stand for, refuses it.
  * The fragment is written as percent sequences.
  * A mail address passes on its recipients and `subject`, `body`, `cc` and `bcc` only. `attach` and the rest are refused, because
    some mail clients attach a file by one, and a line break in a body is refused.
* **Also refused, in words:**
  * a web or mail address with a **backslash** as the drawing holds it, because a browser reads `https:\\host\share` as
    `https://host/share`;
  * an `http` or `https` address with an **`@` in its authority**, empty too, because it shows one name and opens another (RFC 9110,
    4.2.4). `ftp` and `ftps` keep a user name;
  * an address or sub-address **longer than 4,096 characters**, which is never cut and then followed.
* The schemes are one list.
* **The last check** is made by the window on whatever is about to be opened. It must be an address of the list, written exactly as a follow writes it. It must be at most **8,192 bytes**, with no backslash, control character, line break or invisible mark.
* The link followed is the one marked `Default`, else the first that is not invisible, else the first.

**Only a person's click opens an address.**

* Ctrl+click with nothing selected, a plain click in Presentation Mode, and a licence name of the splash or About panel open one.
* A click the control channel sends, `window.followLink` (but for a program started with `--automation-open-links`), the opening
  of a drawing, pointing at a shape and a recalculation open none
  ([Control protocol](../control-protocol.md#opening-web-and-mail-addresses)).
* **On Linux the browser is handed the click's activation token** (xdg-activation, and on X11 a start-up notification id), so
  that the system may let it take the front, as a minimised browser needs. The window waits at most half a second for the token,
  and opens the address without one when none comes.
* **On Wayland the token carries the click's input serial**: the serial of the window's latest key press, button press or touch
  down.
* Whether the browser comes to the front is the system's and the browser's choice. On KDE Plasma on Wayland the browser comes to
  the front.

## Fields

### Making a field


* **The row.** A field added is the row of the `IX` one more than the highest of the shape's rows and its `fld`s, from 0. A shape
  holds at most **1,024**.
* **Categories.** The categories are the dialog's: Custom Formula, Date/Time, Document Info, Geometry, Object Info, Page Info,
  Shape Data and User-defined Cells. Each field is the function the document-info functions map it to.
* **Page Info lists the page's rows** after its own fields, by their labels: the rows of the page's own Shape Data
  ([the rows of a page](data.md#the-rows-of-a-page)). On a BPMN page Description, Version and Author are listed always. A field
  of one has the id `prop.<row>` and the formula `ThePage!Prop.<row>`, and inserting one of the three on a page that lacks them
  makes all three, empty, in the same step. A field on a background page reads the background page's own rows.
* **A custom formula names a cell of another page and a shape of its own page as the ShapeSheet window keeps them**:
  `Pages[Plan]!ThePage!PageWidth` and `Sheet.5!Width` (and the
  rules after it). The page is found by the name of its tab first, and the answer's `formula` shows that name.
* **User-defined Cells** lists the shape's `User` rows but those DiaCraft keeps for itself, whose names begin with `DiaCraft`; rows of
  other names stay, another program's among them. A field on a row not listed keeps working, and `text.insert_field` takes its name.
* **Format.** A field is made with its kind's default format, which the Data Format list changes, **and never with none**:
  * a text `@`;
  * a number, a duration or a currency `esc(0)`;
  * a date and time `{<211>}`;
  * a length `esc(7)`, and an angle `esc(12)`;
  * a shape data row's own, when it holds a picture. A date row that holds none takes `esc(0)`, which shows a date without a
    time of day as the date alone (the text item of a data graphic and a data callout too).

  An empty picture gives empty text, so a text field with an empty `Format` shows nothing. A blank `format` is none given, and a
  list's items in a row's `Format` are no picture.
* **A yes or no** (a Boolean Shape Data row, or a formula that gives TRUE or FALSE) is 1 or 0 through a picture of numbers
  (`esc(0)`, `0`), and TRUE or FALSE through any other picture (`@`) or through none. Data callouts, the text items of data
  graphics and the fields of an opened file read it the same way. Reports, the Shape Data window and the conditions of data
  graphics read TRUE or FALSE.
* **A range replaced.** `at` with `to` puts the field in place of the characters from `at` up to `to`, by the rules of `text.insert`
  ([Symbols](#symbols)). The field takes the format of the first character that it replaces. A field that the range covers stays,
  behind the one that is put in.
* **In the window** the field takes the place of the letters selected in an open text box. The box opens again with the caret behind
  the field.
* A field **shows its value through its format**, which the file stores too.
* **The `Format` of a field row, like every cell that holds a text, says `STR`.** The `Label`, `Prompt`, `Format` and
  `SortKey` of a Shape Data row are the exception: they say no unit.

### Field rows in a VSDX save

**A field row of a drawing from an `.odg` file, or of an older build, that lacks its `Type`, its `Format` or its unit is given them
when the drawing is saved to a VSDX type.** The row's own cells are never changed but an empty `Format`.

* The `Type` is the kind of the row's formula: a number for the page number, the page count and an object's `ID`; a date for
  `NOW()` and the document dates; a text for the rest.
* The `Format` is the default of that kind, or `h:mm tt` for a time that shows no date.
* A text says `STR`, and a number says no unit.
* A date says `DATE`, with the date as `YYYY-MM-DDThh:mm:ss`: the date its text reads as, else the drawing's modification time,
  then its creation time.
* A row of an instance takes its `Type` and `Format` from its master's row.
* **A field row of another program's VSDX package is left whole, as read: no `Type`, `Format` or unit is added to it.** The pass
  completes the rows of a drawing whose units DiaCraft states alone.

### Fields in an `.odg` file

**Such a row, and the row of a field made here, is the `.odg` field of its formula all the same.**

* `PAGENUMBER()`, `PAGECOUNT()`, `FILENAME()` and `NOW()` are `text:page-number`, `text:page-count`, `text:file-name` and
  `text:date` (`text:time` for a `Format` that shows a clock and no date). A `Type`, a `Format` and a date's unit are cells an
  element cannot say, which DiaCraft's data carries.
* Any other field (a page name, the creation, last edit and print dates, a document property, a shape's own cell, a shape data
  row) is the text it shows, and the save says so. The format's specification maps only those four.
* **A date or a time field of an `.odg` that states its value has that date.** A `text:date` with `text:date-value`, or a
  `text:time` with `text:time-value`, that is not fixed is read as a `NOW()` row. Its `Value` is the date stated,
  `YYYY-MM-DDThh:mm:ss` with `U` `DATE`, and it shows the text the file shows.
  * A time of day alone is on 30 December 1899. A time zone is dropped (the clock as written), and so is a fraction of a second.
  * So a save to a VSDX type writes that date, not the drawing's times. The `.odg` model writer states the date on the element it
    writes (the file's own element when its value says that date already).
* A field that states no value, or one that is no date, has its shown text. A save to a VSDX type takes the date from that text
  when it reads as one, else from the drawing's times, else leaves the text.
* The Object Info `Type` field is `TYPEDESC()`.

### The clock

**The clock is the session's, and fields show the computer's time zone.** A field that shows a time takes the offset of the moment shown, so summer time is right.
Files keep UTC. Where the zone cannot be read, UTC is shown.

* The browser version carries no zone database. It shows every time with one offset, the one the browser gives for the present moment.
* A field keeps the text it was last worked out as. A file opened in another zone shows its saved text until its fields are updated.

* A drawing made in the session holds the time it is made as its creation date.
* A drawing never saved shows that time for its last save and its last edit.
* A print date not set shows nothing.
* Our rule. **A cell that tells the time holds the time of the save in a VSDX file**, in the session's zone, with the
  unit `DATE`. The reference application shows a stored 0 as 30 December 1899 on a page that it does not open first.
  * The cells are those that call `NOW`, `DOCCREATION`, `DOCLASTEDIT`, `DOCLASTSAVE` or `DOCLASTPRINT` and hold no value, or a 0
    with no unit. Such are a field of a built-in master, and a cell that a person types, which an edit works out with no clock.
    They hold what their whole formula reads (`YEAR(NOW())` the year).
  * It is the file's and not the drawing's. A cell that the file holds already with that formula keeps the value it has there.
  * The print date of a drawing that was never printed has no value to hold, and is written as it is.

### When a field updates

A field **updates by itself** when a command makes its shape, when an edit moves or sizes its shape, and when a page is added, renamed, deleted, copied or moved. It also updates when a commit of another page reaches it: it reads a cell of another page through `Pages[..]`.

It also updates when an edit changes what it reads without writing a cell of its shape, in the edit's own undo
step.

* A dimension or a measure line shows its length when a shape it is glued to moves, is sized or is fitted to its members again.
* A field of a connector shows the end or length of its route as it stands.
* A field that reads a cell of another shape shows that cell.
* At the end of an edit the fields worked out are those of the shapes whose `Field` rows hold other values than before it, and
  whose text does not show them, and no others. So a move that changes no field's value works none out.
* At most 10,000 shapes of an edit and 10,000 fields of a page, within the steps one recalculation may take. Past that the texts
  stay for `text.update_fields`.
* `text.update_fields` brings the clock and the file name up to date. It is how every field of an opened file is brought up to
  date; the text a file holds is kept until then.
* An edit does not know the file. So a field that reads the file's name or folder (`FILENAME`, `DIRECTORY`), by its own formula
  or by an inherited one, keeps its text through every edit.
* **A Save As to a VSDX type that gives a page the name a VSDX file keeps works out only the fields that show a page's name**.
* **A field on a background page that reads the page** (`PAGENUMBER`, `PAGENAME`, the page number of an OpenDocument master page
  among them) shows the page that uses the background. So no refresh works it out to the background page's own answer: it keeps
  the text the file saved.
* **The formula in force counts**, in these rules and: the field's own, else the one it inherits. A row that
  holds a value with `F="Inh"` has the inherited formula.

**A shape that a command makes shows the values of its fields at once**, in the command's own undo step, with the session's clock, time zone and file.

* This holds for every command that makes shapes: a drop, a paste, a duplicate, a drag with Ctrl held, Duplicate Page and Change Shape.
* It holds for a drop of a group or of several shapes, on a connector or into a container. It holds for an import, a builder and shapes brought from another drawing.
* The fields of a copy are worked out too. A page number, an `ID` and a name are those of the place where the copy lands.
* **A field that tells the time keeps the text it has.** Such a field calls `NOW`, `DOCCREATION`, `DOCLASTEDIT`, `DOCLASTSAVE` or `DOCLASTPRINT`, as a date that a person inserts does.
* So a copy shows the date of the shape it was copied from. A field with no text of its own is worked out, as the date of a built-in master is.
* A text that is the master's is not the shape's own.
* A field with no value (an error, an empty name) stays empty.
* The fields of the shapes the command did not make keep their text, and so does a file that is opened.
* At most 100,000 shapes and 10,000 fields of a page are worked out, within the steps one recalculation may take. Past that the texts stay for `text.update_fields`.

### A master's fields on an instance

**A shape that holds no `Text` of its own shows its master's, and each field of that text shows the shape's own
`Field` row of the same `IX`.** That is the row's `Value` (the shape's own cell merged over the master's) through its `Format`. A
`Type` 5 row whose value is a plain number with no unit shows as the date that serial names. The `Value` is the one saved, except
where it follows a call that answers for the shape (`DOCLASTSAVE`, `CONTAINERSHEETREF`): that value is worked out on the shape.
**Every reader shows the same text.**

* The characters the master's `fld` holds are the master's own form: the master's row through its format. They are shown only
  where the shape holds no cell of the row, where its value has no text (an error, a colour, a point), and past the first
  **1,024** distinct fields of one text.
* One reader gives this text to the window and the PNG, SVG and PDF exports, the text box, Find and Replace, copy as text and the
  reports. It gives it to `TEXTWIDTH` and `TEXTHEIGHT`, a shape operation's copy of the text, Convert to Group of an instance and an
  `.odg` save.
* **`text.update_fields` and an edit's own refresh count those fields among the ones they examine.** Each is worked out on the
  shape. Where it then shows other characters its value is kept in the shape's own row (`F` `Inh` where the shape holds no
  formula of it, as the reference application saves it), and **no `Text` is written into the shape**. So a VSDX save writes the
  instance as the reference application does.
* An edit that changes what such a field reads (a Shape Data value, a cell) shows the value on the shapes the recalculation
  reaches, and on no other.
* Typing into such a text gives the shape a text of its own, made of the parts it showed, so its fields keep the values they
  showed.

### What a refresh costs

A refresh **counts every field before it works any out**.

* At most 100,000 fields for `text.update_fields`, and 10,000 for an edit's own refresh.
* A shape of more than 1,024 fields is **skipped and counted** (`skipped`).
* The whole call shares one budget of 5 million evaluator steps.
* For each shape its rows and the texts shown are indexed once, so the work follows the number of fields, and not their square.
* A custom formula and a format are at most 4,096 characters.

## Symbols

**SYMBOL.** The Symbol dialog shows every character of a font, and the ribbon's menu fifteen of the most used. `text.insert` puts
the characters in; there is no symbol command of its own.

* **The font and the subset.** The dialog opens on the face of the text where the symbol goes; its list of fonts is the Font box's,
  narrowed by name. The list of subsets holds six sets (Common, Currency, Arrows, Math, Greek, Shapes) and then the Unicode blocks
  the face has a character in. A block holds what the regular face draws, in code order, without controls, spaces, blank marks and
  glyphs of colour alone. A set is shown whole, and a character the face lacks is drawn by another face, as the page draws it. The
  dialog opens on Common; a change of font keeps the subset when the face chosen has it, else it goes to Common.
* **The code.** The box Character code holds the chosen character's code. A code typed in hexadecimal, with or without `U+`, is
  taken on Enter or when the box is left: its character is chosen in its block. A code that is no number, is past U+10FFFF, is half
  of a surrogate pair, is not in the font or has nothing to show leaves the grid as it is and says why.
* **The face on Insert.** `text.insert` gets `font` when the face draws the character and the text would not use that face by itself
  (a face other than the text's, or a character of an East Asian or complex script). A character the face lacks gets no `font`.

* **A range replaced.** `text.insert {id, text, at, to}` puts `text` in place of the characters from `at` up to `to`, as
  `shape.set_text` does: fields and markers stay, and the characters put in join the run of the first one replaced.
  `to` is given with `at` only, and is not before it. A locked text refuses the replacement, as `shape.set_text` does.
* **The face of what is put in.** `font` names the face of the characters put in, checked as checks a name.
  Each one takes it in the cell it reads: a letter of an East Asian script in `AsianFont`, one of a complex script in
  `ComplexScriptFont`, every other in `Font`. The text around them keeps its own faces, and characters whose cell gives the face
  already get no cell. The face joins the drawing's font table.
  - The characters and the face are one undo step, **Insert text**.
  - A shape with `LockFormat` takes no `font`.
  - One call formats at most 256 stretches of one script.

## The Insert tab in the window

* **Pictures** (`window.insertPicture`) shows the desktop's file chooser on a thread of its own. The filter is the picture types,
  SVG and SVGZ among them, and all files as a second, because the engine tells a picture by its bytes. It sends `insert.picture` with
  the path chosen, and selects the shape. With `path` it needs no dialog.
* **Link** (`window.hyperlinks`, Cmd+K; one shape or more selected) opens the Hyperlinks dialog: a list of the shape's links,
  Address, Sub-address and Description, a button that adds a row, and Delete and Default. OK sends one `hyperlink.set`, and Cancel nothing.
  With nothing selected it opens on the links of the page on view, when the page has any.
  * **Browse...** beside the Sub-address opens the **Hyperlink** dialog: Page (the drawing's pages), Shape (text) and Zoom
    (Default Zoom, Page, Width, 50%, 75%, 100%, 150%, 200% and 400%). It opens on the page the Sub-address names, else the first.
    Its OK writes `<page>` or `<page>/<shape>` into the Sub-address of the draft, and the zoom into the row's `ExtraInfo`.
    It opens only for an empty Address, a zoom (an Address that starts with `?`) or the path of this drawing's own file. Else the
    dialog says that only places in a drawing can be browsed, or in this drawing for another `.vsdx`, `.vsd`, `.vdx` or `.diacraft`.
  * **Browse...** beside the Address opens a menu of **Internet Address...** and **Local File...**. Local File... is the desktop's
    file picker, titled Link to File, on a thread of its own, every file shown. Open writes the full path into the chosen row's
    Address and **opens nothing**, and a click never follows a link to a file. The browser version gives no path,
    so Local File... is greyed there.
  * Under the Address is the box **Use relative path for hyperlink**.
* **With several shapes selected** the list says it holds the links to add to the shapes, and starts on one empty row, whatever
  links they hold. OK sends one `hyperlink.add` with the rows that go somewhere; none sends nothing.
  * A shape passed over on a locked layer is counted in one notice: "Hyperlinks added to 1 shape; 1 shape on a locked layer was
    skipped." That is a layer locked while the dialog was open, because the window keeps such a shape out of a selection.
* **A Ctrl+click** on a shape with a link (with nothing else selected) asks `hyperlink.follow` where it goes. A link in this
  drawing shows its page and selects its shape. A web, FTP or mail address is opened at the next frame, after the last check.
* **On the desktop** the address is read by a URL parser, and the text it wrote is handed to the system's browser on a thread of
  its own.
  * One address opens at a time: a click while one is opening is answered in words, and nothing waits for the thread when the
    program closes.
  * An address the parser does not read is refused in words, so that no path is ever made of it.
  * A browser that cannot be started is said in the status bar with the address, and a click on those words copies it.
  * Every address, mail and FTP ones too, goes to the default **web browser**, which does what it does with it.
* **In the browser version** the address opens in another tab, after the same last check.
* `window.followLink` answers the address and does not open it, unless the program was started with `--automation-open-links`.
* **The shape's right-click menu.** A shape with links, right-clicked alone, lists them by name in place of **Hyperlink...**, then
  **Edit Hyperlinks...**, which opens the dialog.
  * The names and the order are `hyperlink.list`'s `menu_label` and `menu`: not the invisible links, the lowest `SortKey` first,
    then row order, each by its description, else by where it goes.
  * Choosing one follows it as a click does.
  * A connector's menu does the same with the links of a connector.
  * The menu of an empty part of the page lists the page's own links in the same way.
  * Elsewhere the menu's **Hyperlink...** opens the Hyperlinks dialog.
* **Field** (`window.field`) opens the Field dialog: a Category list, a Field Name list, a Data Format list with a **sample** of
  what the field will show, and a custom formula for the Custom category. OK sends one `text.insert_field`, at the caret of an
  open text box, in place of the letters selected in it, or at the end of the one shape selected.
* **Symbol** (`window.symbols {font?, subset?, code?, insert?, close?}`, `window.symbol {text, font?}`) puts characters at the caret or over the selection of an open text
  box, or at the end of the text of the shape selected. Both send `text.insert`, so the undo step is **Insert text** either way.

## Pictures, links and fields in files

* A picture, a link, a field and the characters of a symbol are cells and text, so `.diacraft` holds them as the model.
* **VSDX**, for a drawing made here, writes the picture as a part of the package with its relationship, the `Hyperlink` rows as
  cells, and the `Field` rows with their `fld`s.
* **`.odg`** writes a picture, a link as a `text:a` wrapper, and a page number, page count, file name and date field as the fields
  of that format. Any other field is written as the text it shows, and DiaCraft's data in the file keeps the field.
* **A picture added to a page of a VSDX file is written when the drawing is saved over that file**, as a picture of a page added
  in the session is. That is a row of the page part to a part that holds it: one of the file's that holds the picture, else one
  made from the drawing's bytes.
* **An embedded object that a paste or a move brought to such a page** is written as a row of the page part to the part that holds
  its document. An object whose document the drawing does not hold is refused in words: save the drawing as a `.diacraft` drawing or
  as another `.vsdx`. An object of an `.odg` drawing that an undo brings back after a Save As is no added one: the next save writes it
  again.
* **A field of the file whose characters a refresh changed keeps its element** in a save over the `.odg`. The splice writes the
  element again, its start and end tags as the file had them, around the changed characters.
* A field the model holds only as its text (an author's name, a fixed date) that was retyped is written as the typed characters,
  with a save note.

**Not built.**

* In the Hyperlinks dialog, Internet Address..., the Zoom list's Page and Width, and the box Use relative path for hyperlink are
  greyed. The order of the Zoom list is DiaCraft's own.
* With several shapes selected, the dialog shows none of their links, even the ones they share, and cannot change or take one
  away. The reference application's shared dialog also shows only the added row.
* A field is inserted by the dialog, not typed. No field is edited after it is made: change it by taking the text out and
  inserting it again.
* A field added to a text of an `.odg` file that is saved over is written as its text for other programs. DiaCraft's data in the
  file keeps the field, and a save note says both. The page number, page count and file name of an added shape are fields there
  too.

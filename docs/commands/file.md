# File commands

<!-- generated: commands file -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `document.activate` | Switch Windows | View > Window |  | document: text, the id of the document to make the active one: drawing, or master:N for a master window (see document.list). Every command then works on that document, and the drawing is as it was when it is made active again | edit |
| `document.inspect` | Inspect Document |  |  | language: text, optional, a code the window offers (en for English). With it source_template has name, and shown, the name in that language | query |
| `document.list` | Documents |  |  | none | query |
| `document.remove_bpmn_details` | Remove Technical Details of BPMN Files |  |  | none | edit |
| `document.remove_bpmn_settings` | Remove Settings of Other Programs |  |  | details: true or false, optional. Whether the technical details of BPMN files go too, in the same undo step (default false: they stay). Answers {holders}, how many elements held settings, and with details true also details, how many held details | edit |
| `document.remove_unshown_objects` | Remove Objects and Pictures No Shape Shows |  |  | fills_in_styles: true or false, optional. Whether the pictures of fills that only a named style of the file uses go too (default false: they stay). Answers {removed, bytes}: how many things were taken out of the drawing and the bytes of their files. It takes out the embedded documents, controls, pictures and linked file addresses that no shape shows, and the pictures of fills that no shape, master, style of a shape or background uses, as one undo step. With none, it answers removed 0 and records no step | edit |
| `document.run` | Run in Document |  |  | document: text, the id of the document to run the command in. It is drawing, stencil:ID for a stencil open for editing, or master:N for a master window (see document.list); command: text, the id of the command to run, which may not open, close, save or switch documents. Those are document.activate, document.run, file.new, file.open, master.edit, master.close and the stencil commands that open, close or save a stencil, which name the stencil in their own params, and in a stencil edit.undo and edit.redo, as a change of a stencil is a step of the drawing's undo history; params: object, optional, the command's own params. The step the command makes is recorded in that document's undo history, and one made in a stencil in the drawing's. The active document is the one it was before | edit |
| `file.check_compatibility` | Check Compatibility | File > Info |  | path: where the drawing would be written, as file.save_as takes it (its extension says which kind of file it is). Left out, it means the drawing's own file, as file.save saves it; drop_macros: true to leave the macro project out of the file, as file.save_as takes it. It is false when left out, and given only with a path; drop_objects: true to leave the embedded objects of the other format out of the file, as file.save_as takes it. It is false when left out, and given only with a path; force: true to ask as a save with force would. Such a save writes over the drawing's own file even if something else has changed it on the disk after the drawing was opened or last saved (false when left out); drop_unread: true to replace a .bpmn file that holds things the drawing was not given, as file.save_as takes it (false when left out) | query |
| `file.export` | Export | File |  | path: where to write the picture, and its extension (.png, .jpg, .gif, .tif, .bmp, .emf, .wmf, .svg or .pdf, in any case) says which. A JPG may be named .jpeg, .jpe or .jfif, a TIFF .tiff and a BMP .dib. A .emz or .wmz name writes the EMF or the WMF, and a .svgz name the SVG, in one gzip stream (RFC 1952), with the same choices, refusals and limits as the plain type, and the answer adds `plain_bytes`, the size of the plain file. It may be a .drawio or .dio file, a copy of every page of the drawing as one diagram file, whose `written` field says what the file could not keep. A stencil is refused, and a macro project is left out and said there. It may be a .drawio.svg or .drawio.png, the picture of one page with that diagram file inside it. It may be an .html or .htm file, a web page: one file of inline SVG with a list of links to the pages, no script and nothing fetched, whose `pages`, `title` and `details` are below. It may be a .pptx file, a presentation: a wide slide for each page with the page's name as its title and the page as a picture under it, which takes `page` and `pages` and no other choice. A .bpmn name writes a BPMN 2.0 process model of the pages chosen that hold a BPMN shape, as a copy, whose `written` field says what the file could not keep (a stencil is refused). It takes `page`, `pages`, `details` and `simulation`, and refuses dpi, text, transparent, compressed and title. A .mmd or .mermaid name writes one page as a Mermaid flowchart, whose `written` field says what the text could not keep (a stencil is refused). It takes `page`, and refuses dpi, text, transparent and compressed. An .excalidraw name writes one page as an Excalidraw scene, whose `written` field says what the file could not keep (a stencil is refused). An .excalidraw.png or .excalidraw.svg name writes the picture of that page with the scene inside it; page: the ID of the page to export. It is the first page that is not a background when left out, and it is ignored for a .drawio file, which holds every page. It is the page drawn by a .drawio.svg or .drawio.png, and the one page of a web page or a presentation, which is refused with pages; pages: for a web page, a presentation or a BPMN file only. It is `all` (the default: every page that is not a background, in order) or a list of page ids. Each is a page of the drawing, refused with page; title: for a web page only, the title and heading of the page (the drawing's file name without its type when left out). The title of a presentation is the drawing's own, which document.set_properties sets; details: for a web page or a BPMN file only. It is true (the default) for a closed Shape data table under each page that has shown shape data rows, and for the Shape Data in a BPMN file, false for none; dpi: pixels to the inch of a raster picture (PNG, JPG, GIF, TIFF or BMP), the short form of a custom resolution each way alike with no bound of 400. It is 96 when left out, above 0 and at most 2400, and refused with options.resolution, for an SVG, a PDF, an EMF, a WMF, a .drawio file, a web page or a presentation; text: for an SVG, a PDF or a web page. It is `text` (the default: letters are text where the font allows it) or `outlines` (every letter as paths), refused for a .drawio file or a presentation; transparent: true for no white paper under the drawing of a PNG, an SVG or a PDF, and for the see-through colour of a GIF being that of the background nothing draws on. It is refused for another type, a .drawio file, a web page or a presentation; compressed: true for the compressed form of a .drawio or .dio file. It is the same for the file inside a .drawio.svg or .drawio.png (false when left out: plain). Another type takes no form from it, and a web page or a presentation refuses it; simulation: for a .bpmn file only, false to leave the simulation out. It is true when left out; drop_unread: for a .bpmn file only, true to replace a .bpmn file that is an earlier form of the drawing's model and holds things that the new file lacks. It is false when left out: such an export is refused with the list of them, and nothing is written; scope: what the picture is of, for a raster picture, an EMF, a WMF, an SVG or a PDF. It is `page` (the default: the page on its paper), `content` (the box round every shape of the page, those of its background pages counted, line widths and shadows inside) or `selection` (the shapes of `shapes`, alone). A PDF may also be `all` (every page that prints, in file order), `view` (the part `view` of a page) or `custom` (the pages `from` to `to`). With such a scope, with `selection` or with `pdf` a PDF is published: its links, a contents list and its properties are in it, a layer is taken by its Print cell, and a selection is a page as large as its page. A page with nothing to draw is refused under `content`, and so is a selection that draws nothing; view: for a published PDF of the scope `view`, the part of the page as {left, bottom, right, top}. It is in inches from the page's lower left corner, cut to the page; from: for a PDF of the scope `custom`, the first page. It is counted from 1 among the pages that print; to: for a PDF of the scope `custom`, the last page, at most their count; pdf: for a PDF, the choices of the published file, an object with `minimum_size`, `color_as_black`, `background`, `properties`, `tags` and `archive`, each true or false. Left out, `background`, `properties` and `tags` are true and the others false; name: for a published PDF, the name that heads its contents list. It is the drawing's file name without its type, else its title, when left out; shapes: the ids of the shapes of a `selection`. It is needed for that scope and refused for another. With no `page`, the page is the first that holds them all; options: the choices of a raster picture, an object. Its keys are `resolution` (`screen`, `printer`, `source` or {"x", "y"} of 32 to 400), `size` (`screen`, `printer`, `source` or {"width", "height", "unit"} of `px`, `cm` or `in`), `background` (#RRGGBB), `rotation` (`none`, `left` or `right`), `flip_horizontal`, `flip_vertical`, `interlace` (PNG and GIF), `color_format` (PNG, TIFF and BMP: `bilevel`, `color16`, `color256`, `high16`, `true24`, `gray16` or `gray256`, JPG: `rgb`, `ycc`, `gray` or `cmyk`), `color_reduction` (PNG, GIF, TIFF and BMP: `none`, `adaptive`, `diffusion` or `halftone`), `transparent_color` (PNG and GIF, #RRGGBB), `compression` (TIFF: `none`, `group3`, `packbits`, `group4`, `lzw` or `modified_huffman`, BMP: `none` or `rle`), `operation` (JPG: `baseline` or `progressive`) and `quality` (JPG, 0 to 100). A key the type does not have, and a pair of choices that do not go together, are refused; screen_ppi: the pixels to the inch of the screen, for a raster picture, 96 when left out; printer_ppi: the pixels to the inch of the printer, 600 when left out | edit |
| `file.new` | New | File | `Cmd+N` | template: text, optional. A built-in id from template.list or a template file (.diacraft-template, .otg, .vstx or .vstm), blank when omitted; units: metric or us for a built-in or blank drawing. It defaults to the system measurement region; variant: text, optional, only with a built-in template that has variant_choices in template.list (cross_functional_flowchart). It is cross_functional (the template's own drawing), horizontal, shared_process or vertical, the last three making their lanes with a sample flowchart on them (not with wizard or sample); wizard: optional object for a built-in startup wizard. It is either {empty:true} to create its template page or {input:{...}} with the complete parameters of its diagram builder; sample: text, optional, an id from sample.list. That sample diagram is made by running its script into a drawing of its own, unsaved and with no file, in the units given (not with template or wizard); language: text, optional, a code the window offers, English when omitted. The content of a finished BPMN process, and the lane and phase titles of a cross-functional variant, are in that language, where a text with no translation stays English | edit |
| `file.open` | Open | File | `Cmd+F12` | path: the drawing, stencil or template file to open (.diacraft, .diacraft-stencil or .diacraft-template, DiaCraft's own, or .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm), or an OpenDocument drawing (.odg) or drawing template (.otg). The file's own type decides, not its extension. A flat drawing .fodg is read, saved back as a flat file by file.save, and saved by file.save_as as a .diacraft file, an .odg or a VSDX type, as any drawing is, but never as a .fodg. It may be a draw.io diagram (.drawio or .dio, and any file whose bytes are one, a .xml among them, and an SVG or a PNG image that holds a diagram). The bytes decide, and the window's Open dialog lists only .drawio and .dio. Such a diagram opens as a drawing of its own that has no file, clean and with nothing to undo, and the result's imported field says what the open left out, drew plainly or routed again. An opened diagram has no file of its own, and file.save_as writes it as a .drawio file too, or as a .diacraft file, an .odg or a VSDX type. Its own file is written only by a save or an export that names it. It may be a legacy XML drawing, stencil or template (.vdx, .vsx or .vtx, told by its root). That opens as a drawing of its own that has no file, and a .vsx as a stencil of its own, clean and with nothing to undo, with what the open left out in the result's imported field. No save writes these three types. It may be an SVG drawing (.svg or .svgz, told by its bytes) that holds no diagram. That opens as a drawing of its own holding it as one picture in the middle of its page, with no file, clean and with nothing to undo, the result's warnings saying why a picture shows as a placeholder. It may be a scene (.excalidraw, .json or a scene inside a .png or .svg file) or saved clipboard JSON, which opens as a drawing of its own with counted import notes and no source file to save over. It may be a DOT graph (.dot or .gv), a GraphML graph (.graphml) or a Mermaid flowchart, sequence diagram or class diagram (.mmd or .mermaid), each opening as a drawing of its own with editable shapes and glued connectors. The answer's file.diagram is flowchart, sequence or class for a Mermaid file. It may also be a BPMN process model (.bpmn) or an XPDL process model (.xpdl, or an .xml file whose root is an XPDL Package), opening as a drawing of its own with editable BPMN notation; edit_template: true to open a template file itself, to change the template. It is false when left out. A template then opens as a drawing made from it, which has no file until it is saved with file.save_as; as_copy: true to open the file as a copy (Open a copy on a recent drawing's row). The copy is a drawing of its own that holds what the file holds, has no file, is clean and has nothing to undo, and that file.save_as gives a file to, while the file itself is only read. The answer's file.as_copy is true (false when left out) | edit |
| `file.print` | Print | File | `Cmd+P` | path: where to write what would be printed, a PDF with a page for each sheet of paper (.pdf, in any case); page: the ID of one page to print. It is every page that prints when left out, or the page of a scope that names one; text: `text` or `outlines`. With `text` (the default) letters are text where the font allows it, and with `outlines` every letter is drawn as paths; color: `color` or `grayscale`. With `color` (the default) the drawing's colours print, and with `grayscale` black and white: every colour as its grey, 0.299 red + 0.587 green + 0.114 blue; scope: what to print. It is `all` (every page that prints, in file order), `current` (the page `page` names) or `view` (the part `view` of the page `page`). It may also be `selection` (the shapes `shapes` of the page `page` and nothing else) or `custom` (the pages `from` to `to`). When it is left out `page` prints that page, and no `page` every page; view: the part of the page in view, {left, bottom, right, top}. It is in inches from the page's lower left corner, cut to the page; shapes: the IDs of the shapes to print, a member of a group printing with its group; from: the first page to print. It is counted from 1 among the pages that print; to: the last, at most their count | edit |
| `file.print_header_footer` | Read Print Header and Footer | File |  | none | query |
| `file.print_preview` | Print Preview | File |  | page: the ID of one page to look at. It is every page that prints when left out, or the page of a scope that names one; scope: what to print. It is `all` (every page that prints, in file order), `current` (the page `page` names) or `view` (the part `view` of the page `page`). It may also be `selection` (the shapes `shapes` of the page `page` and nothing else) or `custom` (the pages `from` to `to`). When it is left out `page` prints that page, and no `page` every page; view: the part of the page in view, {left, bottom, right, top}. It is in inches from the page's lower left corner, cut to the page; shapes: the IDs of the shapes to print, a member of a group printing with its group; from: the first page to print. It is counted from 1 among the pages that print; to: the last, at most their count | query |
| `file.save` | Save | File | `Cmd+S` | force: true to save over the file even if something else has changed it on the disk after the drawing was opened or last saved (false when left out). A drawing opened from an .odg is saved as an .odg (an .otg as the template it is), and a change the .odg writer does not write is refused with the reason and nothing is written. A drawing opened from a flat .fodg is saved back as a flat file, whatever the file is called. A drawing opened from a .diacraft file, or saved as one with file.save_as, is saved as a .diacraft file of the same kind (a drawing, a stencil or a template), whatever the file is called. One opened from a VSDX file is saved as that. A drawing whose own file is a .drawio or .dio (one that file.save_as wrote) is written again as that, every page, from the drawing alone, in the form (plain or compressed) that Save As chose. The result's `written` field says what the file could not keep. A file is never turned into another format by its name: a file whose name is another format's (a VSDX package called a.odg, an .odg called a.diacraft) is refused with the way out, which is file.save_as | edit |
| `file.save_as` | Save As | File | `Cmd+Shift+S` | path: where to write the drawing, and its extension says which kind of file it is. It may be .diacraft, .diacraft-stencil or .diacraft-template (DiaCraft's own format, which any drawing can be saved as, and the default for a drawing with no file). It may be .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm: a drawing opened from a VSDX file is written into that file's own parts as before. A drawing with no file and a .diacraft drawing have no VSDX file to write into, and are written from the drawing alone. It may be .odg (a drawing) or .otg (a drawing template), the OpenDocument package: a drawing opened from an .odg is written into that file's own package. A drawing with no file and a .diacraft drawing are written from the drawing alone, and a stencil is never saved as one. It may be .drawio (or .dio, its other name), every page of the drawing as one diagram file, written from the drawing alone, whose `written` field in the result says what the file could not keep. A stencil is never saved as one, and every page is written whatever is shown. It may be .drawio.svg or .drawio.png (any case), the same file inside the SVG or the PNG picture of the first page. It may be .excalidraw, one page of the drawing as an Excalidraw scene, written from the drawing alone, whose `written` field says what the file could not keep (a stencil is never saved as one). The file written becomes the drawing's own file. A drawing with a page that its .excalidraw file does not hold stays unsaved (`dirty` true), and a later file.save writes the same page again, the first when that page is gone. It may be .bpmn, a BPMN 2.0 process model of every page that holds a BPMN shape, written from the drawing alone, whose `written` field says what the file could not keep (a stencil is never saved as one, and neither is a drawing without a BPMN shape). The drawing stays unsaved (`dirty` true) while the last save left out something a person drew. A drawing is saved in its own format unless this names another. A save across the VSDX and OpenDocument formats writes the file from the drawing alone, and what the type cannot say rides inside the file: the result's `carried` field says what. A flat .fodg is never offered (save the drawing as an .odg). A drawing opened from a flat .fodg is saved by this command as any drawing is, written from the drawing alone. The .fodg is left as it is, and file.save writes it back as a flat file; force: true to save over the drawing's own file. It does so even if something else has changed it on the disk after the drawing was opened or last saved (false when left out); drop_macros: true to leave the macro project out of the file. It does so when the drawing holds one and the type cannot hold it: a VSDX type that allows no macros (.vsdx, .vssx or .vstx, whatever language the project is in), or a file of the other format. It is false when left out: a save to a type that cannot hold the project is refused, and nothing is written. A Save As that leaves it out leaves it out of every file.save into that file after it, and the drawing keeps it; drop_objects: true to leave the embedded objects of the other format out of the file. Each shape that showed one shows its picture, and the drawing still holds them. It is false when left out, and the objects are then written where the type can hold them and ride in the file where it cannot. A Save As that leaves them out leaves them out of every file.save into that file after it. The result's `carried` says what the file carries. A .drawio file holds each object as its picture whatever this says, and no macro project. So a drawing with one is saved as it only with drop_macros; compressed: true for the compressed form of a .drawio or .dio file. It is the same for the file inside a .drawio.svg or .drawio.png (false when left out: plain). Another type takes no form from it; page: for an .excalidraw file only, the ID of the page it holds (the first page that is not a background when left out). It is refused for a .bpmn file, which holds every page; pages: not for a save, which holds every page: file.export chooses pages; simulation: for a .bpmn file only, false to leave the simulation out. It is true when left out, and file.save keeps the choice of the Save As; drop_unread: for a .bpmn file only, true to replace a .bpmn file that is an earlier form of the drawing's model and holds things that the new file lacks. It is false when left out: such a save is refused with the list of them, and nothing is written. A file.save never asks, since the file is then the drawing's own | edit |
| `file.set_print_header_footer` | Edit Print Header and Footer | File |  | header_left: text, optional, the left text of a printed header (empty clears it, as with the other five texts); header_center: text, optional, the centre header text; header_right: text, optional, the right header text; footer_left: text, optional. The left footer text; footer_center: text, optional, the centre footer text; footer_right: text, optional, the right footer text; header_margin: number, optional. The distance from the top of the paper in inches; footer_margin: number, optional, the distance from the bottom of the paper in inches; font_family: text, optional. The shared font family (empty for the default); font_points: whole number, optional, the shared font size in points; bold: true or false, optional. Use the bold face; italic: true or false, optional, use the italic face; color: text, optional, the text colour as #rrggbb | edit |
| `file.status` | File Status | File |  | none | query |
| `report.export` | Export Shape Report to CSV | Review > Reports |  | report: text, the id of a report that report.list gives or its name in any letter case, as report.run reads it; path: text, the file to write, whose name must end in .csv in any letter case. Another type is refused before anything is read, and so is the drawing's own file, and the file is written whole or not at all; scope: text, optional. With page (the default) it reads one page, and with all every page, the foreground pages in order and then the background pages, with a Page column first; page: whole number, optional, only with scope page. The id of the page read (default: the first page that is not a background); separator: text, optional, comma (the default), semicolon or tab. Answers {report, name, path, bytes, scope, pages, matched, rows, read, cut, notes, message}. Its bytes is the file's size, pages the pages read and matched the shapes of the report's class. Its rows are the records written under a heading record (for inventory one for each kind of shape, and with scope all one for each page and kind). Its read is the shapes the scan read, and cut whether a cap stopped it (at most 20000 shapes read on a page and 200000 in all, 100000 records and 64 MiB). Its notes are the caps met, the fields that got a quote before them because a spreadsheet would run them, the fields cut at 32767 characters and the values of Shape Data longer than 32768 characters that were cut as they were read, never written into the file. The columns are report.run's, so the heading of a process list's file starts with Displayed Text. A run that matches nothing answers matched 0 and message (inventory's goes on to say what it counts when the scan read shapes) and writes no file. It changes nothing in the drawing and records no undo step | edit |
| `report.list` | List Shape Reports | Review > Reports |  | none | query |
| `report.run` | Run Shape Report | Review > Reports |  | report: text, the id of a report that report.list gives (inventory, door-schedule, window-schedule, space-report, asset-report, move-report, equipment-list, pipeline-list, valve-list or instrument-list) or its name in any letter case; page: whole number, optional. The id of the page read (default: the first page that is not a background); place: true or false, optional. Whether the table is placed on the page as well, as one undo step (default false); at: array of two numbers, optional, with place. It is where the table's centre goes, in inches from the page's left edge and from its bottom edge (default: the page's centre). Answers {report, name, page, matched, columns, rows, read, cut, notes, message, id, width, height}. Its matched is the shapes of the report's class, and columns {key, label} in order. Each list's first column, Displayed Text, is always there, and in the equipment, pipeline and instrument lists it holds the shape's tag where the shape has no text. Its rows are the cells of each match as plain text, at most 500 rows of at most 16 columns and 160 characters a cell. For inventory there is one row for each master's name with how many shapes of it the page holds, in name order. The connectors of the Connector tool are in the row Dynamic connector, the shapes with no master's name are left out, and matched is the shapes counted. Its read is the shapes the scan read (at most 20000, top-level shapes and members), and cut whether a cap stopped it. With place it adds the table's id and its size in inches. A run that matches nothing answers matched 0 and message (inventory's goes on to say what it counts when the scan read shapes), places nothing and records no undo step | edit |
| `sample.list` | Sample Diagrams | File > New |  | none | query |
| `template.list` | Templates | File > New |  | query: text, optional, at most 128 characters. Each word must start a word of the template's name, category, ID, description or keywords, ignoring case and accents, in English or in the language asked for. Omit it or use empty text for the full catalogue; language: text, optional, a code the window offers (en for English). It adds shown, the name in that language, beside each name | query |
<!-- end generated -->

## Results

| Command | Answer |
|---|---|
| `document.activate` | `{document, switched}`. No undo step, and no document changed. `switched` is false for the document that is active already. A call that would change the active document is refused inside a batch. A stencil is never the active document: it has no page to show. |
| `document.inspect` | `{title, version, pages: [{id, name, background}], history: {undo, redo}}`, the pages in the order they are numbered: the foreground pages first, then the background pages, each in the file's order. The list below the table has the members that it adds for some drawings. |
| `document.list` | `{active, documents}`, each document `{id, kind, title, active, unsaved}`, and for a master window `owner` and `master` (the master's `ID`). The drawing is first, and with no drawing open `active` is null. |
| `document.remove_bpmn_details` | `{holders}`: how many elements held [technical details of a BPMN file](#technical-details-of-a-bpmn-file). One undo step, or none when `holders` is 0. |
| `document.remove_bpmn_settings` | `{holders}`: how many elements held [settings of other programs](#settings-of-other-programs). With `details: true`, also `details`: how many elements held [technical details](#technical-details-of-a-bpmn-file). One undo step. |
| `document.remove_unshown_objects` | `{removed, bytes}`: the things taken out of the drawing and the bytes of their files. One undo step, or none when `removed` is 0. |
| `document.run` | `{document, command, result}`, `result` being the command's own answer. The document is active for the call only, a failure included, and the command's undo step is recorded in that document, or in the drawing for a stencil. |
| `file.check_compatibility` | `{writer, format, variant, carried, checked, bytes}`: what the save would write, made in memory and not written. The writer is `diacraft`, `vsdx_model`, `odg_model`, `vsdx_splice`, `odg_splice`, `drawio_model`, `excalidraw_model` or `bpmn_model`, and for `bpmn_model` the answer also holds `written`. It adds `notes`, a line for each thing that no shape shows, when there is one. It fails as the save would, in the same words, and changes nothing. |
| `file.export` | `{format, page: {id, name}, width, height, bytes, skipped: [{kind, count, first}], scope, part: {left, bottom, width, height}}` for a picture. The size is in the format's own units and `part` in inches. A raster picture adds `ppi: {x, y}`, and an SVG with shapes of hidden layers adds `hidden_shapes`. A draw.io name answers, a web page, a presentation, and a Mermaid name. |
| `file.new` | The drawing as `document.inspect` gives it, with `template` (`{id, name, builtin: true, units}`, and `variant` when one was asked for), `stencils` (`{open, ignored}`) and `warnings`. A template file adds `file`. A sample adds `sample` (`{id, name}`). With `language`, `template` also has `shown`, the name in that language. |
| `file.open` | The drawing as `document.inspect` gives it, with `file`: `{variant, bytes, warnings, warning_count, skipped_count, diacraft}`, and `stencils` when the file's list opened any. `diacraft` is `{state: "absent"}`, `{state: "loaded", version, children}` or `{state: "unreadable", why}`. |
| `file.print` | `file.print_preview`'s answer, with `bytes` and `skipped` added. It writes the PDF a printer would be given, a page for each sheet, and changes nothing in the drawing. |
| `file.print_header_footer` | `header` and `footer`, three stored texts each (left, centre, right); `header_margin` and `footer_margin` in paper inches; `font_family`, `font_points`, `bold`, `italic` and `color`. |
| `file.print_preview` | `{sheet_count, pages: [{page: {id, name}, paper: {kind, name, known, width, height}, orientation, sheet, printable, page_size, scale, across, down, sheets: [{number, column, row}]}], jobs: [{first, sheets, paper}]}`, sizes in inches. A print the drawing cannot have is an error in words. |
| `file.save` | As `file.save_as` answers for the drawing's own file and type. An `.odg` answers, a `.diacraft` file, and a draw.io file. |
| `file.save_as` | For a VSDX type `{bytes, variant, dirty: false, parts: {kept, rewritten, added, removed}, warnings, warning_count, carried, checked}`: `carried`, and `checked`. The other formats answer as their rules say. Both save commands add `flushed: false` when the system did not confirm the file ([Saving](#saving)). |
| `file.set_print_header_footer` | The answer of `file.print_header_footer`. One undo step. |
| `file.status` | `{dirty, has_file, format, variant, kind}`. |
| `report.export` | `{report, name, path, bytes, scope, pages, matched, rows, read, cut, notes, message?}`. It writes the CSV file whole or not at all, changes nothing in the drawing, and is no undo step. A run that matches nothing writes no file and says `No shape on the page matches the report "<name>", so no file was written.` |
| `report.list` | `{reports: [{id, name, description, provisional, columns: [{key, label}]}], caps: {shapes, rows, columns, cell_chars}}`, the ten in the dialog's order, Inventory first. A query. |
| `report.run` | `{report, name, page, matched, columns, rows, read, cut, notes?, message?, id?, width?, height?}`. With `place: true` the table is placed as one undo step, and the answer adds its `id` and size in inches. A run that matches nothing answers `matched: 0` and `message`, places nothing, and records no undo step. |
| `sample.list` | `{samples: [{id, name, description, stencils: [{id, name}]}]}`, in the order of the gallery. The scripts are not run. |
| `template.list` | The matching entries whose stencils have shipped, their categories and the ordered Featured IDs. Each entry has its default page, theme and stencils, its `variants` (the units), a `starts` entry per unit (pages, paper size in inches, stencil IDs), and `variant_choices` where it has kinds. With `language`, each entry and each of its `variant_choices` also has `shown`, the name in that language; `name` stays English. |

`document.inspect` adds a member when the drawing has something to say in it:

- `source_template` (ID and units), when the extended properties record a known template filename. With `language` (a code the
  window offers) it also has `name`, the template's name in English, and `shown`, the name in that language.
- `unshown_objects`, when the drawing holds what no shape shows:
  `{count, bytes, items: [{part, bytes}], kept_by_styles?: [{fill, bytes, styles}]}`, at most 20 of each.
- `bpmn_settings`, when elements of the drawing hold [settings of other programs](#settings-of-other-programs):
  `{holders, bytes, programs, namespaces}`.
- `bpmn_details`, when elements of the drawing hold [technical details of a BPMN file](#technical-details-of-a-bpmn-file):
  `{holders, bytes}`.

## Saving

- **A refused save says what to do.** A save to a VSDX type that cannot be made says what stands in its way, such as two pages
  that share one drawing, a damaged theme or a drawing too large. The words name Save As a `.diacraft` file where the old file
  cannot take the change, where a VSDX file cannot hold the drawing, and where the fault is DiaCraft's own. The sentence that
  names parts and relationships goes to the log.
- **A file changed on the disk is not replaced without `force`.** The session records the size, the modified time and the
  content of the file it read or wrote. `file.save`, and `file.save_as` onto the drawing's own file, compare them with the
  file before they write. Where the size and time match, they read the file once to compare its content. If anything
  differs, the command fails with an error that says so and names `force`, writes nothing, and leaves the drawing as it was.
  `{"force": true}` saves anyway. A file that has gone from the disk is written again. A save as another file is not
  compared. A file that cannot be read is judged by its size and time. In the browser only a stencil of My Shapes is
  compared by content.
- Our rule. In the window that error is a question: Overwrite (the same command with `force`), Save As, or
  Cancel. A save that was to be followed by a close is followed only when the file is written.
- Our rule. While a file is being read, the window takes no edits from the person. A program on the control
  channel is not held.
  - A file that a person opens gets a tab of its own, so what the program changed stays in its drawing.
  - A program's `file.open` was to take the place of the drawing in front. When that drawing changes while the file is read, the
    drawing is kept, the file is not opened, and the answer says so.
- Our rule. The desktop window makes and writes the file of a save beside its own thread, and goes on drawing. The
  drawing that is being saved takes no changes until the save has ended: none by key or by hand, and none from a program, which is
  told "A save is under way. Try again when it has ended." Queries, exports and changes to the other open drawings go on.
  - A save that has not ended after half a second shows a card over its drawing, "Saving Plan.vsdx...", and the seconds from the
    second one on. The card has no Cancel. The tabs of the other drawings stay free.
  - A program's `file.save` or `file.save_as` is answered when the save has ended, with the command's result or its error. One of
    a drawing that is being saved already waits its turn. A save inside a `command.batch` or a `document.run` holds the window.
  - `file.new`, `file.open` and `window.closeDrawing` of a program are refused, with the same words, for the drawing that is being
    saved. When a person asks for one of the three, it waits for the save, and is dropped when the save fails.
  - No recovery copy is written while a save runs. DiaCraft that ends waits for the save, 10 seconds at most. A save that has not
    ended by then leaves the recovery copy, if there is one, for the next start.
  - The browser has no other thread for it: a save there runs to its end on the page's thread.
- **A link is resolved when the drawing is opened.** A drawing opened or saved through a link writes the file the link led
  to then. `file.save` and `file.save_as` judge the extension of the file that would be written. `file.save` of a file
  opened from a name with another extension is an error, and `file.save_as` names the kind of file.
- **A folder the system does not confirm** (ours). Some network drives and mounted file systems take the saved file and never
  confirm that its folder is on the disk. The save is done all the same: the file holds the drawing, and the drawing has
  no unsaved changes. The answer of `file.save` and `file.save_as` then has `flushed: false`. A safe save has no such
  field. If the power fails in the next moments, the old file may be there again.
  - The window says it in the status bar, once for each folder in a run of the program: "Saved Plan. This folder does not
    confirm that the file is on the disk, so DiaCraft keeps a recovery copy." With recovery copies turned off, the
    sentence ends after "on the disk".
  - The window writes a recovery copy at once, although the drawing has no unsaved changes. The copy goes with the next
    save that is safe, when the drawing is closed, or when DiaCraft ends in the ordinary way. After a loss of power the
    next start offers it, and its row says "Saved, but not confirmed on the disk".
  - `diacraft-cli convert` still ends with status 0 and says it in one line on standard error. Exports, settings and
    stencils do not say it.
- Our rule. A save of a VSDX type reads the file it made back to check it, a page at a time. A shape the file says as
  the drawing does is the drawing's own as soon as its page is read; of a page of 8 MiB of XML or more, as soon as a run of 1,024
  shapes is read. What the save holds at its worst moment and 150 MiB for the program may come to 2,883 MiB.
  - **From its first moment to its last** a save holds what the session holds, the file the drawing stands on, the pictures and
    kept parts, and a tenth of the drawing for the room round its allocations.
  - **While the file is made** it also holds the package of the file the drawing stands on, inflated, and the text of the file
    being made.
  - **While the file is read back** it also holds the file it made, its text, a copy of its pictures, and the page or the run of
    shapes that is being read. The package of the old file is let go of by then, so the figure is the larger of the two moments
    and not their sum.
  - **A file whose shapes differ from the drawing's holds more**, and is not kept when that passes the same figure.
  - **The session holds a drawing it saved once.** The model the file reads as is kept for the next save to compare with. It
    shares each page, master, style sheet and shape that equals the drawing's own.
  - **A save with no room lets go of what the session keeps beside the drawing, the least that makes the room.** First these are
    the undo and redo steps. Then it is the model of the file as well, and the file is written whole from the drawing.
  - The first of the answer's `warnings` say which was let go of, and that the file was written whole.
  - Nothing is let go of when that would not make the room. A stencil, and a drawing that stands on an `.odg`, let go of the
    steps alone.
  - `file.check_compatibility` lets go of nothing. It is refused, in words that say the save itself has the room.
  - **The figure is known before anything is made**, and it is a little more than the save takes. A drawing of plain shapes on
    three equal pages has the room of a `.vsdx` save at 77,000 shapes, about as many as open.
  - **A drawing of a few very large shapes can open and have no room for a save**, because a run of 1,024 of them is most of the
    drawing.
  - **A `.diacraft` save is held to what an open of the file may take**, so that the file opens again. Of plain shapes on three
    equal pages, it is refused from about 58,000 shapes. A `.vsdx` save takes such a drawing.
  - No option raises the figure. The drawing saves once a page or enough shapes are deleted. To keep all of it, save it in
    parts: delete the other pages and use Save As, once for each part.
- Our rule. A drawing that one type of file refuses for its size is saved as another. The refusal begins with the
  types that take the drawing, by their endings: "the drawing is too large for this type of file, so save it as .diacraft /
  .vsdx (Save As)". DiaCraft's own type stands first. A VSDX type is named only when the data of another format that the drawing
  carries fits in one: a drawing read from a large `.odg` may carry more than the 60 MiB that such a file takes. The cause
  follows. A stencil, a template and a drawing with macros are named the types of their kind. When no type takes the drawing,
  the refusal names none.
  - A `.diacraft` save refused for the drawing's size ends with "remove shapes or pages, or save the drawing in parts". So
    does a save of a VSDX type that has no room.
- **The six VSDX types.** A file is a drawing, a stencil or a template, with macros allowed or not, by the content type of
  its document part and not by its extension. `file.save` keeps the type the package has, and `file.save_as` takes the type
  from the extension.
  - **A template opens as a drawing made from it** (`file.open` without `edit_template`). The session keeps no file's bytes
    and no path, so `file.save` is an error that says to use `file.save_as`, and `file.status` says `has_file: false`. The
    drawing is unsaved from its first edit, and the template on the disk is never written. The drawing's creation date is
    the time it is made. `file.open {edit_template: true}` opens the template itself.
  - A Save As between the types rewrites the document part's content type and keeps every other part. A drawing or template
    saved as a stencil keeps its pages and says so in `warnings`. A stencil saved as a drawing or a template gets an empty
    page part for each page that had none.
- **Macros are bytes.** The VBA project of a `.vsdm`, `.vssm` or `.vstm`, with its signature parts, is kept by every save,
  never run and never read.
  - Saving a file that holds one as `.vsdx`, `.vssx` or `.vstx` fails with an error that names the two choices, and writes
    nothing. `file.save_as {drop_macros: true}` leaves the project out of the file with every relationship to it, names its
    parts in `warnings`, and counts them in `macros_dropped`. The drawing keeps its file, so the macro file is untouched.
  - A part named as a part of a project is treated as one, whether or not the file calls it one
    ([`diacraft-format.md`](../diacraft-format.md) 7.3).
  - The window shows that refusal as the card "Leave the macros out?", and Save without runs `file.save_as` again with
    `drop_macros`. A program gets the error and no card. `file.save` keeps the type and is never refused for macros, and no
    save is refused for an embedded object.

### What a VSDX save writes

- Our rule. A save of a VSDX stencil writes the stencil's own title as `dc:title`. A title a person or a
  file gave is kept by every save. `Untitled`, or a blank title, is no name: a stencil made by a first save or a Save As is
  written with no `dc:title` element, and no name is made up from the file's. A save into the drawing's own file leaves the
  title that file holds.
- Our rule. A master's `Prompt` stays exactly as it is, the empty one too. A save of a VSDX stencil that
  writes the file anew or changes it gives every master that has none, in this order:
  - the `Prompt` the drawing's file holds for it, also when the master was changed after it. Its `ID` and its `BaseID` find
    it there. Where it has no `BaseID`, its `ID` with its name or its shapes does;
  - else the alt-text description of its one top-level shape (`master.alt_text`, at most 32,768 characters);
  - else its own `Name`, or its `NameU`.

  A save with no change writes the file as it was. A drawing saved as a drawing or a template gets no prompt. The title, the
  prompts and the absence of Quick Shapes are the file's alone: a stencil save does not change the drawing in the session.
- Our rule. A stencil file has no place for Quick Shapes, so a save of a VSDX stencil leaves DiaCraft's
  `quick_shapes` data out of the file, and only that. A stencil opened again has no choice of its own.
- Our rule. A save of a VSDX file, a stencil or a drawing, writes each master that DiaCraft made or changed
  with an icon. DiaCraft draws it from the master's shapes: an `.ico` of one 32 by 32 picture, a 32-bit bitmap with its mask
  (4,286 bytes).
  - A master whose shapes and connections are as the file reads keeps the file's icon text as it is, or none if it had none.
    Another name does not count as a change.
  - A save with no unsaved change draws nothing.
  - Where a save writes the file from the model, a held icon that is no whole `.ico` file counts as none, and DiaCraft draws one
    in its place.
  - A master with no shape, with more than 2,000 shapes or with a frame that cannot be drawn whole gets no icon, and the save
    goes on. So does a master past the limits of one save: 4,096 masters, 4,096 frames, 32 million units of drawing work, and
    four frames that run out of the 25,000 steps of their themed or unsaved cells.
  - The drawing in the session is not changed: the icons are in the file.
- Our rule. The display names of the built-in stencils and masters come from one table keyed by their
  stable ids, which translations read.
- **A row an instance holds of its own is saved with its type.** After a size change, an instance holds the `X` or `Y` of a
  `Geometry` row as `F="Inh"` with the result of the change. The row has its `IX` and the `T` of the master's row (`LineTo`,
  `MoveTo`, ...). The rows a write makes go in the order of their `IX`. A `Connection` row is left as the master has it.
- Our rule. The root style of a VSDX file DiaCraft writes states what the renderer assumes for a cell no row
  holds.
  - The root of a drawing made by `file.new` holds a `Paragraph` row 0: `HorzAlign` 1, `SpLine` -1.2, `BulletFontSize` -1,
    the rest 0 or empty. It holds the nine cells of the text block: `DefaultTabStop` 0.5, and `TextBkgnd`,
    `TextBkgndTrans` and `TextDirection` 0, beside the margins and `VerticalAlign`.
  - It holds the cells of the first `Character` row: `FontScale` 1, `ComplexScriptSize` -1 and the cells that are 0. The model
    states no face; puts one into the file. `TextPosAfterBullet` and `ColorTrans` are left out, as a reader takes
    them as 0.
  - A Save As to a VSDX type of a drawing that came from no VSDX file adds to its root the cells whose absence a reader
    reads as another value, and only those. A cell the root holds is never changed.
  - A drawing read from a VSDX file is given none of these cells by a later save. The `.odg` writer takes a
    `ComplexScriptSize` of -1 as no attribute.
- Our rule. The root style of a `.vsdx`, `.vsdm`, `.vssx` or `.vstx` file written from the model names four cells
  of its first `Character` row: `Font`, `AsianFont`, `ComplexScriptFont` and `LangID`. The reference application draws words in
  a face with serifs where the root names no face.
  - `Font` is `Calibri`, the default face, and the font table lists it. `AsianFont` and `ComplexScriptFont` are 0.
  - `LangID` is the drawing's language. Where the drawing states none, it is the person's editing language, or `en-US`.
  - A cell the root holds is kept. A `Font` of 0 or empty names no face, and is written as `Calibri`.
  - The cells are written for a drawing made here or from a template, and for one from a `.drawio`, `.odg`, `.svg`, `.vdx`,
    `.bpmn`, Mermaid, DOT, GraphML or `.diacraft` file. A save into a file leaves the root as it is.
  - A save into a file keeps what the first save stated beside the drawing, while the drawing says nothing
    else. An edit of the root style changes the cells that it sets and leaves the others of the four. A font table it replaces
    keeps the rows by name alone of faces that cells still name, `Calibri` among them, at their places. No face gets a second
    row. `DocumentSettings` keeps its attributes and its list of angles. A file of another program is given no row.
  - A drawing read from a VSDX file is given the cells only where the file names DiaCraft as its application and its table
    lists `Calibri` by name alone, as DiaCraft writes them. Any other drawing from a VSDX file keeps the root it has.
  - An `.odg` saved from such a drawing holds that row of the table in DiaCraft's data. So a VSDX file saved from the `.odg`
    names the face on its root as well.
  - **The cells are the file's and not the drawing's.** Such a file opens without the three face cells. It also opens without
    `LangID` where the drawing states no language. So the faces on screen, the Font box, the list of missing fonts and the
    language of the words are as they were, and a second save is no edit.
- Our rule. A `Character` or `Paragraph` row past the first that DiaCraft makes holds every cell
  In its section, so a reader of the file and the renderer read one value.
  - The 12 cells of `Character` are `Size`, `Color`, `Style`, `Case`, `Pos`, `FontScale`, `Letterspace`, `DblUnderline`,
    `Overline`, `Strikethru`, `DoubleStrikethrough` and `ComplexScriptSize`. The 12 of `Paragraph` are `Bullet`,
    `BulletFont`, `BulletFontSize`, `BulletStr`, `Flags`, `HorzAlign`, `IndFirst`, `IndLeft`, `IndRight`, `SpAfter`,
    `SpBefore` and `SpLine`.
  - A Save As to a VSDX type completes the rows of a drawing whose rows are DiaCraft's to state: one that came from no VSDX
    package. The value is what the drawing's own reading says. A paragraph of an `.odg` that states no alignment is
    left-aligned (`HorzAlign` 0).
  - The held styles of an `.odg` stand beside the completed rows, so the `.odg` written back says what the source said.
  - A drawing that came from a VSDX package keeps the file's own rows. The rows of a shape that is written anew follow
    A save into a file leaves the rows of its other shapes as they are, and a save with no edit writes the same
    bytes.
- **Words on a group** (ours, of [text](text.md)). A group of a master of DiaCraft's own that shows words of its own
  while typing on it goes to a member that shows none takes its typing itself: the VSDX file gives it `IsTextEditTarget` 1. Another
  program then types on the words that are seen. The words, their place and their look do not move.
  - A Save As gives it on every page. A save into the drawing's own file leaves a page that no edit touched, and a save with no
    edit keeps the file's bytes.
  - It is the file's and not the drawing's: the drawing in the window keeps the cell as its master gives it.
  - A group of a master that is not DiaCraft's own, and a group whose member shows words too, are left as they are.
- Our rule. A VSDX file holds a Windows metafile without the record of 22 bytes that a `.wmf` file begins with (`D7 CD C6
  9A`). Other programs show a crossed box for a picture with it.
  - The part is named `.emf` and begins with the metafile's own header. The `ForeignData` of the shape says `EnhMetaFile`, `MappingMode`
    8, and in `ExtentX` and `ExtentY` the size that the record said, in hundredths of a millimeter.
  - It holds for every picture of a page or a master, however it came into the drawing. The picture that stands for an object has the
    form too, with no size, when the file is written whole. A save into the drawing's own file leaves it as that file has it.
  - **It is the file's and not the drawing's.** The drawing in the window keeps the picture as it was put in, and a `.diacraft` file
    holds it so. A drawing that was opened from the VSDX file has the picture without the record, drawn the same.
  - A page or a master that no edit touched keeps the form its file has. An edit of the page gives its metafiles this form.
  - A metafile whose records set no window keeps its record, which is all that says where it draws. One without a record gets none.
  - **An `.odg` gets the whole `.wmf` file**: the record comes back from the size, with its checksum.
  - A metafile with no record has the size its attributes say, for `MappingMode` 7 and 8. An organization chart sizes a picture by it.
- Our rule. A VSDX file says of our lists where their items begin, which way they go and how much room is round them.
  Another program lays the items out by that. Without it, that program puts the first item onto the head of the list as soon as an item
  is inserted, and puts the items of a bar one under the next.
  - The member at the head says so in two `User` rows: `msvStructureType` is `Heading`, and `msvSDContainerHeadingEdge` is `Bottom`. That
    is the band with the name of a Class, an Interface or an Enumeration, and the corner of an Alternative fragment. It is also the title
    of a to-do list or of a data legend, and the first row of a List box.
  - A list whose master does not say which way its items go has `msvSDListDirection` in the file. It is 0, from left to right, for the
    Menu bar, the Tab bar and the Status bar. It is 2, from top to bottom, for the others.
  - Five lists of the wireframe stencils say where their items stand, so that the items make the box that is drawn. `msvSDListAlignment` is
    0 for the List box, the Tree control, the Drop-down menu and the Tab bar, and 2 for the Status bar. `msvSDContainerMargin` is 0.5 pt
    for the List box and 1 pt for the Status bar. `msvSDListSpacing` is 0.5 mm for the Tab bar.
  - The drawing's master holds the rows, and so every shape made from it has them. The band of a class that takes after no master holds
    its own.
  - **They are the file's and not the drawing's.** An open takes them off again, so the ShapeSheet, a `.diacraft` file and
    `drawing.compare` know nothing of them.
  - Another program may work a margin or a spacing out again. It then writes other digits, or the product on a page with a scale, and on
    the list of the page the value that it inherits. An open takes these rows off as well, by the formula or the value.
  - A formula of your own in one of these rows stays with the drawing, also while it comes to the number above. `Width/144` is such a
    formula: it reads another cell.
  - A list of an earlier release gets them too, at the first save after an edit. Its master keeps its identity. A save with no edit
    writes the same bytes.
  - The list of another program is left as it is, and so is a row that says something else.
- Our rule. In a VSDX file an entity of the database stencils (Crow's Foot, UML database and IDEF1X) is a group with
  one member. The member has the box of the name and says that it is the heading of the list, as. The entity draws
  that box itself, so no part of it could say so.
  - The member has no words, no figure, no fill and no line. Its place and its size are formulas of the entity's, so it follows a name
    of several lines.
  - The master of the entity has the member too, and so has every entity of the drawing that is made from it, in a group or a container as
    well. A stencil file (`.vssx`) holds the entities as single shapes.
  - **It is the file's and not the drawing's.** An open takes it off again, so a click, a selection, the count of shapes, the ShapeSheet
    and Ungroup know nothing of it. A save puts in the same one, under the number that the file has for it.
  - The attributes and their order are not touched, and the master keeps its identity. An entity of an earlier release gets the member at
    the first save after an edit.
  - A member of which another program wrote only what differs from the master's is ours still, and stays as the file holds it.
  - A member that another program changed (words, a figure, a connector on it) is that program's. The entities of its master then stay
    groups in the drawing.
- Our rule. A VSDX file says of the titles of our containers that they are headings, in the two rows of
  Another program that fits a container to its contents then leaves the title its room. Without the rows, it draws the
  outline through the title or puts the contents onto it.
  - A container with a member for its title has the rows on that member. These are the Dialog form, the Application form, the Notification
    bubble, the containers and the browser of the wireframes, the Fragment and the field container of a data legend.
  - The containers of the gallery that a design draws have them on the member of the title, on the page itself.
  - `msvSDContainerHeadingEdge` names the edge of the title that faces the inside: `Bottom` for a title at the top, `Left` for one at the
    right, `Top` for one at the bottom and `Right` for one at the left.
  - The rows are the file's and not the drawing's, and the container of another program gets none, as.
- Our rule. A container that draws its title itself gets a member with the box of the title in a VSDX file, as an
  entity does. These are the Component, the Node and their instances, the packages, the Subject and the Composite
  state of UML, and the containers of the gallery that no design draws.
  - The box ends where the block of the container's words ends. So the box of a Component holds the line of the stereotype and the name
    below it, and follows when the stereotype is hidden.
  - The words of a package stand in its tab, on top of the box, so the member of its title stands there too.
  - A container of the gallery has no master, so each has a member of its own. The box is at the side of the title, with the edge of.
  - An open takes the member off again, and a member that another program changed stays, as with an entity.
- Our rule. A VSDX file and an `.odg` hold a wider text block for a label whose words stay whole
  ([text](text.md#text-boxes-and-the-text-block)) and that has a word longer than its block. Other programs do not
  know the row, and would break the word.
  - **It is the file's and not the drawing's.** The save measures the words and puts the block in, and an open takes it out again. So
    the drawing keeps its cells, and a `.drawio` save of the opened file writes the box and the margins it had.
  - `TxtWidth` of a label that is one word is
    `IF(ISERR(FIND(" ",SHAPETEXT(TheText))),MAX(Width,TEXTWIDTH(TheText)),Width*1)`. It follows the word when another program
    changes it.
  - `TxtWidth` of any other label is `MAX(Width,0.7893 in)`, with the width its longest word needs. When another program changes
    the words, that width stays until DiaCraft saves the drawing again.
  - The block stands where the words do. For words at the left, `TxtPinX` is `Width*0` and `TxtLocPinX` is `TxtWidth*0`, for words
    at the right `Width*1` and `TxtWidth*1`, and for words in the middle there is neither. The first paragraph says the side.
  - A VSDX file holds the rest of the block too, so words in the middle have both pins there. An open takes these
    cells off a label that had no cell of a block. A label with a block of its own keeps them.
  - An instance gets a `TxtWidth` of its own, and the value of a `TxtLocPinX` that is its master's. Both are the master's again
    when the file is opened.
  - A label with a block of its own (turned, beside its shape, a lane's title) has what that block's `TxtWidth` says in place of
    `Width`. It is written letter for letter, so an open gives the label's own formula back as it was. It keeps its pin on the shape, and
    `TxtLocPinX` alone says the side. Where that cell says `Width` itself, as beside the shape, the `MAX` has `(Width)`: the bare
    name there stands for no cell.
  - A save into a file measures again only the labels whose words, formats or width changed. A larger font of the label's master or
    style counts as such a change. The others keep the block they have.
  - A label whose lines run down, and one with a pin that a person set in its block, are left as they are.
  - A VSDX file also holds a block of its own for the label of a connector,
    which an open takes out in the same way.
- Our rule. Every VSDX writer writes a language cell as the tag alone (`<Cell N="LangID" V="fr-FR"/>`), with
  no formula and no unit: `LangID` and `DocLangID` under a sheet, and the `LangID` of a `Character` or `Property` row.
  - A formula that is no string is written with its unit. A cell the file already holds, a number a file holds (read as the
    language it pairs with), and an `Annotation` row's `LangID` are left as they are.
  - The session's cell is not changed by a save: `.diacraft` holds the typed formula whole, and an `.odg` says the language
    in `fo:language` and `fo:country`.
- Our rule. Every VSDX writer states the cells that the program that opens the file needs and DiaCraft does without.
  - `NoFill` 1 in each `Geometry` section of an open path that has nothing to fill: the shape's `FillPattern` is 0, or the path lies
    on one straight line. That program draws a line end only on such a path. An open path that DiaCraft draws filled, a closed
    path, and a section that says `NoFill` itself or by its master keep what they have. Where a master gets the cell, a shape of it
    gets `NoFill` 0 unless its own path is an open one with nothing to fill.
  - `Color` 255, `Snap` 1, `Glue` 1, `Active` 0, `Status` 0, `Visible` 1 and `Print` 1 on each `Layer` row that lacks them. A row
    with no `Color` is colour 0 to that program, and one with no `Visible` or `Print` is hidden or not printed.
  - `SelectMode` 1 on the group of an `.odg` table in place of the 0 that its reader gave it, so that a second click takes a cell.
    A group that the file has with a 0 keeps it, edited or not.
  - `ImgOffsetX` 0, `ImgOffsetY` 0, `ImgWidth` `Width*1` and `ImgHeight` `Height*1` on each shape with a picture, its own or its
    master's, where neither states the cell. That program shows no picture without them.
  - An unedited drawing of another program's VSDX file that is written whole gets none of these cells.
  - A save into a file keeps the bytes of the shapes and layer rows that have no edit, and a second save with no edit writes the
    same bytes. The drawing in the window does not change: where it takes over what its file reads as after a Save As, these
    cells are taken out again.
- Our rule, beside. The `Value` of a `User` or `Field` row that reads as a text says the unit `STR`
  in the VSDX files DiaCraft writes, and no other cell does.
  - A number, an empty value, a colour, `Themed` and a cell that says a unit already are left as they are. A `Property`
    row's `Value` is typed by its `Type`. A `Field` row whose `Type` is not 0 is typed by it and left as it is.
  - A save into a file gives the unit only to a text the file does not hold, so another program's cells stay as they were.
  - A drawing never saved and a Save As from `.diacraft` or `.odg` give the unit in a drawing whose units are DiaCraft's to
    state: one that came from no VSDX package, or from one whose properties name DiaCraft. The drawing becomes what the file
    reads as.
  - The `Label`, `Prompt`, `Format` and `SortKey` of a Shape Data (`Property`) row say no unit: what DiaCraft writes or
    builds holds none, and a `STR` found on such a cell by a write or a build is taken off. A cell that no edit writes keeps
    the unit its file gave it. `Value` and the cells of a user-defined cell, an action, a link, a layer and a field say `STR`.
- Our rule. A shape that states one of the seven cells of its text block, itself or by its master, is written
  with all seven: `TxtPinX`, `TxtPinY`, `TxtWidth`, `TxtHeight`, `TxtLocPinX`, `TxtLocPinY` and `TxtAngle`. A program that reads
  a missing width as 0 puts one letter on a line.
  - A length the shape does not state gets the formula DiaCraft reads for it (`Width*1`, `Height*1`, `Width*0.5`,
    `Height*0.5`, `TxtWidth*0.5`, `TxtHeight*0.5`) with its value. The angle is 0. A length of a size that is no number is
    left out.
  - A master's shape gets the cells, and an instance of another size its own values as `F="Inh"`. A shape that states none of
    the seven gets none.
  - A save into a file leaves a block that the file holds as it is. An added instance of a master the file holds with a part of a
    block gets the cells itself.
  - The reference application's files state a block whole or not at all. The file of another program can state a part. It then
    looks as it did there for as long as DiaCraft saves into that file. A file written from the drawing alone looks as DiaCraft
    draws it.
  - The session's cells are not changed by a save, and the check after the save counts the added cells as no difference.
- Our rule. Each run of a text is written into a VSDX file on a row of its own, numbered in the order of the
  text. The program that opens the file gives row 0 to the first run, row 1 to the second and so on, whatever the marks say.
  - The `cp` marks of a text are 0, 1, 2 and so on, and so are its `pp` and its `tp` marks. The first stands before the first
    word. A text of one run has a mark only where its row says something. A drawing from an `.odg` or a `.drawio` file can name
    one row for several runs, or have words before the first mark: it is given the rows that this needs.
  - A mark that the only run of a text already has stays, also where it names no row. No empty row is added for it: the run
    takes what stands under a first row.
  - Where the words of a master begin on another row than 0, that row is the master's row 0 in the file. Words of a shape of it
    that no mark stands before then get a row 0 of their own, so that they keep the look they had.
  - A row that takes the place of another holds each cell the other had for its words, from the shape, its master, its style or
    the default. A formula is kept as a formula, unless it is a master's and names one of the master's shapes.
  - **A `Character` or `Paragraph` row past the first states every cell of its section**: the 12, and
    `Font`, `AsianFont`, `ComplexScriptFont`, `ColorTrans` and `LangID`, or `TextPosAfterBullet`. It states them also over a row
    of its master. A cell that nothing gives has the value DiaCraft reads for a missing one, such as 0 or the language of the
    drawing. A `LangID` of a run with Chinese characters or kana that no one gave a language is the one of
    [the letters](text.md#the-text-of-a-shape), Japanese, Chinese or Korean, and not the drawing's. The face is `Calibri` where the root style of the file says so, and 0 in a file of another program,
    so that the words have the face of the first run there.
  - A drawing does not hold the default face of such a row where the root style of its file names that face and the
    first row of the text names none. So the words have one face in an `.odg` as well. The default face that a person chose for a
    part of such a text goes with it: DiaCraft shows the same, and other programs show an `.odg` of it in the face of the words
    beside it. Where the root of the file names no face, such a row says what a person chose, and the drawing keeps it.
  - A save into the file leaves the face in each row of a text that nobody edited. A text that was edited gets whole rows.
  - Runs side by side on one row become one run. A blank and a line end that a program could take for the indentation of the file
    stay two. A mark with no word after it has a number and a row of its own.
  - The rows of a section stay in the order in which they stand where no row is added.
  - A table of an `.odg` stays the table of its file. The numbers and the rows that its cells are given are no change of their
    words.
  - The words of a master are numbered too. A shape of it that has rows or words of its own is given its rows by what it showed.
  - **A shape that the file already holds with this text and these rows is left as it is**, whoever wrote the file. One whose
    words, text rows or master changed is numbered, because it is written anew in any case.
  - A formula that names a row by its number, such as `Char.Size[2]`, is never changed. Where another run would get that number,
    the text keeps the marks of that kind. A formula that names a cell of another shape, or a cell by a text in quotes, counts
    for every shape of the drawing.
  - The drawing in the window keeps its own numbers after a save, and so does each formula. A drawing that a save across makes
    the model its file reads as has the file's numbers.
  - A `.diacraft` holds the rows of the drawing. A drawing can go from an `.odg` through a VSDX file into an `.odg`. Its plain
    words then have the style of their paragraph again: a row that is a whole copy of the first goes, where no style of the
    `.odg` stands on it. The other rows lose a `ColorTrans` or a `TextPosAfterBullet` of 0, which an `.odg` says by saying
    nothing.
  - A text of more than 65,536 runs keeps its numbers. So does a shape past the 2,000,000 cells or the 50,000,000 looks of one
    save, a drawing with two pages of one number, and a drawing whose pages would be too large for the file with the rows it lacks.
- Our rule. A shape is written with the `Character`, `Paragraph` and `Tabs` rows its words use: the first, and
  each one that a `cp`, `pp` or `tp` of its text names. Words typed over a text in two formats leave another behind.
  - A row past the first that no words use is left out. The rows that stay have the numbers of their runs. A
    master keeps a row that the words of one of its shapes name.
  - A shape on a page that shows fewer formats than the words of its master holds the others as deleted (`Del`). Formatting a
    part of its text later gives the part a row with a number above them. A row that a master keeps for the words of one of its
    shapes alone is deleted on none, because the program that opens the file would then show no word of that shape.
  - A shape that holds such a row as deleted already is written without the `Del`: the words of its master named the row, and
    other words were typed over them. A row that the words of the master name stays deleted, and so does one that they did not
    name in the file either.
  - A formula can name a row past the first by its number, such as `Char.Size[2]`. A shape with such a formula, its own or its
    master's, keeps every row of that section. A master also keeps them for a formula of one of its shapes. A formula of another
    shape that names the row, such as `Sheet.5!Char.Size[2]`, does not count for shape 5.
  - A save marks at most 100,000 rows as deleted, and looks at no more than 20,000,000 rows, cells and parts of texts. A shape
    past a limit is written as it is, never with a part of the change.
  - A save into a file leaves a row or a `Del` that stood so there, with no words using the row, as the file holds it. A shape
    that gets its first text of its own is written with the rows its words use.
  - A row that the master did not hold in the file did not stand so there. When the words of a master get another format, a
    shape of it with fewer gets the `Del`.
  - A shape with no text of its own shows the words of its master, in the file too. A row of the shape that only those words
    used goes with them. So does a row of a master that only the words of its shapes used.
  - The session's rows are not changed by a save, and the check after the save counts the rows left out as no difference.
- Our rule. The rows of each path in the file are numbered 1, 2, 3 and on, in the order DiaCraft draws them. The
  program that opens a VSDX file counts them from 1. It does not show a path that starts at 0, and it draws a path with a gap
  askew.
  - An old `.vdx` file can leave numbers out (1, 2, 3, 5, 6, 8). A scene that an earlier version saved as `.diacraft` has rows
    from 0. The drawing in the window keeps its own numbers, and every save numbers the copy it writes in the same way.
  - Each formula that names a row by its number names the same row in the file: `Geometry1.X5` becomes `Geometry1.X4`. This
    covers a formula of another shape, such as `Sheet.5!Geometry1.X5`. A row named inside a text, or after a call, stays as it is.
  - A shape on a page gets the numbers of its master's rows, `Del` rows too. A gap in the rows of such a shape means that the row
    is the master's, and nothing changes. A row that only the shape has comes after the master's last row.
  - A path stays as it is when nobody can tell its rows apart or knows its master. So does a master, with its shapes, when one of
    the shapes has a row of its own between two rows of the master.
  - A save into a file leaves a path as the file holds it while the path has the same row numbers there, whoever wrote the file.
  - A save looks at no more than 20,000,000 rows and formulas. A drawing past the limit is written with its own numbers.
- **How much a file holds.** One page of a VSDX file holds about 8,000 Tasks of the BPMN stencil.
  - One page has at most 256 MiB of XML and 32,000,000 elements and attributes, and the file 48,000,000. One shape, or one
    group with all that is in it, has at most 6,000,000. The save and the open have the same limits.
  - At most 98 groups lie inside each other in a VSDX file, and 190 in an `.odg`. A save of a deeper drawing is refused in words
    that say so. A `.diacraft` file holds it.
  - The file writes every shape whole, however many are alike. A Task is 12 shapes, 3,819 elements and attributes and 33 KB of
    XML, because it holds the geometry of every mark it can show. 5,000 Tasks on one page are 167 MB of XML in a file of 14 MB.
  - The memory has a limit of its own. An open may hold 2.6 GB, and 1 GiB in the browser: the file, its parts and the drawing,
    in which what is alike is held once. A save holds the XML of the largest page twice beside the drawing.
  - A save past the limit writes nothing and says "the drawing could not be saved: the drawing is larger than a VSDX file can
    take. Use Save As to save the drawing as a .diacraft file". An open past it says "this file is too big to open safely" and
    names the limit, such as `xml_too_complex`.
  - A `.diacraft` file keeps such a drawing, because it writes what is alike once. 5,000 Tasks on one page are a file of 480 KB.
- Our rule. A document, a control or a linked file whose last shape was deleted is not in the file a save writes: not
  its bytes, its picture, its address or what only it led to.
  - A delete and a cut count, and so do a deleted layer, group, page or master of the Document Stencil, and Convert to Group.
  - A shape, a master or another part that still leads to it keeps it. A macro project stays, also when a deleted shape named
    it. Where what a part that stays leads to cannot be read, no part leaves the file.
  - Undo brings it back after the save too, and the next save writes it again. So does a paste of a shape that was cut.
  - What comes back leads in the file to its own document, object, picture or link. This holds for a shape that Undo or Redo
    brings back after a save, a page that Undo brings back beside a copy of it, and that copy.
  - No shape is given the part of another shape. A picture put on a page takes no relationship id that another shape of the
    page names, and no such save is refused.
  - A shape whose relationship leads to a part that neither the file nor the drawing holds is saved without its object. The
    save says so for each page or master: `1 shape of the page "<name>" was saved without its embedded object: what it led to
    was not found`, or `N shapes ... were saved without their embedded objects` for more (`object_not_found`).
  - A shape that more than one object of the drawing fits is saved without an object, with its picture where it has one. A copy
    of a page in a `.diacraft` of an earlier version can be such a shape. The save says `1 shape of the
    page "<name>" was saved without its embedded object: more than one object fits it, and the drawing does not say which is
    the right one`, or the same of `N shapes` (`object_unclear`).
  - What another program left in the file and no shape showed when it was opened stays. So does what an older version of
    DiaCraft left there after a delete.
  - The same holds for a save as `.diacraft`, for what a save across formats carries, and for a recovery copy.
  - A `.diacraft` saved after an edit, and a recovery copy, leave out the preview picture that the VSDX file or the `.odg` had
    of the first page: it shows the drawing as it was. With no edit the picture stays.
- **What a save into a `.vsdx` keeps.** In the part of a page or a master it writes the shapes that changed, and copies the
  bytes of the rest.
  - A shape that no edit touched keeps its exact text, with the quotes, the line ends and the empty tags that another program
    gave it. So does what stands between two shapes, such as a comment or an element of another program.
  - A group is one shape here: an edit of a member writes the whole group.
  - An added shape stands right behind the shape before it in the drawing. A deleted shape takes the white space before it along.
  - A part in UTF-16 is written whole. Its content stays, and its spelling becomes DiaCraft's.
  - A page or master part that is damaged anywhere, or that is not the one the drawing was opened from, refuses the save, and
    nothing is written.
- Our rule. A save into a file of an unusual build changes what the edit changed and nothing else.
  - Two masters of such a file share one part, by two relationships or by one. A changed master gets a part and a relationship
    of its own. The other master keeps its bytes, and each page leads to the part of the master it shows.
  - The copies that one save makes of such parts hold at most 1 GiB together, the most a package may hold. A save past that
    writes nothing and says "the masters of this file share one part, and each would need its own".
  - Two pages, masters or styles of a damaged file have one number. A save that renames a page follows its name in the formulas
    and links of every sheet, the second page of a number included.
  - A language cell stays as the file holds it when an edit only moves its page or shape in the order.
  - The row of a deleted page leaves the file's list of published pages, and no later save puts it back.
- Our rule. DiaCraft up to 0.2.8 left a deleted document in the file, 0.3.0 some deleted pictures in an `.odg`, and
  another program may leave such a thing too. A save cannot tell it from one that is wanted, so it stays and a person is told.
  - `document.inspect` and `file.check_compatibility` name the embedded documents, controls, pictures and linked file
    addresses that no shape shows, and in an OpenDocument drawing also the pictures of fills that no shape, master, style
    of a shape or background uses. A fill that only a named style uses is told as such.
  - They name a thing of a page or master that is gone too, which an older version can have left in a `.diacraft` or an
    `.odg` when the page was deleted. A picture or document that another part of the file has, such as a theme, is not named.
  - `document.remove_unshown_objects`, **Remove Objects and Pictures No Shape Shows**, takes them out of the drawing as one
    undo step. A fill that only a named style uses stays unless `fills_in_styles` is true. A macro project is never
    counted or taken. The window has no button for it.
  - A save into the drawing's own file then takes them out of the file, and after an Undo writes them back. In an `.odg`, a fill's
    picture that comes back gets another entry when a picture put in meanwhile took its name.
  - A flat OpenDocument drawing (`.fodg`) keeps its fill pictures inside itself, and they are not offered.

## Opening other formats

`file.open {path}` reads the formats below as a drawing made from the file and not tied to it.

- **What every import shares.** The drawing is clean, with an empty undo history and no file, and is named after the file's
  stem. The result has `file.variant`, `file.form`, `file.new_from_import: true` and the `imported` report. Each class of
  `imported` starts with the format's prefix and counts one kind of thing that was approximated or left out.
- **A refusal leaves the session as it was**, with words that say why and, for a text format, the line. The command line's
  `convert` and `export` print the classes and their counts, without the cases, which may be text of the file.
- **Save** points the person to `file.save_as`, and the source is never overwritten.
- **No line jumps where the file's program drew none.** `LineJumpCode` is 0 on each page of these files. They are a BPMN
  model, an XPDL package, an Excalidraw scene and a GraphML file that places its nodes. The same holds for a page of an `.odg`
  that has no page data of DiaCraft's. A page of an `.odg` that has such data keeps the code it says, and jumps lines as any page
  does where it says none. A page of a flat `.fodg` is a page of another program, and takes 0. Show Line Jumps turns the jumps
  on. A graph that DiaCraft lays out jumps lines as any page does.
- **A page says its paper.** A page whose shapes the file places names the paper of its size (`PaperKind`), when it is one within a
  hundredth of an inch a side. It says the way it is held (`PrintPageOrientation`) for a size that is no paper too. This holds for
  a BPMN model, an XPDL package and a GraphML file, and for draw.io files. A page that DiaCraft lays out
  says neither. So another program that opens the saved drawing does not lay a landscape page on upright sheets.

### Excalidraw scenes

- `file.open` knows a scene or a saved clipboard JSON by its contents, `.excalidraw` and `.json` files among them. The result
  has `file.variant: "excalidraw"` and `file.form` `scene`, `clipboard`, `png` or `svg`.
  A scene out of a picture has `scenejson_from_picture` as its first note. A picture whose scene is damaged is refused with
  the class `scenejson_picture_damaged`. The drawing has one foreground page. A stored page colour may add a background
  page. Each shape keeps its element's `id` and whole-number `seed` in the `User` rows
  `excalidraw_id` and `excalidraw_seed`.
- Shapes, text, groups, connected paths and labels, freehand and the supported embedded pictures stay editable.
  - Damaged or unusual input is repaired as the source editor repairs it, and each repair is counted. A repair mends no
    `elements`, a missing or repeated id, or a missing position or size. It also mends a negative size, a line with fewer
    than two points, a label position outside 0 to 1, or a text two shapes list. Of a key written twice the last value
    counts, a `null` reads as the value left out, and groups or frames that hold each other are taken apart. What the
    editor deletes on opening is left out and counted: texts with no words, arrows whose two points coincide and
    elements with no width and no height.
  - An element of an unknown type is left out and counted. A locked element gets every lock, selection included.
  - A group with a box that an arrow is bound to holds `ObjType` 8, as grouping gives it,
    so a route goes round its members.
  - The look follows the source editor's rules: CSS colours and their alpha, a 2 px stroke, each font's line height, the
    width of a freehand stroke, closed and filled loops, rounded corners and part ellipses. Older files' `strokeSharpness`
    and `font` are read. Only an arrow's bindings glue. No router runs.
  - The drawing is worked out before the open drawing is replaced, so a refusal keeps its document and history. A large page
    is worked out some shapes at a time, as a draw.io page is. A drawing that does not fit even so is
    refused before any page is worked out.
  - Frame clipping, binding movement and other differences of look are counted. [The mapping](../scene-json-import.md) lists
    the fields and limits.
- `file.save_as {path, page}` with a name that ends in `.excalidraw` writes one page: the one `page`
  names (the window gives the page on view), or the first that is not a background, with the background pages it shows. The
  answer has `format` and `variant` `excalidraw`, `page {id, name}`, `elements`, `written` and `dirty`. The file becomes the
  drawing's own. `page` with any other type is refused. A stencil is refused, and a drawing with a macro project is saved
  only with `drop_macros`.
- `file.save` writes the page the Save As wrote, whole, or the first that is not a background when
  that page was deleted.
- While the drawing has a page its file does not hold, it stays unsaved (`dirty` true in the answer and
  in `file.status`), so closing it asks. The card names the reason and offers Save As. The mark goes when those pages are
  deleted and the drawing is saved, or when it is saved as a type that holds every page.
- `file.export` writes the same scene as a copy. The copies `.excalidraw.png` and `.excalidraw.svg` are
  DiaCraft's picture of the page with the scene inside: in the PNG's first text chunk after `IHDR`, or in a `metadata` element that is
  the first child of the SVG's root. The keys `dpi` and `transparent` go with the PNG, `text` and `transparent` with the SVG, and none
  with the scene alone.
- `written` is the field a `.drawio` write answers, with `scene` true. Shapes on hidden layers are left out and
  counted (`excalidraw_write_hidden_left_out`).
- The scene is held to the reader's own budgets and read back in memory before anything is written. A
  scene DiaCraft could not open again is refused (`this page is too big to save safely (<class>): <words>`), and the file
  that was there stays.
- **How a shape is written.** A shape whose one outline is its box, an ellipse that fills it, or the diamond of its sides'
  middles is that element. Any other outline is a `line` for each figure, in a group.
  - A 1-D shape is an `arrow` when it has a line end or an end glued to something the file can hold, and a `line` otherwise.
    A route's line jumps are not drawn.
  - A text whose block is in the middle of its shape, level with it and no larger, is bound to it. So is a label shape tied
    to a box or an arrow that has no text of its own. Any other text is free, in a group with its shape.
  - An element opened from a scene gets its own `id` and `seed` back. Everything else of it comes from the cells.
  - **Hand-drawn look.** A shape is sketched when its own cells, its master's or its styles' say so, so a drawing that
    `document.sketch` switched on is sketched as a whole. The ground of a page design stays clean.
    - `roughness` is 1 or 2. A shape whose `SketchAmount` rounds to 8, as a shape from a scene has, gets 2 from a
      `SketchLineChange` of 0.1375. Any other gets 2 from 0.275, so `shape.sketch` gives 1. `roughness` is 0 when
      `SketchLineChange` and `SketchFillChange` are both 0, and when `SketchAmount` rounds to 0.
    - A sketched shape with no kept `seed` is written with its `SketchSeed` as `seed`, when that is 1 or more.
    - The added weight of a sketched line (`SketchLineWeight`) is not written
      (`excalidraw_write_sketch_weight_dropped`). A curve of a sketched outline is written as straight pieces, which wobble
      apart from the curve (`excalidraw_write_sketch_curve_straightened`).
  - **Hatches.** `FillPattern` 2, 5, 15 and 16 are written with `fillStyle` `hachure`, and 3 and 4 with `cross-hatch`; the
    pattern's colour is `backgroundColor`. Level and upright lines (6, 7, 13 and 14) are `hachure` too, counted
    (`excalidraw_write_hatch_approximated`), as is a hatch whose ground shows a colour other than white. Any other pattern is
    a solid fill, counted (`excalidraw_write_fill_pattern`).
  - **Handwritten labels.** The text of a page that `page.handwriting` made handwritten is written in Excalidraw's own
    handwriting, Excalifont, whatever its face. Words on the ground of a page design and on the Sketch Paper keep theirs.
  - **Broken lines.** `text` has the lines as they are drawn, with the hyphen of a line cut at an optional hyphen (U+00AD).
    `originalText` has the text's own breaks alone, and no such hyphen.

### DOT graphs

`file.open` reads a Graphviz DOT file whose name ends in `.dot` or `.gv`, after every reader that knows its files by their
bytes has passed on it. The result has `file.variant: "dot"` and `file.form: "text"`, one page, and the prefix `dot_`.

- **Nodes** are shapes in the file's order, with ids from 1, named after the node when the drawing can hold the name. Each
  has its own outline (box, ellipse or diamond) and four connection points. A corner a port names is added as a point.
  - A `doublecircle`, and `peripheries` of 2 or more on an ellipse or a box, give a second outline with no fill, 4 points
    inside the first at any size; a shape too small for it shows one. Three or more draw two, counted as
    `dot_shape_approximated`, and so are two of any other outline, which draws one.
- **Edges** are connectors, each end glued to the whole shape, or to the point of a compass port.
  - A loop goes from the node's right side round to its top, unless an end names a port: that end stays at the port, and the
    other takes the first free side. A loop whose two ends name one port, with no path in the file, moves its end to the first
    free side (top, right, bottom, left), counted as `dot_loop_port_moved`.
  - Edges between the same two ends with no path, past a rank of the layout, each take a lane of their own.
  - Of any others, the first is routed. The rest run on either side of it in turn, or farther and farther outside it where
    it turns one corner, up to 64 of them (`ConFixedCode` 1). A label stands upright.
- **Layout.** With a `bb` on the graph and a `pos` on every node, places and sizes are the file's, and an edge's `pos` is its
  path, held as drawn by hand (`ConFixedCode` 3). Any other graph is laid out by `page.relayout`'s flowchart style, and the
  page is fitted round it.
  - Its right-angle and curved connectors, and the page, have the flowchart routing style of the graph's `rankdir`, so each
    leaves its node on the side the next rank is on. Straight ones
    are style 2. In a graph with places, the right-angle and curved ones are style 1.
  - The space between ranks is `ranksep`, or more where an edge's label needs it, with room for the marks at both ends.
  - Where the page would pass its limits, the space is `ranksep`. A graph past the limits of a layout stays in rows, and
    the report says why.
- **Subgraphs** give defaults to their nodes and edges, and an edge to a subgraph goes to each of its nodes.
  - A name used again inside the same parent goes on with that subgraph: its nodes, and the defaults it set itself. Any other
    default is the parent's at that place.
  - The same name inside another parent is another subgraph.
- **Text** is measured, and a shape grows round its label unless `fixedsize` says otherwise. A node with no label, or with
  `\N` alone, shows its name, in which `\n`, `\l` and `\r` end a line. An edge label that keeps the file's path stands with
  its middle at `lp`, or half way along the path on a white ground.
- **Character names** in a label are read as characters: every name of HTML 4.01, such as `&beta;`, and numbers such
  as `&#946;` or `&#x3b2;`. Any other `&` stays as written.
- **Limits.** A file holds at most 16 MiB, 8,192 nodes and 16,384 edges.

### Encodings of XML files

A BPMN model, an XPDL package, a GraphML graph, a draw.io file, an SVG picture and a legacy XML drawing are each one XML
document.

- **Read as they are:** UTF-8 and UTF-16.
- **Read as Windows-1252:** a file whose XML declaration names Windows-1252 by any of its usual names, in any case. `ISO-8859-1`,
  `latin1`, `US-ASCII`, `ASCII` and `cp1252` are among them. Browsers read each of these names as that one encoding. The five
  bytes that Windows-1252 leaves open are the control characters with the same numbers.
  - The first bytes of the file decide. A file with a byte order mark is never read this way, whatever it declares.
- **Read when the file is plain ASCII:** a file that declares another older encoding. These are the other and
  `windows-125x` encodings, `KOI8`, `GBK`, `GB2312`, `GB18030`, `Big5`, `Shift_JIS`, the `EUC` encodings, `windows-874`, `IBM866`
  and the Mac encodings. Such a file reads the same in UTF-8.
  - A file with a letter past ASCII is refused. The words name the encoding and say to save the file as UTF-8.
- **Refused:** every other declared encoding, such as UTF-7, EBCDIC or UTF-32, and text that is not UTF-8 while the file
  declares UTF-8 or nothing.
- **Limits** on the size of a file count its text as UTF-8. One byte of Windows-1252 can be three bytes there.
- **Writing.** DiaCraft writes UTF-8.

This does not apply to the XML parts of a package, such as `.vsdx`, `.odg` or `.docx`, or to DiaCraft's own files.

### GraphML graphs

`file.open` reads a file whose name ends in `.graphml`, after every reader that knows its files by their bytes. The result
has `file.variant: "graphml"`, `file.form: "text"` and the prefix `graphml_`. Each graph at the top of the file is a page,
named after the graph when there are several.

- **Nodes** are shapes in the file's order, with ids from 1, named after the node's id. The outline, line, fill and label are
  the file's drawing extension's, else those of a shape drawn in DiaCraft. The label is the look's own, else the key called
  `label` (or `name`), else the id. A label beside or under its node stands there. A label written in HTML is read as text,
  with character names as a DOT label has them.
  - A node with no id, or with the id of a node before it in the file, is left out with what it holds. The answer counts these
    nodes (`graphml_node_invalid`), and its note names the first of their ids.
- **Groups** are containers that keep the file's size, with the label at the top and the nodes inside as members. A closed
  group is drawn open and counted. A node that holds a graph and is no group has no frame.
- **Edges** are connectors. An edge with a path keeps it as drawn by hand (`ConFixedCode` 3), and its ends are where the path
  meets each node's outline.
  - An end away from the middle of its node is glued to a connection point there: one of the node's four within half a unit,
    else a point added, up to 256. Any other end is glued to the whole shape.
  - An edge with no path is routed, and edges between the same two ends are drawn beside each other, past the ranks between
    them too.
  - A `hyperedge` of two ends is a connector from its `in` end to its `out` end. With one of the two given, the other end is
    the opposite one; with none, it has no arrowhead. A hyperedge of any other number of ends is left out and counted.
- **Data** is Shape Data: a row for each key the node or edge has a value or a default for, as text, a number or a Boolean.
  A whole number a drawing cannot hold exactly stays text.
- **Layout.** When every node has a place, the file's is kept at 72 units to the inch. Any other graph is laid out down the
  page by the flowchart style, a group at a time from the innermost, and its connectors have the flowchart routing style of that
  direction.
- **Limits.** A file holds at most 16 MiB, 128 graphs at the top, graphs 32 deep, 8,192 nodes and 16,384 edges. A document
  type that only names an external definition is read and left out. A document type with a subset of its own, or an entity,
  is refused. Nothing the file names is opened. A compressed `.graphmlz` file is refused in words.
- **Encodings.** As in [Encodings of XML files](#encodings-of-xml-files).

### BPMN models

`file.open` reads a BPMN 2.0 model whose name ends in `.bpmn`. The result has `file.variant: "bpmn"`, `file.form: "xml"` and
the prefix `bpmn_`. The classes that tell of a simulation have the prefix `bpsim_`.

- **Pages.** Each diagram of the file is a page with its name, at most 128. A file with no diagram is one page with all its
  processes.
- **Units.** A diagram's `resolution` from 1 to 10,000 says how many units make an inch. Any other value, or none, is read as
  96. The report names the number used.
- **Shapes** are instances of the BPMN Shapes masters, at the file's places and sizes. Their Shape Data holds the kind, the
  markers, the id, the name and the documentation. What triggers an event is in the general trigger row and the row of its type.
  A boundary event is attached to its activity: on a task or a collapsed sub-process
  by its pin, on an expanded one as a member on its edge. One whose middle is not on the outline is attached to the nearest place
  of it and is not moved. Only an event whose activity cannot be found stays loose, and the report counts it
  (`bpmn_boundary_unattached`).
- **Which shape is in front.** The order of the file is the drawing order, with two exceptions. An expanded call activity is
  behind every shape whose box lies in its box. An expanded sub-process is behind what the model puts in it. So the file may
  list such a shape first or last.
- **Pools** hold their lanes, and the lanes their shapes. Where lanes hold lanes, the innermost are the pool's. Lanes with no
  pool get one. A pool with no process is as long as the longest pool of the page.
- **Expanded sub-processes** hold what the model puts in them, wherever the diagram draws it: steps, data and notes are
  members of the shape. So they go with it in a move, a copy and a delete. A sub-process in another is a member of that one. The
  outermost one is in the lane, and what it holds only through it. Nothing is moved or sized for this. A sub-process that the page
  shows closed, or does not show, holds nothing there.
- **Which sub-processes are expanded.** One whose shape says `isExpanded`, and one whose diagram draws the shape of an element
  that it holds. A line does not count, nor does an event attached to it.
- **Connectors** are glued to the shapes they join, with the file's bends, else routed. Flows between the same two shapes of
  a process with no places and no pool run beside each other. An association of a text annotation is
  such a connector, and the note draws no leader of its own beside it. Each is a
  member of the containers that hold both its ends.
- **Envelopes.** A message flow whose edge has `messageVisibleKind` gets a Message shape on its middle. The shape has the id, the
  name and the documentation of the message that the flow's `messageRef` names, and `BpmnInitiating` is true for `initiating`. A
  `messageRef` that names no message leaves the shape without text and is counted.
- **Data on a flow.** An edge that names no element, between a data shape and the edge of a sequence flow, is one Association with
  the direction One. Its `BpmnId` is the id of the edge without `_di` at the end. The two data associations that it stands for
  are not counted as missing. An edge without an element of any other form is left out and counted.
- **An association to a flow.** An association whose end is a sequence flow or a message flow, as a note's may be, is a
  connector that ends on that flow, in a file with a diagram and in one without. The line of an association has no such point,
  so an end on one is glued to nothing. It stays where its path ends, or at the middle of the other line on a page that DiaCraft
  lays out, and the report counts it (`bpmn_end_unglued`).
- **All of these follow their flow.** An Association is glued by its end to the flow's own connection point, the first row of the
  flow's `Connection` section. The envelope is glued there by its pin, as in
  [Connections a file's formulas make](connectors.md#connections-a-files-formulas-make). The row of such a flow holds a formula
  that keeps the point half way along the path, whatever way the flow is routed.
- **Colors** of BPMN in Color (`background-color` and `border-color` of a shape, `border-color` of an edge and `color` of a
  label) are the shape's own fill, line and text colors. The fill is that of the body, so of a pool it is not the name strip. A
  lane with no fill of its own shows the fill of its pool. A value that is not `#` and six hexadecimal digits counts the colors
  as a setting of another program.
- **Label places.** The box of a label is the box of the words. The text block of the name is that box and the block's own
  margins, also outside the figure. So the words stand where the file's program put them.
  - A block is at least as wide as the widest word of the name, so no word breaks. A name under its figure that needs more
    lines grows downward from the top of the box.
  - A box that asks for a block within 1 unit of the master's own, or a box without a size, sets nothing. A label of a routed
    connector stays where the route puts it.
  - **A box that cannot be meant** is not followed. Some programs count it from the figure instead of from the diagram. This is
    the case for an event, a gateway, a data object or a data store whose box is more than 100 units from the figure and comes
    within 100 units when read that way. It is also the case for an activity whose box does not touch it, and either touches it
    when read that way or is more than 100 units away. Such a name stands where its master puts it, and the box adds nothing to
    the page. The open counts these names (`bpmn_label_place_left`). A save gives the boxes back unchanged until someone moves
    the name.
  - **A name with no box**, such as every name of a file with no label bounds, stands where its master puts it. So it stands under
    the figure of an event, a gateway, a data object and a message, with the top of its block on the figure's lower edge. A data
    store's name is put under the cylinder. Such a name, and one whose box cannot be meant, wraps at 90 units of the diagram, or
    at its widest word when that is wider.
- **Label sizes.** A label whose `labelStyle` names a `BPMNLabelStyle` of its diagram has the `size` of the `Font` in it, in
  units of the diagram. So 12 is 9 points where 96 units make an inch. A size from 1 to 400 is taken. The master's own size, and
  any other value, sets nothing. The name of the font, bold and the rest of it are not read.
- **Resources and roles.** Every resource of the file is in the drawing's list, in `User.BpmnResources` and its numbered rows,
  with its kind. A name loses blanks at its ends, gets a comma for a semicolon and keeps at most 100 characters. Two names that
  differ only in letter case are one, and the list holds 256. A resource that the simulation names stays apart, with ` 2`, ` 3`
  and so on after a name that is taken. An activity with a role that names a resource gets the rows
  `BpmnResponsible`, `BpmnAccountable`, `BpmnConsulted` and `BpmnInformed`. A role named `Accountable`, `Consulted` or
  `Informed` goes into its row, `Simulation` into none, and any other into Responsible. A row holds at most 32 names.
- **Categories and process properties.** The categories of a flow node, a data reference and a sequence flow are in
  `BpmnCategories`, apart at semicolons. The documentation of what a plane names is the page's `BpmnDocumentation`. The frame of
  a pool has the process's name in `BpmnProcessRef_Name`, its type in `BpmnProcessRef_ProcessType` and the number of lanes in
  `BPMNLanes`.
- **Simulation scenarios.** `BPSimData` of BPSim 1.0 and 2.0 becomes the drawing's [simulation](diagrams.md#simulation). It is
  read in the `extensionElements` of `definitions`, of a `relationship` of any type, of a process and of a collaboration. The
  scenarios of up to 16 such parts are joined in the order of the file, as BPSim 2.0. A scenario or a calendar whose id is taken
  gets `_1`, `_2` and so on after it, and what names it in its part follows.
  - **Where a value goes.** The values of an element stand on its shape, on each page that shows it. Those of a process stand on
    the frame of its pool, or on its page when it has no pool. Those of a resource stand on the resource in the drawing's list.
  - **Who is needed.** The selections of an activity and of its roles become its `needs`, in every scenario that states one. A
    resource is found by its id, else by a name that one resource alone has. A selection that asks for all of some and any one of
    others, or that is another expression, is kept and no run uses it.
  - **What no run uses is kept** in the drawing: calendars and the values that belong to them, expressions, priorities,
    properties, results and the content of other programs. Nothing in the data is run or fetched.
  - **What the report says.** `bpsim_scenarios_read` counts the scenarios and names them. `bpsim_not_carried` counts the values of
    what the drawing does not show, such as a lane, and those that BPSim 2.0 or one currency has no place for.
    `bpsim_kept_unread` counts the values that no run uses. `bpsim_refused` counts the parts that are left out whole, with the
    reason.
  - **An open never fails because of a simulation.** Data past a [limit](diagrams.md#limits-of-a-simulation), such as 65
    scenarios, is left out, and the drawing opens without it. The other parts of the file are read.
- **Links to pages.** A sub-process drawn closed that another diagram's plane names gets a `Hyperlink` row that leads to that
  diagram's page. So does a call activity whose `calledElement` is a process that another page shows. It is the row
  `process.link_subprocess` writes ([Diagrams](diagrams.md#sub-process-pages)), so the shape leads there as a shape made here
  does. When several diagrams name one sub-process, or show one process, the first in the file is taken. No page leads to
  itself, nothing is turned into a sub-process, and nothing is counted. No diagram means no page for the content.
- **What no shape shows is kept** in `User` rows, for a later save as BPMN. A row stands only where the file says something.
  - The drawing: `bpmn_definitions_id` and `bpmn_target_namespace`.
  - A page: `bpmn_diagram_id`, `bpmn_collaboration_id` and `bpmn_process_id`, the process of what is in no pool. Its
    `bpmn_resolution` is the file's number when it is used. `bpmn_origin_x` and `bpmn_origin_y` say where the page's upper
    left corner is in the diagram, in its units.
  - The frame of a pool: `bpmn_process_id`.
  - A data object or data store: `bpmn_object_id`, the same on all shapes of one object or store. A save as BPMN gives the
    object or store that id again.
  - An event with several triggers: `bpmn_triggers`, their words separated by semicolons.
  - A sequence flow: `bpmn_condition`, the text of its condition, and `bpmn_condition_language`.
  - An id is kept once, and only when it is an XML name without a colon of at most 255 characters.
- **DiaCraft's extension** has the namespace `urn:app.diacraft:extension`. Other programs can ignore it.
  - Four attributes on a plane, `pageX`, `pageY`, `pageWidth` and `pageHeight`, give the page its size and every shape its
    place. When one is missing or is no usable number, the page is fitted round the drawing.
  - `shapeData` in the `extensionElements` of an element puts its rows on the shape, and `pageData` puts them on the page. A
    row goes on when `shapedata.define` takes it, and every value is a constant, never a formula. A shape holds at most 512
    fields, and one file gives at most 200,000 rows.
  - A row that says what kind of thing a shape is counts only where the file's element leaves that open. So a change that
    another program made to the element wins.
  - `name` on the edge of an association is its text, for BPMN gives an association no name.
- **Technical details** that no shape shows are kept in the drawing ([Technical details of a BPMN file](#technical-details-of-a-bpmn-file)).
- **Layout.** A model with no diagram is laid out. With no pool and no lanes, the flowchart style runs from left to right.
  With them, each step stands in its lane, in the column its place in the flow gives.
- **Limits.** A file holds at most 16 MiB, 5,000 shapes, 8,000 connectors and 256 pools of at most 128 lanes. One element
  declares at most 256 XML namespaces, and the whole file at most 65,536. A file with a document type declaration is
  refused.
- **Encodings.** As in [Encodings of XML files](#encodings-of-xml-files).
- **Memory.** Shapes of one kind and one size share their paths, so a file of 5,000 shapes and 8,000 connectors opens. A file
  whose 5,000 tasks all differ in size needs more memory than an open has, and is refused before a shape is made; 4,200 such
  tasks open.

#### Technical details of a BPMN file

A BPMN file says more than its diagram shows. A drawing opened from it keeps those parts, so that a save as BPMN writes them
again.

- **What is kept.** A root element that nothing drawn names stays with the drawing. Among the details are:
  - data types, messages, signals, errors, interfaces and correlations;
  - the date, duration or cycle of a timer, and the message, signal or error that an event names;
  - the condition and the number of a loop, the condition of a complex gateway, and the service of a task;
  - data associations that no line shows, and data objects that no reference names;
  - the inputs and outputs of a process, assignments, the roles of a process, and the mark that a process can be run;
  - the notes of a process or a collaboration that no page shows;
  - the name of the whole file (`definitions`), when it is not the title of the drawing.
- **Where.** In the drawing's data, beside the [settings of other programs](#settings-of-other-programs): through `.diacraft`,
  `.vsdx` and `.odg`, through a copy and a paste, and a deleted shape takes its own with it.
- **What is left out.** `bpmn_details_kept` counts what is kept. These are left out:
  - elements that no diagram shows;
  - nested lanes, a further lane set and a lane set of a sub-process;
  - choreographies and conversations;
  - the fonts of labels, and the ids and name of a category;
  - the name and version of the program that wrote the file;
  - a detail that names nothing in the file, has a form that BPMN does not know or is too large. The open counts it
    (`bpmn_details_left_out`).
- **What a save says.** `bpmn_write_details_written` counts the details in the file. `bpmn_write_details_left_out` names the
  shapes and pages whose details were not all saved, and none that had no detail. `bpmn_write_settings_missing` names those whose
  data is gone from the drawing.
- **Handing a file on.** A detail may be a secret, as the address of a service or a script is. `file.export` with
  `details: false` keeps the technical details, because the process would say something else without them, and leaves out
  the settings of other programs inside them.
- **Taking them out.** `document.remove_bpmn_details` takes every technical detail out of the drawing, the condition rows of
  flows included, in one undo step, **Remove Technical Details of BPMN Files**, and answers `{holders}`. With none, it makes
  no step. Shapes and texts stay as they are. `document.remove_bpmn_settings` with `details: true` takes settings and
  details out in one step.

#### Settings of other programs

A drawing opened from a BPMN file can hold settings of the program that made the file. No page shows them, and they may hold
a password.

- **What is kept.** Attributes and elements of other namespaces on the root, on a page's diagram, plane, collaboration and
  process, on a pool, a lane, a step, a definition of an event, data, a flow, their shapes and labels, and on a resource.
  They are kept in the drawing: through `.diacraft`, `.vsdx` and `.odg`, through a copy and a paste, and a deleted shape takes
  its own with it.
- **What is left out.** Content of another program on anything that no shape or page holds, and a setting past the reader's
  limits. The open counts them (`bpmn_extension_ignored` and `bpmn_settings_too_large`).
- **What a save says.** `file.save_as`, `file.save` and `file.export` write the settings back, and `written` counts the shapes
  and pages:
  - `bpmn_write_settings_written`: the settings are in the file;
  - `bpmn_write_settings_left_out`: not all settings of the shape or page had a place;
  - `bpmn_write_settings_missing`: what the shape names is gone from the drawing;
  - `bpmn_write_settings_names`: a copy still names the shape it was copied from.
- **Handing a file on.** A drawing handed on holds these settings too. `file.export` with `details: false` writes none of them,
  for a `.bpmn` file that goes to somebody else.
- **What is told.** `document.inspect` answers `bpmn_settings` when an element holds a setting: `holders` (the shapes,
  pages, resources and the document that have one), `bytes`, `programs` (the programs they belong to) and `namespaces`, at
  most 20 of them. A namespace is cut at 120 characters, and control characters and marks that turn the writing direction
  are shown as codes. A name and password in an address are left out. No answer, note or log holds a value.
- **Taking them out.** `document.remove_bpmn_settings` takes every setting out of the drawing in one undo step, **Remove
  Settings of Other Programs**, and answers `{holders}`. Settings inside technical details go too, and the details stay.
  With `details: true` the technical details go in the same step, and the answer has `details`. It is refused with "This
  drawing holds none." when there is nothing to take out. Shapes and texts stay as they are.
- **File, Info.** The page shows a block **From a BPMN file** when the drawing holds settings or technical details. The block
  says how many elements hold each, and names at most three programs: the host of each namespace without `www.`, or the word
  after `urn:`. A tip has the whole namespaces. One button takes out what is there with one click: **Remove What the BPMN File
  Brought** when there are details, else **Remove Settings of Other Programs**. Undo brings it all back. A drawing with
  neither shows no block.

#### Saving and exporting a model

`file.save_as` with a `.bpmn` name writes every page that holds a BPMN shape as a BPMN 2.0 process model, from the drawing
alone, and `file.save` writes to it from then on. `file.export` writes the pages chosen (`page`, or `pages`: `all` or a list
of page ids) as a copy.

- **An end at a flow's point beside its line** is written where it is drawn once that point is on the line.
- **What is written.** The BPMN shapes and flows with their places, names, colors and Shape Data, the settings of other
  programs and the technical details that the drawing holds. `details: false` leaves the Shape Data and the settings out of
  an export, also the settings inside a technical detail, and keeps the technical details. `simulation: false` leaves the
  simulation out.
- **Which shape is in front.** The diagram lists the pools first, each with its lanes, then the other shapes in drawing order, and
  the flows last. A sub-process stands before what it holds, the outermost first, and an attached event after its activity. So a
  program that draws in the order of the file paints no sub-process over what it holds.
- **The simulation.** A drawing with a simulation scenario writes every scenario as BPSim 2.0, in one `relationship` at the end
  of the file, so that a tool that reads BPSim gets the same arrivals, times, costs and needs. The entries name the file's ids.
  A resource that a selection needs and Responsible does not name gets a role called `Simulation`. A scenario that inherits
  from none gets the times, costs and probabilities of the Shape Data rows where it has none. An event that waits and has
  arrivals but no interval gets an interval of 0. The values of shapes that are not in the file are left out and counted. The
  drawing does not change. A drawing without a scenario writes nothing of this. A simulation that DiaCraft does not read is left
  out, and a note says so.
- **What is left out** is in the answer's `written`, a class at a time with its count and first cases. The window, the command
  line and MCP say the same sentences. A drawing with no BPMN shape, and a stencil, are refused.
- **The unsaved mark.** While the last save left out something a person drew, the drawing stays unsaved, and closing it asks.
- **A fuller file of the same model** is not replaced without being asked. Before a Save As or an export to a `.bpmn` file that
  exists and is not the drawing's own, DiaCraft reads that file. When it can be read, and one of its processes, collaborations
  or participants has an id that the save writes too, DiaCraft counts what the old file has and the save lacks.
  - **What is counted.** Settings of other programs, technical details, elements that no diagram shows, kinds DiaCraft does not
    draw, nested lanes and anything else that an open would count as lost.
  - **How it is compared.** Settings and details are looked for on the element with the same id, and those of an element that
    was deleted from the drawing are not counted. A technical detail is compared with its whole content, and a root element
    counts as one. An export with `details: false` counts every setting of the old file.
  - **What is not counted.** The direction of a gateway follows its flows, and a process is called after its page, so neither
    is counted. A reference to another file is a detail, and the save writes it. A file that is opened and saved to its own
    name raises no question for its details when all its elements are drawn.
  - **The answer.** When anything is counted, the command fails, writes nothing and says: "*name* holds things that DiaCraft did
    not open, and this save would remove them: *list*. Give another name, or say drop_unread: true." With `drop_unread: true`
    it goes on. `file.check_compatibility` fails in the same way and takes the same parameter.
- **No second question.** Once the file is the drawing's own, `file.save` does not read it. A change that another program made
  to it is the changed-file question, which `force` answers.
- **Other files.** A file of another model is replaced as any file is, and so is one that cannot be read, because it is
  damaged or past a limit. The web version has no file to read and asks nothing.

### XPDL packages

`file.open` reads an XPDL package of versions 1.0 to 2.2 whose name ends in `.xpdl`, or in `.xml` with a `Package` root in one
of the four XPDL namespaces. Other `.xml` files open as before. The result has `file.variant: "xpdl"`, `file.form: "xml"`
and the classes with the prefix `xpdl_`, beside those of [BPMN models](#bpmn-models).

- **One drawing for both.** Steps, flows, pools and lanes become the same shapes as for a BPMN model.
- **Pages.** Each `Page` of the file is a page, named by it. A connector between two pages is not drawn and is counted. Two
  processes without a pool or a page that lie over each other are two pages.
- **Places.** Shapes, pools, lanes and paths stand where the file puts them, with the units to an inch that the file says, else
  96 (`xpdl_units_used`). Programs do not agree on what a place is counted from, so the open reads each file by what fits it
  and says so (`xpdl_places_read`). Of the places of several programs those of one are used (`xpdl_tools_left_out`).
- **Blocks.** A sub-process that the file shows open is drawn open when it holds at least half of its steps, else closed. All
  its steps are members of its shape then.
- **What has no place.** On a page with places, the rest stands in rows under the drawing (`xpdl_place_made`). A path that does
  not meet its shapes gives way to a routed one (`xpdl_path_left_out`). A page without any place is laid out
  (`bpmn_layout_made`).
- **Ends without a name.** An association or a message flow that names no shape is glued to the one its path ends on
  (`xpdl_end_by_path`).
- **Flows of other processes.** A flow that names a step of another process is drawn when one step of the package alone has
  that id. A flow to a step inside a closed sub-process of another process is not drawn.
- **Data symbols that no one placed.** A data input or output with no name that the file puts at the corner of the page is not
  drawn, and is counted (`xpdl_data_not_placed`). A line to it stays when its path has two points or more, and ends where the
  path ends. Else it is left out and counted (`xpdl_line_not_placed`).
- **Bends alone.** One editor writes the bends of a path and not its two ends. The open starts and ends such a path where the
  line from the middle of each shape to the nearest bend crosses the shape's border.
- **Hidden elements** are not drawn, and are counted (`xpdl_not_shown`).
- **Simulation data** in an XPDL file is not read, and is counted (`bpsim_refused`).
- **Other files** that a package names are never opened, and are counted (`bpmn_import_ignored`). The answer and the card name
  no address, because an address can hold a password.
- **What is left out** is counted: the kinds of detail an engine needs, such as performers and data fields, all of them named,
  and each extended attribute by its name.
- **Limits.** Those of a BPMN model. A file holds at most 16 MiB.
- **Encodings.** As in [Encodings of XML files](#encodings-of-xml-files).
- **Saving.** No save or export writes XPDL.

### Mermaid diagrams

`file.open` reads a Mermaid flowchart, sequence diagram or class diagram from a file whose name ends in `.mmd` or `.mermaid`.
The header says which of the three it is. The result has `file.variant: "mermaid"`, `file.form: "text"`, `file.diagram`
(`flowchart`, `sequence` or `class`) and the prefix `mermaid_`. Another type of Mermaid diagram is refused by its name.

`edit.paste_external` pastes a text as the same shapes when its first line is a header DiaCraft claims. Front matter,
directives, comments and blank lines before it are passed over. Any other text is pasted as text. A claimed text that cannot
be read is refused and pastes nothing.

Nothing in a diagram runs: click actions, menus, pictures, icons and settings are counted and never run, fetched or applied.

#### Flowcharts

A paste claims a flowchart by its header: `flowchart`, `graph` or `flowchart-elk`, then a direction or nothing.

- **Nodes** are instances of Basic Flowchart and Basic Shapes. Five outlines no master has, and a block of text, are shapes of
  their own. About twenty shape names open as a plain box. Each node is as large as its label needs. Letters are 8 points unless a style says otherwise.
  A field before a node's text, as in `A[|borders:lr|Text]`, is left out and counted. What stands after the closing quote of
  a node's text is a part of the label: `A["Quoted" and more]` reads `Quoted and more`.
- **Cylinders.** `[(text)]`, `cyl`, `cylinder`, `database`, `db` and the lined cylinder stand upright, as the Can master. `h-cyl`
  and its other names lie on their side, as the Database master. An export writes each as the same.
- **Labels** keep their lines (`<br>`, a line end and `\n`). A label is shown as HTML, so a character reference such as
  `&lt;`, `&nbsp;` or `&#39;` is its character. A code is a character too: `#35;` by its number, `#quot;` or `#check;` by any
  name of the HTML standard that ends in `;`. A code whose name the standard lacks stays as written and is counted. Markdown
  marks are taken off. `<b>`, `<i>`, `<strong>`, `<em>`, `<code>`, `<small>` and `<p>` with no attribute, and `<span>` and
  `<font>` with any, are left out and their text stays; `<p>` begins a line. That their bold, italics and other text formats
  are lost is counted once for each label. Other HTML tags and icon names stay as text.
- **Connectors** are glued to the whole shapes. Dotted, thick and invisible links and their end marks are cells of the
  connector. The text of a link may go on in the next line. A link's length is not used. Links between the same two nodes run beside each other, past the ranks between
  them too.
- **Styles.** `classDef`, `class`, `:::`, `style` and `linkStyle` give fill, line, line width, dashes, text colour, size, bold
  and italic. Any other property is counted. A `style` statement for a list, as in `style A,B …`, is left out and counted.
- **Layout.** The flowchart style runs in the header's direction, 0.52 in between nodes and ranks. The connectors have the
  flowchart routing style of that direction, with curved bends, so each leaves its node on the side the next rank is on.
  Subgraphs give their nodes with no frame, and a link to a subgraph is not drawn.
- **Limits.** A text holds at most 1 MiB, 10,000 nodes, 10,000 links and 32 levels of subgraphs. A label is cut at 8,192
  characters.

#### Sequence diagrams

A paste claims a sequence diagram when `sequenceDiagram` stands alone on its line and the text names a participant. A file is
read whatever follows its header, and a header alone opens an empty drawing.

- **Lifelines.** A participant is a lifeline, an actor an actor lifeline, from left to right in the order the text first names
  them. Every head is as tall as the tallest. Lifelines stand at least 1.5 in apart, and farther where a text needs it. The
  other participant types are drawn as lifelines and counted.
- **Messages** go down the page in the order of the text. Each is the master of its arrow (message, reply message,
  asynchronous message or self message), a level line glued at both ends to points 0.25 in apart on a lifeline or an
  activation. Its text stands above the line, or right of the loop of a self message, in 8-point letters. Crosses, half
  arrowheads and central connections are drawn as similar arrows and counted. `autonumber` puts numbers before the texts.
- **Activations and notes.** `activate`, `deactivate`, `+` and `-` give activations, each nested one half a width to the
  right. A note stands left or right of a lifeline, or over one or two.
- **Blocks.** A `loop` is a Loop fragment and an `opt` an Optional fragment, with the block's text in square brackets as the
  guard. A `break`, and a `par` or `critical` with no section, is an Other fragment with that word in its tag. An `alt`, and a
  `par` or `critical` with sections, is an Alternative fragment with that word in its tag and one Interaction operand for each
  part. `par_over` is drawn as `par`. A block or a part with no text has an empty guard.
- **Frames** stand behind the lifelines. A frame reaches past the lifelines, messages and notes of its statements and past
  the frames in it. On the left it reaches far enough that no lifeline runs through its tag, and on the right as far as a
  long guard needs. A guard that a lifeline would cross moves just right of it where the next lifeline leaves room, else it
  stays and is crossed. Lifelines, messages and notes are not members of a frame: a frame that you move leaves them.
- **The title,** from `title` or else from the front matter, is a text of 12 points, bold, over the middle of the drawing.
- **Moving a lifeline** takes its messages and activations with it. No connector is routed.
- **No text wraps.**
- **Not drawn,** and counted: boxes, highlights (`rect`; what is in one is drawn), and the places where `create` and
  `destroy` start and end a lifeline.
- **The accessible title and description** become the page's alt text.
- **Long diagrams.** A lifeline has points down to 64 in under its head, an activation down to 12.5 in under its top. An end
  further down is drawn in its place, not glued, and counted.
- **Limits.** A text holds at most 1 MiB, 500 participants, 5,000 messages, 5,000 notes and 32 levels of blocks. A label is
  cut at 8,192 characters.

#### Class diagrams

A paste claims a class diagram when `classDiagram` or `classDiagram-v2` stands alone on its line and the text names a class.
A file is read whatever follows its header, and a header alone opens an empty drawing.

- **Classes.** Each class is an instance of the Class, Interface or Enumeration master of UML Class. `<<interface>>` and
  `<<enumeration>>` (or `<<enum>>`) name the master. Any other annotation is shown in the keyword line. Attributes and methods
  are the members of the class's list, with a separator between them, so a class is edited like one dropped from the stencil.
  A static member is underlined and an abstract one is italic. Generic types show angle brackets. A class is as wide as its
  widest text, at most 6 in, and a longer member wraps.
- **Relations.** A connector is glued to the two classes. Its master follows its marks and its line: Generalization (`<|--`),
  Realization (`..|>`), Composition (`*--`), Aggregation (`o--`), Directed Association (`-->`), Dependency (`..>`) and
  Association (`--`, and `..` drawn dashed). With a mark at both ends, a triangle names the master before a filled diamond, a
  hollow diamond and an arrow, and the other mark is drawn on the line.
- **Labels and multiplicities.** A label is the text of its connector. A multiplicity is a text of 8 points beside its end of
  the line, and follows the line when a class moves. Up to 2,000 of them on a page follow. The rest stand at their places and
  are counted.
- **Layout.** The flowchart style runs in the diagram's `direction`, with a general class above a special one, 0.52 in between
  classes and 1 in between ranks when a relation has a multiplicity. Connectors are routed at right angles.
- **Not drawn,** and counted: the frames of namespaces (their classes are drawn), notes and styles. A lollipop interface
  is drawn as an Interface class.
- **Limits.** A text holds at most 1 MiB, 1,000 classes and lollipop interfaces, 500 members in one class and 10,000 in all,
  5,000 relations, 1,000 notes and 500 namespaces in at most 32 levels. A label is cut at 8,192 characters.

### Legacy XML drawings

`file.open` opens a drawing (`.vdx`), a stencil (`.vsx`) or a template (`.vtx`) of the legacy XML format.

- **What opens.** The file's root says it is this format, whatever its name. The extension says the type: a `.vsx` opens as
  a stencil, any other as a drawing. The result has `file.variant` (`vdx`, `vsx` or `vtx`), `file.kind` and `file.form:
  "xml"`. A file named as one of the three that is none is refused in words.
- **What is kept.** Pages, backgrounds, layers, shapes, groups, masters and their icons, styles, colours, fonts, connections,
  text, and the cells of every section with their formulas, units and values. Pictures are kept by what their bytes are: PNG,
  JPEG, GIF, TIFF, BMP, enhanced metafiles and Windows metafiles. A Windows metafile is drawn as the shapes it holds.
- **Connections.** Where no formula glues an end of a 1-D shape, a row of the page's `Connects` list does:
  - A row that names a connection point glues the end to it. `ToPart` 100 plus a number names the point of the row with
    that number, and counts before the cell beside it. Without such a part number `ToCell` names the point:
    `Connections.X<n>` is the n-th of the shape's rows, its master's too, in their order, and `Connections.Row_<n>.X` the
    row with the number n. A number that no row has names no point.
  - A shape whose connection rows leave a gap in their numbers has its points numbered anew from 0 as the file opens, as
    rows of its own. The part numbers of the list and the cell names keep their points, and a part
    number that named no row names none.
  - A row that names the whole of a shape by its cell (`ToCell` `PinX`) glues a connector to the whole of it, and no other
    1-D shape. The part number 3 alone names nothing.
  - `FromCell` or `FromPart` says which end of the line the row is for.
  - A glued end gets the cells an end glued in DiaCraft has. Its row names both cells and both part numbers, and is saved
    so. An end glued to a point goes to it, and a connector's path that ran from end to end follows with its legs square.
    An end glued to a whole shape stays where the file has it until a shape moves.
  - A glued line that is no connector keeps the rows of its path, at the open and when its shapes move: nothing routes it
    ([a connector is routed again](connectors.md#when-a-connector-is-routed-again), a plain line never).
  - A row that glues nothing is left out, and its end keeps the place the file gives. The open counts these ends
    (`vdx_glue_loose`), and apart from them the ends that the list glues (`vdx_glue_unset`: no formula in the file).
  - An end that a formula glues keeps it. Its row, and a row that names a guide, are given the cell or the part number
    they leave out.
- **A page with no size.** A page sheet with no width or no height, or with an empty one, gets that side from the page of
  a blank drawing, times `DrawingScale` over `PageScale`. A scale that is absent, not a number or not above 0 counts as
  1. A side the file writes is kept, 0 included, and nothing is counted. A master's sheet gets nothing.
- **A shape with no size.** A 2-D shape of a page or a master, in a group too, that states no width and no height gets
  1 by 1 inch of the drawing. Its pin is at its lower left corner (`LocPinX` and `LocPinY` 0 unless stated). A side is
  stated by the shape, by the master's shape it stands for, or by a style that either takes, with the styles that one is
  based on. A shape whose size only a style states gets no cell and stays 0 by 0, as a size never comes from a style.
  A shape with one side, a 1-D shape and a guide stay as they are, and nothing is counted.
- **What is left out** is counted, and `file.warnings` says the same in words. Macros are never run or kept. Embedded
  objects and ink are not shown, and neither are bytes that begin as a Windows metafile and are cut off before the first
  record; the shape keeps its frame, cells and text. Print settings, event lists, data connections and add-on data are
  dropped.
- **Saving.** Nothing writes the three types. `file.save_as` writes the types its `path` parameter lists. A stencil saves as a
  stencil type or as a drawing.
- **Limits.** A file is refused past 64 MiB, 4,000,000 XML items, 2,000,000 cells, 500,000 shapes, 200 nested elements or 64
  nested groups. An attribute holds at most 1 MiB, and a text past 1 MiB is cut and counted. A document type or an entity is
  refused. Damage is told with its line and column.

## `.diacraft` files and saves across formats

`file.open` reads DiaCraft's own format, and `file.save` and `file.save_as` write it. [The format page](../diacraft-format.md)
describes the file.

- Which types a Save As writes is the engine's to say. The window's Save dialog asks the engine and lists
  those types, and its Open dialog lists DiaCraft drawings first.
  - A `.diacraft-template` opens as an unnamed drawing made from it (`file.open` without `edit_template`, or `file.new
    {template: path}`). The template's identifier ledger still stands, the stencils it names are open, and the template on
    the disk is never written. `file.open {edit_template: true}` opens the template itself, and a save writes it with the
    built-in stencils open at that moment.
  - A `.diacraft-stencil` opens as a drawing with `file.open`, and `stencil.open {path}` reads it as a stencil. A `.diacraft`
    drawing or template given to `stencil.open` is refused by its content, not its name.
- The bytes decide, in this order: DiaCraft's own package, then the OpenDocument package, then draw.io and
  scene JSON, then VSDX. No other reader can claim a `.diacraft` file.
  - The kind the file says it is decides, and the extension only gets a warning: a `.diacraft` file called `a.vsdx` opens,
    and `file.warnings` says so.
  - The answer is the document as `document.inspect` gives it, and `file: {variant, kind, format, new_from_template, bytes,
    warnings, warning_count, skipped_count, diacraft}`. Its `variant` is `diacraft`, `diacraft-stencil` or
    `diacraft-template`, and `format` the version the file says. Its `warnings` holds the first 20, and `skipped_count`
    counts the parts of a role this build does not know, kept as bytes.
  - A file of a later major version is refused in words (`made by a newer DiaCraft (format 2.0)`). A damaged file, or one
    past a limit, is refused in words with the class and no path or text of the file. Damage confined to pictures, themes
    and kept parts does not refuse the file: it opens, and `warnings` counts what was lost.
- A read and a save are held to what is left of the process's memory budget beside everything the
  process holds: the open drawing and its file, the open stencils and every other session. The model is counted once.
  - A `.diacraft` read takes the same reservation as a VSDX read, before the file is loaded. A path that names nothing, a
    folder or a pipe is refused at once. A file larger than the room is refused from its size, and not a byte of it is read.
  - A refusal says it is for memory, in words that give the numbers (`not enough memory beside what is open`). A file too
    large for the whole budget is told as too big. The file opens once the memory is given back. No refusal is an abort.
- The drawing's working file decides the save path, and `file.save_as` switches the working file to the
  file it writes, which `file.save` then writes in its own format.
  - A `.diacraft` drawing, or one with no file, is saved as `.diacraft`, or from the model as a VSDX type, an `.odg` (a
    drawing) or an `.otg` (a template). A VSDX drawing is saved into its file by splicing, or as `.diacraft`. An `.odg` is
    saved into its file by splicing, or as `.diacraft`, which loses none of it.
  - The engine's own shapes are handed to the `.odg` writer flattened to what an `.odg` shape is. A drawing made from a
    built-in template is given without DiaCraft's own skeleton package data, which no `.odg` says.
  - The thumbnail and the generator follow the content stamp, never the unsaved mark. While the drawing is
    the content its `.odg` held, the writer writes them as the model holds them. Otherwise the generator is DiaCraft and the
    first page is drawn as the thumbnail, at most 256 pixels.
  - Refused in words, with nothing written: a stencil as an `.odg` or `.otg` (OpenDocument has no stencil format), what the
    `.odg` cannot say that is the drawing's own, and a `.fodg`, which no Save As writes.
  - **`file.save` never turns a file into another format by its name.** A name of another format than the file's is refused
    with the words of the file's own format, and `file.save_as` is the way. A name that is no type is refused, listing the
    types. The link, changed-on-disk and atomic-replacement rules of the other types hold, and every save is made whole in
    memory first.
  - The answer of a `.diacraft` save is `{bytes, variant, kind, format, macros_dropped: 0, dirty: false, copied, warnings,
    warning_count, carried, checked}`. Its `copied` counts the entries copied as they were from the drawing's file. An
    `.odg` save answers `{bytes, variant, kind, form: "package", edited, macros_dropped: 0, dirty: false, warnings,
    warning_count, notes, carried, checked}`.
  - A save that changed nothing writes the file it read. One that changed a page rewrites that page's part and the picture
    of the first page, and copies the rest. A page of more than 5,000 shapes has no picture, and neither has a stencil. The
    same drawing gives the same bytes after a reopen.
- A PNG that a file held beside an SVG, WebP or TIFF picture goes into a
  `.diacraft`, `.diacraft-stencil` or `.diacraft-template` file with the picture ([format page](../diacraft-format.md), 3.7).
  - So the drawing shows the same picture after it is opened again, and a later save as `.odg` or VSDX writes that PNG. A
    recovery copy, a paste into another drawing and a master made from such a shape keep it too.
  - A picture that arrives with such a PNG does not change what a picture of the drawing shows. Where the two have the same bytes and show different PNGs, each
    keeps its own.
  - A PNG that DiaCraft drew is not stored: it is drawn again.
  - A copy that these PNGs would take past the clipboard's 64 MiB goes without them.
- `file.save_as` writes the crossings: a drawing opened from a VSDX file as an `.odg` or `.otg`, and one
  opened from an `.odg` as one of the six VSDX types, each by the target's model writer.
  - A title or property changed or taken away after an `.odg` is read wins over the file's in a copy of another type, one by
    one. The box, name and display of its comments are left out of a VSDX type, which has no words for them.
  - What the target cannot say rides in its carrier, and the answer's `carried` says what: `{classes, document_level, macros,
    objects, signatures_stale}`. Every save answers it, empty for a save into a file and for a save as `.diacraft`.
  - The classes are plain words. They are line ends, gradients, hatches, glue directions, layer settings, style names,
    document properties, settings, macro project, embedded objects and window settings. They are also unknown parts, dash
    patterns, fill images, page layouts, package details, digital signatures, shape data, page data, style data and
    document data. Nothing is carried
    unnamed. The window's note words the field.
  - A deleted embedded object is not carried, nor is a deleted picture. An `.odg` that was
    not saved after the delete makes no difference, and stays as it was. An object that an undo brings back after a save is
    written again, as the object frame it was.
  - An `.odg` holds the objects of a background page in DiaCraft's own data, for such a page has no object frames. An object
    that another page shows too is then in the file twice: once as a frame, and once in that data.
  - **Options, never requirements.** `drop_macros` leaves the macro project out where the type cannot hold it. A macro
    project goes into a VSDX file of a macro-enabled type only. `drop_objects` leaves the other format's embedded objects
    out, and a shape that showed one keeps its picture. The drawing keeps both, so a `.diacraft` saved later holds them. A
    table drawn from its cells is no such object, and only an object that one of its cells holds is left out.
  - **What a Save As leaves out stays out of every later save into the file it wrote**, in every pair of formats. The drawing
    keeps what was left out.
  - After a save across to VSDX, the drawing becomes the model the file reads as, with no undo step, when that holds everything
    the drawing did. A picture an `.odg` held gets the cells of its box (`ImgOffsetX`, `ImgOffsetY`, `ImgWidth` `Width*1`,
    `ImgHeight` `Height*1`), and a cropped one those of its crop. A picture that a master gives gets none: the box is
    the master's.
  - **An Undo or a Redo can go over a save across.** It brings back a version as it was read from the earlier file, and
    `file.save` then writes the present file whole from that version, as the Save As did.
  - The `.odg` model writer carries a VSDX drawing's style sheets in DiaCraft's document file, with every cell they hold, the
    page cells of the root style among them. Two style sheets of one ID are refused in words. The shapes' links to their
    style sheets are lost, and a warning says so. Each master instance is written as the shape it shows, with its master's
    text and rows, and the master rides in DiaCraft's document file.
  - A cell that a master gives a shape by a formula stays the master's. The file writes the value for other programs, and
    DiaCraft's data in it says that the shape inherits the cell, so the shape opened again follows the theme and its master.
    A cell of the shape's place and size holds the master's formula as its own. A later change to that formula in the master
    does not reach the shape.
  - A style sheet that lacks a `Name`, a `NameU` or both is written under a name made for it, and read back without the names
    it lacks.
  - **A StarView metafile (`.svm`)**, the picture LibreOffice writes for an embedded object, a chart or a formula, and for some
    pictures, is drawn from its own bytes, on the page and in every picture of the page. An `.odg` keeps it as it was, as its own
    entry under the media type and the ending its file gave it. A `.vsdx` shows it by an EMF made from it, and a `.drawio` or an
    `.excalidraw` file holds a PNG made from it. DiaCraft's data in the `.vsdx` holds the metafile, so DiaCraft reads it back.
    [What a metafile picture leaves out](clipboard.md#what-a-metafile-picture-leaves-out) says what it draws plainer.
  - **A picture in a format DiaCraft does not draw goes along as its bytes**, such as a PDF, or a StarView metafile whose header
    does not read. An `.odg` holds it as its own entry, under the media type and the ending its file gave it: in the opened file,
    for a copy, and in an `.odg` written whole. A TIFF is written with a PNG that stands for it.
    Background pages are written.
  - **A VSDX type holds no such picture.** It shows a frame of the same size with the placeholder the page shows, and
    DiaCraft's data in the file holds the picture, so DiaCraft reads it back. An embedded object of an `.odg` that is no OLE
    object is the picture that stands for it there, and so is a table that is not drawn from its cells; the object rides in
    DiaCraft's data.
    - The warnings say by number and kind what other programs do not find. Examples are "2 embedded objects are pictures in
      this file" and "1 table with no picture that a .vsdx holds is an empty frame". For a picture it is "1 picture in a format
      that a .vsdx does not hold is an empty frame". The save that writes the file from the drawing says it, and a later save into the file does not.
    - The check after the save counts none of them, because the file read back holds them. A `.drawio` file names such a picture
      in its own notes (`drawio_write_picture_dropped`).
  - **The save after a Save As, with no edit, is no edit**, and gives the file's own bytes (`edited: false`). An object or a
    picture is held once by every save into the file, an edit too.
- `file.check_compatibility` makes in memory what a save would write, reads it back, and writes nothing. It is
  a command for programs: the window has no place for it.
  - Its params are `file.save_as`'s. Without `path` it means the drawing's own file as `file.save` saves it, and then
    `drop_macros` and `drop_objects` are refused.
  - The answer is `{writer, format, variant, carried, checked, bytes}`. Its `writer` is `diacraft`, `vsdx_model`,
    `vsdx_splice`, `odg_model`, `odg_splice`, `drawio_model`, `excalidraw_model` or `bpmn_model`. Its `checked` is `null`
    where the save is not checked, and `carried` is empty for a splice. For `bpmn_model` the answer also holds `written`.
  - It fails as the save would, with the same error in the same words, naming this command. The one exception is a save that lets
    go of undo steps to have the room.
  - It is a query: no undo step, and the unsaved mark, the history, the working file, the ledger and every baseline stay as
    they were. A save that follows it writes the same bytes and answers the same.
- Every save that splices into a VSDX file is checked after the file is made, as a save from the model is.
  The file is read back and compared with the drawing class by class, and `checked` names each class that differs. The file
  is written all the same.
  - The forms a save gives the drawing are no loss: page names the target program keeps, language cells as tags
    and the unit of a text cell. So are a section other than Geometry without another program's
    `IX`, root cells a writer stated and the cells. A macro project the person chose to leave
    out is no loss.
  - Each embedded object, linked object and linked picture is asked for where its shape leads: the same document or address as
    in the drawing. A shape that leads to its preview picture, to another shape's document or to nothing counts in `objects`
    (a linked picture in `pictures`), even when the document itself is in the file.
- Every save that splices into an `.odg` is checked the same way, and `file.check_compatibility` answers the
  same `checked` for `odg_splice`.
  - A shape or page the save rewrote is not asked for the markup it held. Shapes are paired by their place. Points come back
    within a hundredth of a millimetre, and an angle may come back a whole turn off. A turned or flipped shape's outline is
    judged by its values. A cell the theme gives is the theme's to draw.
  - **A very large file is read in parts.** The file is read whole when half of the memory the save has left holds a second
    drawing like the one saved. Any other file is read twice, first all but the shapes of its pages and then the shapes, a
    part at a time. The check names the same classes with the same counts either way, and in parts the save takes longer.
  - `done` is false for want of memory only when the parts of the package, or one shape of it, have no room.
  - A Save As of another program's drawing kept as a `.diacraft`, and the saves after it, ask for the markup that the save
    writes as the first file had it. Where a person changed the letters of a paragraph, the look of a run or the outline of a
    custom shape, the file is asked for the cells. The look of each letter is compared, and a link is still asked for.
  - A gradient that nothing shows is no content: No Fill leaves one in the drawing, and no file holds it. One that the drawing
    or the file shows is compared.
  - The number of a shape is asked for where a formula or an issue of Check Diagram names it. An `.odg` numbers the others by
    their place, so a shape brought to the front has another number there, and nothing is told.
  - A flat file turns or flips the members of a group and not the group. Each member is asked for where it stands on the page.
  - A row of text formatting that no letter is on, or a field's row with no field, is no content. A copy or a paste is judged
    in every later save as in the first.
  - What the save said in its own notes is not named again: a route kept as the file has it, a group frame not kept, or an
    outline approximated. Nor are a pattern written solid, a field written as text, or a shape whose markup was not written.
  - Letters of one look have one row in the file, whatever rows the drawing holds them in. The plain letters after a word made
    bold are such letters. The look of each letter is compared.
  - A link in the text of an `.odg` is asked for by its address, on the characters where the drawing has it. A
    link whose words were deleted is not asked for. A `.diacraft` and a `.vsdx` are asked for the places of the links.
  - **A colour of fixed numbers is no loss.** A colour chosen in DiaCraft is held as `RGB(r,g,b)`, the save writes the colour
    alone, and the check names nothing when the file holds that colour. A colour formula that reads a cell or the theme is
    named lost (`formulas`) when it does not come back.
  - **What the master and the style sheets give is asked too**, here and in a save of another drawing as an `.odg`. For each
    cell a master gives by a formula, the shape in the file resolves to the same formula, or `formulas` names it. A shape
    that has another master or other style sheets in the file is asked for the fill, line, shadow and text block it shows.
- A drawing made by `file.new`, blank or from a template, keeps its model and no file's bytes. It has no
  file, so `file.save` says to use `file.save_as`, and `file.status` is `{has_file: false, format: null, variant: null, kind:
  null}`.
  - Its first save is `.diacraft`, and the window offers that type first. A Save As to a VSDX type writes from the model:
    its `created` is the drawing's own, `modified` the save's, no thumbnail, and DiaCraft as
    `Application`. The page and master names in `docProps/app.xml` are made from the model.
  - A drawing opened from a `.vsdx` is saved as a `.vsdx` by splicing, silently. A drawing opened from an `.odg` is saved as
    `.odg` by splicing, or as `.diacraft`.
- A deleted shape's id is not given again, also after a reopen. The file keeps, for each page, the
  highest shape id ever given on it. A ledger raises a mark and never lowers one: a row below the page's highest id reads as
  that id, and a row for a page the drawing lacks is ignored. An id above 2,147,483,647 raises no mark: such a shape is kept
  and saved as it is, and a shape added takes the id after the page's others. A page with fewer than 1,000,000 ids left up
  to 2,147,483,647, as many as a page holds shapes, takes no more shapes: `no shape ids are left on the page`.
- The content stamp is the fingerprint of the model as it was read from a VSDX file, or as a `.diacraft`
  file says it.
  - It is made when it is first needed, not at the open and not at a save into the VSDX file. The document it is made from is
    kept in memory until then, and counted in the session's memory.
  - It says whether the drawing is the content its file held: an edit that is undone makes them equal again. A drawing that
    never came from a foreign file has none, which reads as edited. The decision never asks the unsaved mark, which does not
    survive a reopen.
- `file.status` answers `{dirty, has_file, format, variant, kind}`. `format` is `diacraft`, `vsdx` or
  `odg`, and `variant` the extension of the type the file was read or last saved as. The key `kind` is `drawing`, `stencil`
  or `template`. The last three are `null` for a drawing with no file.
- A test can pin the clock every save reads its time from, so two saves compare byte for byte.
- Every save of a changed drawing, and every Save As, records the time in UTC as the drawing's modified time,
  in the file and in the drawing.
  - It is `modified` of `docProps/core.xml` in a VSDX type, `dc:date` of `meta.xml` in an `.odg`, the model's date in
    `.diacraft`, and `modified` of `mxfile` in a draw.io file, which an open reads too (at most 64 bytes).
  - A Save with no change into the drawing's own file records none and writes the bytes it wrote. A save is no undo step.
    `DOCLASTSAVE()` gives the last save time, or the creation time of a drawing never saved.
  - A Save As with no edit is still no edit: the thumbnail, the generator and `Application` stay.
- A cell called `Value` with no `V` whose element holds text has that text as its value, whatever its `F`
  says: `<Cell N="Value" F="Inh">Seats left</Cell>`.
  - The text is read as XML reads it: CR LF, or CR alone, is one line feed. The cell's own value is its last word, also over
    a master's cell that calls `SHAPETEXT`. A cell with a `V` as well reads the `V`.
  - A save writes the text back as read, with no `V`. A cell given another value is written once as `V`, and its text goes.

## `.odg` files

`file.open` reads an OpenDocument drawing, and `file.save` and `file.save_as` write one. The window, the CLI and the MCP
server reach them through those commands. A save into the opened file is a splice: it changes only what an edit touched, in
the file's own bytes. A drawing that is not the opened file is written from the model.

Two terms hold on this page. An **added shape** is a shape the file does not hold: one drawn, dropped, pasted or duplicated
in the session. **DiaCraft's data** is the `diacraft:` attributes on a shape's own automatic style and DiaCraft's document
file in the package, which DiaCraft reads back and other programs ignore.

### Opening and saving an `.odg`

- The file's own type decides, as for the six VSDX types. `file.open` sniffs the package (the manifest's root
  row, else `mimetype`) and reads an `.odg` with the OpenDocument reader. Any other file goes to the VSDX reader.
  - The answer is the document as `document.inspect` gives it, with `file: {variant: "odg", kind: "drawing", form: "package" |
    "flat", new_from_template: false, bytes, warnings, warning_count, skipped_count, diacraft: {state: "absent"}}`. The key
    `warnings` holds the first 20. The key `skipped_count` counts what the reader kept in the file's bytes without modelling
    it.
  - **A body named `office:graphics`**, as LibreOffice 3.4 wrote it, is read as `office:drawing`, in a package and in a flat
    file. A save writes `office:drawing`, whether the drawing was edited or not.
  - **A file of another kind of OpenDocument document**, a presentation, a spreadsheet, a text document, a chart, a formula,
    an image or a database, is not opened, whatever its name. The words say what it is, as "this is a presentation, not a
    drawing (not_a_drawing)", for `file.open` and for `file.new {template: path}`.
  - **The first warning says what the drawing does not hold**, when there is any. Its first line is `What DiaCraft does not
    hold of this file: a save into the file keeps it, and a copy saved as another file (.diacraft or another format), or a new
    drawing made from it, is without it`.
  - A line follows for each class, with its count. Form controls are kept as placeholders, which a copy writes as plain
    shapes. The other classes are font declarations that repeat a name, style properties no copy writes (a default tab
    distance), and markup no part of the drawing holds.
  - A file that does not open leaves the open document as it was. The words hold neither the path nor the file's text. The
    reader's words say what is wrong in plain terms: "this file holds no drawing", "this file is not an OpenDocument drawing",
    "the file is damaged: a part of it is missing". The exact cause follows in brackets, and may name a part or an element of
    the format. Words that hold nothing of the file are told whole, and a cause that may hold a name or a value of it is told
    alone and cut short. A refused VSDX file is told in the same way.
  - **A drawing template (`.otg`) opens as a drawing made from it.** The key `file` says `variant: "otg"`, `kind: "template"`
    and `new_from_template: true`. The drawing keeps no file's bytes and has no file until `file.save_as` gives it one. With
    `edit_template: true` the template file itself opens, and a save writes a template.
  - A call of `file.new {template: path}` starts from an `.otg` too. A drawing is refused there as "not a template", and a
    flat template is refused in words.
  - **An `.odg` read from a file has its content stamp pending**. A drawing that visits `.diacraft` and comes
    back unedited keeps the thumbnail and generator it was read with. The session keeps the file's bytes and the index that
    maps each shape of the model to its element.
- A custom shape whose path stretches at a point keeps its round corners round, in every frame, as
  LibreOffice draws it. That is a shape with `draw:path-stretchpoint-x` or `-y`, or of a type that stretches by its name,
  such as `round-rectangle`.
  - The `User` section holds the sides of the path's box as `ODFViewWidth` and `ODFViewHeight`, and the formulas of the
    shape's cells name them. So a resize keeps the corners, also when the longer side changes. The text area, the glue points
    and the handles follow.
  - A `rectangle` and an `ooxml-rect` are the frame's box, whatever their path says.
  - A save with no edit leaves the bytes, and a resize leaves the path, the equations and both attributes. An outline that a
    person changes is written without the attributes, and a type that stretches, or is a box by its name, is then written as
    `non-primitive`.
- A drawing opened from an `.odg` is saved as an `.odg`. `file.save` writes it to its file, and `file.save_as`
  takes the type from the extension. Save As to another type writes from the model.
  - The link, extension, folder and changed-on-disk rules of the other types hold: `ChangedOnDisk`, `force`, and a link refused
    unless it leads to the drawing's own file.
  - The answer is `{bytes, variant: "odg", kind, form, edited, macros_dropped: 0, dirty: false, warnings, warning_count, notes,
    carried, checked}`. The key `notes` is, `carried` is the (empty for a save into the file), and
    `checked` is the check of the file read back.
  - There are no `parts`: the writer keeps every part it does not edit, and `edited` says whether it changed any.
  - **A deleted shape takes its files out of the package**, each with its row in the manifest.
    These are the files of an embedded object and the picture that stands for it, the preview of a table, and a picture. A
    picture that another took the place of goes too.
    - A file that another shape, a fill or a style still names stays. So does a file that no shape named when the drawing was
      opened.
    - After an Undo the next save puts them back under their names. When another object has the name by then, the one that came
      back takes the next number (`Object 2`).
    - The files that a save wrote for a copy of an object are in no `.diacraft` or VSDX file made after it with nothing to show
      them: such a file holds the object once.
  - **A page that Undo brings back after a save is saved again, whole and in its place.** Its element has all that it held:
    its look, title, notes, transitions, comments, layers and form settings, and what other programs wrote there. A
    background page comes back the same way, and a copy of the page is saved too.
    - The page stands on the master page that it was on. A master page, a page layout or a style that a save took out in
      between is written again. It has its old name, or the next free one when another thing has that name by then.
    - What cannot be written is left out, and the save says so. That is a style or an element whose namespace is not known, or
      an `id` that another element has by then.
    - Two pages of one name are refused. Rename one of them, then save.
  - A custom property of a VSDX drawing is a date, a number or a truth value in `meta.xml` only when its text is one, and
    otherwise a string that holds the text exactly.
  - **A value that a formula works out from elsewhere is saved when it moves.** A formula may read another shape, a page, the
    document, the clock, the text or another cell of its sheet. The file's element cannot work such a value out by itself, so
    the save writes the shape, or the page's cell, again when the value differs from the file's. The equations of a shape's own
    outline change nothing: the element works them out. A flat `.fodg` holds no document cell and only the size, margins
    and orientation of a page.
  - **A resized shape is saved with the outline it shows.** The frame of the file stretches an outline whose parts are shares of
    the width and the height, and the save leaves such an outline as it is. Where a part keeps another measure, the save writes
    the outline again, and DiaCraft's data keeps its formulas. That covers the round ends of a Start/End shape and the corners
    of a rounded rectangle, also in the session that first saved the shape. A size of letters, a line weight or a margin that a
    formula works out from the shape's size is written again too. A shape with no width or no height, such as a door in plan, is
    written with the line that its first save gives it.
  - **A two-ended shape is saved with the `Width` that is typed over its own.** Its ends stay where they are, and the path or the
    points in the file follow the typed width. DiaCraft's data keeps the cells that the two ends do not say, such as `LocPinX`. A
    figure that needs another kind of element, or that is in a group of the file, is written anew where it stood. A width that
    the shape guards does not change, and the file stays as it was. What other programs show of a plain line.
    Its connection points are at the middles of its sides at that width when the file is opened again.
  - **Corners that are rounded later are round in the file.** A change of `Rounding` alone writes the path again where the
    shape has corners, those beside an arc among them, so other programs round them too. A shape with no corner, such as a
    circle, keeps the outline it has there. So do a shape whose outline the file works out with equations, and a rectangle or
    a polygon that another program wrote as such.
  - **The type a drawing is saved as is the type it was read as**, not what its file is called. An `.odg` called `a.vsdx` is
    saved as an `.odg`, and a VSDX file called `v.odg` as a VSDX one.
  - Save As in the window starts with a name of that type, and gives that type to a name typed with no extension. A call of
    `file.save` on a VSDX drawing whose file is called `.odg` fails with words that say to use `file.save_as`.
- A flat OpenDocument drawing (`.fodg`: one XML document whose root is the office `document`) is read by every
  route. Save writes it back as a flat file. Save As writes a `.diacraft` file, an `.odg` or `.otg` package or a VSDX type,
  and never a `.fodg`.
  - `file.open` tells it by its content, so the name decides nothing. It reads it as the package that holds the same elements,
    so the model is the package twin's: the same pages, shapes, order, looks, texts, glue and picture.
  - **Groups take their marks from the glue and from the members**: a flat file has no place for them.
  - The key `file` says `form: "flat"`, and the first warning says what Save does with it. The Open dialog lists `.fodg`.
  - **`file.save` writes a flat file back in place, whatever it is called.** Unedited, it writes the file's own bytes with
    `edited: false`. An edit is spliced into the one document, and untouched markup stays byte for byte. No thumbnail is
    rendered. A second save is no edit. The changed-on-disk check and `force` hold.
  - **The title and the properties are written into `office:meta`**, by the code that writes a package's `meta.xml`. The element
    is written again whole, or made as the root's first child. Elements that DiaCraft does not read and comments keep their
    places, and everything outside the element keeps its bytes.
    - A namespace the root lacks is declared on the root. A prefix the root binds to another namespace stays, and DiaCraft's
      names take the next free one (`dia1`).
    - A custom property is written with its name, its value and the nearest OpenDocument type.
    - The drawing's language goes with them, as `dc:language`.
    - An `office:meta` that has an attribute is not read into fields, so a title or property that is set or changed is refused
      there. Other edits are saved.
  - **What the flat writer cannot write is a refused save.** The file and the drawing stay as they were. Such a change is:
    - one of the document's masters (a dropped stencil shape brings its master), themes, color table, cells, style sheets
      or Snap & Glue settings;
    - a page added, taken away, moved or renamed.
  - The refusal says that a flat file has no place for the change, and names a change of the whole drawing: `What changed belongs
    to the whole drawing (a theme)`. When several changed, it names the first in this order: masters, theme, color table,
    cells, Snap & Glue, style sheet. A title or a property that an `office:meta` with an attribute does not take is named too.
  - The refusal ends `Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds
    it: a drawing opened from a flat file is saved only as a flat file by Save.`
  - **Data that OpenDocument has no field for goes into an element of DiaCraft's own**, `document`, the last child of the root
    ([file format](../diacraft-format.md) 7.4). It holds the print header and footer, shape data sets, linked data with its
    links, diagram rules with their issues, and what pages, the document and custom properties keep beside their cells.
    - A change of this data alone is an edit. With none of it left, a save takes the element out.
    - Another program that saves the file may drop the element: the drawing then opens without the data, with no error. A title
      or a property changed there leaves the header and footer out, for they are stamped with it.
    - A shape that a link or an issue names gets its `ID` written when the save moves its number. A group has no place for one,
      so a save that would move the number of a linked group, or of an added one, is refused in words.
    - An element of another version is kept as it is and not read. The save then says which data it could not write.
  - **Data a flat file has no place for is said, and the file is written all the same** (`not_in_a_flat_file`). These are the parts kept from another
    program's file, whose bytes need entries of a package.
    - The first of `warnings` says it: `The kept parts were not saved: a flat .fodg file has no place for them. Save the drawing
      as .diacraft, .odg or .vsdx to keep them.`
    - It comes on every save while the drawing holds them, a save with nothing else changed among them.
    - `dirty` stays `true`, so closing asks. The rest of the file is written as for a drawing without the data.
  - **`file.save_as` is available for a drawing from a flat file**, and writes it from the model: a `.diacraft` file, an `.odg`
    or `.otg` by the model writer, or a VSDX type. The flat file stays as it was, and the file written becomes the drawing's
    own.
  - Its `office:meta` and `office:settings` come along as a package's `meta.xml` and `settings.xml` do. An inline picture
    becomes an entry of `Pictures/`. Container markup that no field reads, such as `office:scripts`, is not held, so Save As
    does not carry it ([gaps](../gaps.md) F257).
  - **`file.save_as` of any drawing to a `.fodg` is refused** (`BadParams`), judged on the file that would be written. A call
    of `file.save` on a package called `.fodg` is refused by its name (`the file name must end in .odg`). The window's Save
    dialog never offers `.fodg`.
  - A flat template is refused as a template is. A hostile flat file (a DOCTYPE, UTF-16, another kind of document, a tree past
    the depth cap, a cut file) is refused in words that name the kind of trouble and hold none of the file.
- After a save, the session's file is the bytes the save made, and its index is the writer's. The next
  save compares the drawing with those and does not read the file again.
  - **The same drawing saved again is no edit and writes the same bytes** (`edited: false`), and a note is said once. This
    holds for a move, a resize, a turn, a restyle, a retext, a delete, a reorder, an added shape, a connector, a page resized
    and a page split.
- The writer's gate counts the drawing, what the save reads of the file beside it, the package it makes and the
  model's growth after the read. The save also counts what the engine holds beside the drawing. That is the undo and redo
  steps, the pages as the file was read and as the last save gave them to the writer, the shapes that save flattened and the
  shapes the copy replaced.
  - These are measured, never priced by a share. Each page, chunk of a shape list and shape is counted once, whoever holds it,
    and a group's members are walked as a page's shapes are. What the drawing shares costs nothing.
  - A shape is priced by its cells, rows, sections, text and kept attributes. An outline of a master that many shapes hold is
    priced once. A shared formula is priced once too, and an unshared one at 25 times its text.
  - The walk stops as soon as the sum passes what a save may hold. A refusal for memory names the save's limit, never what is
    left, and names what the engine holds beside the drawing when that is much. A drawing whose history holds more than a save
    may hold is refused before anything is made.
  - **A save holds the drawing once.** It compares each page with the page as the file gave it, or as the last save had it,
    which the session holds. It reads the file again once, for the numbers of its shapes, its styles and the shapes that
    changed, and lets go of each shape after it is read. Of a shape on a page that the last save changed it keeps the element,
    and the place only on a page with a group, a connection or a formula that names a shape. So a large drawing opened from an
    `.odg` can be saved again and again.
  - The gate weighs the drawing itself, with each sheet and list that shapes share counted once, and takes that where it is less
    than what the read counted. So a page of thousands of copies of one shape counts for what it holds.
  - Once the package is made, the memory of the edit and of the read of the old file is free for the reads that check the file made.
  - After a save, DiaCraft reads the file it wrote to check it. A check that the memory left does not hold is left out, and the
    file has been checked by its markup all the same.
  - **An `.odg` that DiaCraft wrote whole is written whole again** when there is no room to change it in place, by the writer of
    the first Save As, which holds no second model of the file. The first of the answer's `warnings` says so. The refusal for
    another program's file names the types that take the drawing.
  - A Save As of a drawing opened from an `.odg` to another format reads that file's package data, one shape at a time. So it
    holds no second model of the file.
  - The check after the save has what the save leaves of its memory. Where that does not hold a second model, the
    check holds one part of the shapes at a time, at most a quarter of what is left.
  - A mass delete is no such case: 4,000 rectangles with 3,990 deleted cost a few megabytes. The estimate stays within a factor
    of three of the reader's own figure. Whole-drawing edits of 350,000 shapes are refused after one or two.
- An edited save writes a PNG of the first page, at most 256 pixels on its long side, on white paper, as the
  package's thumbnail. An unedited save keeps the file's own, byte for byte. A drawing that cannot be drawn keeps the file's
  thumbnail and says so in `warnings`.
  - The first save of a drawing with no file writes the picture even when nothing changed, into a package that has none, with
    its manifest row. A package that has one keeps it.
  - A first save whose picture cannot be made writes none and says so. An edited save writes no second manifest row for a
    thumbnail the manifest lists.
- A signed drawing keeps its signature parts as they are. An edited save warns that the signature does not
  match the edited drawing, and a Save As too. A Save with no edit says nothing.
- A save keeps to the version a part declares in `office:version`, and never raises it.
  - A part of ODF 1.0 or 1.1, or one that declares none, gets **no `xml:id`**. A shape an added connector is glued to gets
    `draw:id` alone, and glue is by `draw:id`.
  - It gets **no `svg:d` and no `svg:viewBox` on a `draw:connector`**. An added or rerouted connector is its `svg:x1` to
    `svg:y2`, and a path it held goes, with its `draw:line-skew`, when it is routed again.
  - One note for each such connector names it and its page (`route_dropped_for_version`), also when the file held no path for
    it.
  - The rule covers the connector and `xml:id` only. A `draw:path` keeps its `svg:d` in every version, because the schemas of 1.0
    and 1.1 require it there.
  - Saves of every kind of edit in 1.0 and 1.1 documents are valid against OASIS's RelaxNG schemas of those versions. A part of
    1.2 or later is written as usual.
- A connector that the file holds no path of is routed when the file is opened. A file of ODF 1.0 or 1.1
  says only the ends and the kind of a connector, and so do some later files. A `line` connector stays the straight line between
  its ends, glued or not.
  - A routed connector gets the first route DiaCraft makes for one of its kind between these ends, with the line jumps of the
    page.
    A `standard` one bends at right angles and a `curve` is a curve. A `lines` one is straight.
  - That route goes round the two shapes it is glued to and through any other, as the routes of an import do ([routes past other
    shapes](connectors.md#routes-past-other-shapes)). A route that went round another shape and was saved into a file of ODF 1.0
    or 1.1 comes back without its way round. The save names such a connector (`route_dropped_for_version`).
  - A `standard` connector with a `draw:line-skew` has the route that LibreOffice Draw draws for it: its own one, each leg moved
    by the length the file says. Where that route is not known, such as at a shape whose words stick out, the connector gets
    DiaCraft's.
  - Its words stand in the middle of the box round that route ([the label of a connector](connectors.md#the-label)). Words typed
    later on a connector that had none stand there too. A connector that DiaCraft wrote keeps them halfway along the route.
  - The words keep the turn that they have on a connector with a path. They are level on the page. In a group, and on a connector
    that the file turns, they lie along the line between the two ends. A turn that DiaCraft's data in the file says stays.
  - The route is a line and has no fill (`NoFill` 1), also where the style of the connector has one.
  - A connector with a path in the file keeps the path, and gets no jump over one that is routed.
  - **The open is no edit.** The drawing is not marked as changed, a save with no edit writes the bytes of the file, and an edit
    of another shape leaves the connector's element as it is. The check after a save opens the file in the same way.
  - A drawing saved as a `.diacraft` or a `.vsdx` and then as an `.odg` again has no path on such a connector, and the skew that
    the file said, until something routes the connector or frees an end of it.
  - A connector that loses a shape it is glued to (a cut or a delete that leaves it) is routed again from its free
    end. The next save writes the route it has then as its path.
  - A save that writes the first path of a connector keeps the place of its words beside it, in DiaCraft's data.
  - One open routes at most 10,000 connectors. The others keep a straight line, and so does one that DiaCraft makes no route
    for. A warning says how many (`connectors_not_routed`).
- A connector of a `.vdx`, `.vsx` or `.vtx` page that has a start and an end but no path is routed when the file is opened. Some
  programs write such connectors, with a `Geom` element that has no rows, or none.
  - A connector here is a 1-D shape whose `ObjType`, its own or from its style or master, holds 2 and not 4, with no row that draws in any of its
    `Geometry` sections. A section that says `NoLine` or `NoShow` 1 and has no rows was hidden on purpose, and such a connector stays as it is.
  - It gets the first route DiaCraft makes for one of its `ShapeRouteStyle` (its own, else the page's `RouteStyle`) between its two ends, with the
    line jumps of the page. A connector with a path keeps it, and so does a 1-D shape that is no connector.
  - One that is glued to nothing and is level or upright gets the straight line between its ends. It takes the step of
    [a drawn line between two free places](connectors.md#where-a-line-turns) only when an end of it moves.
  - Its ends stay where the file has them, glued or not, but for an end that the `Connects` list glues to a point and
    that is off it ("Connections" above). Its line, its arrowheads, its layer, its words and every other cell stay.
    Only the rows of the path and the place of the words are taken from the route. The path is a line and has no fill
    (`NoFill` 1), also where the shape says a fill.
  - None stays invisible. One that DiaCraft makes no route for (one on a locked layer, say) gets a straight line from its start to its end.
    So does each one past the first 10,000 and each one past the steps of the open.
  - The path is part of the drawing: it is saved as any other, it moves with its shapes, and Undo does not take it away.
  - The open says nothing about it, for nothing was lost. A connector in a master of a stencil stays as it is.
- The faces of a cube, a can, a sheet with a turned corner, a bevel and the other shapes with more than one
  filled part are painted one over the other, each in its shade, as LibreOffice Draw paints them.
  - The shade goes by the type of the shape. The top of a cube is 20 percent lighter than its front and the side 20 percent
    darker. A shape with no type of its own can say the shade in its path.
  - The shades are worked out from the fill the shape has when it is drawn. Another fill or theme colors the faces too.
    Every color of a gradient is shaded, and of a hatch the lines. A picture and a pattern of a master keep their colors.
  - The shape stays one shape. Its `User` row `DiaCraftFaces` lists, for each `Geometry` section, the part it belongs to and the
    shade in percent, such as `1,0;2,20;3,-20`, or `-` for a section that is not filled. A part that lies on one before it has
    `NoFill` 1. With another number of sections than entries the row is passed over, and the shape is filled as its cells say.
  - The row is not written into the markup of an `.odg`: the path and the type of the file say the same, and stay as they are
    until the outline is edited. Then the row goes along in DiaCraft's data. A `.vsdx` holds the row and the cells, and another
    program shows the whole shape in the plain fill.
  - In a shape that is turned in space, and in one with the hand-drawn look, every face has the plain fill.
- A shape that LibreOffice took over from another program's drawing has its outline twice in the file.
  DiaCraft reads the second path, `enhanced-path` in the namespace `http://openoffice.org/2010/draw`, which is whole, and the
  first one where the second does not read.
  - A view box of no size on such a shape counts in hundredths of a millimeter of the frame. A resize gives it the size that the
    shape had, so that the outline follows the frame. This holds for a shape by itself and for one in a group that is resized.
    - A file can state the size of the path's own box beside such a view box (`drawooo:sub-view-size`). That number is then the
      side of the box for the paths. The text area and the connection points stay in hundredths of a millimeter of the frame. A
      resize leaves the paths as they are, for they follow the frame.
    - Everything the outline says is stretched as one: its paths, the text area, the connection points and the handles. Round
      corners are stretched too, but for a shape that stretches at a point.
    - The equations of such a shape name the size of the frame, `logwidth` and `logheight`. Along a side that the view box has no
      size for, they read as the side of the box. The save that gives the box its size writes `width` and `height` for them, so
      that the file opened again draws what the window drew.
    - A side with a size of its own keeps it, and `logwidth` or `logheight` along it still follows the frame.
    - In a drawing with a scale, the frame is the one on paper: such a box and the size that an equation names count there. A save
      that puts the drawing on paper of another scale gives the box the numbers it had.
    - Any other edit leaves the view box and the equations as the file has them.
  - Some files name such a shape by its type alone, with no path. DiaCraft draws the type at the size the shape has when the file
    is opened. A resize stretches that outline, and the save writes it as the path.
  - An edit of the outline writes the first path and takes the second one out.
  - A custom shape of the type `ellipse` that has no path at all is the ellipse that fills its frame.
- A `draw:path`, `draw:polyline` or `draw:polygon` stands where the box of what it draws is at the corner of the shape. The size
  of its view box gives the scale. The origin of the view box is not used. The box of a curve is that of the curve, not of its
  control points. A save writes the path of a drawn line in its own box. An edit that leaves a margin in the frame of a file's
  polygon or path is carried in DiaCraft's data, for the file cannot say it.
- A sheared path, polygon or polyline (`skewX`, `skewY` or a `matrix` in `draw:transform`) opens with its points
  where LibreOffice Draw draws them, and its words upright in the middle of the box it takes. A save keeps the transform while the
  frame is as it was, and writes a moved point of the outline at its place before the shear. Once the shape is resized,
  turned or flipped, a save writes the outline as it is seen. Other shapes open without their shear, and the open says so.
- A hatch of the file opens as the DiaCraft fill pattern nearest to it: by its kind, then its direction
  (0, 45, 90 or 135 degrees), then the distance of its lines. `FillForegnd` is the color of the lines and `FillBkgnd` the
  ground, clear where the file draws none. The file keeps its hatch while the pattern and the color of its lines are as they
  were. A change of either fills the shape in the color of the lines, or with nothing, and DiaCraft's data holds the pattern.
  A changed ground color is in DiaCraft's data alone. A table cell with a hatch is drawn in its fill color.
- A style can say a part of a hatch, such as its name, whether it has a ground, or the color of that
  ground. The styles above it say the rest. Each part is that of the nearest style that says it, in a save and in a copy too.
- An arc of the file (`draw:kind="arc"`) runs from `draw:end-angle` to `draw:start-angle`, as LibreOffice Draw
  draws it, so `draw:marker-start` stands at the end angle.
- Some pages of a VSDX drawing have no form in an `.odg`. The drawing is saved, every save tells what the
  file says in their place, and the drawing in the window stays as it is.
  - A page with no width or no height is written at the size its root style gives it. Where that gives none, it is written on
    US Letter paper, and the save tells it.
  - A page whose background page is missing, or is not a background page, is written with none. Nothing was drawn behind it.
  - A drawing of background pages alone gets one page more, which shows the background page. A drawing that was opened from an
    OpenDocument file with no page gets none: it is saved as it was read, and the save tells nothing of it.
  - A page size, margin or orientation that is a formula is written as its value, and DiaCraft reads the formula back.
  - A background page named exactly `Page 1` has no display name in the file, because LibreOffice shows one of that name in
    another size. DiaCraft reads the name back.
- The markup of a drawing with a scale is on paper, as in the files of other programs. At 1 to 50 a wall
  5 m long is 10 cm in the file, on a page of the paper's size, and `settings.xml` says the scale.
  - DiaCraft multiplies by the scale when it opens the file, so the drawing has its own lengths in the window. A file of
    another program with a scale opens the same way.
  - Letters, line widths, margins and the space round a text are lengths on paper in the drawing and in the file.
  - A shape that another program moved is read at the place that program gave it. A place with a formula that it only
    rounded to its grid stays the drawing's own number.
  - A file has one scale. A drawing whose pages have more than one scale is written in its own lengths, and other programs show
    it in real size. So is a drawing that gets a scale in a package with no `settings.xml`.
- A page written as an empty element (`<draw:page .../>`) is opened and closed round what is put in it.
  - A part that lacks `office:font-face-decls`, `office:styles` or `office:automatic-styles` gets the element when the save puts
    something in it, and only then. It stands where the schema puts it: `office:font-face-decls`, `office:styles`,
    `office:automatic-styles` and `office:master-styles`, in this order.
  - Where the place is not certain, because the element it would go before declares a namespace of its own, the save is refused
    in words.
  - A manifest with the OpenOffice.org document type declaration is scanned as the reader scans it, so a save that adds a
    manifest row is not refused for it.
- A shape inside a hyperlink (`draw:a`) of an `.odg` is a shape of the page, or of the group, that the hyperlink
  stands in. It is listed, drawn, edited, glued to and exported as any other.
  - The hyperlink is kept round the shape as the file has it, with what else stands in it. It is no row of the shape's
    Hyperlinks section, so DiaCraft neither shows nor follows it.
  - It goes with the shape: into and out of a group, to another place in the order, and to the file after a move, a resize or
    a retext. A deleted shape takes it along, and a group that is deleted or taken apart takes the hyperlink round itself.
  - A copy of the shape stands in a copy of the hyperlink, without the hyperlink's `xml:id`, which only one element may have.
  - A hyperlink round several shapes stays one element until an edit deletes, moves in the order or regroups one of them, or
    puts a shape between them. It is then divided, and each part has the same address.
  - Save As, and a drawing that came through `.diacraft` or a `.vsdx` of DiaCraft's own, write one hyperlink for each shape.
- The answer of `file.save` and `file.save_as` for an `.odg` has `notes`. It is empty when the drawing holds
  nothing a LibreOffice save would drop. Else it holds one `{class: "libreoffice_would_drop", words, cross_shape_formulas,
  shape_data}`.
  - It is judged by shape on the copy the writer gets. A trigger is a cell whose formula names another shape (by `Sheet.<ID>`
    or by name), a `Property` row, or a `User` row other than the engine's markers `DiaCraftRoute` and `DiaCraftAddedPoints`.
  - A connector's glue is not counted, and an instance of a master is no trigger. The members' formulas that read their group
    are counted. So is a member whose master has such a formula for its place or its size.
  - It is no warning, and comes with every save, unedited ones too. The window shows its words once a session, in a banner a
    person dismisses. The count is held to the flattening's step bound.

### What a save writes for an added shape

- The writer writes an added shape as a native element, and the engine's shapes are not that. A dropped
  shape holds only its pin, a stencil shape links to its style sheet, formatted text holds `Character` and `Paragraph` rows,
  and `connector.add` writes no route cell the writer reads.
  - So the save hands the writer **a copy** of the drawing in which each added shape is flattened. The engine's model is not
    changed.
  - A shape an earlier save flattened is given again when nothing it was made from changed: the shape, the document's styles,
    themes, colours and sheet, its master, its glue and how a connector is drawn. Else it is flattened again.
  - A flattened shape **keeps its links to its master** (`Master`, `MasterShape`), which go into DiaCraft's document file, and
    has the three links of the root style. One that has a master has no style link: read as its own, it would go before the master.
  - A shape of a stencil that has a style of its own holds in the copy what the style says over its master, and its link goes. One on
    the `Theme` style keeps the link, and so does a shape of the file on any style but the root's.
  - A shape of the file whose line, fill and text have different styles keeps the one that most of them have, for the file says one.
    What the others say is held in cells of the shape.
  - Its frame, fill, line, vertical alignment and margin cells are constants of the values the shape resolves to. A themed
    colour is worked out, and a palette index becomes its RGB.
  - A cell of these that the shape holds with neither a value nor a formula (`<Cell N="PinX"/>`) hides the master's. The file
    says the number the shape is drawn by: 0 for a place, a size or a turn.
  - A 1-D shape takes the vertical alignment and the margins only where itself or a style sheet other than the root states
    them. A 2-D shape with a `Geometry` section keeps each end that is not none, with its size, in DiaCraft's data, and takes
    those such a style sheet gives as constants. One with no outline draws no end, and the check after the save names them.
  - **A line end of none that the shape holds over another is kept as none.** The other is the end its master, its style sheet
    or its theme gives. A shape with an open outline also keeps the size it holds for an end of none.
  - **A `Geometry` section that is the master's is said to be so, and is not written out.** It is the master's when the shape
    holds none of that number, or holds the master's rows with each cell inherited or equal to the master's constant. The file
    then has a few words for the outlines of a shape (`as-master`, [the file format](../diacraft-format.md) 7.3), with the
    values that are not the master's. An edit of the master reaches the shape after the file is opened, as it did before.
  - The outline is in the markup for other programs as always. A shape that a person edited by hand carries that section
    whole, and its other sections stay the master's. So does each shape of a flat file, which holds no masters, and each line
    and connector.
  - **A save into the file says these words again of each shape that it changes.** They follow the shape's size, the values its
    outlines come to, and its master. A move or another look leaves them as they are.
    - An edit of the master's outline writes them again for every shape of the master, though nothing of those shapes changed.
    - An outline that a person edits is written out whole, and goes back into the words once an undo makes it the master's again.
    - A shape that loses its master, as a member of a group that is taken apart, has its outlines written out.
    - An outline that the file has written out, and that the shape holds as the file does, stays written out.
  - Its other `Geometry` sections and its `Connection` section are merged with the master's. A 1-D shape's connection points
    ride in DiaCraft's data, so a shape glued to a point of a line is glued again after a reopen.
  - A row or a section of the master's that the shape deletes is named as deleted in DiaCraft's data, so it does not come
    back from the master when the file is opened.
  - A line of a VSDX drawing, glued or not, keeps the formulas of its frame, such as `GUARD(EndX-BeginX)` for its `Width`.
    So its frame follows its ends after the file is opened again.
  - A turn or flip of 0 that a top-level 2-D shape holds by its own formula keeps the formula, such as `ANGLETOPAR(0 deg,
    ...)`. A constant 0 writes nothing.
  - A connector (glued, marked `DiaCraftRoute`, or with a route cell) gets the `ShapeRouteStyle` and `ConLineRouteExt` that
    its cells and its master's give, 0 where they give none. So a connector that follows its page still does after a reopen.
    Its `draw:type` is that of the route it is drawn in.
  - A straight line that you glue to a shape, such as a `draw:line` of another program, also after a `.vsdx` or `.diacraft`
    file, is a connector of the type `line`: it stays straight here and in other programs. A line with a route set on it, or
    one whose `ObjType` says it is a connector, is written as that route.
  - The copy holds no id of the file's (`xml:id`, `draw:id`).
  - A group is copied with its frame as constants, its other cells and sections as they are, and each member flattened in
    place.
  - Every master of the model is the copy's, so the writer writes them all into the document file. `DrawingSizeType` is left
    out of a page of a flat drawing; a package keeps it in the document file.
  - A colour a person chose (`RGB(r,g,b)`) is a constant, because the writer refuses a formula in a style cell. An added shape
    keeps its formulas beside the values.
  - **What the `Theme` style gives a shape is written as values for other programs, and is not the shape's own.** This covers
    its fill, line, line ends, transparency, gradient and shadow, its vertical alignment, and the font, size, color and
    alignment of its text. DiaCraft's data in the file says that the shape does not hold these cells, so the shape opened
    again follows its theme. A cell that another program changes becomes the shape's own.
  - **A fill, a line, a shadow or letters that a shape has of its own stay its own under a theme**, also where the common
    style of the file gives the same value. DiaCraft's data holds the value, for a reader takes it from the common style.
  - **A page with no theme states these values too**, for the `Theme` style is empty in the file and another program has
    defaults of its own. So a drawing whose theme is taken away shows in LibreOffice Draw the fill, the line and the words that
    DiaCraft draws. Words that name no face are said in DiaCraft's default face, Calibri. A shape of a master stands on the
    `Theme` style there too, so a theme chosen later reaches it. A drawing with no `Theme` style, one that never had a theme,
    states none of this.
  - **A value that a person takes off a shape of the file is written as the shape then shows it**, on a page with no theme too. So
    another program shows the white fill and the black line that DiaCraft shows.
    - Such a value goes with Use Default for a fill or a line, or with a cell that is emptied in the
      ShapeSheet. That can be a cell of the fill, the line, a line end, the margins or the vertical alignment.
    - DiaCraft's data says that the shape holds no value of its own there, so it follows a theme applied later.
    - A member of a group is written so too. A shape that nobody edited keeps its bytes.
  - **A change of the theme writes these values again**, for each shape of the file that follows the style, in a group or
    not. An edit of such a shape, or of its group, writes them again for that shape, so bold words keep the font, the size and
    the color of the theme. A part of a text that is formatted alone has its values too, and so has a shape added to an opened
    `.odg`, with its words.
  - **A save that these values make impossible is made without them.** The save says so in `warnings`. Other programs may then
    show older colors, lines and fonts, or none. DiaCraft shows the drawing as it is, and a drawing that is refused without the
    values too is refused as before.
  - **A file that another program saved keeps the look.** LibreOffice drops the cells of the `Theme` style, and a flat `.fodg` has
    no place for them. The shapes then show the values of the file, and follow a theme again once one is applied. The text keeps the
    font and the color of the file.
  - **DiaCraft loses nothing of an added shape without a word.** The copy carries everything the shape holds itself, in
    DiaCraft's data, so the file read again draws the same. What the master holds is kept by the link. The corners a master
    rounds are also in the copy, as inherited cells, so that another program, which knows no master, draws them round.
  - That covers rounding, a shadow (one from a style sheet as constants), a moved text block, shape data and `User` rows. It
    covers the layer, the text's background and direction, `Character`, `Paragraph` and `Tabs` rows, run markers, fields, and
    any other cell or section.
  - A shape, and a member of a group, that takes its shadow from its master holds none of it when the file is opened again. The
    markup says the shadow for other programs, and the shape goes on following its master.
  - What a style sheet other than the root style gives a shape is the shape's own in the file, under its own cells and its
    master's. This covers the cells of the fill, the line and the text block, such as the second color of a pattern, the
    stops of a gradient that is on, and the rows that format the text. A shape with no text has them too, for words typed
    later. A color or a font of the theme is written as its value, for a part of a text that is formatted alone as well. A
    stop of a gradient that the theme gives no color is no stop, so the gradient that the shape shows is the one that is saved.
  - **When the theme's look cannot be written**, the save is made once more without it, with all its checks, and a warning
    says so. Other programs then show older colors, lines and fonts for those shapes, or none.
  - **A save says when other programs show words without a format that no `.odg` can say**, such as the transparency of a
    color. The warning gives how many shapes it is and the first. DiaCraft keeps the format in its data, and shows it again.
  - A group has the same in DiaCraft's data, for its frame and its words, because the format gives a group no look.
  - A shape or a group that shows none of its master's words shows none when the file is opened again. A group that shows them
    has no text of its own when the file is opened again, so a later edit of the master reaches it.
  - Three losses are left, and are classified and said. They are a cell of the text formatting, or one of the fill or the
    line, that a style sheet gives and that comes to no value, and the link to the Theme style when the three links differ.
  - The note gives how many shapes lost it and the first. It is said again only for a shape that loses something more.
  - `ResizeMode` is carried when it is not 0, and a 0 is carried when the shape would have another value without it.
  - The label cells of a line or a connector are carried, with a text and without one. So a reopened line keeps its label
    size at its own scale, and a label typed after the open stands where it would have stood before the save.
  - **A shape read from an `.odg` is written back as it was read** when the drawing goes through `.diacraft` and is saved as an
    `.odg`. A `draw:rect` stays a `draw:rect`, on its style name, its lengths in the file's units. A moved one gets a fresh
    `svg:x` and `svg:y`. The layer and text style name are written only where the file had them.
  - Dashes, gradients, hatches, turns and flips are written, as is a turned or flipped group. What stays a refusal says its way
    out ("What is refused", below).
  - The work is counted and held to 14,300,000 steps, about 140,000 added rectangles in one save. A group with no name of
    its own makes the save look through every shape of its page, which more than doubles the steps of a BPMN task. Each copy
    is charged to the save's memory before it is made.
- A shape copied from a shape of the file can hold attributes and elements the model has no field for. The save
  is not refused, because copying a shape is common.
  - A copy of a custom shape is written with the geometry of its program (its type, its handles and its formulas) and with
    the attributes and elements of the file's own that the shape has. Once its outline is changed, its geometry is
    DiaCraft's.
  - One warning says how many attributes and elements the copy held that the file does not.
    The attributes and the geometry element the writer writes itself are not counted.
  - Cells, sections and text the writer does not write are told.
  - A copy keeps a fill that the shape has from the file, a hatch or a gradient of another program, while the cells that it
    gave are as they were. It keeps a dash that the shape's style, or a style above it, names in the same way. So another
    program draws both alike. A dashed line whose styles name no dash has the dash that its cells say.
  - **What such a shape names, the file holds.** A save takes out the automatic styles that nothing names. So a shape that
    Undo brings back after a save can name one that is gone, or a name that another style has by then. The save looks for
    each. A style that says what the opened file said of it keeps its name. Any other is written again as it was, under its
    own name where that is free and else under another. This holds for the styles of a table and its cells, of a link, a
    field and a ruby text, and of the words of a callout. The paragraph style that another shape names for its text says the
    side and the indents of its first paragraph. Only a dimension line shows its words by it.
  - **A name that the opened file itself has no style of** stays as it is, and the save makes no style under it.
- The text of an added shape is written with its look in a save into an opened `.odg`, and in a Save As of
  it to another `.odg`, as in one written anew: its runs, paragraphs, lists and fields. So other programs show
  a bold red heading bold and red. This holds for a drawn or pasted shape, a text box, a picture, the label of a line or a
  connector, and the words of a group.
  - An automatic style of the file that says exactly the same is named. Else the save makes one, which every text of that look
    shares. So the paragraphs and runs of a copied text name none of the styles of the text it was copied from but common ones.
    A link, a field, a ruby text and a list in it keep theirs. They lose them in a paste into another drawing, where
    the same name may say something else.
  - **A list of the opened file is written again as the file had it**.
  - A value that a formula gives is in the markup, and DiaCraft's data keeps the formula. What the markup cannot say, such as a
    transparency out of range, rides in that data too. So DiaCraft reads every cell back.
  - **The tab stops are written**, in the style of each paragraph: the stops of the `Tabs` row that the paragraph uses, each
    place counted from the paragraph's left indent, as OpenDocument counts it. A decimal stop is a `char` stop at a full stop.
    A `DefaultTabStop` of the shape's own is written there too, as `style:tab-stop-distance`, where it is not 0.5 in or the
    paragraph holds a tab. The rows ride in DiaCraft's data as well, which DiaCraft reads them from. Stops of a file's own style
    that say more than the rows, such as a leader, are written as the file had them.
  - **Read back**, a stop of a file stands as far past the paragraph's left indent as its place says, as OpenDocument counts it,
    unless the default paragraph style says to count from the margin (`text:relative-tab-stop-position="false"`).
  - No look refuses the save. A length past what a file holds, a font that has no name and a color that is none are left out of
    the markup.
  - A look that another program gives the words afterwards is read, as DiaCraft's data is stamped by the look written. The save
    reads the file it made once for the stamp, and writes it again. A text with no look of its own costs neither.
  - A shape copied in the file, or pasted from another `.odg`, keeps the links, bookmarks and reference marks of each paragraph
    whose characters are the ones it was read with. The copy of a link has no `xml:id`. A link whose namespace prefix the file
    does not bind declares it. A picture among the characters is not copied.
- Some objects are written again as their own elements: a callout, a dimension line, a 3-D scene and a
  text box beside an image map or contour (`draw:caption`, `draw:measure`, `dr3d:scene`, `draw:frame`).
  - This holds for a drawing that is not the opened `.odg`: Save As, or a drawing that came through `.diacraft`. It holds
    for an added shape in a save into the file too: a duplicate, a paste, an undo after a save took it out.
  - They are written from the element the shape holds and the flips it was read with. A callout's point is mirrored across its
    frame, and a dimension line's points swap.
  - A scene's `dr3d:transform` takes the mirror. For a turn it takes a stretch and the turn about the line of sight that fit
    the scene into its box as LibreOffice does: `rotatez (<degrees>)` for LibreOffice's camera, else a `matrix`.
  - Where the turn cannot be worked out, the upright box of the turned frame is used, with the note `scene_turn_approximate`.
    The turn, width, height and flips ride in DiaCraft's data.
  - **A turned callout is written upright about the middle of its frame**, its turn in DiaCraft's data, in a copy and a save
    into the file alike. The data of a callout or a scene in a group holds the turn and the flips the page shows. The style
    keeps what no cell reads: `draw:caption-type`, `draw:measure-align` and a solid's `dr3d:edge-rounding`.
  - **A form control is written as a custom shape that stands for it.** So is an object whose element cannot say what the
    drawing holds: a text added to a callout, dimension line or scene, an outline drawn on it, a callout without its points,
    or a dimension line that is not one-dimensional.
  - The stand-in holds only what ODF allows a custom shape. What the object held beside (a callout's point, a scene's camera,
    lights and solids, a control's name) goes in DiaCraft's data. Its words go before its geometry, where another program
    draws them.
  - The save says so in the note `object_stand_in`, naming the page and the shape. LibreOffice draws a plain shape in its
    place.
  - An object DiaCraft cannot draw and has no picture of is drawn as its frame's outline, a pale fill, a cross and its name
    (`User.ODFObject.Value`). That covers a table that is not drawn from its cells, an embedded object, a 3-D scene, a
    dimension line, a callout, a form control and fontwork.
  - The label is left off when the frame is too small to read it in. The status bar says "N objects DiaCraft cannot draw,
    shown as labelled boxes". The labels have their own layout budget (`Limits::max_label_chars`, `Limits::label_time`).
  - **A custom shape with an extrusion is no such object.** It reads, edits and draws flat as an ordinary custom shape, with
    its outline, glue points and text, and keeps the extrusion's attributes for the save.
  - **A copy of an embedded object or a table is saved whole.** That covers a duplicate, a copied page, a copied group and an
    undo after a save.
    - The copy is a frame with the object's own element. Its files stand in a folder of its own under the next number above
      every `Object N` of the file, its picture under the same number, each with its row in the manifest. No two frames share
      an object, in a save into the file and in an `.odg` written whole. A flat `.fodg` holds the object in the frame.
    - The picture that stands for the object is written with the bytes it has, also one in LibreOffice's own metafile, which
      DiaCraft draws. A copied table has none of the ids of the first one.
    - An object with no picture is a frame with its object too, and no plain shape. One whose file names a picture and does not
      have it is copied as well, and its frame names the picture as before.
    - An object that came from a VSDX file and is copied after the drawing was saved as an `.odg` has its object in the next
      save, which writes the file whole.
  - **An embedded object or a table that an undo brought back is no copy.** The save writes it again with its files, under
    their old names while the file has no others there.
  - **Three things are refused in words**, with nothing written, as a copy and after an undo. They are a form control or
    another object that DiaCraft shows as a labelled box, a text box that holds an object's frame in its text, and an object
    that lacks one of its own files. The words name which it is, and the way out is to delete it.
- An added custom shape's outline is written as the path it draws, in sets.
  - The sections that fill go in one set, with `S` when none of them strokes. The sections that only stroke (`NoFill`) go in
    a set with `F`. Hidden sections (`NoShow`, or `NoFill` and `NoLine`) go in a set with `F` and `S`.
  - Each run of a section is a subpath (a `MoveTo` starts one), closed with `Z` where it ends at its start.
  - A fill-only section beside one that fills and strokes, or a filled section of several runs not all closed, cannot be split
    without changing the fill. Then one set holds every filled section as one ring with `S`, and the next set holds the runs
    of every stroked section with `F`.
  - **Arcs are exact at the size written.** An `ArcTo` is `A` or `W` on the circle's box, and a bow of 0 is a line.
  - An `EllipticalArcTo` with `C` 0 and `D` above 0 is `A` or `W` on the ellipse through its three points; three points on a
    line are their chord. An `Ellipse` row with axes along the frame is `U` from 0 to 360 degrees. With turned axes it is four
    cubic curves, a quarter turn each.
  - **A line with no end** (`InfiniteLine`) is the part of its line on the page, in a set with `F`. A row after it that draws
    from the pen, before the next move, draws nothing, as on the canvas.
  - **A coordinate that is a share of the frame** (`Width*k`, the bare name, the constant 0) is that share. One whose formula
    names another cell or calls a function, such as `MIN(Width,Height)*0.12`, is the share its value is at the size written.
    So is a plain number of inches, and a length beside the size (`Width*0.5+0.25`).
  - A row that no path says, such as a `NURBSTo` whose values are missing, is refused. The shape then keeps the stand-in
    rectangle, with a warning that says so. A later change of its rows, such as a line weight that a point stands by, is saved in
    DiaCraft's data, and the rectangle stays. The rectangle is filled only where the outline is filled, and stroked only where it
    is stroked, so an open line with no fill hides nothing in another program.
  - Rows of shares (`RelMoveTo`, `RelLineTo`, `RelCubBezTo`, `RelQuadBezTo`, `RelEllipticalArcTo`) are written by their values.
    The reader makes such rows for polygons, polylines, regular polygons, rectangles and straight paths. So a flipped triangle
    of a file draws as the mirrored triangle in a program that reads only the outline.
  - The corners of an outline under a `Rounding` above 0 are round in the path where the page shows them round (
    of [Format](format.md)): an arc where both sides are straight and run along the frame's axes, else cubic curves. An arc
    of the outline between two corners is a shorter part of its own ellipse. The model's rows go in DiaCraft's data.
  - The reader makes a section of each subpath. A shape whose sections follow the sets, one run each with plain flags and
    rows, carries nothing more. Any other carries its rows in DiaCraft's data.
  - An outline of more than 8,184 subpaths or 100,000 rows is refused and keeps the stand-in, because the reader stops at 8,188
    sections. No master of Basic Flowchart or the Gane-Sarson stencil is written as the stand-in.
  - An outline edited in a shape of the file is written in the plain form while its rows are that, else as an added shape's
    outline. Rows the reader would give back as others are carried, stamped with the path written, so a path another program
    changes wins over them.
  - **A line of the file that becomes a figure is saved as one.** A `draw:line` says its two ends and nothing else. When a
    point is added to it, or it is drawn on, closed or bent, the save puts another element in its place: a
    `draw:custom-shape`, or a `draw:path` for a bent line that keeps its two ends. The figure keeps the line's name, layer,
    style, words, title, description, place in the order and connectors. A figure that an undo makes a line again is a
    `draw:line` again.
  - The same holds for a polyline or a path of two points, which is a line too. A polygon, and a polyline or a path of more
    points, keeps its element.
  - The points of a polygon or a polyline, and the path of a `draw:path`, say no fill flag and no formula of a row. An edit
    that sets one writes the points or the path, and DiaCraft's data carries the rows in the same way.
  - No path says `NoSnap`, `NoQuickDrag` or a formula of a flag. DiaCraft's data carries each beside the path, for every kind
    of element, in an `.odg` and in a flat file.
  - A cell that names the first point of its section (`Geometry1.X1`, `Geometry1.Y1`) is that point's own place. So an outline
    that the drawing tools close is written closed, whatever its saved values round to.
  - **A shape that shows no row** (it never had a `Geometry` section, or its sections or all their rows are deleted) is written
    as its frame, with its words, neither filled nor stroked. The save says nothing of it, and the shape has no row when the
    file is read again.
  - **A polygon, polyline or path of the file with no point left** keeps its element, its size, its place and its view box.
    All its points stand on one corner of the view box, so that another program has no outline to draw. DiaCraft's data says
    that it has no row, so DiaCraft reads it with none.
  - **A row or a section that a master's instance deleted stays deleted**, in `Geometry` and in `Connection`. The path draws what
    the shape shows, and DiaCraft's data keeps the mark.
- A `draw:circle` whose outline is stretched out of round is saved as a `draw:ellipse`, because a reader
  draws a circle with its smaller side. The element keeps its attributes and children, so an arc stays an arc. A circle of a
  file whose box was not square already is drawn round in it, and stays a circle. A circle given by its centre and one radius
  (`svg:r`) is refused when its sides would differ.
- A drawn curve that is put in a group, or taken out of one, keeps its two ends: DiaCraft's data says where they are on the
  page, in a group too.

### Lines, fills and styles in an `.odg`

- `BeginArrow`, `EndArrow`, `BeginArrowSize` and `EndArrowSize` are written as `draw:marker-start` and
  `-end`, with `-width` and `-center`. This happens on an added connector, and on an edit of an arrow cell or of the weight of
  a shape of the file, by the restyle rules: a shared style is cloned, and an orphan taken out.
  - **Every number from 1 to 45 is written, in every size class from 0 to 6.** The marker is DiaCraft's own `draw:marker` in
    `office:styles` of `styles.xml`.
  - A mark with no band (2, 4, 5, 6, 8, 10, 11, 13, 39, 42) is named `DiaCraft_20_end_20_<n>`. A mark with a band is
    `DiaCraft_20_end_20_<n>_20_t<k>`, with the band class k = round(100 w / `S`), 1 to 99. The display name (`DiaCraft end 16
    t23`) is always written, because LibreOffice builds a marker's name from it.
  - A marker the file holds under such a name is used as it is: it is DiaCraft's by its name alone. Only the markers the file
    lacks are written. An earlier DiaCraft drew 5, 6, 7, 18 and 35 to 37 with another spread, and the marker's view box says
    which. A line that names such a marker gets the width of that spread, so the older art keeps its size and the size class
    reads back. A file that an earlier DiaCraft wrote therefore opens with the same numbers and sizes. A line of such a
    number that is added to the file names that marker too, so another program draws it with the older art.
    The same holds for the markers of 5, 6, 7, 8, 17, 18 and 19 whose sides and back an earlier DiaCraft wrote straight.
  - A marker of DiaCraft's name that the save left no style naming is taken out, if no common style or style of `styles.xml`
    names it. A marker of another producer, or one no style named before, is left alone.
  - The width is the spread times `S` of the size class at the line's weight, in points to four places (`6.54pt` for number 13,
    class 2, 0.75 pt). Discs, squares and the slanted stroke through the vertex (9, 10, 11, 20, 21) are centred
    (`-center="true"`). A missing size cell is class 2, and a missing weight is 0.75 pt.
  - A number of 0 writes the empty marker name and takes out the width and the centre. A weight change writes again the name
    and width of DiaCraft's markers that the shape's own style names. A marker of another make keeps its width.
  - **Each marker is one path** of the mark's pieces, in whole thousandths of `S`, with holes against their outer contour, so
    even-odd and nonzero fills agree. 38 numbers have shapes of DiaCraft's own. 5, 6, 7, 8, 17, 18 and 19 have arcs of circles,
    each written as one cubic curve, the inner edge of a band included.
  - A test builds all 3,475 markers and checks each against its pieces; the largest needs 2,736 steps. The 1,024-byte bound on
    a path is on the markers the writer draws (the longest is 499 bytes), not on a marker the file holds.
  - **The custom end (254)** is written as number 4's marker at the cell's size class. Its cell, formula and value, is carried
    in DiaCraft's data, so the model reads back as it was. An added picture has no such data, so a picture with a custom end
    is refused in words.
  - DiaCraft's own filled diamonds have markers of their own: `DiaCraft_20_end_20_254`, and `DiaCraft_20_end_20_254_20_short`
    for the short one. Each is read as number 4 at the class its width gives, its cell carried the same way.
  - A number past 45 or a size class outside 0 to 6 has no art. The save writes no marker, and DiaCraft's data carries the
    cells.
  - A line whose weight is above a million points has no marker either. In an added line the end is carried. In a weight edit
    of a line that names our marker, or an end set on a line of the file, it is refused in words. A size cell that is no class
    is refused in a weight edit.
  - **A line end another program changed is told.** The 254 cell is carried with a fingerprint of the marker. When another
    program sets another marker, the reader gives the stand-in 4 and no 254. A rewrite of the marker's width alone is no edit
    and keeps the 254.
  - **The inside of a hollow mark**. ODF's marker is a path in the line's colour, with no fill of its own. So the
    fill DiaCraft paints inside a hollow mark rides in the shape's own style.
  - The fill of a 1-D shape is written (`draw:fill`, `draw:fill-color`, `draw:opacity`, and the gradient, hatch and stipple
    forms of [the markup of an `.odg`](format.md)), and DiaCraft reads it back.
  - **A connector read from an `.odg` takes no fill**, whatever its style says: its own, its parent's or the default
    style's. Its `Geometry` section has `NoFill` 1, so nothing is painted between its bends or under its curve. The fill cells
    are read as any shape's: the inside of a hollow mark takes them, and a save writes them back. `NoFill` set to 0 in the
    ShapeSheet is DiaCraft's own, and rides in its data with the rows of the route.
  - **A route that a read of its path does not give back rides whole in DiaCraft's data**, with its `NoFill`. A read gives
    the path's points on the file's grid of 0.01 mm, with no formula. So a route with a formula, a curve, a frame of the
    connector's own or a point off the grid comes back as DiaCraft saved it. A straight route along the ends, every point on
    the grid, is read from the path alone.
  - LibreOffice 26.8.2.2 draws the inside of every marker empty, and no fill on a connector. Nothing is dropped from the file,
    and `checked` says no more than it did.
- **A copy of a shape of the file says its whole look itself.** The file gives the copy a style with no common style above it. So
  that style says what the file's styles say for the shape that was copied: the width and the place of another program's
  arrowhead, the name of a dash, and the gradient, the hatch or the picture of the fill.
  - The copy looks the same after the file is opened again, and another program finds the whole look in its style. A duplicate, a
    paste after a cut and a shape in a drawing saved under another name do the same.
  - A color, a fill or a line end that was set on the shape, or in a style nearer to it, wins as before.
  - DiaCraft reads the size of another program's arrowhead from its width and the line's weight. Where another weight or a
    Quick Style would give another size, DiaCraft's data carries the size that the drawing shows.
- **A line pattern of 2 to 23 is a dash of DiaCraft's own**: `draw:stroke="dash"` and a `draw:stroke-dash`
  named `DiaCraft_20_dash_20_<n>` in `office:styles`, with `_20_flat` after the number for the form a flat cap draws. Its
  lengths are in percent of the line's weight.
  - This holds for a drawing made by `file.new`, an added shape, a pattern or cap set on a shape of a file, and a style sheet
    written whole. A pattern past 23, a custom one and a fraction have no dash and ride in DiaCraft's data.
  - **A line the file says is dashed keeps the file's dash through every save that does not set the pattern.** A style that
    says `dash` and names none takes its parent's dash, or none, and the program that reads the file draws its own.
  - The model writer writes the stroke as it read it, and names no dash of DiaCraft's beside it. A dash of another make that
    the line's own style names is written as held.
  - A dash of DiaCraft's that the file names is written as held when the cells cannot say the same name again: a style with no
    stroke, or a flat form under another style's cap. Else it is written from the cells.
  - **A pattern the person sets after the read** is written as above, over the inherited or named dash. An edit of anything
    else leaves the dash as the file has it.
  - A dot, a mark of no length under a round or square cap, is written `1%`. A file that holds `0%`, or no length, under one
    of DiaCraft's dash names reads as a dot too.
  - A line or shape that you add, and one whose pattern is set to 2 to 23, says its cap where no style of the file gives one.
- **A line end of another program is drawn as one of DiaCraft's.** The number follows the marker's
  outline: its form, its length, whether its back is hollowed and whether it is filled. The marker's name is not read. The
  size class follows the marker's width; no width, or a percentage, counts as 0.2 cm.
  - A width of 0, and a name that no marker of the file has, draw no end.
  - A solid disc or diamond that is centred on the line's end is number 10. One that is not centred lies on the line, and is
    number 42.
  - The marker, its width and its centre stay in the file as they were until the end or its size is set.
  - A size class grows with the line's weight and a marker does not. On a line heavier than about half the mark's width the
    smallest class is still too big.
- **A dash of another program is drawn as the nearest of the 22 patterns**, by its marks and gap at the
  line's weight, lengths in centimetres too. A dash that is one of the patterns exactly is that pattern.
  - A line that says `dash` and names none, or one the file has not, is drawn with marks and gaps of 0.027 cm.
  - A line, a dimension line and a dashed shape whose styles name no cap have flat ends. Other shapes keep round corners.
    **What DiaCraft drew itself keeps its round ends**: up to 0.3.0 it named no cap for them. The name of the dash tells it,
    and for a solid line DiaCraft's data on the shape. So it holds after another program or a later DiaCraft saved the file.
    A dashed shape that is made solid keeps the flat cap, and Save writes it.
    Flat ends stay flat under a theme too: Save writes the flat cap where the common style of the file names another one.
  - The dash stays in the file as it was until the pattern is set. After a change of the weight or the cap the pattern stays. A
    copy of the line, and another shape put in its place, have the pattern too, whatever their weight and cap.
- A colour set, or a gradient turned off, on a shape whose edit says nothing of `FillPattern` writes
  `draw:fill="solid"` when the model's fill pattern is 1.
  - The pattern is the shape's own, else its master's, else the first its style sheets give, ending at the root.
    `FillGradientEnabled` is found the same way; when it is on, no fill mode is stated, because the colour is not the fill. The
    numbers that a line end is written from, when a cell of the line is set beside them, are found so along the line's styles,
    but for the weight, which is not the master's.
  - So a solid colour set on a gradient, hatch or bitmap fill leaves no gradient, hatch or image name.
  - A pattern of 0 is never stated by an edit that does not change it. The colour is written alone, and the file's fill stays.
    Where the shape's own style states the same, nothing changes.
  - A pattern of 1 that is set while the gradient is on states no fill mode either: the gradient stays, and DiaCraft's data
    carries the cell.
- Style sheets in a saved `.odg`.
  - A style sheet the model adds is an empty common `graphic` style at the end of `office:styles`, with its sheet an entry of
    DiaCraft's document file. A shape whose three links name it has it as its automatic style's `style:parent-style-name`.
  - Another program finds no look in that empty style. So the shape's own style says what the `Theme` style gives it, and
    DiaCraft's document file holds the theme. It says the shadow any style sheet gives, and a save writes that again when the
    style sheet's shadow changes ([the markup of an `.odg`](format.md)).
  - A style sheet of the file is named by its own markup's `style:name`, not by the `NameU` the document file may restore: `My
    Theme` is held as `My_20_Theme`. Names use the characters of an XML 1.0 `NCName`, so `ª`, `µ`, `²` and `½` are written
    `_AA_`, `_B5_`, `_B2_` and `_BD_`.
  - **What is written is read back:** the style sheets added, taken out or carried, and the links of each shape whose parent
    was written. A parent the file does not hold is a refused save. A package of more than 16 MiB is not read back.
  - **A style sheet the model lacks** (an undo of a saved `theme.apply`) is taken out when it is the file's last and an empty
    common style, with its document-file entry and the parents that named it.
  - Any other such style is refused, in words that say an undo took it back, so the way out is a redo.
  - An empty common style of the file, such as the `Theme` style after another program's save, may be filled in again.
    `theme.apply` fills it (`style_added` says so), and the shapes that name it follow the theme. A change of any other style
    sheet of the file is refused.
  - An `.odg` opens one way, for `file.open` and `diacraft-cli export` alike. A theme of the document file that cannot be read
    whole is a warning (`theme_unreadable`, `theme_entry_unreadable`, `theme_list_capped`, `theme_name_unknown`), with its
    bytes kept.
  - **A drawing with no root style sheet is written with one.** A `.diacraft` drawing may have none, or no style sheet at all.
    The `.odg` gets a style sheet named `No Style`, which states the text values DiaCraft assumes, so the text looks the same.
- What an `.odg` holds and DiaCraft does not read is in the `.odg` written from the model too, also after a save
  as `.diacraft` ([format](../diacraft-format.md) 3.15).
  - An automatic paragraph or text style keeps its parent. A value an edit changed is written on the style itself. A paragraph
    style that states no alignment is written with none.
  - A text box keeps its attributes, and what stands among its paragraphs keeps its place there. So does what stands in a list
    or a list item, a field, or an image beside its paragraphs, characters or picture.
  - The automatic styles of `styles.xml` and `content.xml` go back to their own part, also when the two hold one name. A style
    that repeats a name goes after the first.
  - A `style:writing-mode` comes back as the file wrote it.
  - A heading stays a heading when its words change, and an item stays in its list, with the list's style and numbers. A line
    typed beside an item is an item of that list, as in a save into the file. A numbered list that a line left
    goes on with its numbers after that line.
  - What cannot be kept is counted in the answer's `warnings` ([gaps](../gaps.md) F257).
  - An underline or a strike-through whose style states no type is written with the type `single`. The text looks the same, so
    nothing is counted. The type is always stated, because a style above could say `double`.
- **What a style's attributes cannot say is carried, not refused.** A dash, gradient, hatch, palette colour, shadow,
  transparency past 1 and a formula in a style cell are saved. The style keeps its attributes, and DiaCraft's data carries the
  cell. Another program shows the style's own attributes.
  - User cells, sections the writer does not write and a handle's section are carried the same way. So is a formula on a pose
    cell whose value stays the same, as `shape.pin` sets on `LocPinX` and `LocPinY`.
  - **A connector's end is the exception.** Its ends are rebuilt from its glue, so a formula or attribute of its own on an end
    whose glue did not change is refused in words. An error that a recalculation put beside a value is no formula: it is not written.
  - A shape a LibreOffice paste made, whose style repeats another shape's `ID`, reads as a copy with none of that shape's data.
    An edit that adds a cell gives it an `ID` and data of its own. A duplicate `ID` is a refused save, never a lost edit.
  - A group's own cells are carried by its `group` entry. A flat drawing refuses them in words, but for the rows
    that format the group's words, their margins and their alignment up and down, which its face carries.
- Other programs draw a saved drawing as DiaCraft does, for three cases found in a UML Class and Interface
  joined by an association.
  - **A hidden text is written as no characters.** A shape whose `HideText` works out to a value other than 0, such as a
    classifier's keyword line or its template parameter box, has an empty paragraph, and its words go in DiaCraft's data.
    Written out, the parameter box made LibreOffice route glued connectors round a rectangle metres wide.
  - The same holds for a group's own text, such as a label that a data graphic hides: its face has none of the words, and the
    group's entry in DiaCraft's data has them. A flat drawing has no such entry, so its save is refused in words.
  - A text hidden after the file was written leaves its paragraphs with the save that writes the change. A file that still has
    a hidden text in its paragraphs loses it there with the next edit of its shape.
  - Such a text, changed in the drawing opened from the file, stays in DiaCraft's data. Once it is shown, a save writes it in
    its paragraph.
  - The words stay in the data when another program saves the file, in a drawing with a theme too.
  - **A group whose first four connection rows are the side middles in another order** (a classifier's are left, right, bottom
    and top) names the side each row is on in a connector end's glue id. LibreOffice numbers 0 top, 1 right, 2 bottom and 3
    left.
  - The group lists the four ids in `sides` on its entry, which the reader inverts. This holds for an upright, unflipped group.
    A flat drawing has no entry, and a group with none uses the fixed map.
  - **A group with a connector glued to a point that lies elsewhere** says each of its points as a `draw:glue-point`, and the
    connectors name those. LibreOffice puts only four points on a group, on the middles of the sides of the box of its members,
    and would draw the connector to another side. The entry says `glue="own"`. A group of a file DiaCraft opened that has no
    such points gets none, and neither does one in a flat drawing.
  - **Text with no paragraph row of its own is centred and spaced 1.2 lines, as the root says.** A package made from a blank
    drawing writes the root's alignment and spacing on its default graphic style, which LibreOffice applies and the reader
    reads. A drawing read from an `.odg` keeps its own styles. The size is not said there.
  - Many `.vsdx` drawings state no alignment at all. DiaCraft draws their words in the middle, so the file says `center` and
    `middle` on that style. The drawing reads back with none stated.
- What other programs show otherwise in a saved `.odg`. DiaCraft reads each of these back as it was.
  - LibreOffice works out the route of a connector that is glued at an end itself. For a right-angled connector a save writes
    how far each leg DiaCraft draws stands from LibreOffice's own place for it (`draw:line-skew`), and LibreOffice draws the
    legs there. A route that LibreOffice draws the same by itself gets none.
  - Such a connector gets no `draw:line-skew`, and its line can run another way in LibreOffice, when:
    - it is curved, or DiaCraft's route has more legs than LibreOffice's;
    - DiaCraft's route leaves a shape by another side than the one nearest to the connection point. LibreOffice takes that side,
      whatever way out the point says;
    - an end is glued to another connector, or to a point as near to two sides, such as a corner or the middle of a shape;
    - a shape it is glued to has words that stand outside it, an arrowhead, a bevel or a turn in space, or a line whose width
      no style of the file says;
    - LibreOffice could go round the shapes by either side, or the part is of ODF 1.0 or 1.1.
  - LibreOffice gives every page the size of the first page. It cuts the shapes of a background page at the page's margins.
  - LibreOffice sets the words of a line along the line and at its middle. The format has no other place or turn for them.
  - A shape whose parts are only in its master is a group with those parts, whether the drawing lists them or not.
  - LibreOffice draws a gradient that starts in a corner smaller than DiaCraft, with the middle colour round it. A connector
    gets no gradient that comes from a pattern, a master or a style. The figure that a group draws itself does.
  - Two stops at one place make a hard edge, as on the cards of some organization chart looks, and a save writes both. Of
    three or more at one place it writes the first and the last. A stop whose place is a formula is written where the drawing
    shows it, and DiaCraft's data holds the formula.
  - An `.odg` has one `draw:opacity` for a whole gradient. DiaCraft gives it to every stop, and a save writes the opacity that
    all stops share. Where the stops differ, only DiaCraft's data holds them, and another program shows the opacity that the
    file had before, or none.
  - An `.odg` of an older program can give the angle of a gradient with no unit, in tenths of a degree: one of a version below
    1.2, or one of 1.2 that LibreOffice below 7.0 or OpenOffice wrote. DiaCraft reads it so, and reads a number with no unit
    in any other file as degrees, as LibreOffice does.
    - A save into such a file of 1.2 gives those angles their unit (`300` becomes `30deg`), also of a see-through gradient.
      The file then names DiaCraft as its writer, and another program would read the bare number as degrees.
  - LibreOffice turns and flips no gradient with its shape. A gradient of another program's `.odg` opens with **Rotate with
    shape** off, so that DiaCraft shows it as LibreOffice does.
    - A save writes a gradient that turns with its shape as the shape stands: turned, and mirrored for a flip. One that does
      not is laid out in the upright box round the turned shape.
    - Between the quarter turns the stops of a linear gradient are moved, so that LibreOffice draws the colors where DiaCraft
      does: by the box round the shape's filled outline, on an ellipse or a triangle too. Stops can then fall before the start
      or past the end of LibreOffice's gradient. A radial or rectangular one is not turned there. At a quarter turn, one that
      starts at the middle of the top or bottom side is not turned.
  - A see-through picture of an `.odg` says how much of it is seen (`draw:image-opacity`, in the frame's own graphic style), and
    DiaCraft reads it as the `Transparency` of the picture and writes it there. A formula, and a share that is no whole percent,
    are also in DiaCraft's data.
  - A picture that an `.odg` crops (`fo:clip`, in the frame's own graphic style) opens with its crop: the four
    `Img` cells of its box hold shares of the frame. Each length is cut from the picture at the size its file states, 96 dots to
    the inch where it states none. A length below 0 leaves room at that side.
    - A save writes the crop there from the four cells. A crop that is not changed keeps its text, also in a frame of another
      size. A cell whose formula says more than a share of the frame rides in DiaCraft's data. So does a cell whose number the
      crop does not give back exactly: the crop's lengths are written to the micrometer.
    - A value that LibreOffice passes over crops nothing and is kept.
  - A picture whose `NoLine` is changed after its file was opened keeps the border it had.
  - A plain line whose `Width` is typed over is the line between its two ends. So is a two-ended figure in a group.
- The size and alignment of a text that states none are what the drawing program draws.
  - **An added shape's text whose rows state no size is written at the size DiaCraft draws it.** Each paragraph's characters go
    in one `text:span` of an automatic text style with the root's `fo:font-size` (12 points in a blank drawing) and
    `diacraft:default-size="true"`, one style for each size.
  - LibreOffice takes no size from a shape's own style, and takes one from the default graphic style only where the shape stands
    on a common style. It draws other such text at 18 points, but it takes a size from a span. The reader makes no cell of a
    marked size, so the model read back is the model saved. The mark goes when a size is given to the words.
  - The words of a group say their size the same way.
  - **Asian and right-to-left words have the size of the others.** OpenDocument says the size, the weight and the slant apart
    for them, and the file says each beside the one of Latin words. The weight and the slant of right-to-left words are their
    own in DiaCraft too. An opened file keeps the values it has for each until the size or the weight is changed.
  - **A text that names no font is written in the font DiaCraft draws it in**, which its master, a style or the theme gives. The
    same text style says it, marked `diacraft:default-font="true"`. Other programs then break its lines at the same words.
  - A text drawn in the computer's default font, because nothing names one, names none in the file either.
  - A text whose every row states a `Size`, and the text of a shape read from a file, are written as usual. A save into an
    opened file writes the style for added shapes only.
  - **A file whose default styles say no `fo:text-align` reads a root aligned left** (`HorzAlign` 0), as LibreOffice draws it.
    One that says no `fo:line-height` reads a root at a single line (`SpLine` -1), and so does each later paragraph that says
    none. A save writes no line height that the file did not say.
  - **The paragraph style that a shape names (`draw:text-style-name`) gives its words nothing**, as LibreOffice draws it, but
    on a dimension line. A paragraph takes what its own style, its spans' styles and the shape's graphic style say. A save
    keeps the name.
  - A shape whose text style sheet came from a paragraph style of an `.odg` says that look on its paragraphs when it is
    saved. Read again, it looks the same and its `TextStyle` is the sheet of its lines.
- A line spacing in percent is a share of a height, and drawings differ in which height that is.
  - **A drawing of another program takes the height of the font**, as LibreOffice does: how far the letters of a face reach up
    and down together. At 100 % the lines of a face with tall letters stand farther apart than those of a face with short ones
    of the same size. The largest of each on the line counts, the spaces at its end too.
    - More than 100 % adds the room above the letters. Less than 100 % takes it away above them, and the letters stand no
      higher in the line than four fifths of it.
    - The first line of a text, the height of its shape where the shape grows with its words, the row of a table, the caret and
      the selection follow, and so do pictures and PDF files.
  - **Every other drawing takes the size of the letters**, whatever the face: a VSDX file, a `.diacraft` or `.drawio` file, and
    one made in DiaCraft. A drawing made in DiaCraft stays so when it is saved as an `.odg`.
  - It is one value of the drawing, not of a shape. An `.odg` keeps it in DiaCraft's document file: a file without that document
    file is another program's. `.diacraft` files, and VSDX files in DiaCraft's data, keep it as well, so the lines of a drawing
    from another program stay where they were after a Save As and an Undo.
  - A flat `.fodg` always takes the height of the font.
  - A spacing that is a length, such as 14 pt, is that length in both.
  - **Between two paragraphs** a drawing of another program has the larger of two spaces, the one after the upper paragraph and
    the one before the lower. Every other drawing has the two together. The file keeps both spaces as they are.
  - Shapes that are copied or pasted into another drawing, and pages that come with them, take the way of that drawing. Their
    lines can stand closer together there, or farther apart.
- The line break that ends a text is not a paragraph of the `.odg`. It draws nothing in DiaCraft, and another
  program draws an empty paragraph as a line, which moves the words up by half a line in the middle of a shape.
  - DiaCraft's data on the shape says the line break, and the text reads back with it. Once another program changes the words,
    the text is what the file shows.
  - A text with two line breaks at its end has one empty last paragraph, the empty line that is seen.
  - A drawing whose own file has an empty last paragraph keeps it. A last line with a character or paragraph row of its own
    keeps its paragraph in a save into the opened file.
- A text block that a shape has of its own is in the file: a name below its symbol, words in a part of the shape,
  or a turned title. Other programs set the words where DiaCraft does.
  - The outline of the shape says the block (`draw:text-areas`), for shapes whose outline DiaCraft writes. DiaCraft's data keeps
    the cells and their formulas.
  - A line, a connector and a picture have no place in the format for a block. Other programs set their words in the middle, and
    DiaCraft reads the block back. The words of a connector are moved from there by margins of the text
    ([the label of a connector](connectors.md#the-label)).
  - A turned block whose local pin is not in its middle is only in DiaCraft's data. So is a block that is changed in an opened
    `.odg`, or that a resize moves against its shape there, and the block of a shape of the file that gets its first words.
- Words that LibreOffice keeps on one line stay on one line, also when they are wider than their shape.
  - The styles of the file say which: a shape that does not wrap, a text box that grows as wide as its words, and the words of
    a plain shape, a line or a connector. The styles also say where the line stands.
  - A drawing of an older OpenOffice.org or LibreOffice may say nothing of it in its styles. The build number of that program,
    which the file holds, then decides. A save that changes such a drawing writes the statement into its default graphic style.
  - DiaCraft works out the width as it opens the file. That is no edit: the drawing is not changed, and a save writes the bytes
    the file had. A width that a person sets is kept.
  - A shape that you add says in its style whether its words break, where the styles of the file say the other. So does a
    shape that you give another style sheet: its words break, or stay on one line, as before.
  - The first words that you type into an empty shape of the file break in the shape. They still do when the file is opened
    again, whatever its styles say. In another program they stand as those styles say.
- Words that run from top to bottom in an `.odg` run so in DiaCraft, as in LibreOffice.
  - Only the shape's own style says it (`style:writing-mode`, on its paragraph properties first, else on its graphic ones). A
    style above the shape's own changes nothing.
  - The margins and alignments turn with the words: each margin cell holds the padding of the side it is at. A save that
    changes one writes the attribute of the side it came from. A save without an edit writes the bytes the file had.
  - A shape that you add with words that run from top to bottom says so in its style, so another program runs them down
    too.
  - A `TextDirection` that you change on a shape of the file is kept in DiaCraft's data; the file keeps its own mode, and
    another program runs the words as that mode says.
- Words whose styles name no place along the height of their shape stand at the top, as in LibreOffice.
  - This holds for shapes and text boxes, not for lines, connectors or words that fill their area.
  - A shape that names no style, or whose style has no parent, stands its words where the common style `standard` says.
  - A save without an edit writes the bytes the file had. A change of the words alone names no place.
  - Words typed into a shape that had none stand in the middle, and the save says so on the shape's style.
  - A shape that DiaCraft drew, from a stencil or with a drawing tool, shows such words in the middle. A save that puts DiaCraft's data on a shape whose words
    stand at the top names the top on its style.

### Text in an `.odg`

- Each paragraph of an `.odg` is a line of its own, also one that ends with a blank in a format of its own, and one
  of nothing but blanks.
  - Blanks and line ends in a run of their own in a `.vsdx` file are drawn there, and from the `.odg` it is saved as.
- The inner margins of words whose styles in an `.odg` name no padding are those that LibreOffice uses.
  - Each side counts for itself. The nearest style of the shape, its parents and then `standard` that names it gives it.
  - Where that chain reaches a common graphic style, the default graphic style counts next, then 0. Where it reaches none,
    left and right are 0.25 cm and top and bottom are 0.125 cm, and the default graphic style does not count.
  - This holds for text boxes, shapes and callouts with words, not for lines, connectors, a group's face or a picture. A
    shape that DiaCraft drew keeps the margins of DiaCraft. Cells of a table have rules of their own.
  - `fo:padding` as one attribute gives all four sides, as the ODF standard says. LibreOffice does not read it on a shape.
  - A save without an edit writes the bytes the file had. A margin that a person sets is written as the padding of its side
    alone.
  - A save names a padding on a shape that it adds or changes where a read of the file would give another margin than the drawing
    shows, as after a theme. A drawing that holds nothing of an `.odg`, as one opened from a `.vsdx`, names all four on a
    shape with words that it adds.
  - Words typed into a shape that had none stand with the margins of DiaCraft, and the save names them.
- **The language of a run.** A style of an `.odg` states one language for Latin letters, one for Asian ones and one for those of
  complex scripts. A run has one: that of the type most of its letters belong to.
  - A save writes a Japanese, Chinese or Korean `LangID` into the Asian language where the run holds a letter of the Asian
    type, however few. The Latin one stays as the file has it, or unwritten.
  - A run of several types whose own text style states an Asian language and no Latin one is read by the Asian one.
- A line break is a line feed. The text commands refuse a carriage return (`BadParams`), as they refuse any
  control character other than a line break and a tab. A text that a file of another format gave one is written with the
  line break it shows, and DiaCraft's data keeps the text as it was, after an edit of it too. A text that DiaCraft's data
  does not keep is written by its lines, and is read with line feeds.
- A highlight (`fo:background-color` of text properties) that stands under every word of a shape, in one
  colour, is the background of its text block (`TextBkgnd`). A save writes it on the runs again. A highlight under some words
  alone stays in the file and is not drawn.
- The words another program put on a picture (in the `draw:image`) are the words of the picture's shape,
  as wide as they are. An edit of them is written back to the image.
- A shape that is no text frame with `draw:fit-to-contour="true"` wraps its words at its box, from the top,
  with no margin at the sides, whatever its vertical alignment says. The outline of an ellipse is not followed. The file keeps
  the attribute and the alignment.
- A run that another program hid (`text:display="none"` on it, its paragraph or its shape's style) is not
  drawn, takes no room in the line and is not found by a search. A run that says `true` or `condition` is shown. DiaCraft
  keeps the words where they are:
  - An edit of the shown words round them keeps them, and so does Undo. Characters are counted without them, so what is typed
    where they stand goes before them. Replacing the whole text (`shape.set_text` with no range) takes them with the rest.
  - A save into an `.odg` writes them in a run with `text:display="none"`. A `.diacraft` file keeps them.
  - A `.vsdx` file has no hidden text: DiaCraft's data in it carries the words, and no text of the file holds them, so
    other programs do not see them. A `.drawio` file has no hidden text: it holds only the letters of a draw.io label that draw
    nothing. Both saves say in a warning how many words they leave out or hide from other programs. A `.vsdx` whose shape
    another program changed afterwards does not put the words back: they are left out, and the open says so.
  - [`text.copy`](clipboard.md) lists them. The window shows no mark of them.
  - A field among them is its shown text once DiaCraft writes that paragraph again.
  - Words typed into a paragraph or a shape whose own style (not a run) hides its text are written without `true`, so they are
    hidden when the file is opened again.
- See-through letters are `loext:opacity` of the text properties, the attribute LibreOffice writes
  (`urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0`). It says how much of the letters stays:
  `ColorTrans` of the `Character` row is 0 for opaque and 1 for clear, so `ColorTrans` 0.5 is `50%`.
  - It is read from a text style, the text properties of a paragraph style and an automatic style, by the chain of styles as
    the other letter attributes. A value that is not a percentage from 0% to 100% makes no cell and stays in the file.
  - **A share goes with its colour.** The nearest style of the chain that says a share gives it, but none from above the style
    that gives the colour. A style with a colour (`fo:color`) and no share is opaque.
  - LibreOffice writes its automatic colour as `style:use-window-font-color="true"` with `loext:opacity="0%"` and draws it
    opaque. So beside the automatic colour 0% is `ColorTrans` 0, also where no style says a colour, which is automatic too.
    Beside `fo:color` 0% is `ColorTrans` 1, and any other share reads as it says. The file keeps both attributes as they were.
  - A run with a constant `ColorTrans` above 0 is written with it, to nine places. Where no style gives the words a colour, the
    run says the colour they are drawn in too. 0 writes nothing. Where the shape's file, a style above or a master gives
    see-through letters, an opaque run says `100%`, which takes that value back. One of the automatic colour says `0%`, for
    LibreOffice draws such letters white with `100%`.
  - A run or a style that is given a colour drops `style:use-window-font-color`, and the `0%` that stood beside it. A style that
    keeps the automatic colour keeps its `0%` for opaque letters, in a file written anew too.
  - The root of a part declares the namespace only when a part of it has the attribute. A save into an opened file changes the
    attribute of a run whose `ColorTrans` or colour changed and keeps everything else.
  - A `ColorTrans` with no value, or with one outside 0 to 1, has no attribute. It is a row cell with no attribute.
    A `.fodg` is read and written the same way.
- Letters that no style gives a colour, or that say `style:use-window-font-color="true"`, have the
  automatic colour. DiaCraft draws them white on a dark ground and black on a light one, and works the colour out each time it
  draws.
  - The nearest style that says something decides, and `true` wins over `fo:color` of the same style. `Color` is then 0 with a
    mark of DiaCraft's own, which a `.diacraft` file keeps and no `.vsdx` file holds.
  - The ground is the highlight of the text block, else the fill of the shape. The fill makes letters white only where the shape
    paints it under at least half of the places along them. A label below a dark shape, a word in the hole of a ring and one that
    reaches far past a small mark stand on the page, and are black.
  - A solid fill counts as its colour, a gradient as the middle of its first and last colour, and a pattern as the middle of its
    two, a hatch of the file among them. A see-through fill is mixed with white. A shape with no fill stands on the white page.
    What DiaCraft does not draw does not count: the fill of a line, a page background of the file, a picture or a hatch that the
    file names and does not hold. A shape underneath, or the group round it, does not count either.
  - A change of the fill, or a move of the text block, changes the letters in the same picture, with no undo step of its own. A colour that a person gives
    them ends the automatic one, black included, and Undo brings it back.
  - **A drawing that a DiaCraft before 0.3.1 saved** says nothing of black letters. Where `meta:generator` names such a version and the
    default styles say no colour and no `true`, these letters are the drawing's own black, as that version drew them. An edited save
    writes its own generator, so it says `fo:color="#000000"` on the default graphic style, and adds that style where the file
    has none.
  - A save writes nothing for such letters, or `style:use-window-font-color="true"` where a style above gives a colour. Letters
    that are see-through as well are written with the colour drawn. Letters given a colour lose the attribute and its opacity.
  - A picture, a print, a `.drawio` file and a `.vsdx` file get the colour drawn. In the `.vsdx` it does not follow the fill.
  - An `.odg` written anew says the colour of its letters on the default graphic style, so that LibreOffice does not choose one.
- A text is compared with the file's paragraph by paragraph: by the characters, the `Paragraph` row and each
  run's `Character` row, **never by a row's `IX`**. A plan keeps the equal paragraphs, edits those that differ, and puts in or
  takes out the rest.
  - A kept paragraph keeps its bytes. A paragraph written again keeps the `text:span` of each unchanged run (in the shared head
    or tail, in the same place with the same row), with its `xml:id`.
  - An edit inside one run of raw text, with the runs and row unchanged, is spliced in place: a span keeps its bytes, and a
    bookmark or a soft page break stays.
  - Any other edit writes the paragraph's content again from the model. A run with a row is a `text:span` whose automatic text
    style is the span's own when it had one, else a style of the part with exactly the row's attributes.
  - Else it is a style named with the prefix most of the file's text styles use, one more than the largest number (`T13`
    beside `T9` and `T12`). A paragraph's own style (`P`) changes only when its row does, by the same rule. An orphaned text
    style is taken out.
  - The attributes are `fo:text-align`, `fo:margin-*`, `fo:text-indent`, `fo:line-height`, `style:writing-mode`, and
    `fo:font-size` in points. The bits of `Style` give the weight, style, variant and the complex forms. Underline,
    strike-through, overline, `fo:text-transform`, `style:text-position`, `fo:color`, `fo:letter-spacing` and
    `style:text-scale` follow their cells, and so does `loext:opacity`.
  - A face is the `style:font-name` of the part's own `style:font-face`, declared in `office:font-face-decls` when the part has
    none for the family.
  - Every colour written (`fo:color`, `draw:fill-color`, `svg:stroke-color`) is `#` and six hexadecimal digits. A palette
    index becomes its RGB, and a chosen `RGB(r,g,b)` becomes a constant.
  - A paragraph put in is a `text:p`. Beside a list item with its row, it is an item of that list, with that paragraph's
    style. Beside a paragraph of a list header with its row, it stands in the header.
  - A paragraph put between two paragraphs of one list item is an item of its own. What followed it in the old item stays
    behind it, in its item.
  - A paragraph taken out takes its list item or header only when nothing else is left in it.
  - Where no neighbour has its row, it goes outside any list. Between two items of one list, the list is cut there.
  - Paragraphs put in at one place are written in the model's order. One that would become a list item ahead of a paragraph
    already put in after the list is written after it, outside the list.
  - **Refused, in words:** a change mark, an index mark or another element the writer does not map, an XML comment and a `CDATA`
    section, in a paragraph that changed. So is a format that cuts through a field.
  - **A text with a part or a format that no markup says is written, and DiaCraft's data carries it.** Such a part is a tab
    stop marker or markup of another format. Such a format is a size below 0, or a color whose formula has no value. The file
    need not have it before: an undo can bring it back after the edit was saved. A text that is too long for the data is refused
    in words.
  - Links, bookmarks, reference marks, soft page breaks and text fields are put back. A page number, page count or file
    name field is kept: its shown text is among the characters, and its element stays.
  - **A text format set where no character is** is saved: on a shape with no words, on an empty line, or left by a formatted run
    deleted from a line's end. DiaCraft's data keeps the rows, and a style sheet or a theme gives a shape such a format too. The
    first word typed into a shape with no words has the format, and letters typed after others join the run before them.
  - On a shape with no words the empty paragraph names a style that says the format too, so the first word typed in another
    program has it. A drawing written anew, and an empty line of a text, have the format in DiaCraft's data alone.
  - A format taken away from a shape with no words is gone from the file too.
  - Also refused: a bullet of more than one character (`BulletStr`), a bullet font that is a number other than 0, and an edit
    that cuts a list whose elements the file writes under more than one prefix.
  - A row cell that holds a formula is written as the value it works out to, and DiaCraft's data in the file keeps the formula.
    It also keeps a cell that no attribute gives back: a `Size` or an `SpLine` of 0, two strike-throughs in one row, and the
    size, the font or the character of a bullet beside `Bullet` 0. A `Paragraph` row from 1 with no `HorzAlign` is another: it
    shows centred, and a paragraph of a file that states no alignment reads as left. The text is kept with its rows, so each
    run finds its own.
  - A text of several looks whose data would pass 512 KiB is written without that data: each run keeps its look, and a formula
    in a row becomes its value. A field that the file has no element for is then the text it shows. An `.odg` written anew and
    a shape added to an opened `.odg` are saved with such a text the same way. The save says so once for the shape
    (`long_text`). A text that DiaCraft's data in the file already holds cannot grow past that size.
  - A run that is written again states each attribute that its paragraph's style or a parent of its own style states and its
    row does not, with the value the drawing shows. The parents count to the last, an automatic style or a common one. A
    paragraph put on another row does so for its alignment, its indents and its spacing. An `.odg` written anew leaves this to
    DiaCraft's data, so other programs can show the style's look there.
  - No attribute says a font of 0 or a `Bullet` of 0. Where a style or a master gives another, DiaCraft's data in the file keeps
    the text with its rows. Other programs show the style's font there, and no bullet.
  - A row that only loses cells takes them out of its run's own style, and what a parent of that style states shows again.
  - A shape whose file holds no `text:p` is a shape with one empty paragraph. Its first text goes after its title, its
    description and its glue points and before a custom shape's geometry, or into the text box of a frame.
  - An empty paragraph with a style is kept while its shape has no text. A file made anew writes the shape's first text in place
    of that paragraph. The first text has the look of that paragraph's style, in the window and in the file.
  - Also refused: a family that cannot be a name. It does not refuse the text of an added shape.
  - A row cell with no attribute, such as `TextPosAfterBullet` where no list level says it, is kept in DiaCraft's data with
    its row, and the row's other cells are written. So are a font other than entry 0 of the table and a formula with no value worked out.
  - The work is counted and linear: each paragraph and run is walked once, and each paragraph of the file is tokenized once,
    its bytes charged before. A text over 2,000,000 paragraphs or 16 MiB is not rewritten.
  - The lists of paragraphs, about 250 bytes each, are charged before they are made. When a paragraph is put in, taken out or
    made a list's, the package made is read again once to count the paragraphs of each changed shape.
- A bulleted line of another program's `.odg` stands where LibreOffice Draw shows it.
  - A list level places its label by widths when it states `text:space-before`, `text:min-label-width` or
    `text:min-label-distance`, or states no label alignment. `IndLeft`, `IndFirst` and `TextPosAfterBullet` then come from
    those widths and the paragraph's own margin and first-line indent. A gap of nothing is 0.001 cm, because 0 stands for
    the next stop to the right of the bullet. A gap that the stops give by themselves gets no cell.
  - A size in per cent at such a level is a `BulletFontSize` below 0: `45%` is -0.45. A level that states no size gives -0.45.
    Less than 25 % reads as 25 %, and more than 400 % as 100 %. A size stated as a length reads as that length.
  - A level placed by `style:list-level-label-alignment` alone gives its margin and first-line indent, and a size it states as a
    length. So does a list style of one level with no `style:list-level-properties`, which DiaCraft 0.2.8 and 0.3.0 wrote.
- A paragraph whose `Paragraph` row has a list's cells (`Bullet` not 0), and that no neighbour has the row of,
  is an item of a `text:list` the save makes. Its automatic `text:list-style` has one level and is named `L` and a number.
  - Its `text:list-level-style-bullet` has the character of `Bullet` 1 to 7 or of `BulletStr`, and the face of `BulletFont`.
  - The seven numbers with no face of their own are said in OpenSymbol, the symbol face of LibreOffice, so that they look there
    as in DiaCraft: U+25CF, U+25CB, U+25AA, U+2751, U+2756, U+27A2 and U+2713. DiaCraft reads them back as the numbers
    where it wrote the list: at the bullet's own size of 100 % they need nothing more, and at a size that a person chose the
    level says so in DiaCraft's namespace (`diacraft:bullet-number`). The same marks in that face from another program, such
    as LibreOffice's usual `●` at 45 %, stay a character with its face and size. So does a list of DiaCraft's at a size that a
    person chose, after a program that drops DiaCraft's word has saved it: it then looks as before.
  - With a `BulletFont`, the numbers are U+2022, U+25C6, U+25AA, U+25A1, U+2756, U+27A2 and U+2713 in that face.
    DiaCraft 0.3.0 wrote these seven with no face, and they are still read as the numbers.
  - The level says its label by widths and never by a label alignment, because LibreOffice takes no indent from one. It states
    `text:space-before` and `text:min-label-width`, and the paragraph says its margin and first-line indent beside them.
    `IndLeft`, `IndFirst` and the gap (`TextPosAfterBullet`) give the four lengths. At 0 or less, the gap is the distance from
    the bullet's start to the next stop: `IndLeft` or a multiple of `DefaultTabStop`. The other cells of the row go on the
    paragraph's own style.
  - The size is always a percentage: -0.45 is `45%`, and 0 and -1 are `100%`. A size in inches is its share of the letters of
    the paragraph's first character, which count as 12 pt where that character states no size. A share under 25 % or over 400 %
    is written as the nearer limit. A `Bullet` of 8 or more with no `BulletStr` is refused in words.
  - DiaCraft's data also keeps what the list level does not give back. That is a gap of 0, or the one that the stops give, a size
    in inches or of 0, and a share outside the limits. It is also an indent that widths cannot say: the bullet left of the text's
    edge, or a first line that hangs by more than twice the gap.
  - Where other programs show the words without such a gap, the save says so in `warnings`. It does not say so of a paragraph whose
    row is still the file's, for that is written with the file's own list.
  - The items that come in a row at one place are one list: two bulleted paragraphs and a plain one are one list and a
    paragraph. A plain paragraph of the file given such a row is wrapped in a list of its own.
  - The style of another list of the shape is named again when its level reads as the row's cells, and no style is made. So a
    bullet taken off, saved and put back has the look it had while another line of its list is there.
  - A nested bullet list from an `.odg` that keeps its source markup keeps each horizontal indent its paragraph style declared,
    and the list level keeps its own spacing, widths or label alignment.
- When the row of a line of a list in the file changes, only the kind of cell that changed decides where the
  line goes.

  | Changed | Whose it is | In the file |
  |---|---|---|
  | alignment, text direction, right indent, spacing, line spacing | the paragraph's | The line stays in its list. Its paragraph gets a style made from the one it names. |
  | left and first-line indent | the list's, when its level states them (`style:list-level-label-alignment`) | As another bullet. |
  | | the paragraph's, when it does not | As the alignment. The margin adds to the level's `text:space-before`, and under a level of widths to its `text:min-label-width` too. |
  | the gap after the bullet, under a level of widths | the list's | As another bullet. |
  | another bullet: its mark, size or face | the list's | The line goes into a list of its own at its depth. Its style is a copy of the file's with that level changed. A level placed by its label alignment is placed by widths in the copy, and a level of widths gets other widths when its own do not give the line's gap. |
  | no bullet | | The line leaves its lists and is a plain paragraph at its place. |
  | a bullet on a numbered line or a header's | | The line leaves its list, for a list of its own. |

  - A numbered line reads with no bullet and no number. A change of the other cells leaves it numbered.
  - What stands before the line stays in the list. What stands after it goes into a second list of the same style at the same
    depth. No empty list or item is left behind.
  - The list's and the item's `xml:id` and the item's `text:start-value` stay with the first. The second list has
    `text:continue-numbering="true"` when a level of its style is numbered.
  - Lines in a row that changed alike are items of one list.
  - A soft page break, a comment, an element of another program and an item with no paragraph stay at their place between the
    lines.
  - The bytes between two paragraphs are written anew, and those of a list that is not cut stay. A prefix that a list declares is
    declared again on a paragraph that leaves it.
- The text of an added shape that came from this file stands in the lists it was read in: a shape that Undo
  brings back after a save took it out, a duplicate, and a paste in the same drawing.
  - The lists name the list style that the file said, with all that it says: the colour of a mark, a picture for one, how a
    number is written, and each of its levels. The style is written again when a save took it out, with the styles and the
    picture it names. It has its own name, or another where a style has taken that name.
  - Shapes that share a list style share it after the save too.
  - An item keeps its `text:start-value`. A list that continues the numbers of another list of the same text still does. A list
    that continued those of another shape's list starts at its own first number, and the note of the save counts it.
  - No list or item has the `xml:id` it was read with.
  - A line stays in its list when only its alignment, its spacing or its indents changed. Its paragraph style says them. A
    level that states indents (`style:list-level-label-alignment`) keeps only the lines that have these.
  - A line whose bullet, bullet font or bullet size changed is in the list that its row says, and a line that lost
    its bullet is in none. The note counts what the file's list style said besides, once for each level of a style. The other
    shapes keep the file's list.
- A field put into a text of the file after the file was read has no element in a save into that file.
  Another program shows the characters the field shows. DiaCraft's data on the shape keeps the field and its row, so DiaCraft
  reads the field back. The save's note says both.
  - A page number, a page count and a file name in the text of an added shape, or in a group's words, are fields for other
    programs too. Any other field there, a date among them, is the characters it shows, and the note counts it.
  - A text whose data would pass 512 KiB is not in DiaCraft's data. A field put into it is its characters alone, and the note does
    not say that DiaCraft keeps the field.
- Bookmarks, reference marks (a point, or the two ends of a range), soft page breaks and text fields the model
  holds as plain text **stay in the file when their paragraph is written again whole**, with their own bytes.
  - A plain-text field is a fixed date or time, the title, the author, or another field of the standard that shows only its
    characters. The page number, page count and file name are `Field` rows.
  - Each element's place is its offset in the model's text, carried block by block across the edit. A block is the run of plan
    steps between two kept paragraphs. A kept paragraph, and one edited in place, keeps every element where it stands.
  - In a block, the common prefix of the old and the changed text (length p) is taken first, then the common suffix of the rest
    (length s). An offset up to p stays, one from the old length less s on moves by the change of length, and any other goes to
    p.
  - A block that puts in no paragraph sends its elements to the start of the next kept paragraph, or to the end of the last.
    The elements at one offset keep their order.
  - An element stands at the top level at a paragraph's start or end, and between two runs of different rows. It stands inside
    a run's `text:span`, which is not split, when the characters on both sides are that run's.
  - **A field is kept when its characters lie wholly in the common prefix or suffix**, inside its run's span. A field whose
    characters changed is written as the characters, with no element.
  - **A page number, page count, file name, date or time keeps its element only where the drawing has a field of its kind.**
    Letters typed in the place of such a field are letters in the file, though they are the same as it showed. A field that
    moved along its text takes its element with it. A plain-text field goes too where a field of the drawing takes any of its letters.
    A paragraph in which a field came, went, moved or became another kind is an edited paragraph.
  - The save says so once for each kind of field in a shape, however many of that kind changed, so a shape has at most 42
    notes.
  - **Memory:** a paragraph's tokens are held to the save's memory while it is planned, and given back after. One whose tokens
    do not fit is refused as a limit ("memory for the paragraphs of a retext").
  - A paragraph of 1,300,000 bookmarks, 600,000 paragraphs of one each, and 50,000 changed fields each save within 3 GB of
    address space, at a peak of 0.8 GB. A range outside the text is a fault (`write_mismatch`).
  - **White space** in a paragraph with elements is written in one pass. A space is plain unless it would not read back as one
    (after another space with only elements between, at the start after elements alone, after a field, and at the end), where
    it is `text:s`.
  - A space that ends a paragraph is one of the model's characters. The reader keeps a run of spaces there as one space, and
    drops only a run that holds a tab, line feed or carriage return.
  - **A soft page break between paragraphs** is an anchor at the start of the paragraph after it, and maps as a bookmark does.
    While that paragraph is kept or edited in place, the break stays, and a paragraph put in before it goes before the break.
  - When the paragraph is written whole or taken out, the break lands with its block. On a paragraph's start it goes between
    the paragraphs, at the start of the list item in a list. Else it goes inside the paragraph at its offset. Its bytes, and
    the white space before it, are copied.
  - **A link (`text:a`) stays on its words**, and its start tag is copied byte for byte.
    - What is typed at its start or right after it is outside it. What is typed or deleted inside it leaves it round what is
      there. Text made bold inside it is one link round several spans.
    - An edit that puts in or takes out line breaks and changes nothing else keeps every character of each link, shared out among
      the paragraphs it reaches.
    - Enter inside it makes two links with one address, and an `xml:id` stays with the first. Two joined paragraphs keep each
      link on its words.
    - When the text changed on both sides of it, it is looked for by its words, as whole words. It goes to the same one of
      them when the changed stretch holds them equally often before and after the change. Else it stays round the whole words
      left at its start or end.
    - This is settled when the text is edited, and the drawing holds the answer. So it holds in a drawing kept as `.diacraft`
      or as `.vsdx` too, and in an `.odg` written from it.
    - A paragraph that is again as the file had it, after an undo or a word typed again, has its links again.
    - **A link that an undo or a redo brings back after a save took it out of the file** stands round its words again, with the
      attributes it was read with, its styles among them. A prefix that the file binds in more than one way is declared on its
      tag. It has its `xml:id` again too, unless the first part of a link that was cut in two has it.
    - A link whose words are deleted goes with them, and nothing is said. One whose text was replaced and whose words are not
      found is left out, and the save says so once for the shape (`text_links_left_out`).
    - Words of at most 64 different lengths are looked for in one change, the shortest first.
  - **The paragraph written is read again** and must hold exactly those elements, each at its offset with its bytes.
  - **Refused in words:** a link inside a link, a change or index mark, and any other element the writer does not map. So are a
    format that cuts a field, and an element put where the namespace prefixes its bytes use are not in force.
  - The work is counted and charged to the save's memory before the elements are listed. It is linear in the elements, the
    spans and the characters compared.

### Order, flips and glue in an `.odg`

- An added shape and a page reorder in one save are written.
  - Where the order is the document's, one plan puts the moved and added shapes in the model's order. The shapes that stay are
    a longest run that keeps its order, and the rest go after the shape before them.
  - Where the page's shapes carry `draw:z-index`, no element moves. An added shape takes the value of the shape before it (the
    least value when it is first) and is put after that shape's element.
  - A shape of the file with no value gets the value the order needs. The order the reader will read must be the model's, or
    the page is refused in words (values that repeat). The second and third saves are no edit.
- An edit routes again only the connectors glued to the shapes it changed. Every other connector keeps its
  bytes.
  - The line-jump rebuild rewrites a connector no command routed only when a hop is made or taken away. A hop has no place in
    an `.odg` path, so the save keeps the file's path for such a connector and says it could not write the route.
  - **The rows with the hop ride in DiaCraft's data beside that path**, so the hop is there when DiaCraft opens the file again.
    They are stamped with the path. Once another program writes another path, the file draws that one, and nothing is said of the
    hop.
  - A connector that the file gives no path has no rows there: it is routed when the file is opened, with its hops. If its ends
    moved, the save writes the path without its hops, and the rows ride beside it.
  - A route is compared with the file's by its corners on the page, hops out. Rows that spell the route another way are no
    change, and keep the bytes and `draw:line-skew`. After a save that kept the file's path, a later save writes the model's
    route once its hop is gone, where the corners of that route are not the file's. A route that is written gets a
    `draw:line-skew` of its own.
  - A line jump that goes, as when the line it hops over is deleted, goes from the file too. Where the file's own path draws the
    jump, as a gap between two pieces or an arc, the path is written again. Where only DiaCraft's rows draw it, the path stays,
    and the rows without the jump take the place of those with it. Where the file draws none, as for a connector without a path,
    nothing is written.
  - A change of the page's height keeps `PinY`, so every end moves by the change. An untouched connector keeps its own path
    shifted by it, with its `draw:line-skew` and `svg:viewBox`, hops included.
  - A kept route is named once, in the save that kept it, until it changes, and a height change does not name it again. A path
    with two subpaths is no hop.
  - A connector's element draws its route alone, and a line's element draws its first path from its two ends. Their other paths
    ride in DiaCraft's data when they change, and so does a line's first path, whatever its form. The other paths are the
    bracket of a message to itself and the hidden path of a message line. The element stays as it is.
  - A path that begins with no move gets `M 0 <shift>` in front. A number that moves keeps four places, or the places it had
    when it had more.
- A turn or resize of a flipped shape writes the turn of its frame **without the file's flips**, which stay as
  `draw:mirror-horizontal` and `draw:mirror-vertical`. A shape flipped both ways reads back at the angle asked.
  - Beside exactly one mirror, the turn written is minus the model's, because LibreOffice 26.8.2.2 draws a single mirror after
    the turn.
  - A change of flips is written. A turn or resize with no flip change, of a plain element whose `draw:transform`
    flips its frame, is refused in words. A custom shape's flipping term goes, and its mirrors say the flip.
  - An added shape with `FlipY` gets `draw:text-rotate-angle="180"`, so its text reads as in the session. An added connector
    glued to point 1 or 3 of a shape with one flip names LibreOffice's point 3 or 1 on the frame it draws.
  - An added connector with line jumps is written as the corners of its route, its rows carried in DiaCraft's data.
  - An added connector of any other rows (an arc, a rounded corner, a spline) has the one line it draws as its path, where its
    own frame puts it on the page, its rows carried too. One that draws no line has a style with no line. One that draws more
    than one line is written with no path and with a note that names it (`path_not_written`). Other programs draw a line of
    their own between its ends, and DiaCraft reads what it draws.
  - **A turn, a flip or a resize writes the `draw:glue-point` elements of a shape of the file again**, on the box the shape
    then takes up on the page, which is where LibreOffice places them. That holds for a custom shape, a rectangle, an ellipse,
    a circle, a polygon, a polyline, a path and a frame, a picture with points of its own too. It holds in a save into the file
    and in a Save As.
  - Such a point's way out turns with the shape to the nearest side. A point placed by `draw:align` or by a percentage keeps
    that form through quarter turns, and is written as lengths from the middle after any other turn.
  - **A turn of a polygon, polyline or path glued at a standard point is refused in words.** LibreOffice places those points
    on the shape's box on the page, and no attribute says otherwise. So is a turn of an outline with an elliptical arc glued
    at a `draw:glue-point`, whose box DiaCraft does not work out.
    - With nothing glued to it, such a shape is turned, and DiaCraft's data keeps the standard points on its own sides. A
      drawing opened from that file and saved as another `.odg` has them there too.
  - An added shape whose connection points are not the four side middles is written with them as its geometry's glue points
    (`draw:glue-points`, their directions in `draw:glue-point-leaving-directions`) and `diacraft:glue="own"` on its style.
    An added picture with such points has a `draw:glue-point` for each of them after its image, and the same mark.
  - An added line, arc or figure along a line has a `draw:glue-point` for each point that lies on its element, and the same mark.
  - A connector glued to its row r names glue point r + 4, as does one glued to a shape of the file whose style says so. A
    move of a shape whose `draw:transform` gives plain numbers writes plain numbers back.
- A save into the file writes a change of a shape's flips (`shape.flip`, `FlipX`, `FlipY`) by what the element
  is. A copy writes the flips of a callout, a dimension line, a 3-D scene and an image-map text box in the same forms.
  - A custom shape is edited in place. Its `draw:enhanced-geometry` takes the mirrors for the flips on the page and the turn of
    its text, its frame is written whole, and a flipping term of its `draw:transform` goes.
  - A `draw:rect`, `circle`, `ellipse`, `polygon`, `polyline`, `path`, `regular-polygon` or text-box frame is rewritten in
    place as a `draw:custom-shape`. It holds the path of its rows and the mirrors, and stays a custom shape after a flip back.
  - It keeps its name, style, layer, ids, text, glue points, links, listeners and DiaCraft's data.
  - A picture keeps its element and says `style:mirror` on a style of its own, a vertical flip being a horizontal mirror and half
    a turn. A line and a connector are written by their ends. A connector whose `FlipX` or `FlipY` is not 0 is written in a frame
    of its own: its path is the one drawn, and the rows of its route ride in DiaCraft's data. A group is written by its members,
    its own turn and flips in DiaCraft's data.
  - What the markup does not say (rows that read back as others, the rounding, a picture's turn and flips) goes in DiaCraft's
    data. An undo before a save leaves the file as it was. An undo after a save is a flip back, written the same way.
  - A connector glued to point 1 or 3 names the point the file numbers for the flips. Connection points come back as the
    session has them: where the markup would read a point elsewhere, the points go in DiaCraft's data.
  - That covers any point of a polygon, polyline or path, and a way out that is no direction along the page's axes.
  - A flip of a polygon, polyline or path the file turned, glued at a standard point, is refused in the words of a turn.
    Written as a custom shape, its standard points are on its frame in LibreOffice, and the connector would end elsewhere.
  - A Save As to `.odg` of a drawing that is not the opened file follows the same rule for points and refusals. A flip of an
    upright outline, and a flip alone of a turned one, save.
  - One limit remains in LibreOffice, with no refusal. A resize of an outline the file turned ends a connector at a standard
    point 0.15 to 0.30 cm off. DiaCraft reads it right.
  - **Elements with no place for a mirror.** A caption keeps its element, `draw:caption-point-x` and `-y` mirrored in its
    frame, and its flips in DiaCraft's data. A dimension line with one flip on the page is written from its second point to
    its first.
  - A frame that holds an image, an image map or a contour beside its text box, or shows nothing, keeps its element. A 3-D
    scene takes a mirror along its camera's axis as the last term of its `dr3d:transform`, and a flip back takes it out.
    LibreOffice shades mirrored faces dark.
  - A connector glued to a caption, such a frame or a scene names the file's point on the side of the page that its row faces,
    after the flips. A caption and a scene stand upright in the file, so there the turn counts too, a group's with their own:
    as the nearest quarter turn, and half way between two as the lower one (45 degrees as none). A frame says its turn itself.
    So does a caption that another program turned with `draw:transform`, as long as no more than its flips and its place change.
  - A flip of an element written empty (`<draw:rect .../>`) is saved with a text, title or description given in the same save.
  - A turn or resize of a plain element whose `draw:transform` flips it writes its frame whole as `scale (1 -1) rotate (...)
    translate (...)`.
  - An outline with a `NURBSTo`, a spline, a turned elliptical arc, a turned ellipse or an infinite line is written as follows.
    A spline of degree 1 to 3 with equal weights is exact, and any other is fitted cubics. A turned ellipse is four cubics,
    and an infinite line is cut at the page's edges.
  - **A flip of an embedded object or a table rides in DiaCraft's data.** Its frame says none, because no program draws
    an object mirrored.
  - **Refused in words:** a flip of a form control (the words say to undo it, or to save as `.diacraft`), and a flip of a shape
    whose outline no path can say.
- A drawing opened from an `.odg` is saved in place after a connector's glue changed. That covers
  `connector.reconnect`, `connector.reverse_ends`, an end dropped on or taken off a shape, a glued shape moved or deleted, and
  the undo of any of them.
  - Connections are matched by the elements they join, so a save that numbered the file's elements again is no change.
  - An end names its shape by `xml:id`, else `draw:id`, else an id the writer gives it once for the page. The glue point is the
    number the shape has for it: the standard points by their map, beside one flip as the reader numbers them, a custom
    shape's own and listed points, and `diacraft:glue="own"` from four on.
  - An end glued to the whole of a shape names no point, and LibreOffice places it. A free end loses both attributes. The ends
    and the path go as for a connector that moved.
  - The cells of a glued end are not carried in DiaCraft's data: the reader rebuilds them from the glue.
  - **A connection the markup has no place for rides in DiaCraft's data**, on its page. It is one of an end or a shape held by
    a guide, of a shape glued by its side, of a second place of one end, or of a shape the page does not hold.
  - Read again, the page has every row with its cells and parts, and a guide moves what is glued to it.
  - The save counts those that tie two shapes of a page (`glue_by_data`), because other programs show each shape where it is
    and do not hold it there. A flat drawing has no such data: it leaves them out and says so (`glue_left_out`).
  - A row that names no part is the glue its cells say, as in a VSDX file, and comes back without the part.
  - A formula of a glued end that is not the glue's own, such as the pin of a shape, rides in DiaCraft's data too.
  - One whose shape another program moved or took away is left out on opening, with one warning
    (`diacraft_connection_ended`).
  - **A line of the file that is glued to a shape is saved as a connector**, because a `draw:line` has no attribute that names
    a shape. Its element becomes a `draw:connector` of the type `line` where it stands. A line that its `ObjType` makes a
    connector gets no type where DiaCraft routes it round corners, so that other programs bend it too.
    - It keeps its name, ids, layer, style, title, description, events, words, place in the order and group, and what
      DiaCraft does not know of it.
    - It stays the straight line between its ends, and no command or save routes it. Its flat ends, the place of its words and
      its own connection points ride in DiaCraft's data. In another program its words can stand upright and not along it.
    - An end glued and taken off again before a save leaves the line as it was. One taken off after a save leaves a connector
      with a free end.
    - An end of a connector that is glued to such a line is written at its place, with the glue in DiaCraft's data.
    - A file of ODF 1.0 or 1.1 has no place for a connector's path. Its two ends say the line.
  - **Refused in words, with nothing written:** a dimension line of the file glued to a shape (`draw:measure` has no attribute
    for it), and an end glued or unglued on a line that the file holds as an outline (`draw:polyline`, `draw:path`). So
    are a shape that is not the first holder of its name on the page or whose name is empty, and a formula of its own on a
    glued connector end whose glue did not change. An error beside the value is no formula. A formula on a free end rides in DiaCraft's data.
  - **Two shapes of a page that share an id**, as another program can write them. The connectors of the file mean the first of
    them. A save that changes the order of the page keeps each connector on its shape.
    - Where another shape with the id would stand first, that shape is given an id of its own, which is free in the whole file.
      An animation of the page keeps its shape too.
    - Something else can hold the id: an attribute of another program, a link into the drawing or the metadata of the package.
      DiaCraft cannot tell which shape it means. The save of a connector glued to the shape is then refused in words.
  - **The file made is read again**, and each glued end is held to the model's glue; a save that would number a point
    otherwise is refused.
  - A connector glued to a point the shape's rows hold and its file does not declare, as doubling adds, is saved naming the
    point's number. The point is written as a glue point of the file ([connection points](draw.md)).
- A connector of the file glued to a shape an undo put back (a delete of both ends, a save, then the undo) is
  saved with the shape and the glue.
  - `connector.style` with no `ids` changes the page's own cells, which DiaCraft's document file carries: it is saved and says
    nothing of the page. A curved connector is written.
- A shape of an `.odg` that a formula, a connection, a comment, a data link or an issue of Check Diagram names
  keeps its `ID` through a save into the file. The reader numbers a page's shapes by their place, so a shape put or taken away before
  a named one moves its number.
  - The save writes the number where the reader takes it: `diacraft:id`, with `diacraft:version`, on the shape's automatic
    style, copied for that shape alone when another shape shares the style. A group's `id` goes in its entry, with `nth` where
    its name is not its own.
  - It is written for each shape of the file that a formula of an added shape names: a lane put in a structure from the file,
    a shape dropped into a container, a callout for a shape of the file.
  - It is also written for the target of each added connection, and for each named shape whose number the save moves.
  - A shape a comment, a data link or an issue names gets it too when the save moves the places of its page. A data link also gets it
    when the file would read the shape under another number.
  - A flat drawing cannot name a group, so a comment on one is saved as a comment of its page (`comments_on_groups`).
  - The file made is read, the shapes it numbers otherwise than the session are found, and the save is made again with their
    numbers, at most four more times. A save that moves no place and names nothing anew writes no number.
  - **Refused in words:** a formula, a data link or an issue that names a group of a flat drawing whose number the save would
    move. LibreOffice drops the attribute on a save, and the reader then numbers the shapes by place.

### Groups in an `.odg`

- A group that is read takes the marks that routes need, where it holds no `ObjType` of its own. Only
  DiaCraft's document file in a package holds them.
  - A group with a placeable or glued member takes 8, as grouping marks it: routes go
    round its members. When a connector is glued to such a group too, it takes 9 and stays one obstacle.
  - In a flat `.fodg`, which has no place for a mark, a group that a connector is glued to takes 1, as gluing marks it.
  - The check after a save names no difference for these marks.
  - A save writes nothing for the 8 or 9 of a group with no name of its own: its element stays as it was, and takes no name. A
    named group holds its mark in DiaCraft's document file.
- A group of added shapes is saved as a `draw:g` holding its members, placed on the page by the groups round
  them, with no `draw:z-index` on a member. It reads back as the session's group, and is saved again as no edit.
  - **A turned or flipped group is written.** Each member is written at its pose on the page, and the group's figure or words
    in its face at the group's pose. The group's page turn and flips go in its entry as `turn="a fx fy"`, beside `box` and
    `frame`.
  - Read again, the group is turned or flipped with its members' own cells. A face another program turned turns the group.
    Without the entry or a face, the group is the upright box of its members.
  - A turn with no place in a package's entry (a group whose name is not its own) is keyed by its place. In a flat `.fodg` it
    rides on the group's own automatic style. A group is written as its members with the note `group_frame_not_kept` only
    when its frame is not numbers.
  - A flip of a group of the file, in a save into that file, is written by its members. **Still refused in
    words:** a picture whose page flips are on, and a text on a group whose frame is not numbers.
  - **A group's own text is written in its face:** one more member on the group's frame. It is the custom shape of the group's
    figure, or for a group that draws none, a custom shape with no fill and no line whose style says `diacraft:face="text"`.
    It is first when `DisplayMode` is 1, and last otherwise.
  - The face holds the words the group shows (an instance's own, or its master's) with their runs, paragraphs, lists and fields.
    The text block is the face's text area, and the margins go on its style.
  - DiaCraft's data of the words rides on the face's style. So other programs draw the words in place, and DiaCraft reads them
    back as they were while their characters and their look are the ones written.
  - The words of a group of the file keep their paragraphs as the file has them until the words are changed. So a group that is
    moved, turned or given another fill keeps the links, the bookmarks and the bold type of its words, also in other programs.
  - A group of the file whose text changed has its face written again. One that gained text gets a face, and one that lost it
    loses it.
  - DiaCraft folds the face back into the group, with or without an entry, taking the markup's words when another program
    changed them. A group whose entry keeps no frame takes its face's frame. A group with two faces folds the first and reads
    the second as a shape, with a warning.
  - **A group's frame is judged against the box of its members**, at a millionth of an inch or a billionth of the group's
    largest length, whichever is more. A group of members turned by any angle is the box, and is written with no note.
  - A group whose frame is not that box is written as its members, with one note for each such group naming it and its page.
    Such a frame is held by `LockCalcWH` after a member moved out, has a margin, or has a pin set away from the middle.
    A resize of a group with a member set to Reposition only can make one too.
  - A group in a group is judged by the box of its leaves. A group of the file that a save changed something under is judged
    the same way. A connector glued to the group itself is named in the note, because its end stays where it was in the file.
  - **DiaCraft's document file keeps such a frame** for a group whose `draw:name` is its own on the page and that no connector
    is glued to. It keeps it too for a glued group whose frame is still the box with only its local pin elsewhere, such as a
    UML classifier's at its bottom-left corner.
  - The entry holds the members' box in the frame (`box`) and the frame (`frame`: the width, the height and the local pin). A
    save gives such a group a name of its own, as it gives one with data (below), and gives no note for it.
  - The reader puts the frame over the box while the members' box is the size it was written beside. That is within 0.0008 inch on
    paper or a billionth of its larger length, whichever is more. A group turned off the quarter turns has 1.75E-4 of that length
    more. Another program writes its lengths on a grid of a hundredth of a millimeter, so a group that it only saved again
    keeps its frame and its turn. LibreOffice moves the members of some flipped groups farther than that. Such a group reads
    as the box of its members, without the flip of the group. A group another program moved whole keeps its frame. One whose
    member another program moved apart reads as the box. Each box read in place of a kept frame has one warning
    (`diacraft_group_frame_stale`).
  - The markup holds no frame of the group, so other programs read it as its members' box, and the figure below when it draws
    one.
  - A group with no name of its own, an upright, unflipped glued group whose frame is not the box, and every upright group of a
    flat drawing keep the note.
  - **A group's own outline is no edit of its element:** its `Geometry` rides in its entry, so a resize of a group of the file
    that draws a figure of its own is saved.
  - **A group that draws a figure of its own is written with one more member:** a custom shape on the group's frame. Its path
    is the group's `Geometry`, with its master's merged in. Its automatic style says the group's fill, line and shadow and
    carries `diacraft:face="1"`.
  - **The shadow of the figure is the one the group shows**, its own, its master's, a style sheet's or of the page's default
    type. An inner one is written hidden, as a shape's is ([the markup of an `.odg`](format.md)).
  - The figure member is first when `DisplayMode` is 1, and last otherwise. A group whose `DisplayMode` is 0, or whose outline
    is rows no path can say, has none.
  - The figure member has the group's layer, no name and no id, takes a number among the page's shape elements, and is no shape
    of the model. A group with an entry is read by it.
  - A group with no entry, from a file another program saved without DiaCraft's document file, takes the member's frame, its
    `Geometry`, and the fill, the line and the shadow its style gives. A text on it is not read, and the reader says so.
  - A save writes the figure of a group of the file again, in its place, when the group, a group round it or the page changed,
    or when its master, its style sheet or its page gives it another shadow. A figure that moves between first and last is
    taken out and written anew.
  - A save writes a figure for a group of the file that has none once the group changes, and takes it out when the group draws
    none. A save that changes nothing of the group leaves it as the file has it.
  - **A picture that is a member of an added group is written where the group's map puts it.** An added picture that holds
    members is refused in words.
  - **An added line or connector that holds members** (a block arrow, a bus) **is a group in the file.** Its entry holds its
    two ends, their formulas and what each is glued to, and its frame. The save says how many such groups a page has and how
    many of their ends are glued (`line_groups`), because other programs show what they draw and not their ends.
    - The entry also holds a turn that a formula of the group's master gives, so the arrow turns with its ends when the file is
      opened again. A save after an end was moved writes the turn and the length together.
  - A line may hold a turn of its own while its pin follows its ends, as a junction or a pair of fan blades does. It keeps
    that turn in the file, also where the ends happen to say the same.
  - A shape or a group whose `Width` or `Height` is 0 or negative (a line drawn to the left, a flat arrow) is drawn on a
    frame of the same middle with sides above 0. DiaCraft reads its own sizes back from its data in the file.
  - A line in a group keeps a pin or an angle that its two ends do not say, until another program moves an end.
  - **A group whose last shape is deleted stays in the file, empty.** Nothing in the file's own markup says where it is, so its
    entry holds its frame, and the group comes back in it. A group round it is measured without it.
  - An empty group that has no such entry, as in a file another program wrote, is no shape of the drawing. The open says so, and
    a save into the file keeps it. When another program puts a shape in the empty group, that shape says where the group is, with
    the warning `diacraft_group_frame_stale`.
  - A flat `.fodg` has no entry. The save leaves the empty group out and says so: "1 empty group was left out: a flat file cannot
    hold it" (`empty_groups_left_out`). An end that was glued to it stays where it is, glued to nothing.
  - A group with words or a figure of its own whose last shape is deleted is written as the plain shape it draws, with the note.
  - **A part that a shape leaves to its master is in the file too.** A shape of a `.vsdx` drawing need not list every part of its
    master, and its page shows the master's. The file has an element for each such part, where the page shows it, so other
    programs show the whole group. The group's entry marks the element (`from-master`). DiaCraft makes no part of it, so the
    shape still leaves the part to its master. A flat `.fodg` gets no such element.
  - Read again, it is the same one-dimensional shape. An end that another program moved with its group stands where the group
    has it in the file, with no glue and no formula, and one warning says so (`diacraft_group_ends_moved`).
  - A group's own cells beyond its frame, its sections, its `ID` and its link to a master ride in `group` entries of
    DiaCraft's document file. A group that a formula or glue names has an entry for its `ID` alone.
  - An entry is **found by the group's `draw:name`, which is unique among the page's groups**. A group made in DiaCraft with no
    name is named `Group_<ID>` (`Group_<ID>_2` when a group of the page has that name) in the saved copy, and its entry has no
    `nth`.
  - **Of the groups of a page that share a name, one keeps it**: the file's own, or else the first added one from the back.
    Each other added group is written as `<name>_<ID>` (`<name>_<ID>_2` when that is taken), and its entry says the name it
    was given (`given`). DiaCraft reads the given name back, and a later save writes the same names. Another program shows the
    written one.
  - A flat `.fodg` has no document file, so the groups of one name keep it there.
  - **A group of the file that holds no data of its own** has no entry to find, and is written with no name, as the file had
    it. That is a group with no cell beyond its frame, no section but that of its title and description, no named `ID`, no
    master link, and only the four standard connection points.
  - An entry for a group with no name, an empty one or a shared one says its place among the groups of that name in `nth`,
    always, the first too. It keeps no `ID` alone.
  - Such an entry is written only when the file holds it, or holds it for the same group at another place. A save that moves a
    group among the groups of its name, by a regroup, a delete or an added group before it, writes the entry with the changed
    `nth`.
  - **A group of the file that is given data, a layer say, and has no name of its own is named as an added one is.** It is
    `Group_<ID>` when it has no name, and `<name>_<ID>` when another group of the page has its name. So no program that reorders,
    adds or takes away groups moves a group's data to another.
    - Only the start tag of that group changes. Of the groups of one name, only those given data take another, and when all of
      them are given data the first keeps it.
    - A shared name is read back as the name the group had (`given`). A group that had none is read back as `Group_<ID>`.
    - In a Save As `.odg` of a `.vsdx` or `.diacraft` drawing, this holds for each group that came from an `.odg` and has data
      or a master link.
    - A title or a description needs no name: a save writes it on the group's element, as it does on a shape's.
      A group that stands for a master's keeps it in its entry as well.
  - **That refusal has words of its own, and none of them says to undo.** It names the group (`the group with no name numbered
    2 on the page "Page-1"`) and says nothing was written; for a flat file it says so.
  - It gives three ways out: name the group, put its data on a shape beside it, or use Save As to save the drawing as a
    `.diacraft` file, which holds it.
  - **The rename of a group is saved as any edit is.** The save writes it in the group's element, where other programs read it,
    and writes the group's entry under it. So a nameless group that is named can be given data, in the same save too.
  - A name that an undo takes away is taken out of the element. A group that has a look or data by then is named `Group_<ID>`
    in the file, so that its entry is found.
  - A group that is given the name of another group on its page, as one inside another group can be, is drawn as `<name>_<ID>`
    when one of the two has data. Its entry says the name it was given.
  - **The rename of a master is saved too, and its instances go on standing for it.** The rename gives each instance
    the name of the master. A group's element has room for its first name alone, so the file opened again shows an instance
    that is a group, a BPMN task say, under the name it had before. One that is a single shape keeps the master's name.
  - The cause is the group's, not the last change. A second save, a save after another shape moved, and the undo of that move
    leave it as it was. The words are short and cut the page name at 40 characters. The window shows the first 1,000
    characters of a refused save.
  - **A group with no connection points says so in its entry**, because the reader gives every group the four standard rows. The
    group comes back with none.
  - A line or connector with none says the same on its own style. A segment's outline that holds a flag of its own (`NoFill` 1,
    as `connector.add` makes it) is carried whole. A group with no key of its own gets no entry for its connection points
    alone, and comes back with four.
  - **What a group's own markup gives it is no data of DiaCraft's.** A nameless group of the file whose data is still what its
    markup gave it (its graphic style, `draw:style-name`, and its glue points, `draw:glue-point`) needs no entry, because the
    reader builds that data again.
  - So a save that rewrites the document file for something else, such as a window setting turned, is no refusal. It keeps the
    item of the group's VSDX data ([the `.diacraft` format](../diacraft-format.md), 7.3). The same group given data in
    DiaCraft is still refused.
  - **Words are no such data.** A nameless group of the file can be given words, in bold or another look, and saved as often as
    a person likes. The words and their look are on a shape that the file holds for them. When the words are deleted and
    their look stays on the group, the save is refused, because no shape holds the look then.
  - **A group that is cut and pasted, or copied, is written anew.** Its entry then holds the fill, the line and the connection
    points that the markup of the first one gave it, also when both have one name.
  - **A group with a name of its own keeps the unit it shows its size in.** With words it is measured by the shape that holds
    them, and without by its first member. Its entry names the unit where that would be another.
  - **This is judged up to a save's rounding.** A cell value within a trillionth of an inch and of its own size is the same
    number, so a moved nameless group with glue points of its own saves again.
  - The cached value of a formula cell is not judged for a group whose entry is left out, because the reader makes it again, so a
    resized group saves too. A name, a formula, a unit, a place and every other attribute must be equal.
  - **A group of the model is the file's by the element it is in, never by its `ID`.** A shape put last, taken out or added in
    a save changes the `ID`s the reader gives the shapes after it. The save's two indexes say which element each shape is.
  - The reader reads the entries before the pages. An entry no group of its page takes, because the group was renamed or taken
    away in another program, is warned of once (`diacraft_group_unclaimed`). A page that has none is warned of
    (`diacraft_group_unknown`).
  - **An entry with no `nth` binds to a group only while exactly one group of the page has that name.** Else it is left unread,
    with one warning (`diacraft_group_name_shared`). The `ID` of an entry no group takes is given to no other group of the
    page, so a formula that names it reads no shape.
  - A copy of a group that holds an object has an object of its own, as a copy of an object on the page has. A member the file
    holds, put into the group, moves into it with its object.
  - A group dropped from a master of several shapes carries its links to the master (`master`, `master-shape`) in its entry,
    and a file read again has them. A saved group can be moved, given data and deleted.
  - **A shape of the file can move into or out of a group.** Group, Ungroup, Add to Group, Remove from Group and an added shape
    put into a group of the file are saved into the file.
  - **A shape of the file can become a group**, as a data graphic made of items makes it (`data_graphic.apply` with `graphic`, and
    `data.link` with one). The save writes the group where the shape stood, with the shape's outline and words, and its
    connectors stay glued. When the graphic is taken off, the shape is plain in the file again.
  - **An arc, a curve or a figure along a line in a group is written as the outline it draws**, as one of the page is. It is a
    `draw:path` or a `draw:polyline` on the page, in groups of groups too, turned and flipped as the groups round it are. Each
    of its connection points is a `draw:glue-point`, and a connector's end on one names it.
    - DiaCraft measures the group by the two ends of such a line and not by its outline, so the group and its members read back
      where they are.
    - DiaCraft 0.3.0 wrote the line between the ends in a group. That element stays while the member is as it was, and an edit of
      the member gives it the outline.
    - When another program moves the group, or the figure in it, the figure moves with its ends. When one turns or reshapes the
      outline, the file's own shape is read.
  - Each element of the file moves whole into the list that holds its shape (the page or a `draw:g`). It keeps its bytes: its
    name, layer, styles, text, `xml:id` and `draw:id`, kept attributes and children, and its position.
  - What changes is `draw:z-index` (none inside a `draw:g`; a page whose top-level shapes carry it is numbered again), the
    formulas in DiaCraft's data, `diacraft:id` when a named shape's number moves, and a position the same save moved.
  - A group whose last member is deleted is written as the shape it draws, and as an empty `draw:g` when it draws nothing. When it
    holds shapes again, by an undo or by Add to Group, the save writes a `draw:g` in the place of that shape.
  - A group taken apart loses its tags, title, description, face, entry, and its automatic style when nothing else names it. A
    hyperlink round the group goes with it, and a hyperlink round a member moves out with the member. A connector keeps its
    element and its glue.
  - **Refused in words:** in a flat `.fodg`, a regroup that would move the number of a group that a formula or a connection
    names.
  - **A flat drawing keeps none of a group's own data**, because it has no document file. User cells, Shape Data, its own
    connection points beyond the markup's, and any other cell or section the markup does not give a group are refused in
    words. A title and a description are written on the group's element.
  - The words name the group, say a flat file keeps none of it, and hold no "Undo"; nothing is written. The data goes on a
    shape beside the group, or Save As writes a `.diacraft` file. `edit.undo` takes the data back, and the save is then no
    edit.
  - In a flat drawing, what the markup gives a group, a group moved or resized, data on a member, and an added group that holds
    none are saved as in a package. A master link is refused as in a package. A group made in DiaCraft comes back from a flat
    file with the four standard connection points.
  - A group that the flat file gave a fill and a line keeps them when Undo brings it back after a save took it out. A copy of
    it has them too. The save writes them as the group's own style.
  - A Data Flow's label is written as the text of its connector, with its place carried, and the route of a connector that
    moved is written again.
- A group read back from an `.odg` keeps its size and place formulas, and so do its members.
  - A group's own `PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY`, `Angle`, `FlipX` and `FlipY` that hold a formula,
    its own or its master's, ride as cells in its entry, formula and value.
  - A group of the file whose local pin gets such a formula is saved in place, as an item of a data graphic is when it is drawn
    again with an offset. A local pin set to another number is refused in words, as a formula put on its pin alone is.
  - The reader puts each over the cell it rebuilt while the value agrees. A length agrees within 0.0008 inch on paper or a
    billionth of the group's largest length, whichever is more. Where the group is turned off the quarter turns, it agrees within
    1.75E-4 of that length more. For the formulas of a member group, the group is the one round it. An `Angle` agrees within a
    billionth of a radian, a flip exactly. Else the reader keeps the rebuilt cell without the formula and warns once
    (`diacraft_group_frame_stale`).
  - A member at any depth keeps every formula of its frame and pose cells, its own and its master's, on its own style. The
    reader gives it the markup's value before it judges the formula. A member another program moved or resized loses that
    formula, with the warning `diacraft_stale`. A `Width` or a `Height` is the same within 0.0008 inch on paper or a billionth
    of the side, so a member that another program only saved again keeps the formulas of its size.
  - A member that another program turned or mirrored keeps that turn or mirror. Where a formula of its master gives another, the
    cell has the file's number and no formula, so that a move or another page does not turn it back.
  - The same holds for every member of a group that is read upright because the turn kept for it does not fit its members.
  - **A shape of another program's file that is grouped in DiaCraft keeps its numbers in the file.** The session ties it to its
    group, and the save leaves its element and its style byte for byte. A shape DiaCraft made, in this
    session or in an earlier one, carries its ties.
  - A flat `.fodg` takes no added tie of a shape with no master, because it cannot keep the `ID` of the group the tie names. The save
    writes the numbers and is not refused.
  - **Every group keeps its frame:** a glued group, one keyed by `nth`, and one in a flat `.fodg`, whose `box`, `frame` and
    `turn` go on its automatic style (LibreOffice drops them on a save).
  - So a reopened org chart position widens its parts, a UML class grows with its compartments, a page design follows the
    page's size, and the check after a save names no frame formula lost.
  - A frame that is not numbers, or is past the reader's limits, is written as its members with the note
    `group_frame_not_kept`. Other programs draw the members where the markup puts them, and end a connector glued to a group
    on its members' box.
- A group of the file whose members are all made again is written anew where it stood. Examples are the
  Planting Key when it shows other parts, a position after `orgchart.change_family`, and a group after Change Shape
  (`shape.change`).
  - The engine flattens it as an added group. When it needs a key, it is named by an `ID` it keeps, the same at every later
    save: `Group_<ID>` when it has no name, and `<name>_<ID>` when another group of the page keeps its name.
  - What names the group by its `ID` follows it. A connector of the file glued to it is glued to the rewritten element, and a
    comment on it stays on it. Containers, formulas, hyperlinks and layers are as they were.
  - Another program's nameless group that holds no data stays nameless. **Still refused:** a shape added to a group of the
    file that keeps one of its own members.
- A classifier list is a group of its parts, with its items beside it.
  - Its local pin at its bottom-left corner is kept in the group's entry, glued to or not. So the file reads back with the pin
    as two lengths of 0, not `Width*0` and `Height*0`, and the save says nothing of the frame.
  - An `.odg` has no list. A UML Class, Interface or Enumeration (its four header parts) is written as a `draw:g` of the parts,
    its name in the group's face, and each Member and Separator as a shape of the page. LibreOffice Draw shows a group and
    free shapes.
  - DiaCraft's data beside the shapes holds the list's `Relationships`, its `User` rows, each item's tie, and the formulas by
    which a part follows its group (the master's `GUARD(Sheet.<group>!Width)` and the like), naming the group's own `ID`.
  - A classifier made in DiaCraft, saved in place and read back, shows its name and saves again as the same bytes, and its
    parts follow a resize. A Member's height stays its master's `TEXTHEIGHT` formula, so after a reopen a Member fits its
    words.
  - The name becomes the group's own text on reading. A program that saves the file again may drop DiaCraft's data: DiaCraft
    then reads a group and free shapes, and nothing is laid out. The reference app's own form comes back the same.

### Tables in an `.odg`

- A table that is the first child of its frame is drawn from its cells. It is a group that
  holds a rectangle for each cell with its fill and words, then a shape for the lines of each look. The group keeps the
  frame's place, name, `ID` and glue. [Shapes commands](shapes.md#a-table-of-an-opendocument-drawing) says what can be done
  with it.
  - At opening, each row takes what its words need, measured with the fonts at hand. An empty cell needs one line of its own
    letters. The height of the frame is shared over the rows, first to those whose words need it, as the program of the file
    does. Words that need more than the frame make the table grow downwards, and its top left corner stays. A cell over
    several rows gives what it lacks to the last of them. Opening is no edit.
  - In a table that is lower than its rows say, a cell over several rows can lack height all the same, by no more than what
    the rows before its last one shrank by. It gets that height when the table's size changes, or when a table with changed
    words is saved and opened again. A cell of one row has the height that its words need in every table of up to 99 rows.
  - A save with no change of its words writes the file's own table and its picture. A drawing with no edit is saved as the
    file's own bytes.
  - A save of changed words writes them into the cells of the file's table. Bold, size or colour on a whole cell counts
    as a change of its words. Only the changed paragraphs change. The small picture beside the table is taken out, and the
    program that opens the file draws the table from its cells. An undo that gives the table every word it was opened with
    puts the picture back at the next save. A change of the table's size writes the frame's width and height as the table is
    drawn, and the picture stays.
  - A field put into a cell, such as a page number, a date or a shape's data, is saved in an `.odg` as the characters it shows.
    The save says that DiaCraft keeps the field in its own data in the file, as it does for a shape. In a cell
    that is not so, and the field is plain text when the file is opened again ([gaps](../gaps.md) F524). A `.diacraft` file keeps
    the field. A field that the file itself has in a cell stays.
  - A save writes the heights of the rows when a word or the size of the table changed and one of these holds. A row grew
    by its words. A change of size was laid out from rows as they were drawn. The size changed and the file states no height
    for one of its rows. The file, with its changed words, its earlier heights and the height of the frame that the save
    writes, would be drawn with other heights than the table has on screen. A change of the drawing scale is a change of the
    table's size. For a changed cell over several rows that starts in the first row, the file states the last of those rows
    as high as the program of the file draws it.
  - A table stays the object of its frame, shown as the picture the file has for it, when it has no row or cell, or more than
    5,000 places. So does one past 20,000 places in a drawing. The open says which limit it passed.
  - A table or a drawing element inside a cell is not drawn. A cell with a gradient, hatch or picture fill is drawn in its
    fill color. The file keeps all of these, and the open says so.
  - A `.diacraft` file and a VSDX file hold the table as its group, with the file's table beside it, so an `.odg` saved from
    either holds the table again.
  - A save after a table's width changes writes the width of each column that stated none, so the table opens as wide as it
    is shown.
  - A table that is written anew takes the changed words with their links, and gets row heights and column widths where
    opening would find other sizes than the drawing shows. That covers a copy, and a table of a `.diacraft` or VSDX file
    saved as an `.odg`. A link that cannot be written is named in a warning.
  - LibreOffice Draw turns only the lines of a turned table, and not its fills and words. It shows a flipped table unflipped,
    and the flip rides in DiaCraft's data. DiaCraft turns and flips a table whole.
  - A table whose cells' places or looks another program changed is saved as an ordinary group, and the save says so. A table
    with no name becomes a group named `Group_<ID>`. When the program changed only words, they are written into the table.
  - A `.vsdx`, `.drawio`, `.svg` or `.pdf` file shows the cells, lines and words of a table.

### What an `.odg` save refuses

- **A refusal says, in words of its own, what was done and what to do next, and the log has the exact cause.** Nothing is
  written and the session is as it was (`EngineError::Failed`). The window shows it as its banner, the CLI prints
  `step N (file.save): ...`, and the MCP server returns an `isError` result. The cases are:
  - an outline edited in a shape of the file that no path can say, and a text edit lists;
  - a line of the file that is bent while it has a fill, that a cell hides (`Geometry1.NoLine`, `Geometry1.NoShow`), or that
    is level or upright and stops short of its end, because no element for a line says that;
  - in a flat `.fodg`, a regroup that moves the number of a group a formula or a connection names;
  - a page whose `draw:z-index` values repeat, when an added shape or a reorder cannot be read back in the model's order;
  - a copy of a form control, of a text box that holds an embedded object in its text, or of an object one of whose files the
    drawing lacks;
  - a text set on a picture that DiaCraft does not draw, or on the picture of an embedded object, whose image holds words
    another program wrote, because they would be lost;
  - a dimension line of the file glued to a shape, and an end glued or unglued on a line that the file holds as an outline;
  - a formula typed on the end of a connector that is glued to a connection point its shape does not have. The words say to pull
    the end off the shape and glue it again;
  - a comment on a background page, and a background page that was renamed;
  - the flips refuses, and a carriage return in a comment.
- **A refusal for something of one shape names it.** Examples are an outline no path can say and a text cell whose formula has
  no value. A second sentence names the shape and its page, counted from 1 ("It is shape 3 on page 2"). Where one cell is the
  cause, a third names it as a formula spells it ("The cell is Geometry1.NoLine").
- **A refusal says the way out.** A refused save into the opened file says "Undo the change (edit.undo) to save, or use Save
  As to save the drawing as a .diacraft file, which holds it", and the undo is followed by a save.
  - A refusal that the undo of a style sheet caused says to redo. The one for a group with no name that holds data has its own
    words and no undo.
  - A file written in a way that the change cannot be added to asks for no undo. It says to Save As a `.diacraft` file, from
    which Save As writes another `.odg`. A fault in DiaCraft itself says so, and that a `.diacraft` file keeps everything.
  - A refused save of a drawing that is not the opened file asks for no undo, but for its size (below). It names a
    `.diacraft` file, a VSDX type, or taking out what an `.odg` cannot say.
- **A refusal for the work or memory of a save says one reason.** It reads "as an .odg this drawing needs more work or memory
  than a save may take, and about 5,000 BPMN tasks are the most that one file holds". It gives no count of the drawing. Only
  when the drawing has a change to take back does it add "undo the change (edit.undo) to save as an .odg".
- **A drawing that is too large for one file is refused as "larger than a save can take".** Each part of an `.odg` holds at
  most 256 MiB. The save counts the words, styles and table rows that it writes, and stops when they pass that. The log names
  what was counted.
- **A picture's words are written in its image.** LibreOffice Draw shows them over the picture, and DiaCraft reads them back
  as the picture's text, with their formatting. DiaCraft shows the words another program changed there. It keeps the words of
  a picture that another program made as they are, and does not show or edit them.
- **The words of an object frame ride in DiaCraft's data**, of an added one and of one of the file whose words changed. The save
  warns that other programs do not show them (`object_words`).
- **A picture that came from the file can always go back into it.** A copy of one, or one that an undo brought back after a
  save, is written also where an inserted picture is refused:
  - in a file with a broken picture link, and in one whose `styles.xml` is in UTF-16. The copy names the entry that the file
    has of the picture;
  - when the picture would shrink past the ratio a package may have. Its entry is then stored.
- **A frame of several pictures keeps them all.** DiaCraft shows one of them. A copy of the frame, and a frame that an undo
  brought back after a save, have the others too, before and after the one shown as in the file.
  - Each has its attributes and its entry of the package. The entry has the name it was read from, or another where something
    in the file has that name. A flat `.fodg` holds the pictures in its markup.
  - The first PNG after an SVG, WebP or TIFF picture is the one that stands for it. It is written once, as DiaCraft writes it
    beside such a picture that a person inserts, and the note of the save counts the element that the file had.
  - A picture that is gone from the drawing is left out, and the note of the save counts it. This can be one that another
    shape showed and that was deleted with that shape.
- **A group and a line keep the connection points that the file gave them.** A copy, and a shape that an undo brought back
  after a save, have the `draw:glue-point` elements of the file, with their numbers and attributes. A connector names a point
  by that number.
  - An element that says another place than the shape's point has is written anew. One whose point was taken away in
    DiaCraft is left out.
  - A rectangle, an ellipse, a text box and a polygon come back as custom shapes, which list their points in their geometry.
    The points that a connector has of its own come back in DiaCraft's data alone, and the note of the save counts the elements.
- **A picture needs no drawing to be written.** One in a format DiaCraft does not draw goes into the file with its bytes.
- **Two shapes of a page with one `ID`** (a VSDX file may hold them) **get their own when the drawing is saved as
  `.odg`.** The first shape keeps the `ID`, and each later one takes a free number. The save says how many
  (`shape_ids_given`), and the session has the same numbers as the file.
- **A shape with two sections of one name** (two `Character` sections, say) keeps both, in their order.
- **How much a file holds.** One `.odg` file holds about 5,000 Tasks of the BPMN stencil with their flows, and fewer when they
  have long texts. It makes no difference whether the page is drawn, copied or opened from a `.bpmn` file. The save of a
  larger page is refused with the reason above.
  - The limit is the memory that a save may use, 2,766 MiB. A save reads the file it made beside the drawing, to note where the
    members of a group stand and to check the file. A drawing for which that read has no room is not saved.
  - An open may take 20,000,000 items, where an item stands for 64 bytes of the drawing in memory. A Task with its flow takes
    3,250 to 3,800.
  - DiaCraft's data in the file names each outline of a Task that is its master's, and does not repeat its rows and formulas.
    It names the formulas of the places and sizes of a Task's members in the same way.
  - An open holds a formula or a row once, however many shapes of the file say it.
  - A shape that carries its whole geometry takes more room. Each member of a Task does so in a flat drawing (`.fodg`). A Task
    that is moved, resized or changed in an opened `.odg` takes no more room than before.
  - A `.vsdx` drawing of 12,000 shapes that take their outlines from masters is saved, single or in a thousand groups. One of
    tens of thousands of shapes that hold formulas or outlines of their own can pass a limit. It saves as a `.vsdx` or a
    `.diacraft` file.
  - Outlines of polylines, and of rows that hold lengths, are paths in the file for as long as an open has room for them. Those
    after that are rectangles for other programs, and the save says how many (`outlines_over_budget`). DiaCraft's data keeps
    each, and DiaCraft shows it as it is.
  - The save counts the rows of these outlines before it writes them. Curves, rounded corners and sections whose fill is written
    apart from their lines take more of an open than it counts. A drawing with more of them than fit has a rectangle for every
    such outline, also where a part would fit.
  - A save past the limit writes nothing and says the reason above. The types of file that take the drawing stand before these
    words.
- **A curved connector is written.** Its spline is written as the cubic pieces that draw it,
  which a curved draw.io connector opens as too, and its own rows are carried. A curve of one straight leg is written as that
  line. So `connector.add` and `connector.style` give no `warnings` for it, as for every master of the built-in stencils.

## draw.io files

`file.open` reads a draw.io file, and the window, the command line (`convert`, `export`) and the MCP server reach it through
that command. A draw.io file opens as a drawing with no file. DiaCraft writes one too: Save As, Save, Export and `convert`
write the whole drawing as a `.drawio` file, or inside a `.drawio.svg` or `.drawio.png` picture. A paste reads draw.io's copied
diagram text with the same reader, and Copy as draw.io Diagram writes one for the clipboard ([clipboard](clipboard.md)).

### Opening a draw.io file

- The bytes decide. `file.open` asks the `.diacraft` sniffer, then the `.odg` sniffer, then the draw.io
  sniffer, and only then the VSDX reader. The draw.io sniffer looks at no more than 64 KiB for the root: `mxfile`, a bare
  `mxGraphModel` or `diagram`, an SVG or PNG image, or an `mxlibrary`.
  - **The name is never looked at.** A draw.io file called `a.xml`, `a.dio`, `a.vsdx` or nothing opens as one. So the window's
    Open dialog lists only `.drawio` and `.dio`, while `file.open` takes any file whose bytes are one.
  - **Encodings** are those of [Encodings of XML files](#encodings-of-xml-files).
  - **A diagram inside a picture** opens as that drawing, whatever the file is called. That is an SVG whose root's `content`
    attribute holds a drawing (as it is, URI-encoded, or Base64 of its `escape` form). It is also a PNG with a `tEXt` or `zTXt`
    chunk of keyword `mxfile` or `mxGraphModel` before its first `IDAT`.
  - Only the SVG's root start tag and the PNG's chunks before `IDAT` are read. The picture round the diagram is neither read
    nor kept. A budget passed while deciding (64 MiB of `content` or of an inflated chunk, 200 to 1 past 1 MiB) is a refusal
    in words, with its class.
  - A file the reader says is no drawing of its kind goes on. That is an SVG or PNG that holds none, such as an SVG whose
    document type has an internal subset, or a PNG whose chunks run past the file or past 10,000.
  - An SVG or SVGZ then starts a drawing holding it as a picture, and any other file goes to the VSDX reader,
    whose refusal says what it is not. A library of shapes (`mxlibrary`) is refused in words by `file.open` and by
    `stencil.open`.
- An import is a drawing with **no file and no bytes**. It opens clean, with no unsaved mark until an edit,
  and has nothing to undo (`history: {undo: 0, redo: 0}`).
  - Its title is the file's stem: `flow.drawio` is `flow`. The endings `.drawio.png`, `.drawio.svg`, `.drawio`, `.dio` and
    `.xml` come off in any case, and a drawing from inside a picture loses a plain `.svg` or `.png` too.
  - `file.save` is refused as for any drawing with no file (`this drawing has no file yet: use file.save_as to give it one`).
    `file.save_as` writes a `.drawio` file, a `.diacraft` file, a VSDX type or an `.odg` from the model. The
    file it came from is written only by a Save As or an export that names it.
  - The result's `file` is `{variant: "drawio", kind: "drawing", form: "plain" | "compressed" | "svg" | "png" | "page",
    new_from_import: true, bytes, pages, warnings, warning_count, skipped_count: 0, diacraft: {state: "absent"}}`.
- **Shapes right below the root.** The root of a page is its one cell without a parent, whatever its id, so a page another
  program wrote with no cell `0` opens with its shapes. A vertex or an edge with a geometry that is directly below the root
  stands on a layer the reader makes, in the order of the file among the file's own layers. A save writes the cell `0` and
  the layer `1` as draw.io does.
- The engine finishes the drawing before it is the session's.
  - **A group with a box that routes go round holds `ObjType` 8**, as grouping gives it:
    a box with a connector glued to it, or one that holds 1 or 8 itself. It is given
    before anything is routed.
  - **Every page is worked out once**: every formula cell, because the reader cannot work `TEXTWIDTH(TheText)` out. The pages
    share one budget of an edit's steps. A page past it keeps the reader's values, and the card says how many pages
    (`drawio_values_not_worked_out`). On every page the budget reached, a full evaluation changes no cell.
  - **A large page is worked out some shapes at a time** where the memory left beside the drawing is short for all of it, and holds
    the same values. A diagram is refused before any page is worked out only when the drawing and 50,000 cells of its largest page,
    or the largest group, do not fit together.
  - **A connector keeps the route draw.io draws**: the reader works it out for each edge style, as draw.io's router does. A
    move of a shape or Reset Connector then routes it as DiaCraft routes any connector.
  - **The engine routes only a right-angle connector whose route the reader cannot work out** (a jetty or a `segment` that is
    no number), where it has no waypoint and both ends are placed. It does so a page at a time, as `connector.reset` routes a
    connector. At most 10,000 are routed for the whole open, in the file's order. The rest keep the reader's
    first guess, and the answer counts them (`left_unrouted`).
  - **A connector's own label is put where the file puts it along the route**: the share of the length rounded to a whole
    px, the distance to the left of the way, and the offset.
  - **With a geometry that is not relative**, the connector's own label stands midway between the two ends as drawn, plus the
    offset, and follows them. It wraps at the geometry's width only with `whiteSpace=wrap`, as every label of its own does.
  - Only `TxtPinX`, `TxtPinY` and `TxtAngle` are written, so the block's size and the file's background stay. A connector with
    no label of its own has the place, as every connector DiaCraft routes has.
  - The routing's commits share one index of the drawing's readers, as an edit's do, so their cost grows with the pages and
    not with their square.
  - A frame that opens as a container and that a shape in it stands out of takes the Automatic Resize None, so it keeps the size
    the file gives it.
- **An end meets the outline that the shape's `perimeter` names**, as in draw.io, and the box where the style names none.
  With `perimeter=none`, or a name draw.io does not know, it runs to the middle of the shape.
- **An entity-relation connector** leaves each end level, by 30 px or its `segment`, with one line between. Its waypoints are
  not read.
- **A connector from a shape to itself** with no waypoint or one is a loop out of the shape's right side. With
  `orthogonalLoop=1` and a fixed end it takes its own edge style instead. With both ends fixed at one place it has no line. With both fixed at two places it is a straight line where the
  edge style is `none` or not set, or is `orthogonalEdgeStyle` without `orthogonalLoop=1`. With `orthogonalLoop=1` and
  `orthogonalEdgeStyle` it is a right-angle route between the two.
  - With the `exit` point alone and `orthogonalLoop=1`, an edge style of `none` or none at all has no line. An
    `orthogonalEdgeStyle` one has none only where the point is the middle of the bottom side, and else runs from the point to
    that middle.
  - For a point inside the shape and no edge style, draw.io draws a short line to the outline, and DiaCraft none.
  - The loop has two bends 20 px to the right of the shape's box, one 10 px above its middle and one 10 px below. The 10 px
    are the page's grid, and the `segment` key gives another length. The connector's `direction` puts the loop at another
    side, and a waypoint moves the bends.
  - Its ends are level with the bends where the edge style is a right-angle one, and else on the lines from the bends to the
    shape's middle.
- **A shape's connection points, and the ends a file fixes on it, lie where draw.io has them.** They are the
  entries of its `points`, the `connections` of its stencil, and the `exitX` and `exitY` (`entryX` and `entryY`) of an end, each
  with its offset.
  - **`direction` turns them with the drawing.** With `direction=south`, `exitX=1;exitY=0.5` is the middle of the bottom side.
    This holds for every shape, a group and a picture too.
  - Three things do not turn. The four standard points stay the middles of the sides. The frame of an annotation is turned
    already, and its points with it. A shape with `anchorPointDirection=0` keeps its points where they are, and
    `User.drawio_anchor_direction` keeps the setting.
  - **A flip mirrors a point whose perimeter is off**: an end with `exitPerimeter=0`, an entry of `points` with the third number
    0, and a stencil's `constraint` without `perimeter="1"`. With `legacyAnchorPoints=0` on the shape it mirrors every point.
    Any other point stays on the side of the page that its shares name.
  - An end with its perimeter on is moved to the outline from there, and `rotation` turns every point with the shape.
- **An end of a draw.io connector whose terminal is another connector** is glued by point glue to a
  connection point the reader adds on that connector. The place is draw.io's, from the points of that connector's route. The
  route of the end's own connector goes by the box of those points.
  - A **fixed** end with its perimeter off is at its `exitX` and `exitY` (`entryX`, `entryY`) shares of that box plus its
    offsets. Its row is `X` `Width*<a>` and `Y` `Height*0.5` plus the distance to the left of the line from begin to end.
  - A **floating** end, or a fixed one with its perimeter on, the default, is half way along the path. Its row is the middle of its own path (`PNTX(POINTALONGPATH(Geometry1.Path,
    0.5))` and `PNTY(...)`), so it stays at the middle when the connector is routed again.
  - The end has the `Connect` row and the formulas `connector.add` writes for point glue. An end within half a px of a row
    already added takes it, and a connector takes at most 4,096 rows.
  - The ends are placed in rounds from the connectors that end on none, so a chain is placed from its far end. An end on a
    loop of connectors, on a connector below another, or past the rows is free at its point (`drawio_end_unresolved`).
  - A `.diacraft` or VSDX save keeps the glue. A straight connector on a connector draws to its end wherever the other one
    moves. The window makes such glue by hand ([connectors](connectors.md)).
- **The open routes a connector on a connector after the one it is on**, a link of a chain at a time, when
  the reader listed it to be routed. Links more than 16 apart go together.
  - Else the legs it has are followed square to the end its target's route gave it, so a bend set in the file
    stays where it is on the page.
  - A page with such connectors is taken twice. Until a target is routed, the connector on it stands where the reader put it,
    and a line jump made across it would stay in the target's path.
  - After the open, a move or reroute of the target routes the connectors on it again in the same edit, after it.
    The rows a draw.io file adds hold formulas of the target's width and height, so they follow the target's
    frame.
- The routes an edit writes are read in the same edit. After it writes the routes and their label cells, the
  settle step works out the cells that read the rows of each connector's first `Geometry` section, and what reads those.
  - Such a cell is a shape tied to a connector by `PNTX(PAR(POINTALONGPATH(Sheet.N!Geometry1.Path, ...)))`, or a text that
    shows its length. The work fits within the steps left of the edit's routing.
  - The commit counts only when something reads the written cells, so a move on a page where nothing reads a route makes one
    commit. A tied label follows its connector in the edit that moved it, and one undo takes both back.
- The result has **`imported`**: `{name, notes: [{class, count, cases}], routed, left_unrouted}`. That is
  the file's name as the person knows it, each class of warning the reader and the finish noted (with at most five cases
  each), the connectors routed and the connectors left. `routed` counts the connectors the finishing step routed,
  not those the reader draws on draw.io's route, and `left_unrouted` those past its limit.
  - The card's sentences are one for each class that applies, and one for the routing. The first says the file was opened as
    a drawing with no file, and that Save asks before it replaces the file.
  - For a format whose open gives a drawing with no file (legacy XML, BPMN, XPDL, Mermaid, DOT and GraphML), the first says
    Save asks for a file name and the file stays as it is.
  - The result's `file.warnings` holds the same sentences without the first, at most 20. **No sentence names the file's
    format.**
  - A class this build has no sentence for is still said, with its count and class. A test reads the reader's source for every
    class it declares and holds each to a sentence. The field reads back bounded, whatever it holds.
- A connector's label cell with a `rotation` of its own within 3 degrees of the line it sits on (3 included,
  taken modulo 180) is laid exactly along the line.
  - The finish tests each such cell once, on the route the drawing shows. An anchor within 1/100 px of a corner is tested
    against both legs, and takes the nearer.
  - The connector's text holds `TxtAngle` `IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,<t>)+<h> deg` and its
    four anchor rows, written when they are the default too.
  - A label that is a text shape holds `Angle` `ANGLETOPAR(ANGLEALONGPATH(Sheet.<c>!Geometry1.Path,<t>),Sheet.<c>!PinX,PinX)+<h>
    deg`. One past the 2,000 tied labels of a page holds the value of that heading.
  - The term `<h>` is 0 when the label reads along the path's way and 180 when it reads back, whichever is nearer the file's
    turn. Every later route works the formulas out again, so the label stays along its line.
  - A `rotation` of 0 or of whole turns is no turn, and the label stays level. A turn further from the line is the file's
    heading on the page, which no route changes. A connector's own label is never turned, as draw.io turns none.
  - Open, `convert`, `export`, MCP and a pasted draw.io diagram read the same. VSDX and `.odg` labels keep their cells.
- A connector's label cell with a `labelBorderColor` opens as a box: a text shape tied to the route, lined
  with that colour at 1 px and filled with its `labelBackgroundColor`.
  - When the cell gives no size, it is as big as its text (`Width` `TEXTWIDTH(TheText)`, `Height`
    `TEXTHEIGHT(TheText,Width)`). It is never taken as the connector's text, which has no box.
  - A label cell with no border keeps its background behind the words (`TextBkgnd`). The words of a connector have a white
    background unless the style says `none` or a colour. The border round a connector's own label and a shape's label is not
    drawn: it is counted with the style keys that are not read, and a save writes it back.
  - A label cell with a fill, a line or a `shape` of its own, and a width and a height, is a **figure** on the connector. It
    keeps its outline, fill, line and words, and is tied to the route as a label shape is.
  - A hidden label cell, and one with data, a link, a tooltip or tags, is a shape of its own and is never the connector's text.
    A hidden one stays hidden.
  - A cell inside a connector whose geometry is not relative is no label of it. It opens as a shape of its own at its `x` and
    `y`, in the connector's page or group, with its line, fill and turn. It is hidden with the connector and not tied to it.
- **A label goes with its connector.** A label of a connector can be a shape of its own: a box, a figure on
  the line, a hidden label, and each label after the first. Such a label is deleted, cut, copied, duplicated and moved to another
  page with its connector. One Undo brings all back, and the answer counts such labels no more than it counts callouts.
  - **Which shapes.** A shape that is no connector and no guide, in the same list as its connector (the page, or one group). Its
    `PinX` and `PinY` both still hold `PNTX(PAR(POINTALONGPATH(Sheet.<c>!Geometry1.Path,<t>,<d>)))` and `PNTY(...)`, with or
    without a number added. Both name one connector and one place. A save as `.drawio` writes such a shape as a label of the
    connector. No mark of the import is asked for, so a drawing saved by an earlier version is mended too. A figure with a
    picture is a group: it is such a shape, and goes with all it holds. The text of an arrow opened from an Excalidraw file is such a
    shape too; its pins are tied another way, and `.drawio` does not write it as a label.
  - Changed words, look, size, turn, data, link or layer make no difference: it is still that connector's label.
  - **What stays.** A shape a person has moved is a shape of its own: a drag or an arrow key writes numbers into its pin. So is
    one tied to another connector, and one with a connector glued to it or to a shape inside it. A label with its own
    `LockDelete` (draw.io's `deletable=0`) stays too; where its connector goes, it is listed under `locked` as a callout is.
  - It goes by `shape.delete`, with a shape whose connectors go along, by a cut, with a layer's
    shapes, and by every command that deletes connectors as part of its work. A callout or a comment on a label goes with it.
    A label on a locked layer refuses the whole delete.
  - Copy, Cut, Duplicate and Move to Page take the labels along, as they take callouts; pasted, they are tied to the copy.
    A label copied alone is copied as any shape is.
  - **What stays names nobody who is gone.** `PinX`, `PinY` and `Angle` of a shape of the same list whose formula names a
    deleted connector become the values they show, and so then does every other cell of that shape that names it. A shape operation that uses a connector up leaves its labels so. A shape
    on a locked layer that would be written so refuses the command.
  - More than 20,000 labels refuse the command in words.
- A refusal ends the open in words, and the open drawing stays as it was.
  - The reader's refusals are `OpenProblem::NotAPackage` for a library or an encoding it does not read, and `Damaged` for a
    document type, an entity, or XML that does not parse.
  - `TooBig` is past a budget of the file, the page, the depth, the work or the model's memory. Each comes with the class word
    and the reader's words, which hold numbers and names cut and escaped, and never the path.
  - **The memory** the model may hold is what is left of the open's reservation after the file, at most the reader's 1 GiB.
    Past it the file is refused as `out_of_memory`, as the other readers refuse.
- The window adds no command: it reads the answer of `file.open`.
  - **The Open dialog's filters** are DiaCraft drawings, the VSDX and OpenDocument types, "draw.io diagrams (*.drawio, *.dio)"
    and All files, each type in one filter only. A test holds each extension to `file.open`'s params doc, and the command
    line's completions to the dialog's lists.
  - `.xml` is not listed, because the bytes decide and a list of every XML file would be no help. A diagram called that opens
    from All files. The browser's chooser takes `.drawio` and `.dio`, and a file dropped on its page opens whatever it is
    called.
  - **The card** is the engine's words for the result's `imported` field, over the drawing, under the message and over the
    save note. Each drawing has one card, closed by its button (`import-note.dismiss`). It shows while its drawing is in
    front, and is gone when a program's `file.new` or `file.open` replaces the drawing.
  - The card is never a modal, and takes no key from the drawing. It wraps to the width and scrolls in a window too short for
    it, and `ui.inspect` has its sentences as `importNote`. A file that does not open leaves the card of the open drawing.
  - **The status bar's list** of what the reader said is the sentences after the first, a line for each class. It says "and N
    more notes" only past the twenty the answer holds. The answer's `warning_count` adds up the counts of the classes (forty
    shapes are forty), while the window counts sentences.
  - **Save** on an import asks for a name, because the drawing has no file. It offers `<stem>.drawio`, the diagram type first
    and the other types after it, in the folder the diagram came from (a browser starts nowhere).
  - Replacing a file asks first: the desktop's dialog, and in a browser that only downloads, the window's name card when the
    name is the diagram's. A compressed diagram is saved compressed, and every write of a `.drawio` shows the summary card.
  - The title is the stem, with no mark until an edit. The diagram's own file is written only by a save or an export that names
    it, and the person is asked first when it would replace the file.
  - The desktop window takes a dropped file, and so does the browser's page.
- The text and data of a shape.
  - In an HTML label, every character name of the HTML standard that ends in `;` is its character, such as `&copy;` or
    `&check;`, and so is a number. Any other `&` is text. A save writes the character itself.
  - A label is the shape's `Text`, its HTML runs `Character` rows and its paragraphs `Paragraph` rows. A label of line breaks
    alone is text, while one empty line is none, as an empty value is. A plain label keeps a line break at its end. In an HTML
    label a line feed of the value breaks the line, as draw.io draws it, unless the style has `nl2Br=0`.
  - `textOpacity` alone makes the letters see-through. `opacity` thins the fill and the line, and not the label, as draw.io
    draws it.
  - A line feed at the end of an HTML label, and an empty last block, are one more line, as draw.io counts them. A `br` at the
    end of a block is none. Such a text ends in one line feed more, as a text's last line feed adds no line.
  - **Sizes and faces of an HTML label** are those a browser gives. Headings are 2, 1.5, 1.17, 1, 0.83 and 0.67 times the size.
    `small` and `big` are 1.2 times smaller and larger. `font size` 1 to 7 is 10, 13, 16, 18, 24, 32 and 48 px. `code`, `pre`,
    `kbd`, `samp` and `tt` are in `Courier New`. `align` and `text-align` set a paragraph's alignment.
  - **Spaces, indents and line heights of an HTML label** are those a browser gives its elements, and those its `margin`,
    `padding`, `text-indent` and `line-height` say. They are cells of the paragraphs: `SpBefore`, `IndLeft`, `IndRight`,
    `IndFirst` and `SpLine`. The larger of two spaces counts. Lists are indented, with the mark hanging left of the words.
    The space above the first line and below the last is also in the margins of the text block. `hr` takes room and draws no
    line.
  - **Words on a background color.** A label whose words all stand on one `background-color` has that color behind its text
    (`TextBkgnd`). It is drawn over `labelBackgroundColor`. A save writes it as `labelBackgroundColor`. A color behind only a
    part of the words is not shown ([gaps](../gaps.md) F443).
  - **Letters that draw nothing**, which pasting can leave in a label with its markup: a `font-size` of 0, or a `color` with no
    opacity. They are hidden words of the text, as those of an `.odg` are: they take no width and no line, Find
    and a screen reader leave them out, and ranges do not count them. Their `Character` row keeps their `Size` of 0 or their
    `ColorTrans` of 1, so a save writes them back. A color that is half clear is half transparent. Letters typed beside them
    take the look of letters that show, and in a label of hidden letters alone that of the cell's style.
  - A right-to-left paragraph (`textDirection=rtl`) carries `Flags` 1, and its `HorzAlign` is the one `align` or `text-align`
    says. It is then mirrored as every right-to-left paragraph is, so left is drawn on the right. Whether the
    file means that side is open ([gaps](../gaps.md) F221).
  - The title of a swimlane, and of a table with a `startSize`, stands in its header, at the top or at the left as the header
    does. A table row draws the sides its style gives.
  - A table draws the line below its title and the lines between its rows and between its columns. They take the color and
    width of its own line. `rowLines=0` and `columnLines=0` take away those between rows or columns, `swimlaneLine=0` the
    line below the title, and `strokeColor=none` all of them. The lines follow the sizes of the cells, as draw.io's do: a merged cell has no line
    inside it, and cells of other widths bend the line between two columns. The lines are a section of the table: they stretch
    with it when it is resized, but do not move when a row or a cell is.
  - **A label that wraps** (`whiteSpace=wrap`) breaks between words only, as draw.io breaks it, so a word longer than its box
    stands out of it. A line can end after a hyphen, before a digit too, as in `48e5b762-5861`, but not after a slash. The shape gets the
    row `User.DiaCraftWrap` 1 for it ([text](text.md#text-boxes-and-the-text-block)), with a label or without, and a
    connector's label gets it when it wraps and has a width.
  - A label that draw.io cuts at its box (`overflow` as `hidden`, `fill` or `width`) gets no row. DiaCraft clips no text, so it
    breaks the long word there. The row goes along in every format, and a `.drawio` save writes `whiteSpace=wrap`. A VSDX file and
    an `.odg` also hold a block as wide as the long word, for other programs.
  - A label beside, above or below its shape that does not wrap begins, ends or is centred where the shape's own width would
    put it, as it is aligned, so a long label does not cross the shape.
  - A wrapper's properties are the shape's `Property` rows (names made safe and unique, 320,000 at most). Its link is a
    `Hyperlink` row, its tooltip the `Comment` cell, and its tags the row `drawio_tags`.
  - The page's own data are `Property` rows of the page, its tags the page's row `drawio_tags`, and the file's variables the
    document's custom properties. A `.drawio` save writes a shape's `drawio_tags` back as its wrapper's `tags`, and a page's as
    the `tags` of the page's root wrapper.
  - A layer's data come back on its layer. Its wrapper's properties, `tooltip`, `link` and `tags` are rows of the page named
    `drawio_layer_…` and labelled `<layer>: <name>`, which a save writes on that layer.
  - A row whose layer is renamed or removed is saved as the page's own data. A link that is no web address is counted
    (`drawio_link_dropped`).
  - **Placeholders** (`%name%`) work in a label whose wrapper says `placeholders="1"`. A property of the shape is a field
    (`Prop.<row>`), and `%page%`, `%pagenumber%`, `%pagecount%` and `%filename%` are the fields `PAGENAME()`, `PAGENUMBER()`,
    `PAGECOUNT()` and `FILENAME()`.
  - Any other name found (a shape above it, a variable of the file, `%id%`, `%width%`, `%height%`) is copied into the text at
    import. `%date%`, `%time%` and `%timestamp%` are left as written and counted (`drawio_placeholder_frozen`), because a read
    has no clock.
  - **After the open**, on every page the budget reached, every cached value is the evaluator's, with no cell left out. The
    width of a label that does not wrap is `MAX(Width,TEXTWIDTH(TheText))`, which the reader caches as the box's and the
    finish measures.
  - **The file's name field** is `FILENAME()` with no text until the drawing is saved. `text.update_fields`, or a Save As and
    then that command, shows the name.
  - **A field of a value with a line feed** shows and caches the property's own text. A copied value has a soft break (U+2028)
    where it had a line feed.
  - **A shape of more than 512 properties** is held whole in its `Property` section: the ShapeSheet window, `sheet.read` and
    every saved format have them all. `shapedata.list` refuses it as a whole, so the Shape Data window shows "the shape has
    more than 512 shape data fields, and at most 512 are read".
  - **Every connector has No Fill** (`FillPattern` 0), as the connectors DiaCraft makes have; a file gives a connector no fill.
  - **Saved as `.odg`**, an import reads back with no difference of this kind: a connector's text keeps the margins and
    vertical alignment of its text block, and tied labels' formulas and the No Fill of connectors are kept.
- An import holds what a drawing DiaCraft makes holds.
  - Every connector has `ObjType` 2 and `GlueType` 2 beside No Fill. A floating end is glued to the whole of
    its shape (a `Connect` row with `ToPart` 3) and holds plain places.
  - **A shape whose style takes its fill or its line away** (`fillColor=none`, `strokeColor=none`) has `FillPattern` 0 or
    `LinePattern` 0, and its outline is not marked for it, so a fill or a line that you set later shows. `NoFill` 1 or
    `NoLine` 1 stands only on a part that draw.io never paints: the sides of a table row, the tab of a figure, a path of a
    stencil that is only stroked or only filled. A connector's route keeps `NoFill` 1.
  - **A fill of marks.** A `fillStyle` of `hatch`, `cross-hatch`, `dashed`, `dots`, `zigzag` or `zigzag-line`, without
    `sketch=1`, opens as the fill pattern nearest to it. The pattern goes by the direction, the gap and the thickness of the
    marks, as `hachureAngle`, `hachureGap`, `fillWeight` and the line's width give them. The marks have the fill color, and
    there is nothing behind them. `dashed` and the zigzags are drawn as `hatch`, and `dots` as an even tint. draw.io's lines stand
    further apart than those of DiaCraft's patterns. A `gradientColor` wins over `fillStyle`, and any other word, `solid` and
    `auto` among them, is a solid fill. With `sketch=1` the fill is solid and the keys of the marks are counted with the keys that
    are not read.
  - **A lane and a table with a title** fill the title with `fillColor` and the body with `swimlaneFillColor`, as draw.io does.
    A shape has one fill, so each section says whether it takes it. With two different colors the title's is kept, and the
    body's is dropped and counted (`drawio_swimlane_fill_dropped`). With `fillColor=none`, the body alone takes
    `swimlaneFillColor`. A lane with no title (`startSize=0`) is all body, and a table with none is filled whole by
    `fillColor`. Such a lane keeps the row `User.drawio_lane`, by which a save knows it for a lane.
  - **A lane without words** has the letters, the paragraph and the text block of its heading all the same. So a title typed later
    stands in the heading and looks as draw.io shows it, and a save writes a lane. Other shapes without words get none of these
    cells.
  - **Round corners** of a lane (`rounded=1`) are arcs of its outline, cut as draw.io cuts them, and no `Rounding`. So are
    those of a table whose title or body alone is filled. With `swimlaneCorners=1` the corners of a lane can be larger than its
    title, and each is then cut where the title ends. A table does not take that key.
  - **The color word `swimlane`** in `fillColor`, `strokeColor` or `gradientColor` is the same key of the nearest lane, table
    or table row the cell stands in. A connector takes the lane that its target stands in, or its own when it has no target.
  - **A stand-in with a dark fill** (red, green and blue each at most 64) is drawn with its line and without the fill, so a
    thin black sign is no black box. With no line it gets one in the color of the fill. Light words inside its box keep the
    fill.
  - **A save across to a VSDX type gives it the `_WALKGLUE` formulas and the trigger**, and from then on the
    session's drawing is the drawing its file reads as.
  - A field's row holds the picture of its kind (`@` for a text, `esc(0)` for a number), and every text a cell holds says
    `STR`. A `Character` or `Paragraph` row of `IX` 1 or more holds every cell the root states for its section beside its
    format's.
  - No two pages have one name **compared without regard to case**: a repeat gets " (2)", " (3)" and so on. The
    root style is a blank drawing's, which states the text cells.
- A cell that holds others opens as a group drawn behind its members, because draw.io draws a cell and its
  label before what the cell holds.
  - The group's own sheet holds `DisplayMode` 1, so its fill, line and words are under every member. The root style keeps 2, and
    a shape that holds nothing gets no such cell.
  - That covers containers, swimlanes, tables and their rows, shapes that hold a port or a connector, `group` cells and groups
    at any depth. It also covers the group a label makes with its picture.
  - A folded container (`collapsed="1"`) opens unfolded. It keeps the corner of its own geometry and takes the size of its
    `alternateBounds`, as when a person unfolds it in draw.io, and its hidden members are shown. With a `rotation`, the turned
    corner is the one that stays.
  - A cell with `transparentBounds=1` takes the box of the cells it holds, whatever size its own geometry has. `groupPadding`
    (one to four numbers, as CSS padding takes them) makes the box larger, and so does the header of a lane, on the side of its
    title. A hidden cell counts, a turned one counts as if it were not turned, a connector counts by its free ends and
    waypoints, and a cell placed relative to the container does not count. Without a cell that counts, the container is a point
    at its place.
  - Open, `convert`, `export`, MCP and a pasted draw.io diagram read the same, and the open's card says nothing of it. A VSDX
    save writes the cell, and an `.odg` save puts the group's figure first in its group.
  - A `.drawio` save does not write the cell. A group that draws its figure or its words over its members is written with a
    front cell, and reopens drawn in front. A group that hid its figure is written without it,
    and its words reopen hidden.
  - **The front cell** is a plain cell, the last child of its group, named `<group id>_front`, in the group's own box, turned and
    flipped as it, with no connector on it, in a group that draws nothing itself. It is no shape: the group takes its figure and
    words and draws them in front (`DisplayMode` 2), and keeps its own name, data, link, locks and connection points. A
    changed text, font, colour or outline of it is taken as it is. A cell that another program moved, resized, turned, wrapped,
    connected, gave a child or followed with another stays an ordinary member, and the group has no figure and no words.
  - A flipped group's connection points lie where those of a flipped shape do. The `direction` of a front cell
    turns the outline and not the points, which are on the group's own cell.
- A data address of PNG, JPEG, GIF, BMP, WebP or SVG is decoded once for each distinct address. It is
  checked by its first bytes against the type it says, and held as its own bytes, shared by every shape that shows it.
  - One picture is at most 32 MiB decoded and 64 megapixels by its header, and all the pictures of a file at most 256 MiB.
    `image=def(n)` takes the page's `n`-th `def`.
  - A `shape=image` is a `Foreign` shape with no fill and no line. With `imageAspect` on (the default) and a size in the
    picture's header, `ImgWidth`, `ImgHeight`, `ImgOffsetX` and `ImgOffsetY` are formulas of the box that keep the ratio,
    centred. Otherwise the picture is stretched.
  - An `image` on another shape (a `label` or `icon` style) makes it a group of its own outline and text with one picture
    member. The member is `imageWidth` by `imageHeight` px (42 unless said), flush with the side `imageAlign` names and
    placed by `imageVerticalAlign`.
  - That picture is over the shape's fill, and over its words where the two overlap. draw.io draws the words on top, but a group
    has one place for its figure and its words together. The usual styles put the words beside the picture or
    under it.
  - A `shape=image` that holds members has the picture as its first member, filling its box. A hidden cell's picture has an
    image box of no size, because the renderer draws a picture whatever its geometry says.
  - **Nothing is fetched.** A picture named by a web address or a path is a rectangle with no fill and a thin grey line
    (`drawio_picture_not_embedded`).
  - An `http`, `https` or `mailto` address, or a plain relative path, is kept as a `Hyperlink` row after the cell's own link. A
    script, a file, a share, a drive, an absolute path or a path that goes up is not kept.
  - A data picture that cannot be read (`drawio_picture_unreadable`) or is past a cap (`drawio_picture_too_large`) is the same
    rectangle with no link. SVG and WebP are shown through a PNG made of
    them.
- A page whose `backgroundImage` is a page link is given the linked page as its `BackPage`, and the linked
  page is a background page.
  - A link to no page, to the page itself or one of a loop gives no `BackPage` (`drawio_background_link_dropped`). A background
    picture is not kept (`drawio_page_picture_dropped`).
  - A `background` colour other than white and `none` becomes a background page named "Background color", numbered when the
    name is taken, one for each colour and drawing scale. It comes after the file's pages.
  - It holds one rectangle the size of the largest page of the colour, with size and place formulas of the page, no line and
    `LockSelect`. The pages of the colour take it as their `BackPage`.
  - A page number or page name field on a background page shows the first page that uses it, directly or through other
    background pages.
  - A page that has a background page keeps it, and its colour is dropped (`drawio_page_colour_dropped`), as is a colour when
    no page can be added. A value that is no colour is not read (`drawio_attribute_unreadable`).
- Each page of an opened draw.io file takes its own measurement units.
  - **DiaCraft's attribute** `diacraftUnits` on the page's `diagram` element wins. It is the code of any unit a page can
    measure in: Measurement units' twenty and also `NM`, `DL`, `DP`, `DT`, `DE`, `C_D` and `P_PT`, in any case, with the
    spaces at its ends left out.
  - A page without it, or whose value is no code, takes its units from its paper, the model's `pageWidth` and `pageHeight`.
    One `drawio_attribute_unreadable` for the page names `diacraftUnits` when the value is no code.
  - An ISO A or B size (A0 to A10, B0 to B10, JIS B4 and B5, and draw.io's own entries of A0, A1, A2, B4 and B5) is
    Millimeters (`MM`). Both values must be given, and they are read with no repair.
  - A US size (Letter, Legal, Tabloid, ANSI engineering C to E, ANSI architectural 9 × 12 to 36 × 48 in, Folio, Executive and
    Statement) is Inches (`IN_F`). Either way round counts, within 1 px on each side.
  - Any other size, a page with no model and a page that gives no whole paper follow the system's measurement region, as
    `file.new` does with no `units`. A page added for a page's colour measures as the first page that takes it.
  - The units are given as `page.units` gives them. `DrawingScale` holds the code as its unit, and the page sheet's size, scale
    and margins are shown in millimetres for a metric unit (`MM`, `CM`, `M`, `KM`) and in inches for any other.
  - No value changes, so the pages are as large as they were, and the rulers follow the page's unit. The shapes' cells stay in
    inches. The command line's `convert` and `export`, and the MCP server, open by the same rule.
- A page's `pageScale` is a drawing scale only where DiaCraft wrote the page with one. In draw.io's own files
  it says how the page prints, and the drawing opens 1 to 1 at every `pageScale`.
  - **DiaCraft's mark** is `diacraftScaled="1"`. A save writes it on the page's `diagram` element, and Copy as draw.io Diagram
    on the model. An open and a paste take it in either place, and any other value is no mark.
  - **Without the mark** the page has no drawing scale. A px is a hundredth of an inch of every size: a box of 120 px is 1.2
    inches wide, and a label of 12 px is 8.64 points.
  - **With the mark** the scale is a drawing scale, and what is on the page keeps its proportions. In draw.io the letters and
    lines of a shape are in the px of its box. A **size on paper** in DiaCraft is therefore the px over the scale. On a page of
    `pageScale` 2 with the mark, a label of 12 px is 4.32 points, and its shape is half as large on paper too.
  - **Sizes on paper:** `fontSize` and the sizes inside an HTML label, `strokeWidth`, `startSize` and `endSize` of a
    connector's marks, `spacing` and its four sides, a shadow's offset, and the border of a connector's label (1 px). A size
    that the style does not name is draw.io's default in px, so it follows the scale too.
  - **Lengths of the drawing**, which the scale does not touch: places, sides, waypoints, connection points, corners and bends
    in px (`arcSize`), a picture's `imageWidth` and `imageHeight`, and the `startSize` of a lane or a table. A `dashPattern` is
    in line widths.
  - Letters are held to 1 to 500 px of a page with no scale, which is 0.72 to 360 points on paper at every scale.
- A page of a draw.io file with no mark prints on the sheets draw.io prints it on.
  - **`pageScale` is the print scale**: how much of the drawing one sheet of paper holds. The page is as many sheets of
    `pageWidth` × `pageScale` by `pageHeight` × `pageScale` as the drawing covers. Its print zoom (`ScaleX` and `ScaleY`) is 1
    over `pageScale`. On Letter paper at `pageScale` 2, one sheet is 17 by 22 inches of the page, printed at 50%.
  - **The printer paper is `pageWidth` by `pageHeight`**, held the way they are, when that is a paper DiaCraft knows within 1 px a
    side. A page of another size, such as 1600 by 900, names no paper and prints on Letter, held the way the page is.
  - **A page has no margins.** The sheets of a print share a band as wide as both margins, and draw.io lays its sheets edge
    to edge.
  - A paper in whole px can be half a hundredth of an inch longer than the printer's, as A3 at 1169 by 1654 is. A print, of any
    page, leaves out a last sheet that would hold no more than that for each sheet before it, up to ten.
  - The page sheet keeps `pageWidth` and `pageHeight` in the row `User.drawio_paper` (`850 1100`), when the file gives both,
    and a print scale in the row `User.drawio_print_scale` (`2`), for a save and for Auto Size
    (of [Page setup](page.md#auto-size)). A page of `pageScale` 1 has no print scale row and no print zoom.
- **Shapes that draw.io draws itself open with draw.io's own outline.** Ten of them are `cloud`,
  `singleArrow`, `doubleArrow`, `curlyBracket`, `module`, `folder`, `cube`, `umlFrame`, `callout` and `umlLifeline`
  (has the others). `umlActor` opens as the Actor of UML Use Case.
  - A measure that draw.io keeps in px is a length in the outline's formulas (`MAX(Height-0.4,0)`), so a folder's tab and a
    lifeline's head keep their size when the shape is resized. The arrows, the bracket and the cloud are shares of the box.
  - `direction` turns the outline in its box, and a cell with members is a group that draws it.
  - The arrows and the bracket are rounded by `Rounding`. The round corners of a folder, a callout and a lifeline's head are arcs
    of the outline. A curly bracket is never filled.
  - A frame fills its tab. Its body is filled when `swimlaneFillColor` is the colour of the tab, and another colour is dropped and
    counted (`drawio_swimlane_fill_dropped`).
  - Three things look otherwise than in draw.io. The two shaded sides of a cube have its fill colour. A head of a lifeline that is
    neither a box nor the actor is a box, counted as a stand-in. The line below the head is solid and has the head's colour: the
    card counts it where draw.io dashes or colours it (`drawio_lifeline_stem_plain`).
  - **The label** is in the part of the box where draw.io lays it out: the tab of a frame, the body of a callout, the head of a
    lifeline. With `boundedLbl=1` it is on the front of a cube, and in the body of a folder, or in its tab with `labelInHeader=1`.
    The text block holds formulas of the box, so it stays there after a resize. It turns and mirrors with the outline.
  - **A connector** ends on the box of the shape, or on what the style's `perimeter` names: the outline of a cloud, the body of a
    callout, or the line below the head of a lifeline. An end on that line is at the height of the next point of the connector,
    and is glued to a connection point there. So messages keep their heights when the lifeline moves.
  - The measures of these shapes are style keys of theirs alone. On any other shape they are counted as settings that DiaCraft does
    not use.
  - The shape keeps its name in `User.drawio_shape`, its measures in `User.drawio_library_values` and its `direction` in
    `User.drawio_direction`. It is in no count of library shapes.
  - **Saved as `.drawio`**, it goes back by its name with these while its outline is the one they give, at any size and through a
    `.diacraft` or VSDX file. A frame that fills its body writes `swimlaneFillColor`, and an arrow or a bracket with a `Rounding`
    writes `rounded=1`. The label's margins are measured from its part of the box.
  - An edited outline, Replace Shape, a `Rounding` on a shape draw.io rounds otherwise, and a mirrored group end that way back: the
    outline is written as a stencil.
- **46 more shapes of draw.io's own open with their outline.** They follow, with the
  points below. Their names, by what they draw:
  - States and UML: `actor`, `component`, `lollipop`, `startState`, `endState`, `umlState`, `umlDestroy`, `umlBoundary`,
    `umlControl`, `umlEntity`.
  - Interfaces: `requires`, `requiredInterface`, `providedRequiredInterface`.
  - Flow charts and logic: `message`, `datastore`, `offPageConnector`, `delay`, `or`, `xor`, `loopLimit`, `manualInput`,
    `tape`, `switch`, `display`, `dataStorage`, `process2`, `internalStorage`, `collate`, `sortShape`.
  - Boxes and marks: `ext`, `plus`, `note2`, `dimension`, `crossbar`, `corner`, `tee`, `cross`, `associativeEntity`,
    `transparent`.
  - Ellipses and isometric figures: `orEllipse`, `sumEllipse`, `lineEllipse`, `tapeData`, `isoRectangle`, `isoCube`,
    `isoCube2`.
  - **Sizes.** The keys of `component`, `note2`, `internalStorage`, `lollipop`, `requires`, `loopLimit`, `manualInput`,
    `corner` and `tee`, and the insets of `startState`, `endState`, `plus`, `ext` and `dimension`, stay in px when the shape is
    resized. So does the `size` of a `process2` with `fixedSize=1`. The other measures are shares of the box.
  - **A line and two bars.** A `lineEllipse` has a level line, or with `line=vertical` an upright one. A `process2` has two bars
    `size` of its width from its sides (0.1), or `size` px from them with `fixedSize=1`. Past half the width they change places.
  - **`shape=process`**, draw.io's first name for a `process2`, has the same bars and label. With `fixedSize=1` and no `size`
    its bars lie on its two sides.
  - **Corners.** `rounded=1` rounds `offPageConnector`, `loopLimit`, `manualInput`, `corner` and `tee` by `Rounding`, and `plus`,
    `ext`, `internalStorage` and `associativeEntity` as a box. The corners of a `umlState` are arcs of its outline. `or`, `xor`,
    `tape` and `dataStorage` stay sharp. So do those of a `process2`, whose bars stay where `size` puts them (approximate).
  - A save writes the corners of the four that round as a box with `absoluteArcSize=1`, so they stay the same however often the
    file is saved.
  - **No fill** for `dimension`, `umlDestroy`, `crossbar`, `requires` and `requiredInterface`. `transparent` draws nothing and
    keeps its text.
  - **The label** is in the whole box but for these. It is under the lids of a `datastore`, right of the stem of a
    `umlBoundary`, under the arrow head of a `umlControl`, and between the bars of a `process2` or a `process`. It is inside the
    second box of an `ext` with `double=1`. With `boundedLbl=1` it is under the fold of a `note2` and as far above its foot. It is
    under the slant of a `manualInput`, between the waves of a `tape`, and right of the point of a `umlState` with a connection
    point.
  - **The label under a lid.** With `boundedLbl=1` it is also under the lid of a `cylinder3` or a `cylinder` and above the wave of
    a `document`. A `cylinder3` keeps the lid's px free when resized. It is saved as an outline whose margins keep the label
    where it is, and so are a `cylinder` with a `size`, a `document` and a `process`.
  - **The old cylinder**, `shape=cylinder` with no `size`, has a lid that follows its height, as draw.io draws it. Half the lid
    is a fifth of the height, and at most 40 px. It is saved by its name while its outline is this one.
  - **A connector** ends on the box of the shape, or on its ellipse when the style says `perimeter=ellipsePerimeter` or begins
    with `ellipse`.
  - **Saved as `.drawio`**, each goes back by its name with its own keys while its outline is the one they give. The line
    width is written from the shape.
  - `wire`, `zigzag`, `icon` and `filledEdge` are not drawn: they are rectangles that keep their names.
- **A connector that draw.io draws as a wide arrow or as two lines opens as one** (`shape=flexArrow`,
  `arrowConnector`, `arrow` and `link`): a connector that follows its shapes, with an outline along its route.
  - `width`, `startWidth`, `endWidth`, `startSize` and `endSize` give the measures of a `flexArrow`, and `width` that of a `link`.
    A measure below 0 is 0. The two others have draw.io's fixed measures.
  - Any `startArrow` and `endArrow` but `none` gives a head, as in draw.io. The fill, the line, the dashes, the opacity and the
    shadow are the outline's.
  - The label is level at its place on the route, as any connector's, and has the background its style gives it.
  - **Saved as `.drawio`**, it is an edge with its name and these keys, whose numbers are the ones it has: a width changed by the
    handle or in Size & Position is the `width` written. An `arrow` whose measures were changed is written as a `flexArrow`.
  - A VSDX file and an `.odg` hold the outline as a figure. Another program that opens the `.odg` shows a path that is glued to
    nothing. DiaCraft keeps the glue in its own data.
- **A filled diamond at an end of a draw.io line opens as DiaCraft's filled diamond.** It is `diamond` or
  `diamondThin` at `startArrow` or `endArrow`, with `startFill` or `endFill` not 0, which is draw.io's own default. The cell names
  a master by `USE`, as a UML composition's does, and the drawing holds that master once. With the fill at 0 it opens as the
  hollow diamond, line end 22.
  - The hollow diamond takes the size class whose length is nearest draw.io's. It is never shorter than the class Very Small, so
    a diamond of draw.io's own size on a thin line is longer than in draw.io.
  - The filled diamond takes the master and the size class that make it as long as the hollow one with the same keys. The master
    is `Filled Diamond`, or on a heavy line `Short Filled Diamond`, which is a third as long for the same box.
  - With a `startSize` or `endSize` of about 28 or more, no class of either master may be that long. The filled diamond then
    differs from the hollow one by up to a third.
  - A drawing that cannot hold the master keeps the hollow diamond and counts it as an approximated arrow.
- **A connector of a draw.io file that has a `jumpStyle` opens with line jumps over the connectors drawn
  before it**, as draw.io draws them. A page where no connector has a `jumpStyle` opens with no jumps (`LineJumpCode` 0).
  - A page where one has gets the rule "the connector higher in the drawing order jumps" (`LineJumpCode` 4), and a jump on an
    upright line stands to the right. A connector with no `jumpStyle` never jumps.
  - `arc` opens as an arc, `gap` as a gap and `sharp` as a square. `line` opens as a gap and is counted
    (`drawio_jump_approximated`).
  - draw.io sizes the jumps of each connector, DiaCraft those of a page. The page takes the size that most of its connectors with
    a `jumpStyle` have, and of two as frequent the first. A connector whose jumps differ from it by more than 1 px is counted.
  - With `noJump=1` and no `jumpStyle` no other connector jumps over it. A curved connector neither jumps nor is jumped over. A
    connector drawn as a wide arrow never jumps.
  - A paste from draw.io onto a page that is there already changes no cell of the page.
  - The jumps are made after the routes. One budget of crossing legs serves the whole file. A page past it, or past what jumps
    are made for ([Line jumps](connectors.md#line-jumps)), opens with no jumps.
  - *Approximate:* an arc is a half circle. Of two crossings less than a jump apart, the first is jumped. `jumpLayers` is not
    read. A connector with both `noJump=1` and a `jumpStyle` can be jumped over.
- An inline stencil (`shape=stencil(…)`, or a `shape=def(n)` that names one) opens as its outline. Each
  figure a paint follows is one `Geometry` section whose rows are formulas of `Width` and `Height`, so a resize keeps it.
  - A `stroke` gives `NoFill`, and a `fill` gives `NoLine`. A `background` figure is painted by the first paint of
    `foreground`, or filled and lined when there is none.
  - **A pen's stroke** (`lineShape=1`, draw.io's free-hand pen) is filled with its `strokeColor`, whatever `fillColor` says, and
    `strokeColor=none` leaves no fill. The key counts on an inline stencil and on the shapes of draw.io's flowchart library; on
    another shape it does nothing. A save writes the fill with that color and writes no `lineShape`: the same picture.
  - A `quad` is one `RelQuadBezTo` row and a `curve` one `RelCubBezTo` row, holding the curve in shares of the box (formulas of
    `Width` and `Height` in a stencil that keeps its ratio).
  - Arcs are `EllipticalArcTo` rows: an arc of more than three quarters is two, and a `roundrect`'s corners are arcs, not the
    shape's `Rounding`. In a stencil that stretches, an arc's angle and ratio are formulas of the box too, so a resize draws the
    stretched ellipse.
  - `aspect="fixed"` keeps the ratio, and `direction` and a group's flips turn and mirror it. The stencil's `connections` are
    the shape's `Connection` rows unless the cell has its own `points`.
  - What the stencil sets inside (colours, alphas, dashes, widths, line joins and caps, fonts, `text`, `image`,
    `include-shape`) is dropped and counted once a shape (`drawio_stencil_style_dropped`).
  - A stencil paints its figures one over another, so a filled figure inside an earlier filled one is no hole: it keeps its
    lines and takes `NoFill`, and a figure that draws neither is left out. A filled figure round earlier filled ones gives
    them `NoFill`. Two filled figures partly over one another both keep their fill, which leaves the area they share
    empty. The shape is then counted once (`drawio_stencil_overlap`). It is also counted when its figures take more than
    1,000,000 pairs of lines, or 16,000,000 pairs of their boxes, to compare.
  - A `path` of several rings is a section for each ring. draw.io fills a path by the winding number. So a ring is a hole when
    it runs the other way round than the ring about it. A ring with filled area on both sides, or on neither, keeps only its
    line. Rings that cross one another or themselves all keep their fill, an area that two of them share is left empty, and
    the shape is counted.
  - A text is decoded once a page. Its XML is at most 4 MiB and 100,000 elements, and a stencil past that or past the model's
    caps is a rectangle (`drawio_stencil_too_large`).
  - One that fails to decode or parse is a rectangle counted as `drawio_shape_approximated` under the name `stencil`. Either
    rectangle takes the corners `rounded=1` gives a box. One with a document type refuses the open, as a page with one does.

### Library shapes drawn as DiaCraft's masters

- A shape of draw.io's libraries that DiaCraft has a master for opens as an instance of that master.
  - **The key table** is one data file of the draw.io reader (`crates/mxfile/src/model/library_keys.tsv`): `key<TAB>master<TAB>
    kind`, and a `<TAB>condition` for a name whose master the style's values choose. It is read only while a file is read.
  - A key is a `shape` value exactly as written (`mxgraph.Flowchart.annotation_1` is no row), or the shape and its icon joined
    by `|`. No key is a name, an alias or a search word of DiaCraft's. The table is the list of what is drawn; the rules below
    say how.
  - **The flowchart library.** `annotation_1` and `annotation_2` are the BPMN Text Annotation, with no leader drawn. 27 more
    names are DiaCraft's flowchart masters. Two go by the picture draw.io draws, not the name: `database` stands upright and
    `direct_data` lies on its side.
  - Among those, `or` is Summing Junction (a circle with two diagonals), `or_2` and `summing_function` are Or (a circle with an
    upright cross), and `summing_junction` is Summing Junction. The wave of DiaCraft's Document and Multiple Documents stays
    the mirror of draw.io's.
  - `start_1` and `start_2` are `figure` rows, drawn as an ellipse. `loop_limit`, `sequential_data`, `paper_tape`,
    `parallel_mode`, `card` and `transfer` have no row.
  - **The basic library** has 31 rows, such as `rect` (the Rectangle; its corner styles and inner band are not drawn),
    `isocube` (the Cube), the stars, triangles, Basic Shapes and Decorative Shapes. Its `document`, callouts, `x`, `tick`,
    `polygon`, `pie`, `arc` and the other names with no DiaCraft figure have no row.
  - **Floor plans.** Nine shapes of the floor-plan library are `figure` rows of their own name: `wall`, `window`, `room`,
    `wallCorner`, `wallU`, `doorLeft`, `doorRight`, `doorDouble` and `stairs`. They open as their own outline: walls
    `wallThickness` px thick (10 when the file says nothing), a bar and a quarter circle for each door leaf, and stairs with a
    line every 25 px and an arrow. The other floor-plan shapes, the furniture, have no row.
  - A thickness stays in px when the shape is resized. In a room, a corner and three walls it is held to the box. A wall or
    window thicker than its box stands out on both sides. Stairs keep the lines they opened with, at most 400: made shorter,
    those past the end lie on it, and made longer they get no more. A save writes the name, `wallThickness` and
    `direction`, and draw.io draws the shape at the size DiaCraft gives it.
  - **The block arrows** are chosen by the style, an absent value being draw.io's own (`direction` east, `notch` 0, `dy` 0.6).
    `arrow` with a shaft and no notch is the Right, Left, Up or Down arrow by its `direction`.
  - With a notch and a shaft, east only, it is the Notched arrow, and with a notch and no shaft (`dy=0`), east only, the
    Chevron. With neither it is draw.io's Signal-In Arrow, which has no row.
  - `twoWayArrow` is the Left-Right arrow (east or west) or the Up-Down arrow (north or south). The name `stripedArrow` (east
    only) is the Striped arrow, and `bendArrow`, `uTurnArrow` and `triadArrow` (east only) are the Bent, U-Turn and Left-Right-Up
    arrows. `quadArrow` is the Four-Way arrow in any direction.
  - **BPMN.** `event`, and the older `shape`, is the Start Event with `outline=standard`, `eventInt` or `eventNonint`, the
    Intermediate Event with `catching`, `boundInt`, `boundNonint` or `throwing`, and the End Event with `end`.
  - `gateway2`, and the older `shape` with `outline=none` and a `symbol` ending in `Gw`, are the Gateway. The names `task` and
    `task2` are the Task with no `bpmnShapeType`, the Sub-Process with `subprocess`, or with `transaction` and `isLoopSub=1`,
    and the Call Activity with `call`. The names `data` and `data2` are the Data Object.
  - The other BPMN names and values have no row, a `transaction` with no `isLoopSub=1` among them.
  - **The words and the Shape Data.** The words of the style fill the instance's Shape Data, so it shows its trigger, task
    type and gateway kind, and Check Diagram, the simulation and the BPMN export know them.
  - An event's `outline` gives the Event Type, and its `symbol` the trigger, in the general trigger row and the row of the
    type. A trigger that the event's type may not have is not written, and its word stays for the save.
  - A task's `taskMarker` gives the Task Type, on a Task alone. The loop, multi-instance, compensation and ad hoc keys give the
    markers, `isLoopSub` makes a collapsed sub-process, and `transaction` a transaction.
  - A gateway's `gwType`, `outline` and `symbol` give the Gateway Type. The older gateway form gives none.
  - A data object's `bpmnTransferType` and `isCollection` give its role and its collection mark.
  - Any other word writes no row and stays for the save.
  - **C4.** `person` and `person2` are the Person, and `webBrowserContainer`, `webBrowserContainer2` and
    `mobileDeviceContainer` the Container; the browser or device frame is not drawn. draw.io's other C4 entries are plain
    shapes that carry C4 data. A BPMN or C4 shape turned by `direction` is a stand-in.
  - **The cloud icon libraries.** The two palettes' names, 372 of the newer and 173 of the older, are rows each to one of
    DiaCraft's generic cloud masters.
  - An icon-carrying shape (the resource icon, the product icon, the group frame) is looked up by the shape and its icon, then
    by the icon alone when it is itself a library name with a row, then by the shape. So one row serves a name used as a shape
    and as an icon.
  - An icon with no row, and every name with none, leaves the shape a stand-in that keeps both names. A group frame is reached
    by its group icon, and one that holds members stays a group with the stand-in frame.
  - The file's fill colours the master's tile and its line the glyph (the tile has no line). A label below the box is the
    shape's own text block there, and the master's own name text is not shown.
  - **The Kubernetes icons and other cloud libraries** are 112 more rows. The Kubernetes palette's `icon` and `icon2` are each
    joined to the 39 values of `prIcon` (`mxgraph.kubernetes.icon2|c_role`), each the Icons for Kubernetes master of the
    value's name with `_` written `-` (`kubernetes.c-role`).
  - A value that is none of the 39 (`control` among them), and an icon with no value, leave the shape a stand-in. The other
    rows are 23 of the second cloud library, nine of the third and two of the management library.
  - An `icon2` without `kubernetesLabel`, or with it off, draws no words and opens unlabelled; with it on, and for `icon`, it
    opens labelled. A save writes `kubernetesLabel=1` for a labelled `icon2`, so it keeps its form.
  - A Kubernetes master is a group of two constant paints, so its picture is the set's own blue and white. The
    group keeps the file's fill and line and a save writes them back, and the label stands under the picture where the file
    puts it.
  - The table's file is the one place besides the cloud import keys that holds the providers' names, and the brands check lets
    it through as such. No key is shown by the program.
  - **The two annotations turn.** Their rows have the condition `turns`, which every direction meets. An annotation whose
    `direction` is `south`, `west` or `north` opens as the instance with its frame turned, standing where draw.io draws it.
  - Its sides swap for the first and the last direction. `Angle` is the direction's turn plus the file's `rotation`, `FlipX` and
    `FlipY` change about, and its pin is the middle of the cell's box. Its connection points, and the ends glued to them, turn
    with it, and `User.drawio_turned` keeps the word.
  - A label in its box has `TxtAngle` that takes the turn back (the other way round under one flip). For a quarter turn the
    master's two sizes of the text block change about, so it stays level. A label beside the box has its pins carried into the
    turned frame.
  - A save writes the shape's name with `direction`, its box as the cell has it, `rotation` less the direction's turn, the
    flips changed back, and the label measured against that box. This holds after a turn, flip or resize made in DiaCraft too.
  - A label that then stands half a turn or three quarters against the box has its pose said the other way: both flips changed
    and half a turn on. A shape with an outline of its own is written with no `direction`.
  - A cell with members keeps its `direction` in `drawio_library_values` and stays the stand-in's frame. An annotation whose
    master cannot be brought stays the box in the turned frame.
  - **The Notched and Striped arrows are lines** in DiaCraft. The line's begin is the middle of the box side the arrow's tail is
    on, and its end the middle of the side its tip is on. The key `rotation` turns them, and a `flipH` box is a line that runs the
    other way with `FlipY`.
  - The label's `TxtAngle` makes it read as in the box, and a save reads the flips back from it. The line keeps the box's
    length and takes the height its master draws (0.315 in and 0.394 in).
  - Its connection points and text block are that box's. A connector fixed to a side that moved in with the thinner box follows
    it, its legs kept as keeps them; a curved one keeps the file's path.
  - **A block arrow** keeps what its style gave `direction`, `dy` and `notch` in `User.drawio_arrow_values`, which `.vsdx` and
    `.diacraft` hold too. A save as draw.io writes them back beside the arrow's name.
  - **A BPMN or C4 shape** does the same with `User.drawio_library_values`: what its style gave `direction`, `outline`,
    `symbol`, `bpmnShapeType`, `taskMarker`, `gwType`, the loop, compensation and ad hoc keys, `bpmnTransferType` and
    `isCollection` (a C4 shape: `direction`). Each is only a word of letters, digits, `_` and `-`, and a flag is `0` or `1`. A
    shape drawn as a master keeps it too.
  - **Every library shape** keeps the settings of its style that the reader does not read, such as `dx`, `indent` and `mainText`,
    in `User.drawio_params`: `key=value` joined by `;`, at most 40 keys and 2,000 bytes. A stand-in, a master, a figure and a
    group do.
  - A key has 1 to 40 letters, digits and `_`, with no digit first. A value has 1 to 200 characters, none of them `;`, `=`, `<`,
    `>`, `"`, `&` or a control character. The keys whose address draw.io opens or fetches are never kept: `link`, `fontSource`
    and `indicatorImage`.
  - A kept setting is not counted with the style keys that were ignored. A shape with a setting that is not kept is counted once
    (`drawio_params_not_kept`): "*N* shapes keep only part of the settings of their library shape".
  - **An HTML label** with markup in it keeps its own `value` in `User.drawio_label`, which `.vsdx` and `.diacraft` hold too.
    A save as draw.io writes it back while it still reads as the shape's text: its headings, lines, classes and spaces stay.
    A label past 64 KiB, or past 16 MiB of kept labels in one drawing, is counted (`drawio_label_not_kept`): "*N* labels are
    too large to be kept as the file has them. A save as .drawio writes them anew".
    - A label with a script, a frame, a picture, a form, a comment, an `on…` attribute, a `javascript:` or `vbscript:` address
      or a `style` that loads something is not kept.
    - Also not kept: a label with a character that the reader drops, such as one that turns text round.
    - A kept label is written only while each address in it is the shape's link. With placeholders on, no tag of it may hold one.
  - **A `figure` row** needs no master. The reader draws the vertex as `shape=ellipse` is drawn, moves a connector's end to the
    ellipse, keeps `drawio_shape`, and counts it as drawn. The oval and the circle of the flowchart library are drawn for every
    `direction`, which stays in `User.drawio_direction`.
  - **The reader** makes a vertex of a master row as a stand-in and marks it with three transient `User` rows. It does not when
    the vertex holds a member or an `image`, or when no row of its name fits its style. A name with no condition asks that
    `direction` be east.
  - A marked shape is counted as drawn (`drawio_library_shape_drawn`, with its key), not as a stand-in.
  - **The swap** is one step of the engine that `file.open`, `convert` and `export`, the MCP server and a paste of draw.io text
    all take before the finish. In the browser an open first waits for the file of the master's stencil.
  - The swap brings the master into the drawing once, charged to the open's memory. A master that does not fit or resolve
    leaves its shapes as the stand-ins they were, counted so.
  - Each marked shape becomes an instance of it. The outline is the master's, and the stand-in's own `Geometry` goes. The box,
    turn, flips, fill, line, `Rounding`, text and its rows, data, locks and the `User` rows `drawio_shape`, `drawio_icon` and
    `drawio_icon_key` stay.
  - A label in its box loses the cells that place it, so the master's text block shows. A label outside the box, or turned,
    keeps them.
  - The label is the shape's own text. A cell with none shows none of the words its master holds, such as a C4 shape's data or
    the Text Annotation's "Text". A BPMN instance takes the typing itself (`IsTextEditTarget` 1), so what is typed on it is the
    file's label.
  - **Connection points.** A `points` list is the shape's own rows, in place of the master's. With the four standard rows the
    master's show, and a connector glued to one of the four is glued to the master's row at the same place (within 0.5 px).
    Else it keeps a row of the shape's own, as does a row the reader added for a fixed end.
  - The parts of a master that is a group (the Cube, the Pyramid, the Semi Circle, the Smiling Face and the BPMN shapes) take
    the file's fill and line on opening. A part keeps what its master sets itself: a face of the Cube or Pyramid keeps its
    shade, the Smiling Face's eyes stay the line colour, and an End Event's ring stays thick.
  - **Saved as `.drawio`**, or copied in draw.io's clipboard form, a shape that is still an instance of its row's master, with
    no `Geometry` of its own, is written with `shape=<its name>` and its icon key. draw.io then draws its own library shape.
  - A block arrow writes the `direction`, `dy` and `notch` of its file while they choose its master. An arrow that Replace Shape
    gave another master of its name writes what chooses that one: `direction` when it is not east, `dy=0` and `notch=15` for the
    Chevron, `notch=15` for the Notched arrow.
  - A shape written by its name has the settings of `User.drawio_params` after its style. Each is checked again, and a key that
    the save writes itself is left out. A shape that stops being written by its name loses them, and the save counts it
    (`drawio_write_params_dropped`).
  - A BPMN shape writes the values that chose its master: `outline` for an event, `outline=none` and `symbol` for the older
    gateway, `bpmnShapeType` for a sub-process or call activity. Where several choose it, the file's own word comes back from
    `User.drawio_library_values` (`outline=catching`, `symbol=parallelGw`).
  - It then writes the file's other words, among them an event's `symbol`, a task's `taskMarker` and a gateway's `gwType`.
    A word stays while the Shape Data row still says what the word says. A kind chosen in DiaCraft writes the first word of
    its row, and a kind with no word writes none. A shape that Replace Shape gave another master writes none of the old words.
  - Its other keys are a vertex's, and `points` come from its own `Connection` rows only. An edit of the outline, or Replace
    Shape, ends the way back.
  - A Notched or Striped arrow with both ends free is written the same way, as a vertex as long as the line and as high as the
    shape, with its `rotation` and flips. With a glued end it is written as an edge, without the library name.
  - The parts of a group master are draw.io's to draw, and are not written in a save or a copy. Text typed into a part, or an
    edit of its outline, ends the way back, and the shape is then written as the group it is.
  - A figure's shape is written with its name the same way while it is no master's instance and its one outline is still the
    ellipse. One made a rectangle is written as that rectangle. Saved as `.vsdx`, `.odg` or `.diacraft`, a library shape is an
    instance like any other and keeps its `User` rows.
  - **Data and labels in a save.** A shape that keeps a library name (`User.drawio_shape`) writes the Shape Data it holds
    itself, the file's and the person's, not the rows its master gives it, nor a BPMN shape's kind rows that its style says. So a
    draw.io file that is opened and saved gains no data, and a row a person fills in is written. Inherited rows are not counted
    as data kept as text.
  - A label beside, above or below its box, as high as the box and at least as wide, is written as that label position. That
    covers `annotation_2`'s, and any cell whose label position puts it outside without `whiteSpace=wrap`.
  - Such a label is written with the shape's own four margins and no offset that moves the block, and `whiteSpace=nowrap` when
    it is wider than the box. A save and an open again keep the block where it was, on one line. A wider one also keeps where it
    begins, ends or is centred (`align=left`, `right` or `center`).
  - **A flip moves no label.** The pins of a flipped shape's text block are mirrored back (`labelPosition=right` with `flipH`
    has `TxtPinX` `-Width*0.5`), and a label that does not wrap stays against the side it is aligned to. The title of a flipped
    lane that holds shapes is the exception: it goes with its header to the other side.
  - Vertical text keeps `TxtAngle` of the other sign under one flip, so it reads from bottom to top. An opened and saved file
    writes the file's own `labelPosition`, `verticalLabelPosition`, `align` and `horizontal`.
  - **The card** says "*N* shapes from draw.io's shape libraries are drawn with DiaCraft's shapes of the same kind". The
    stand-ins' line names the three libraries with most of them ("*N* shapes from shape libraries DiaCraft does not draw are
    shown as rectangles: 7 of mxgraph.cisco19, 3 of mxgraph.office, 1 of mxgraph.mockup, and 1 more").
  - The `imported` field's note of that class has `libraries`, as `[name, count]` pairs. The shapes of draw.io's other
    libraries, and the names DiaCraft draws no figure of, open as rectangles that keep their name. The nine floor-plan shapes
    open with their outline, and a rectangle with a dark fill shows its line alone.
  - **Two shapes of its form mock-ups are drawn too**, and keep their names. An `anchor` shows its label alone. An `rrect` is a
    box whose corners have the radius `rSize`, 10 px where it gives none, and a save writes the radius that it has then.

### Saving a draw.io file

- `file.save_as {path}` with a name ending in `.drawio` or `.dio` (any case; `.dio` is another name for the
  same file) writes every page of the drawing as a draw.io file. It writes to a temporary file beside the target, renamed
  over it, as every save does.
  - **Every page writes its units** (`diacraftUnits` after its name) on every save, Save As and export. That is the unit of its
    `DrawingScale` by its own code, also one outside Measurement units' list (`P_PT`, `C_D`, `NM`, `DL`, `DP`, `DT`, `DE`), so
    DiaCraft reopens the page in it.
  - A cell with no unit, or one that is neither a length nor a time, writes `IN`, Inches (decimal). A colour page is written as
    no page and carries none, and Copy as draw.io Diagram writes none.
  - **A page with a drawing scale** has it as its `pageScale`, and the mark `diacraftScaled="1"` on its `diagram`. Each size on
    paper is written times the scale. Words of 10 points on a plan of 1:50 are 694.44 px, and a line of 1 point
    is 69.44 px, beside walls in the same px. Each page goes by its own scale, a background page too. An open gives back the
    sizes the drawing had.
    - It is a scale set in DiaCraft, or that of an opened `.vsdx` or `.odg` drawing.
    - A page that enlarges its drawing, such as 10:1, writes these sizes to five decimals. A hundredth of a px would be much of
      a thin line there.
    - A scale outside 0.001 to 1,000 drawing units to the paper unit, such as 1 inch to 100 feet (1,200), is written as 1, with
      no mark, and no size is multiplied. It is counted (`drawio_write_scale_dropped`).
  - **A page that a draw.io file gave a print scale** is written with that scale and its paper.
  - **A page is written large enough for its shapes.** The file holds a place, a size and a page to a hundredth of a px. So
    `pageWidth` and `pageHeight` are rounded up to the next hundredth where a shape that ends on the page's edge would be
    written past it, and a metric page reopens at its own size. An open takes an end within 0.02 px of an edge (times the page
    scale, when that is above 1) as on the edge.
  - **A link of a page itself is not saved**, because the file has no place for it, and each is counted
    (`drawio_write_page_link_dropped`: "1 link of a page was not saved: this type of file has no place for it.").
  - **A page that a shape reaches past is said** (`drawio_write_page_grown`). The paper is not moved or stretched to hold such a
    shape. draw.io shows more pages for it, and an open makes the model's page the whole grid of them, so the page comes back larger
    than it was: a shape above the top edge gives a page twice as high.
  - **A dashed line is written as the page draws it.** `dashPattern` holds the marks and gaps of the line's pattern in line
    widths. Under a flat cap (`LineCap` 1) each mark is one width longer and each gap one shorter than the pattern's list, which is
    for a round cap. The file has no place for a flat or a square cap, so such a line is counted
    (`drawio_write_effect_dropped`): opened again here, its marks have round ends.
  - **A line drawn with a pattern master is written as dashes where the master is a dash, and as a solid line otherwise**.
    It is counted the same way.
  - **The titles of the phases of vertical swimlanes keep their place.** They read from bottom to top in a strip of their own, and
    the phase's cell has no place for that. So a text cell over the strip, inside the phase's cell, holds them. draw.io moves it with
    the phase, and opened again here the phase is a group with that text in it.
  - **The file becomes the drawing's own**, and the drawing is marked saved. A drawing that stands on a `.drawio` is written as
    a `.diacraft` file, a VSDX type or an `.odg` from the model. The words for a name of no type list `.drawio`,
    `.drawio.svg` and `.drawio.png`.
  - **Refused, and nothing is written:** a stencil ("a stencil is not saved as a draw.io diagram"). So is a drawing that holds
    a macro project, unless `drop_macros` is true (`MacrosNotAllowed`); the drawing keeps the project, and every later
    `file.save` into that file leaves it out again.
  - A drawing past the writer's budgets is refused in the writer's words. Every file is counted by the reader before it is
    written, and is refused when the reader refuses it, past its budget of work or memory above all.
  - An outline of more sections or rows than the reader builds of a stencil is saved as a rectangle
    (`drawio_write_outline_as_box`). A shape or page with more rows of shape data than are read (320,000, a master's counted
    with its instance's) is refused by name.
  - **Holes.** Filled parts of a shape that share area are written as one path, so that a hole stays a hole. Each shape has a
    share of the work of one write for this. An outline past its share is written section by section as it is, so a hole in it
    may show filled, and it is counted (`drawio_write_holes_unsettled`). It is never written as a rectangle for that, and an
    outline of a few simple figures is always written whole.
  - **Hidden words.** A label that the page does not show is written hidden (`noLabel=1`). That is a shape with `HideText` on
    or a `DisplayMode` of 0, a text of no size or fully transparent, and a member on hidden layers in a shown group. A
    transparent layer color hides a label too.
  - **Hidden letters** are written as they stood: `font-size:0px`, or a `color` of no opacity. A run more see-through than the
    rest of its label writes its own opacity (`color:rgba(r,g,b,a)`), and `textOpacity` is that of the most opaque letters. A
    `.vsdx` or `.odg` save keeps them as the hidden words.
  - `drop_objects` is accepted and changes nothing: an embedded object is written as the picture it shows.
    `file.check_compatibility` of such a name answers `writer: "drawio_model"`, with nothing written.
- `file.save` of a drawing whose own file is a `.drawio` writes it again from the model, in the form (plain
  or compressed) of the Save As that made it its file.
  - **The session keeps no byte of the file**: each save writes it whole, with its summary. A name of another format is refused
    ("the drawing's file name must end in .drawio or .dio: use file.save_as to give it one").
  - A file that something else changed on the disk is replaced only with `force`. `file.status` says `format: "drawio"`,
    `variant: "drawio"` (`"dio"` for a file named so) and `kind: "drawing"`. An opened draw.io file stays a drawing with no
    file.
- `file.export {path}` with such a name writes a copy with every page. It changes nothing in the drawing: no
  undo step, no saved mark, no file given to it.
  - `page` is ignored, and `dpi`, `text` and `transparent` are refused. The drawing's own file is never written. A stencil is
    refused, and a macro project is left out with a note in the summary (`drawio_write_macros_left_out`).
- `compressed` of `file.save_as` and `file.export` (true or false, false when left out) chooses compressed
  pages, and `file.save` keeps the form of the last Save As.
  - `diacraft-cli convert` takes `--compressed` for a `.drawio`, `.dio`, `.drawio.svg` or `.drawio.png`, and refuses it for any
    other type.
  - The open's answer says how a file stored its drawing (`file.form`), so a frontend can ask for `compressed` when it saves a
    drawing that came from a compressed file.
- Every `.drawio` write answers `format: "drawio"`, `variant`, `pages` and **`written`**: `{name, pages,
  notes: [{class, count, cases}]}`. The key `name` is the file's name as the person typed it, and there is a class for each
  kind of thing the file cannot hold.
  - The summary's sentences are the first always, then one for each class counted, and none names the format. `convert` prints
    them to standard error, one a line, and the MCP server's `command_run` answer carries the field.
  - A shape that is saved under its library name, as the master it opened as, is counted for behaviour and locks
    (`drawio_write_behaviour_dropped`, `drawio_write_lock_dropped`) only for the rows and cells of its own sheet. What its
    master brings was never in the file, and an open brings it again.
  - The ground of a page design is drawn plain whatever the drawing's styles say, so a drawing drawn by hand counts no effect
    for it, in a `.drawio` write or in an Excalidraw one.
- Locks, text blocks, routes and glue, for Save and Copy alike.
  - **Locks.** `LockAspect` 1 is `aspect=fixed`, which the reader reads back as `LockAspect`. `movable=0`, `rotatable=0`,
    `deletable=0`, `editable=0`, `resizable=0` and `locked=1` are written on connectors as on shapes. The locks with no key
    are counted (`drawio_write_lock_dropped`).
  - **A text block** of a 2-D shape can stand level in the box but not in the default place: moved, or of another size, as a
    Basic Ellipse's text is. It is written as the margins (`spacing…`, negative past the box) that leave the text the same
    room.
    Flips and turn are counted, and it is not counted as moved.
  - **A label turned half round or three quarters against its box** is saved with both flips changed and `rotation` half a turn
    on. That draws the same, and the label reads as it does in DiaCraft. It holds for every 2-D shape with text but a lane and a
    group whose members are written, because draw.io turns no member with its group. Those two are counted as below.
  - **A connector's text** stands at its share of the route and its distance to the side. A text that stands off an end or a
    corner of the route, not square to it, has no side. The whole way from that place to the text is its `offset`, so the text
    stays where it is.
  - **A negative margin** of a shape (`LeftMargin` and the others below 0) takes the text past the box in DiaCraft, and is
    written as the negative `spacing…` of the same size.
  - **The text of a label** with several paragraphs, runs, indents or a line height of its own is HTML: a `div` for each
    paragraph, a list for bullets. Spaces are `margin-top` and `margin-bottom`, indents `margin-left`, `margin-right` and
    `text-indent`, and a line height `line-height`. The space above the first line and below the last is taken off
    `spacingTop` and `spacingBottom`. Tab stops, letter spacing and some other formats have no place in the file and are
    counted (`drawio_write_text_format_dropped`). In a drawing from another program's `.odg`, whose lines are measured by
    the font, a single line is draw.io's own line of 1.2, 150 % is `line-height:1.8`, and the larger of two spaces counts.
  - **A label over its shape that does not wrap** opens with a text block as wide as its words. It is saved with
    `whiteSpace=wrap` and the margins of that block, so draw.io can break it where its letters are wider.
  - A block turned some other way against the box, or turned a quarter and not the size of the box, is counted
    (`drawio_write_text_moved`). A lane's heading stands where draw.io puts a lane's title, so it is not counted.
    A shape with no text writes its margins alone.
  - **A route** that was not all written, because its `Geometry` was past the rows read or it has more than 4,096 points, is
    straight or shortened. It is counted (`drawio_write_route_cut`: "1 connector was saved with a straight or shortened
    route, because its route could not be written whole.").
  - **A route's style.** A connector DiaCraft routes (it holds `User.DiaCraftRoute`, as every connector read from a `.drawio`
    or `.odg` file does) that draws at right angles is `edgeStyle=orthogonalEdgeStyle`. A curved one is `curved=1` with
    `edgeStyle=none`, or with `edgeStyle=orthogonalEdgeStyle` where it follows its shapes. The rest are `edgeStyle=none`.
  - A route with a slanted leg is `edgeStyle=none` with its points, so that draw.io draws it straight between them. An
    entity-relation and an isometric connector of a draw.io file have such a route.
  - Right angles means that its own `ShapeRouteStyle`, or the page's `RouteStyle` where that is 0, is neither straight (2) nor
    centre to centre (16), and its `ConLineRouteExt` is not 2. `ConLineRouteExt` 1 says nothing of it: the Connectors menu
    and the draw.io reader write it on right-angle and straight connectors alike.
  - **A floating end of a right-angle connector with waypoints stays floating**, where the connector has a bend. Waypoints
    are those of the file it was read from, or of a segment dragged by hand. The end is saved with no `exit` or `entry` keys,
    so that draw.io chooses its point again when the shape moves. A few such ends look a little different when the file opens.
  - **A floating end of a right-angle connector with an automatic bend**, one with no waypoints, is saved at its place on the
    shape's side. It gets `exitX`, `exitY`, `exitDx=0`, `exitDy=0` and `exitPerimeter=0` (the `entry` keys for the end), its
    place as shares of the shape's box to four decimals, the shape's turn and flips taken back.
  - So is a floating end of a loop, a connector with both ends on one shape, with waypoints or without.
  - **An end on the line below a lifeline's head** is glued to a point. It is saved floating when the connector has waypoints and
    the one beside the end puts it there again, and else at its place. It is at its place on a lifeline with a `direction` too,
    and on one whose outline is drawn in front of its members.
  - **A loop with no line**, one with both ends at one place on its shape, is saved with `exit` and `entry` keys at that one
    place. draw.io and DiaCraft then show no line for it when the file opens.
  - So is a floating end of a right-angle route with no bend that runs beside the centre of a glued shape. "Beside" means more
    than 1/100 px off that centre. draw.io and DiaCraft would put such an end in line with the centre, or turn the route there.
  - **A curved connector follows its shapes** where draw.io draws its route again. It is saved with
    `edgeStyle=orthogonalEdgeStyle` and no `exit` or `entry` keys, so that draw.io moves its ends with the shapes. All of these
    hold for it:
    - its route has level and upright legs, and no waypoints of a file or of a segment dragged by hand;
    - its ends are glued to the whole of two shapes, as a floating end of a draw.io file is, and as an end drawn in DiaCraft on a
      shape away from its connection points is;
    - draw.io's ends and bends, worked out from the boxes of the two shapes and the corners written, are each within 1.1 px of
      the connector's;
    - with no corner, it is one leg through the centres of its shapes, with a gap between them.
  - A curved connector that was saved so opens with its corners as waypoints, and a save writes it so again. Once its route is
    changed, it is written as any other curved connector.
  - A floating end of any other curved connector is saved at its place when the leg at it, made longer into the shape, misses
    the centre by more than 1/100 px. Each end is tested alone. A floating end would move along the outline, and the curve would
    change with it.
  - draw.io and DiaCraft both show an end saved at its place where DiaCraft drew it, and every corner stays. In draw.io the end
    is fixed there, so it does not slide along its side when the shape moves, and DiaCraft reads it back as glued to a point.
    After a shape is moved in draw.io, connectors with an automatic bend may need to be drawn again, and so may curved
    connectors that do not follow their shapes.
  - A right-angle route with no bend through the centres of its shapes reopens with its ends where they were. Its floating ends
    are saved with no place and stay floating. So do the floating ends of a straight connector, of a curved one whose leg runs
    toward the centre, and of one on a connector.
  - **What places an end.** A shape of a draw.io file keeps in `User.drawio_perimeter` a `perimeter` that its saved outline
    would not give, and a connector keeps `perimeterSpacing`, `sourcePerimeterSpacing` and `targetPerimeterSpacing` in
    `User.drawio_spacing`. A save writes them again, so that the connector ends where the file had it.
  - **The points of a turned or flipped shape** go back so that draw.io takes each to the place it has in DiaCraft.
    For a shape saved with a `direction`, the shares of its `points` and of the ends glued to it are turned
    back first, and `anchorPointDirection=0` is written where the shape keeps it. For one saved with a flip, each entry of
    `points` has the third number 0.
  - **Glue to a point of a 1-D shape** is a share of the box of the points of its cell (a line of no height has a box of no
    height). DiaCraft's reader reads it back as glue to a point added on that connector.
  - **An end on the middle of a connector's own path** (the row adds for a floating end) is written as a floating
    end on that connector, with no `exit` or `entry` keys.
  - **Glue to a connection point the shape does not have**, such as a point of a 1-D group that is written as a group, is a
    fixed end at the end's own place.
  - **A control handle's glue** is not written, for draw.io has no handle. A handle that is glued is no end: the connector keeps
    its two ends, and each glued handle is counted (`drawio_write_glue_dropped`), on a 2-D shape too.
  - **A see-through gradient** is written with the fill's one opacity (`fillOpacity`): the stops' own where all are alike, else
    the mean of the first and the last, counted (`drawio_write_gradient_approximated`). A gradient with no stops of its own takes
    the opacity of the foreground color.
  - **An end holds on a line**, known by its two formulas, is written as glue to the line, fixed at its shares of
    the box of the line's written points (`exitDx=0;exitDy=0;exitPerimeter=0`, the `entry` keys likewise). Any other formula
    of an end is written as its value.
  - **The drawing's rows.** Every `Geometry` row read for the shapes of one write comes out of one budget of 4,000,000 rows,
    beside the 100,000 of one shape. A shape past it is a rectangle (`drawio_write_outline_as_box`), and a connector straight
    (`drawio_write_route_cut`).
  - The connection points of one write share a budget of 4,000,000 `Connection` rows. A shape past it, or past its own 4,096, is
    written without a `points` key and counted (`drawio_write_points_dropped`). The shape data of shapes and pages share a
    budget of 4,000,000 `Prop` rows, and past it the save is refused in words.
- **A save, and Copy as draw.io Diagram, write DiaCraft's two diamonds as `diamondThin`**: the filled one with
  `startFill=1` or `endFill=1`, and the hollow one (line end 22) with `startFill=0` or `endFill=0`.
  - `startSize` and `endSize` are such that the file opens with the same master and size class. For a class that no size gives,
    such as one you chose on a heavy line, it opens with the nearest length. Where the size to write is Very Small's, neither key
    is written: draw.io's own size stands for it.
  - A custom end is a filled diamond when it is a master DiaCraft makes, or one of its name, and it draws the same picture. Any
    other custom end is written as `classic`.
- **A save, and Copy as draw.io Diagram, write line jumps as `jumpStyle`, `jumpSize` and `noJump`.**
  - A connector with a jump over a connector drawn before it gets `jumpStyle` (`arc`, `gap` or `sharp`; a jump of 3 to 7 sides is
    `arc`) and `jumpSize`, which is left out when it is 6.
  - draw.io's jumps go only over connectors drawn before. A connector that jumps over one drawn after it, as `LineJumpCode` 1, 2,
    3 and 5 can have it, is counted once (`drawio_write_jump_dropped`), and keeps its `jumpStyle` only for its other jumps.
  - Crossings close together share one jump. That jump goes over every connector it crosses between its two ends, so it can go
    over one drawn before and one drawn after.
  - With `LineJumpCode` 4, a connector with no jump gets the two keys too, unless its own `ConLineJumpCode` is 1, 3 or 4,
    so that the file says what happens at the next crossing. One with `ConLineJumpCode` 4 that is not curved gets `noJump=1`.
  - With `LineJumpCode` 0 and no connector that chooses jumps of its own, no key is written.
- A name ending in `.drawio.svg` or `.drawio.png` (any case) is written as that picture with the whole file
  inside. This holds for `file.save_as`, `file.save` of a drawing whose own file is one, `file.export` and `diacraft-cli
  convert`. A plain `.svg` or `.png` stays the picture export.
  - A `.drawio.svg` is the SVG export of one page (the first that is not a background, or `file.export`'s `page`) whose root
    gets one more attribute, `content`, holding the file escaped.
  - A `.drawio.png` is the PNG export with one `tEXt` chunk `mxfile` right after `IHDR`, holding the file percent-encoded.
  - `content` is at most 64 MiB and the whole image at most 256 MiB. The writer reads the whole image back as an open reads it,
    and a refusal writes nothing.
  - A Save As makes the image the drawing's own file (`variant: "drawio_svg"` or `"drawio_png"`, in the answer and in
    `file.status`). A Save writes it again, in the form the Save As chose, the picture drawn as a plain export draws the first
    page: 96 pixels to the inch, white paper, text as text.
  - The save's answer has `written`, with the summary, and `skipped`, what the picture left out or drew by a stand-in.
  - An export is a copy. `page` chooses the page drawn, `dpi` and `transparent` act for a PNG, and `text` and `transparent` for
    an SVG. The answer is `{format: "drawio", variant, pages, page, width, height, written, bytes, skipped}`.
  - A stencil is refused, and a macro project is handled as for a `.drawio`. The window offers the two types after `.drawio` in
    Save As and Export, the browser too. For a drawing opened from an image it offers that image first, named
    `<stem>.drawio.svg` or `<stem>.drawio.png` in its folder.
- A page that a draw.io file gave a format is written with no mark, and no size of it is
  multiplied. An open and a save give back `pageScale`, `pageWidth` and `pageHeight` as they were, also in a drawing saved as
  `.vsdx`, `.diacraft` or `.odg` in between. What a person changes on the page is in the file:

  | Change | `pageScale` | `pageWidth` and `pageHeight` |
  |---|---|---|
  | None, or of shapes, data and layers | The file's | The file's |
  | Auto Size makes the page larger, or it is given a size of whole sheets | The file's | The file's |
  | Another printer paper, or the paper held the other way | The file's | That paper |
  | The page is turned | The file's | The file's, turned |
  | Another print zoom (`ScaleX`) | 1 over the zoom, from 0.001 to 1,000 | The printer paper |
  | The print is fitted to sheets (`OnPage`) | 1 over the zoom of the fit | The printer paper |
  | Another page size, not of whole sheets, with Auto Size off | 1 over the print zoom | The page over `pageScale`, so the page is as large in draw.io |
  | A drawing scale is set | The drawing scale, with the mark `diacraftScaled="1"` | The page on paper |

  - Taking the drawing scale off again gives the print scale back.
  - A drawing that DiaCraft 0.3.0 saved holds a print scale as the scale of its page, with the `User.drawio_print_scale` row
    alone. It is written with that `pageScale` and no mark.
- **A file saved again.** A `.drawio` file that DiaCraft wrote keeps the numbers of its connectors when it is
  opened and saved again. They are the places of a connector's ends and waypoints, the shares at which its ends are fixed, and
  whether it draws at right angles.
  - The open keeps these numbers beside the drawing (`Document::file_lines`), and a save writes them for each connector whose
    ends, glue and route are as the open left them. No format stores them.
  - A connector whose route an edit changed is measured again, and an undo of that edit brings its numbers back. A connector in a
    group that moves keeps its numbers, which are measured from the group.
  - A file of another program is written. DiaCraft knows its own files by `host="DiaCraft"` on the `mxfile`
    element.
  - **A connector's label keeps the place that its file gave it**, a file of any program, until it is moved. The numbers are the
    share along the route, the distance beside it and the offset. A label that is dragged is written where it was dragged to.
  - A waypoint that would be written where the waypoint before it is, within a hundredth of a px, is left out. A curve keeps it,
    because its shape depends on it.
- **A turned connector text.** draw.io does not turn a connector's own label. So a connector whose text lies
  turned on the page, more than 0.01 degree from level, is written as the edge with no `value` and one label cell under it.
  - The label cell is `s<ID>_label` in a saved file: `vertex="1" connectable="0"`, the text and its keys after `edgeLabel;`,
    and a relative geometry at the label's place. Its `rotation` is the heading as draw.io turns it: clockwise, above -180 up
    to 180, two decimals.
  - A level text is the edge's `value`. No edge is written with `horizontal=0`, which would turn the label again.
  - A reopened file reads the cell as the connector's text, and one that lies along its line is laid along it again.
    A field in such a text reopens as a copy of what it showed, because a label cell holds no property of its
    own.
- **Which 1-D groups are edges.** A 1-D shape with members, such as a block arrow, glued at neither end, is
  written as a draw.io group with its members, a vertex at its box, so it keeps its look.
  - Its connection points, and glue to them, are shares of that box, and its text is placed as a group's. Arrowheads on its own
    line, for which a group has no place, are counted with the effects (`drawio_write_effect_dropped`).
  - One glued at an end (a `Connect` row, or an end holds on a line; a glued control handle is no end) is an edge,
    which follows its ends in draw.io. Its members are not written.
  - The write counts it once (`drawio_write_group_as_line`: "1 one-dimensional group with a glued end was saved as a line,
    without its members, because a line has no place for them."). An end glued to one of its members is saved unglued and
    counted (`drawio_write_glue_dropped`).
  - Copy as draw.io Diagram writes both kinds the same way, and its notes say the second.
  - **A 1-D shape with no members that an edge cannot show**, glued at no end, is a vertex of its path with a stencil, as an
    arc is. That is a shape that closes on itself (a polygon, or a curve that comes back to its start, such as a pie slice) or
    that draws several lines, such as a bus. A connector DiaCraft routes is one line, however its line jumps cut it, and so
    are sections that each go on where the straight line before them ends.
  - It is filled as a 2-D shape is, with the renderer's rounding of its corners, where it closes. Its label reads as it does on
    the page, and a level one is spaced in the cell to lie where DiaCraft has it. Glued at an end it stays an edge, which has
    one line, and the other lines are left out and counted (`drawio_write_runs_joined`). An outline of one line of straight
    legs that does not close is a line.
  - **An edge follows the line the shape shows.** A section with no line is not its route, and a path with no line at all is
    written `strokeColor=none`.
  - **A 2-D shape whose frame has no width or no height** and whose lines run outside it, glued or not, is a cell of the box of
    what it draws, with the path as a stencil. Its words stand where its text block stands on the page, spaced from the sides of
    that box; a block of no width keeps them in the box and is counted (`drawio_write_text_moved`). A 1-D one follows the edge
    rules above.
- An open makes a connector's second and later label cells text shapes tied to its route
  (`PNTX(PAR(POINTALONGPATH(Sheet.<c>!Geometry1.Path,<t>,<d>)))` and `PNTY(…)`, plus an offset). A save writes such a shape as
  a label cell under its connector's edge, so it follows the connector in draw.io and opens again tied.
  - **The text of an arrow of an Excalidraw drawing** is tied too: both its pins take one point with a step along the arrow. It
    is written the same way. The step, turned by the leg that it runs on, is added to the cell's `offset`, and the file opens
    it again tied.
  - The cell is `vertex="1" connectable="0"`, its text and keys after `edgeLabel;`, with a relative geometry `x` = 2*t* − 1 and
    `y` = *d* in px. It holds the offset, its width and height when it has them, and `rotation` when it is turned.
  - The side is taken from the connector as it shows: a mirrored connector writes *d* the other way. The label cells of a
    connector follow its own cell and its turned text, whatever the drawing order was, so a reader takes the connector's text
    first.
  - A **figure** on a connector is written back as a cell of it, with its size, place and style, and with its words or none.
    A figure whose pin was moved off its middle (`LocPinX`, `LocPinY`) stays where it shows. One that a person moved is written
    as a shape of the page. A hidden label cell is written hidden, and one with data, a link or a tooltip keeps its wrapper.
  - **A label's fill or line of its own is kept as an approximate box.** The fill is `labelBackgroundColor` and the line
    `labelBorderColor`. A dash pattern, weight, transparency, gradient or shadow of them is counted
    (`drawio_write_effect_dropped`).
  - With no fill, `labelBackgroundColor` stays the background of the words, so a label with a line and such a background opens
    again as a box filled with it. A box as big as its text is written with no size.
  - **The label is written as a shape** when its pin is not that formula (a person moved the label, or the page was past its
    2,000 tied labels). So it is when the connector is not written as an edge beside it, a connector is glued to it, or a label
    that is no figure has no text and no data.
  - A connector with no text of its own reopens with its first label cell that has no border as its text, at the same place.
- A save writes again what the open kept of a style that DiaCraft does not draw.
  - A connector whose `shape` was not `connector` is written as an edge with that `shape`, its widths and its fill. It is drawn
    plain in DiaCraft, and a `link` without arrowheads.
  - A library shape that goes back by its name has the settings of its style again, such as the shaft of an arrow or the words of a
    wireframe. One whose outline was changed has not, and the card counts it.
  - A table row is written as `shape=tableRow` with the sides it draws, while its outline is still a row's. It says the width of
    its title, 0 for a row with none, as draw.io gives a row that says no width a title of 40 px.
  - A table that was read from a `.drawio` file is written as `shape=table` with its title's size and its line keys, so draw.io
    draws its lines again, while its outline is still a table's. The fill of its title goes to `fillColor`, and that of its
    body to `swimlaneFillColor`. A table with a merged cell, or with a row that has a title of
    its own, is written as a stencil that draws the same box and lines, and a title at its top stays in its bar.
  - A dark stand-in that opened without its fill, saved by its name, is written with its file's `fillColor` again, and with
    `strokeColor=none` where the line was DiaCraft's. A fill or a line that you gave it is written as it is.
  - **A fill pattern of lines or dots** (2 to 24) is written with `fillColor` the color of its marks, `FillForegnd`, and the keys
    of draw.io's `fillStyle`. A fill that the file had keeps the file's keys while they still give its pattern, so `dashed` and
    the zigzags go back as they were. A color behind the marks is lost, for draw.io has none, and the shape is counted
    (`drawio_write_fill_pattern`). So is a shape with any other pattern, which is written solid. With no line, the line's width
    is written beside these keys, because draw.io takes the gap of the marks from it.
  - A line feed at the end of a text adds no line and is not written.
  - A picture's `opacity`, which DiaCraft does not draw, and the `labelBorderColor` round a label that has words are written
    back.
- A save, and Copy as draw.io Diagram, keep what hides nothing: the stacking, holes, lanes and the words of
  a group.
  - **The stacking.** draw.io draws a later layer over an earlier one. Where writing layer by layer would put a shape under one
    that it lies over in DiaCraft, the page has as many layer cells as its stacking needs. A further cell of a layer is named as
    the layer, with its id followed by `_2`, `_3` and so on (`1_2`, `L2_2`), and an open reads them as the one layer. Hiding or
    locking one of the parts in draw.io leaves the others as they are.
  - **What lies over what.** A shape lies over another when the box of a figure, a line's leg or a text block of one shares a
    point with one of the other. Shapes that only touch do not, and a hidden shape counts as a shown one.
  - **The limits of the stacking.** A page gets at most 200 further cells and compares at most 10,000,000 pairs of boxes. Past
    either, the shapes that are left go to their layer's last cell, and the page is counted once (`drawio_write_order_changed`).
  - **A hole** is one `path` of the stencil with several subpaths, each hole run the other way round than the figure round it.
    Filled figures that share area are written so, so draw.io shows the hole and does not paint it over.
  - **A lane or a pool** with its heading at the top or at the left is written as a `swimlane` (`horizontal=0` at the left,
    `startSize` the heading's size), its title in the header and its colors in `fillColor` and `swimlaneFillColor`. With the
    body filled and the header not, `fillColor=none` is written. Round corners are written as `rounded=1` with their radius, and
    with `swimlaneCorners=1` where they are larger than the header. A lane that opened with no title has `startSize=0` again. A heading
    at the right or the bottom of a group is written with one flip more, and its connection points and glue with it. A title
    longer than its side keeps `align` and `whiteSpace=nowrap`.
  - **A group that hides its own figure** (`DisplayMode` 0, its own or inherited) and has members is written as `group;` with
    no fill and no line. Its words stay, hidden (`noLabel=1`), and its place, turn, flips, data, link,
    locks and connection points stay. A group that had an outline is counted (`drawio_write_group_figure_hidden`).
  - **The words of a group.** draw.io draws a group's own figure and words before its members. A group that draws them over a
    member gets a `group` cell that holds its place, data and locks, and one more cell after its members, the front cell,
    with its figure and words. draw.io fills no placeholder of a plain cell, so a field in those words is
    written as the text it shows (`drawio_write_field_as_text`), and is plain text when the file is opened again.
  - **A group whose words stand on a member** (of [text.md](text.md)) and that has data, a link or a tooltip is named
    by them: the `label` of its `UserObject` holds the words, hidden (`noLabel=1`), and the member draws them. When the file is
    opened, the hidden label of a group that only says what a member says is not read as words of the group.

## Exporting a picture

A program that wants the picture itself, and no file, runs [`page.picture`](page.md#a-picture-of-a-page-for-a-program).

- Unless `text` is `outlines`, the letters of an SVG, a web page and a PDF are text that can be selected, found
  and copied. Each stands where the window draws it.
  - A ligature, a letter with marks and a letter that the face builds from its own letter and accent are text with all their
    characters.
  - An SVG and a web page hold the letters as they are drawn, after `Case` and small capitals. A PDF holds the stored characters.
  - These are outlines: a letter that no face draws, a letter on its side in vertical text, right-to-left and joined scripts in
    an SVG, and in a PDF the text of a face that may not be embedded.
  - Such letters are outlines by themselves, and the words beside them stay text. `skipped` counts each piece of outlines as
    `TextAsOutlines`.
- `file.export` of a page as a PNG, an SVG or a PDF, a print of a sheet, and each page of a web page or a
  presentation have **a minute for the page**, and half of it for its text. A frame of the window leaves out what it has no time
  for and draws it in the next. A file has no next frame, so its counts are larger than the window's:

  | Count | In the window | In an export |
  |---|---|---|
  | Characters of text laid out | 400,000 | 4,000,000 |
  | Characters of the labels of placeholders | 100,000 | 1,000,000 |
  | Steps for the cells a theme answers | 32,000,000 | 1,000,000,000 |
  | Steps for the cells with a formula and no saved value | 32,000,000 | 1,000,000,000 |

  - The shapes, the rows of outline and the pictures of a page have the same counts in both.
  - **A file holds at most 512 MiB.** An SVG, a web page or a PDF that would hold more fails in words, and nothing is written. A
    PDF counts a picture's bytes once, however often the page shows it.
  - **Past the text, a text block is left out whole.** The answer's `skipped` names `TextCharBudget` for the count and
    `TextBudget` for the time, with how many blocks and the first of them.
  - **Past the steps, a shape is drawn without its theme**: a white box with a black line (`ThemeUnanswered`). A cell with no saved
    value reads as its default (`UnsavedUnanswered`). The clock is looked at between shapes, so one shape has at most 4,000,000
    steps of the first kind and 750,000 of the second. One that takes all of the first ends that working out for the page. One that
    takes all of the second is alone in it, and the next shape has steps of its own.
  - Text that was laid out is kept for the next frame in at most 64 MiB, and so are the outlines of letters.
- **A picture's `Transparency`** is drawn on the canvas, in a print and in each export. It takes that share off the picture's alpha
  after everything else, so the shape's fill shows through. The picture's other adjustments (Brightness, Contrast, Gamma, Blur,
  Sharpen and Denoise) are kept but not drawn: `skipped` names `PictureAdjustment` for each picture that sets one, with which of
  them. A metafile takes no adjustment and reports none.

- `file.export` writes the types that the file name ends in: `.png`, `.jpg` (also `.jpeg`, `.jpe`, `.jfif`), `.gif`,
  `.tif` (`.tiff`), `.bmp` (`.dib`), `.emf`, `.wmf`, `.svg` and `.pdf`. It also writes the compressed forms `.emz`, `.wmz` and `.svgz`.
  The diagrams inside pictures (`.drawio.svg`, `.drawio.png`, `.excalidraw.svg`, `.excalidraw.png`), a web page, a presentation and a
  BPMN file take none of `scope`, `shapes`, `options`, `screen_ppi` and `printer_ppi`.
  - **Compressed.** `.emz`, `.wmz` and `.svgz` are the bytes of the `.emf`, `.wmf` or `.svg` export in one gzip stream (RFC 1952).
    It has the best compression, no file name, no time and the system byte 255. The same drawing gives the same bytes on every
    machine. The choices, the refusals and the limits of bytes are the plain type's, and the limits hold for the plain file before it
    is compressed. The answer is the plain type's with `format` `emz`, `wmz` or `svgz`, `bytes` of the file written and `plain_bytes`.
    `.drawio.svgz` and `.excalidraw.svgz` are no types.
  - **What is written** (`scope`). `page`, which is what leaving it out means, is the page on its paper. `content` is the box round every
    shape of the page and of its background pages, with line widths and shadows inside. Guides are not counted, and neither is a shape
    that only a hidden layer would draw. `selection` with `shapes` is those shapes alone, as a copy takes them: a member of a group lies
    where the page shows it, and a container, a callout and a data graphic go with what they belong to. The box is exact and not rounded to
    pixels: a rectangle of 2 by 1 in with a line of 0.0104 in gives 2.0104 by 1.0104 in. A page with nothing to draw under `content`, and a
    selection that draws nothing, are refused.
  - **What does not print**. A picture of pixels (PNG, JPG, GIF, TIF, BMP) leaves out a shape marked non-printing with
    everything in it, and draws a shape on layers only when one of them is both visible and prints. A PDF leaves out a non-printing shape and
    reads a layer by its `Print` cell. SVG, EMF and WMF draw what the screen shows: non-printing shapes too, and layers by `Visible`. So do the
    web page, the slides, the process document, an Excalidraw scene and its pictures, `page.picture`, the clipboard's pictures and every
    thumbnail. A `.drawio.png` follows the PNG and a `.drawio.svg` the SVG, and the drawing inside keeps every shape. A `selection` of which
    nothing is left to draw is refused in words and writes nothing.
  - **Paper.** A page and `content` lie on white in every type. A selection lies on white in a raster type, or on
    `options.background` when given, and on no paper in a vector type. `transparent` (PNG, GIF, SVG, PDF) leaves the paper out. A GIF
    has no half see-through pixels, so what nothing draws becomes its one see-through colour and a white fill stays white.
  - **Size of a raster picture.** It is drawn at the final size, never made larger or smaller from another picture. A side is inches
    times pixels to the inch, rounded to the nearest whole pixel. It is at least 1 and at most 16,384 pixels, and a picture holds at
    most 64 MiP.
    `resolution` is `screen` (`screen_ppi`, 96), `printer` (`printer_ppi`, 600), `source` (the screen) or `{x, y}` of 32 to 400 each. `dpi`
    is a `{x, y}` of one number for both, with no bound of 400 and at most 2400, and is refused beside `resolution`. `size` is `screen` or
    `source` (the part's own inches), `printer` (the part's screen pixels at the printer's resolution) or `{width, height, unit}` of `px`, `cm`
    or `in`. A given size keeps the drawing's proportion in the middle of the canvas, with the background on the sides left over.
  - **A PNG with no `options`** is what it was: 8-bit RGBA, not interlaced. With `options`, also an empty one, it is written as the
    choices say (interlaced unless `interlace` is false).
  - **Choices of a raster picture** (`options`). A key the type does not have, and a pair of choices that do not go together, are refused
    before anything is drawn, and nothing is written.

    | Key | Types | Values | When left out |
    |---|---|---|---|
    | `resolution` | all | `screen`, `printer`, `source`, `{x, y}` | `screen` |
    | `size` | all | `screen`, `printer`, `source`, `{width, height, unit}` | `source` |
    | `background` | all | `#RRGGBB` | `#ffffff` |
    | `rotation` | all | `none`, `left`, `right` | `none` |
    | `flip_horizontal`, `flip_vertical` | all | true, false | false |
    | `interlace` | PNG, GIF | true, false | true |
    | `color_format` | PNG, TIFF, BMP | `bilevel`, `color16`, `color256`, `high16`, `true24`, `gray16`, `gray256` | `true24` |
    | `color_format` | JPG | `rgb`, `ycc`, `gray`, `cmyk` | `rgb` |
    | `color_reduction` | PNG, GIF, TIFF, BMP | `none`, `adaptive`, `diffusion`, `halftone` | `adaptive` for GIF, else `none` |
    | `transparent_color` | PNG, GIF | `#RRGGBB` | none |
    | `compression` | TIFF | `none`, `group3`, `packbits`, `group4`, `lzw`, `modified_huffman` | `none` |
    | `compression` | BMP | `none`, `rle` | `none` |
    | `operation` | JPG | `baseline`, `progressive` | `baseline` |
    | `quality` | JPG | 0 to 100 | 75 |

    Not every pair goes together (Group 4 is bi-level, a bi-level picture takes black or white as its see-through colour only). A
    `compression` or a `color_format` given alone turns the other choices with it, as a dialog does, and a pair given together is checked
    as it stands.
  - **Metafiles.** An EMF is EMF+ Dual. A WMF is made from a plain EMF of the part, so its letters are outlines. Both keep the true
    size. A WMF has no see-through pictures. So a picture that is turned, is cut by an outline or has clear parts is written as an
    opaque one with what lies under it on the page. That ground has 96 pixels to the inch, or fewer where the part is larger than a
    picture may be.
  - **Vector types.** An SVG is in CSS pixels, 96 to the inch, and holds the shapes of hidden
    layers in a group that is not drawn (`hidden_shapes` counts them), for a page and for `content`, not for a selection. A PDF is in points
    and holds at most 200 in a side. None of the four takes `options`, `dpi`, `screen_ppi` or `printer_ppi`, and `text` is for an SVG, a
    PDF or a web page.
  - **Hidden layers in an SVG.** A picture inside a diagram, a web page and the clipboard hold none of those shapes. When the file would
    pass its size limit, they are left out first, and `skipped` says so.
  - **The answer** has `scope` and `part` (`left`, `bottom`, `width`, `height` in inches from the page's lower-left corner), and for a raster
    picture `ppi` (`x`, `y`). `width` and `height` are those of the picture, after its turn.

- Export in the window lists PNG, SVG, JPG, GIF, TIFF, BMP, EMF and WMF before PDF. `.jpeg`, `.jpe`, `.jfif`,
  `.tiff` and `.dib` name the same types. A `.pdf` asks for the options of a published PDF instead of a part.
  - **The part.** The shapes selected when Export is pressed, alone (`scope: selection`). With none selected, the box round every shape
    of the page (`scope: content`) for a raster picture, an EMF and a WMF, and the page (`scope: page`) for an SVG.
  - **The options.** After the name of a PNG, JPG, GIF, TIFF or BMP file is chosen, a card called **PNG Output Options** (and so on) asks
    them. An SVG, an EMF and a WMF are written at once. The card has the groups General, Transformation, Resolution and Size, with the
    lists and first states of `options` above, and one choice turns another as a `compression` or `color_format` given alone does.
  - **Greyed boxes** show what the choice gives: the resolution in pixels to the inch and the size in inches. Screen is 96 times the scale
    of the display the window stands on, and in the browser 96 times the page's ratio. Printer is what the default printer's driver says
    (macOS and Linux), else 600.
  - **OK** sends `file.export` the `page`, `scope`, `shapes`, `options`, `screen_ppi` and `printer_ppi` off the window's thread. **Cancel**
    writes nothing. A number out of its range is said under its box, and the card stays.
  - **Kept.** Each type keeps the choices of its last OK until the program ends, never in a file or a setting.
  - A program that presses the card's controls gets what a person gets. A `file.export` with a `path` opens no card.
  - **Opening it.** In the desktop program a person's export of one of these types opens the picture with the system's program for its type, while
    [`window.openExported`](window.md#recent-drawings-recovery-and-the-start) is on. A program's export or press opens nothing.

## Publishing a PDF

- `file.export` of a `.pdf` with `scope` (`all`, `view`, `selection` or `custom`) or with `pdf` writes several pages with
  their links, a contents list and properties, as the Publish as PDF dialog does. With neither, and with `scope` `page` or `content` and no
  `pdf`, it writes one page as any picture of a page is written, except that a layer's shapes are kept or left out by its `Print` cell.
  A shape marked non-printing is left out.
  `view`, `from`, `to` and `name` are for a published file: without one they are refused.
  - **Pages.** `all` is the pages a print of the drawing covers, in order, hidden pages left out. `page` is the page named, or the first that
    is not a background. `view` with `view` is the part of a page, cut to it. `selection` with `shapes` is one page as large as its page,
    holding those shapes alone (a member prints with its group), with no background page. `custom` with `from` and `to` counts among the
    pages of `all`. A param of another scope, a range that runs backwards or past the pages, and a `scope` of `content` with `pdf` are refused
    in words, and nothing is written. A published page is drawn as a print draws it: a layer by its `Print` cell, a shape marked non-printing
    left out, no paper.
  - **The choices** (`pdf`, an object): `minimum_size`, `color_as_black`, `background`, `properties`, `tags` and `archive`. Left out,
    `background`, `properties` and `tags` are true and the others false.
  - **Links.** The link a shape's drawing carries (the one a web page takes) is an annotation over the box of the shape. A link to
    a page or to a shape of this drawing goes to that page. A link no click follows, one to a page that is not in the file, and links that
    cannot be read are counted in `links_left_out`. So is each link of a page itself, which has no box to stand over.
  - **Contents list.** One entry, the drawing's name (`name`, else the file's name without its type, else its title), with a line for each
    page.
  - **Properties** (with `properties`): the drawing's title, subject, keywords and author.
  - **The answer** is `{format, scope, width, height, bytes, pages: [{id, name}], links_written, links_left_out, skipped}`, with `width` and
    `height` those of the first page in points, and `archive` (the level written) for an archive file.
  - **Tags (ours).** With `tags` the file holds a part for each page, titled with the page's name. A shape with alt text is a figure that says
    its title and then its description. A shape with words and no alt text is a paragraph. A group with alt text is one figure with its members
    inside. Lines, fills and everything on a background page are passed over. A link stands in its shape's element and says its description, or
    else its address or the name of its page.
  - **PDF/A (ours).** With `archive` the file is PDF/A-2b, and PDF/A-2a when `tags` is on and the drawing states a language. Without a
    language it is PDF/A-2b with its tags kept, and the answer says which level was written. It always holds a title and the drawing's dates,
    and letters that cannot be embedded are drawn as outlines.
  - **Color as black (ours).** With `color_as_black` every color of fills, lines, gradients, words and pictures that is not white is black.
    White stays white, and what is see-through stays as see-through as it was.
  - **Minimum size (ours).** With `minimum_size` a picture that has more than 150 pixels to the inch where it is drawn is made smaller to
    that, and a photograph is stored as a JPEG without what the camera wrote about it (place, time, remarks). Lines and letters do not
    change, and the file is never larger than the standard one.
- Export in the window asks **Publish as PDF** after a `.pdf` name is chosen: **Standard** or **Minimum size**, **Open
  file after publishing**, **Options...**, **Publish** and **Cancel**.
  - **Options** holds the page range: All, Current page, Current view, Selection and Page(s). Selection is grayed with nothing selected.
    From 1 and To the last page are grayed until Page(s) is chosen.
  - It also holds Color as black, Include background, Document properties, Document structure tags for accessibility and PDF/A compliant.
    Background, properties and tags are ticked at first. PDF/A grays Document properties and leaves its tick. A range that is not one is said
    in words and the dialog stays.
  - **Kept.** PDF/A compliant stays until the program ends. Color as black, the tags, the page range, the background and the properties go back
    at the next opening, and Standard is chosen each time. Open file after publishing is a setting of the program, kept from the last publish
    (`[interface] open_published`).
  - **Open file after publishing** is drawn only in a window that can open a file with the system's program, and never in the browser. A
    program that presses Publish writes the file and opens nothing.

## Exporting a web page or a presentation

- `file.export {path, pages?, page?, title?, details?, text?}` with a name that ends in `.html` or `.htm`
  (any case) writes the drawing as **one self-contained web page**, and no other file.
  - `pages` is `all` (the default: every page that is not a background, in the order the tabs number them) or a list of page
    ids, each once, in that same order. A background page named there is a page of its own.
  - `page` is one page, and `page` with `pages` is refused. A drawing whose pages are all backgrounds exports its first page, as
    a picture does.
  - `title` is the page's title and heading, at most 1,000 characters. Left out, it is the drawing's file name without its
    type, else the drawing's own title, else the first page's name.
  - `details` (true by default) adds the closed "Shape data" table. `text` is `text` (the default) or
    `outlines`. `dpi`, `transparent` and `compressed` are refused in words, whatever they hold.
  - Each page is the SVG export's picture of it as an inline `<svg>`: its background pages behind it, text as `<text>` that can
    be selected and found, and the alt text as `<title>` and `<desc>`.
  - The picture stands under an `<h2>` of the page's name in a `<section id="page-<id>">`. Before the pages come an `<h1>` of
    the title and, with more than one page, a `<nav>` that lists the pages as links to those sections.
  - **Nothing is fetched and nothing runs.** The file has `<meta http-equiv="Content-Security-Policy">` with `default-src
    'none'; img-src data:; style-src 'unsafe-inline'`, and one `<style>` of DiaCraft's own.
  - It has no `<script>`, no `on...` attribute, and no `<iframe>`, `<object>`, `<embed>` or `<link>`. Every `href` is a link
    of the drawing or an anchor of the file, and every picture is a PNG in a `data:` address.
  - Every text of the drawing is escaped for where it stands. The ids the file makes are numbers (`page-3`, `shape-3-17`) and a
    prefix per page (`p3-g1`), so no id is in the file twice.
  - The file is UTF-8 with no byte order mark, with `<html lang>` only when the drawing states a language. It is at most 512
    MiB: a page that would pass that fails the export in words, and nothing is written.
  - The whole export is held to ten minutes, as a print is, checked before each page is drawn. Past it the export fails in
    words (`the web page took more than 600 seconds`), and nothing is written.
  - The drawing is not changed: no undo step, no saved mark, no file for it. The file is written whole beside its place and
    renamed over it, and the drawing's own file is never written. The command starts no browser.
  - The answer is `{out, format: "html", bytes, pages: [{id, name}], links: {written, refused}, data_rows, data_rows_left_out,
    documentation_plain, links_dropped, skipped}`, with `skipped` as a picture's.
  - `documentation_plain` counts the documentations of the table that are past a limit of one text and so are written as typed,
    and `links_dropped` the links of those documentations that are written as their words. Both are 0 when there
    are none.
  - `links.written` counts the links the file holds: a shape's own link, its other links when the table holds their rows
    (none with `details` off) and the marker. A link of a shape inside a linked shape is not written, and counts as refused. A shape whose
    data cannot be read counts as one row in `data_rows_left_out`.
  - `diacraft-cli export FILE --out x.html` writes the same page for every page, or for the one `--page N` counts. Its `--dpi`
    and `--transparent` are refused, and `diacraft-cli convert` writes no web page.
- A shape's drawing is wrapped, inside the page's `<svg>`, in an `<a>` for its **default** `Hyperlink` row.
  That is the row whose `Default` is true, else the first by `SortKey` among those not `Invisible` (then by row order), else
  the first.
  - The row is resolved by the rule a click follows. An address of the web, FTP or mail is written again from what was
    checked, and passes the window's last check. It gets `rel="noopener noreferrer"`, `target="_blank"` when the row's
    `NewWindow` is true, and the row's `Description` as the link's `title`.
  - A link of this drawing is `#page-<id>`, or for a shape `#shape-<page>-<id>` (the shape's group gets that id), **when that
    page is in the file**. Otherwise it is not written.
  - **Every other address is not written**: a file, a path, `javascript:` or another scheme, a link past the limits of,
    or a link to a page the file leaves out. The shape is drawn plain, and `links.refused` counts it.
  - The writer looks at each address once more before it writes it. It must be an anchor of the file, or `http`, `https`,
    `ftp`, `ftps` or `mailto`, with no space, quote, angle bracket, backslash or control character.
  - The shape's other `Hyperlink` rows that are not `Invisible` are rows of its "Shape data" table (Label `Link`, the value a
    link by the same rules), and count in `links` as the first does. A link is followed by a plain click in the page.
  - The links of a page itself have no drawing to stand round. Those that are not
    `Invisible` are the first rows of the table, under the page's name, by the same rules.
- A shape whose sub-process page is in the file also has a link of its own to that page, a marker. The
  page is the one `process.subprocesses` names ([Diagrams](diagrams.md)): a two-dimensional shape that stands on the page
  itself, with a link to another page of the drawing.
  - The marker is an `<a href="#page-<id>">` with an `aria-label` and a `<title>` of `Open page "<name>"`, and a figure of its
    own: a rounded square with an arrow that points down and right to a short line.
  - It stands after all the shapes of its page, beside the shape's own link and never inside it. So a shape whose default
    link is a web address still leads to its page.
  - The square is 0.15 in on paper, in the lower right corner of the shape's upright box and 0.05 in from its edges. A box
    narrower than 0.5 in or lower than 0.3 in has it right of the box.
  - `links.written` counts it. A page the file leaves out gives no marker, and `links.refused` counts that row as before and
    no more. A shape on hidden layers has none.
- With `details`, a page whose shapes have shown Shape Data rows gets a closed `<details>` "Shape data". A
  shown row is a `Property` row that is not `Invisible`, a master's too.
  - It holds a table of Shape, Label and Value. The shape is its alt text title, else its name, else the first 80 characters of
    its text, else `Sheet.<id>`. The label is the row's label, or its name when it has none.
  - The value is **the value the row shows**: through the row's `Format`, and a cell that holds a formula and no saved value as
    the picture reads it.
  - The documentation of a BPMN element, a flow or a lane (the row `BpmnDocumentation`, or `BpmnPoolDocumentation` of a lane)
    is read as Markdown and written formatted in its cell. The cell has paragraphs with their line breaks, bold, italic, struck and
    code words, lists with their levels, tables, quotes, rules and links. A heading is a bold paragraph. A link is written for an address a
    click follows (web, FTP and mail, with no user part before the host and no invisible mark), and any other link
    shows its words. A picture shows its alternative text and nothing is fetched. An HTML tag shows as typed, save `<br>` (a line break), an empty anchor and a comment. The same row on
    any other shape is shown as typed.
  - Past a limit of one text (65,536 characters, 2,000 blocks, 32 levels of lists and quotes, 4,096 table cells) a documentation
    is written as its lines as typed, whole.
  - An empty documentation gives no row.
  - A cell of any other row is cut at 2,000 characters; a documentation is not. The rows of one file are held to 100,000 and
    64 MiB of text, where a documentation counts its letters and the addresses of its links. The documentations of one file are
    held to 1,000,000 blocks, table cells and runs in all. Past any of these a row is left out and counted in `data_rows_left_out`.
  - A shape whose layers are all hidden is left out of the table, as it is out of the drawing. A group's member goes by its own
    layers. The browser's own Find searches the drawing's text and this table.
- Export in the window lists **Web page (.html)** after PDF, and the pictures before it. Once the name is chosen (in the browser, the
  name card's kind), the **Save as Web Page** card asks for **Pages to publish**: All, Current page, or From and To by the
  numbers the tabs show, background pages apart.
  - It also asks for the **Page title** (the drawing's name), **Include shape data** (ticked), **Text** (As text, As outlines)
    and, on the desktop, **Open in browser after saving** (ticked). The choices other than the title are kept for the session.
  - OK runs `file.export` off the window's thread, with the work notice and "Exported <file name>.".
  - On the desktop with the tick, the window then hands the file to the system's browser as a `file:` address the app made from
    that path. It is never made from a text of the drawing, and not by the link opener, which follows only
    schemes. A browser that cannot be started is said in words, and the file stays as it is.
  - The browser version has no tick, and hands the page over as every export (`text/html`).
- `file.export {path, pages?, page?}` with a name that ends in `.pptx` (any case) writes the drawing as a
  presentation of 16:9 slides.
  - **The slides** are the pages that are not backgrounds, in the order the tabs number them, or the pages `pages` or `page`
    names, as for a web page. A page marked hidden (`UIVisibility` 1) gets a hidden slide: it stays in the file and is skipped
    when the deck is presented.
  - **A slide** has the page's name as a visible title, whole, in a smaller size from 32 characters on. Under it is the page as
    a PNG, 2,400 pixels on its longer side, on white paper with its background pages behind it, as large as fits and never
    stretched. The picture's alt text is the page's description, else its title, else its name.
  - **The document properties** are those a save as `.vsdx` writes, the custom ones included. The title is the drawing's own. A
    creation date that is no date gives way to the time of the export, and a last printing that is none is left out.
  - **Refused in words:** `title`, `details`, `dpi`, `text`, `transparent` and `compressed`, more than 1,000 slides, and a file
    past 512 MiB. A page that cannot be drawn ends the export and is named.
  - The whole export is held to ten minutes, checked before each page is drawn. Past it the export fails in words (`the
    presentation took more than 600 seconds`) and writes nothing. No count of pixels over the whole deck ends it.
  - **The answer** is `{out, format: "pptx", bytes, slides, pages, hidden, width, height, properties_left_out, skipped}`. The
    key `skipped` counts over all the pages, and `properties_left_out` names at most 20 custom properties that a presentation
    has no place for.
  - **The window** lists **Presentation (.pptx)** after the web page, shows no card, and exports every page off its thread. Its
    notice names at most two of the hidden pages.

## Saving and exporting a BPMN process model

- Save As and Export in the window list **BPMN process model (.bpmn)** after the draw.io types, where the engine
  writes it for the drawing (never for a stencil). A drawing opened from a `.bpmn` file is offered that type first, under the
  file's name and in its folder (the browser has no folder to start in). A save of a drawing with a macro project is asked
  about as for `.vsdx`, with `.vsdm` as the way to keep the macros.
- Once the name of an export is chosen, the **Export Process Model** card asks for **Pages to export**: All pages
  with BPMN shapes, Current page, or From and To by the numbers the tabs show, background pages apart. It also asks for
  **Include shape data** and **Simulation scenarios**, both ticked. The window sends `file.export {path, pages | page, details,
  simulation?}`; it leaves `simulation` out while the tick is greyed.
  - **Current page** is greyed, with "This page holds no BPMN shape.", when `bpmn.graph` finds no element on the page on view.
    **Simulation scenarios** is greyed, with "This drawing has no simulation scenario.", when `simulation.scenarios` lists
    none, or the program has no such command.
  - Tab goes through the controls in reading order, Escape is Cancel, Enter is OK while no box has the keyboard, and each
    control says its label to a screen reader. A From after To is said in words and the card stays. A range with no BPMN page
    is refused in the engine's words.
  - The choices are kept for the session. The export runs off the window's thread, as every export does.
- After a save or an export the card of notes shows the engine's sentences for `written`, the first one always.
  A drawing whose file lacks something drawn stays unsaved, and closing it says "Some of this drawing is not in its file."
- **Replace the Model?** lists what a save or an export would take from a BPMN file that DiaCraft did not open,
  with **Save Under Another Name...** (what Enter does), **Replace** (which runs it again with `drop_unread`) and **Cancel**
  (Escape). It comes up when `file.save_as` or `file.export` refuses for it, as "Saving and exporting a model" says above.

## Export as Mermaid

`file.export` writes one page as a Mermaid flowchart. The text holds the shapes, the connectors and the containers of the
page. It holds no places. `diacraft-cli export` and `convert` write the same text. The window's Export lists it as
**Mermaid flowchart (.mmd)** after the Excalidraw types and writes the page on view; a card shows the sentences of what
was left out. In the browser the text is a download. Save and Save As do not list it.

- `file.export {path, page?}` with a name that ends in `.mmd` or `.mermaid`, in any case, writes the
  page `page` names, or the first page that is not a background. It is a copy: no undo step, nothing marked saved, no file
  given to the drawing, and never over the drawing's own file. A stencil is refused. `dpi`, `text`, `transparent` and
  `compressed` are refused. `file.save_as` with such a name is refused: "a Mermaid text holds too little of a drawing to be
  its file: export it instead".
- The answer is `{format: "mermaid", variant: "mermaid", page: {id, name}, nodes, links, subgraphs,
  bytes, written, skipped: []}`. `written` is `{name, pages, notes: [{class, count, cases}], mermaid: true}`.
- What the text holds:
  - **Nodes.** A shape of a master that Mermaid has a form for, such as Process or Decision, is a node in that form
    (`A["text"]`, `B{"text"}`). A shape from an opened Mermaid file keeps the form it had until its master is changed.
    Any other shape with a text or a connector is written as a box. A group from a master is one node. Another group gives
    its members.
  - **Links.** A connector with both ends glued is a link, with its text, its dotted, thick or invisible line and its end
    marks. A link with a mark at its begin alone is written from its end to its begin.
  - **Containers** are subgraphs with their headings as titles. A cross-functional flowchart is a subgraph that holds one
    subgraph for each lane, in the order of the lanes.
  - **Texts** keep their lines (`<br>`). A character that would change the meaning of the text is written as a code.
  - **The direction** is the way most links go. With no link it follows how the shapes are spread.
  - **Ids.** A shape that was given a name of letters, digits and `_` keeps it as its id. Any other shape is `n` and its
    number.
  - **Alt text** of the page is `accTitle` and `accDescr`.
- What is left out is counted by class in `written`, and `diacraft-cli` says each class in a sentence
  on standard error. A shape written as a box is counted too. These are left out:
  - pictures, and texts with no fill and no line;
  - shapes with no text and no connector;
  - lines that do not join two shapes, a line between a container and a shape in it among them;
  - shapes and connectors on hidden layers;
  - phases;
  - the text of an invisible connector;
  - a mark at the begin of a connector that differs from the one at its end;
  - the format of single words;
  - the end of a text over 8,192 characters.
- Not counted, and not in the text: places, sizes, routes and layers; Shape Data, links and comments;
  colors and fonts; guides; other pages and background pages.
- A page with no shape that a flowchart can show is refused, and nothing is written. A page over
  10,000 nodes, 10,000 links, 32 levels of subgraphs or 1 MiB of text is refused with the limit in the words. A text over
  50,000 characters or 500 links is written, and `mermaid_write_past_usual_limits` says that many pages refuse it.
- The text is read back with DiaCraft's own reader before it is written. A text that would not open
  as it is meant is not written.

## Closing a drawing

File > Close closes the drawing on view with all its windows, after the question about what is not saved, and leaves the program
open. It is the window's command `window.closeDrawing`. [Closing a drawing](window.md#closing-a-drawing) has the order of the
questions, the close of the program over several drawings, and what a program is answered.

## Closing while a file is being written

An export or a shape report's CSV file is written beside the window's thread (in the browser: on the page's thread, and then handed to the browser). A close meanwhile does not drop the file. This covers the title bar's button, Alt+F4, Cmd+Q and Quit on macOS, the system's own close, **Close Window** and Ctrl+W in the browser, and `app.quit`. File > Close closes the drawing and leaves the file to be written.

- The window stays, the status bar says "Waiting for <name> to be written before closing...", and the window closes by itself when the file is written.
- A second close asks "<name> is still being written. Close without it?" with **Wait** (the default: Enter and Escape are Wait) and **Close**. Close ends the job: nothing is written, no temporary file is left and a file of that name stays whole. A write that has already begun is not cut off; the window closes when it has ended.
- When the file cannot be written while the close waits, or a report matches nothing, the window stays open and shows the words as it does without a close. That is also so while the close asks about the drawing: the answer then does not close the window.
- A drawing with unsaved changes is asked about first, as for any close, and the wait comes after. Edits made to any open drawing while the window waits are asked about again before it closes.
- `app.quit` asks nothing: it waits for the file and then closes, also when a person's close is waiting already. When the file cannot be written the window stays open, `app.quit` can be sent again, and a later close asks about unsaved changes as always.
- A close waits for a save of any open drawing in the same way, in the desktop app. A second close asks nothing, because a save is never cut short. When the save fails, the window stays open and says why. When the file had changed on the disk, or the type holds no macros, the answer to that question decides: a save that then works closes the window, and Cancel keeps it.
- In the browser, the page asks before it is left (`beforeunload`) while a file is being written or handed over.

## Printing

`file.print_preview` says what a print would put on paper, and `file.print` writes it as a PDF, a page for each sheet. The
engine has no printer: the window sends the job, with the PDF `file.print` writes. Neither command opens the Print view, and
neither changes the drawing.

- `file.print` and `file.print_preview` take **what to print** as `scope`, the Print view's Print What.
  - `all` (Print All Pages, the default) is every page that prints: the foreground pages in file order, without a hidden one.
    `current` with `page` (Print Current Page) is that page.
  - `custom` with `from` and `to` (Custom Print) is the pages numbered `from` to `to` among the pages `all` prints, counted from
    1, so 1 to their count is `all` (ours). A range that starts at 0, runs backwards or goes past them is refused in words
    (`the drawing has 3 pages to print, and page 4 is past them`).
  - `view` with `page` and `view` `{left, bottom, right, top}` (Current View) is the part of the page in view, in inches from
    its lower-left corner, cut to the page. A part that shows none of it is refused in words.
  - The view prints at the page's own print scale (ours), from the top-left corner of its paper, on as many sheets as it takes,
    with nothing outside it drawn. Only the part is cut into sheets, so a page too large to print whole prints its view.
  - `selection` with `page` and `shapes` (Print Selection) is those shapes at their places on the page and nothing else: no
    other shape and no background page. It prints on the page's sheets that the shapes' paths, line widths and frames reach,
    with half an inch round that (ours).
  - A member of a group prints with its group (ours). A selected shape prints wherever it stands in the page's order, also past
    the count of shapes a frame draws. No shape, or a shape the page lacks, is refused in words (`nothing is selected: select
    the shapes to print first`).
  - With no `scope`, `page` alone is `current` and nothing is `all`. A parameter the scope does not take is refused. The
    answer's `pages` say `area` for a view and `shapes` for a selection.
  - The window's `print.set {pages, from, to}` and its controls give the page on view, the drawing area's view and the
    selection on the page on view.
- The Print view's **Black and white** and `file.print {color: grayscale}` draw every colour of the print as
  **its grey**.
  - The grey is the luma `0.299 R + 0.587 G + 0.114 B`, the weights of ITU-R BT.601 on the sRGB-encoded values, as the theme
    transform `Gray` uses. It is in thousandths, rounded half up, with alpha kept.
  - It covers fills, lines, gradients, patterns, shadows, text, pictures (pixel by pixel) and the colours a theme gives. It is a
    plain grayscale, not pure black on white. The PDF options' **Color as black** is another setting.
  - The preview draws the sheet again in greys the moment the choice changes. The PDF a printer is given, and the one Save as
    PDF writes, have the same greys. A job to a printer also asks the spooler for monochrome. In the PDF, a blur and a masked
    layer are made of the greys.
  - Only the colours change. The links of the shapes, their alternative texts and the words a reader can search are those of the
    print in colour.
- **Headers and footers.** File, Print, **Edit Header & Footer** works on the drawing as a whole. OK sends one edit, and Cancel
  sends none. Headers and footers do not show in the drawing itself.
  - The preview and the PDF for a printer paint the header and footer over the drawing, in physical sheet inches, at their own
    distances from the paper's edges, on tiled sheets and when printing a selection too.
  - With a time field the preview is drawn again at each minute, and with a date field alone when the day turns. A print has the
    moment it is made at, so the seconds `&t` prints there are not the preview's.
  - They move neither the print margins nor the page. Text taller than its box, which is that distance and a line and a half of
    its font, is clipped.
  - `file.set_print_header_footer` takes texts of at most 128 characters each, margins of 0 to 10 inches, and `font_points` of 1
    to 144. Settings left out stay as they are, an empty text clears a position, and the change is one undo step.
- **The fields** of a header or footer text are case-sensitive.
  - `&p` is the physical sheet number from 1, `&P` the number of sheets in the chosen job, and `&n` the drawing page's name.
    `&f` is the source file's stem, and `&e` its extension with the dot.
  - A drawing with no file prints the name the window's Save offers it: `Drawing1` and `.diacraft`. The engine alone, with no
    window (the command line, the MCP server), prints the drawing's title and no extension.
  - `&d` is the short date, `&D` the full date and `&t` the time with seconds, in the system's regional formats as CLDR has
    them. In the United States they are `12/12/26`, `Saturday, December 12, 2026` and `2:05:00 PM`.
  - `&T` is `14:05`, hours and minutes on the 24-hour clock in every region. Date and time are one snapshot of the computer's
    local time, or the browser's offset in the web app.
  - The region is Windows' regional format, macOS's current locale, Linux's `LC_ALL`, `LC_TIME` or `LANG`, or the browser's
    language. A pattern a person changed in the system's settings is not read, only the region and its clock. CLDR's narrow
    space before AM and PM is written as a plain space.
  - `&&` prints an ampersand. An ampersand with a character no code names prints nothing, and so does an ampersand at the end
    of a text.
- **How a header is saved.** The document's kept `HeaderFooter` is the source for VSDX, `.diacraft`, `.odg` and `.fodg`. Only
  the settings an edit changed are written; other attributes and children stay as the reader held them.
  - DiaCraft writes the signed logical font height at 72 points per inch. A drawing holds no `HeaderFooter` until a setting is
    changed: a drawing made by `file.new` saves none, and an OK with nothing changed writes none. Such a drawing shows margins
    of 0.25 in.
  - A margin is read in inches, whatever its `Unit` says; `Unit` names the unit a dialog shows. A `HeaderFooter` DiaCraft makes
    holds both margins in inches, each with the drawing's measurement unit as `Unit`: the first foreground page's, `MM` on a
    millimetre page, the inch for a unit of time.
  - In one read from a file, a margin set is written in inches and keeps the file's `Unit` (the drawing's unit when it gave
    none). A margin not changed is written back as read, or stays absent.

## Templates

`File > New` opens Featured, whose entries lead to the same templates as the category catalogue. Templates browses by category:
choose a drawing, its units and Create. A single-variant template offers its own units. A creation that fails leaves the
drawing on view and its open stencils in place.

- **The template search**, above Featured and Templates, looks through the whole built-in catalogue as words are typed. The box
  holds "Search templates" until something is typed, and a magnifier button ("Start searching") follows it.
  - Every typed word must start a word of the template's name, category, ID, description or keywords, without regard to case or
    accents, folded as the help's search folds them. In the window a word finds a template by its English name, category or
    description and by the one shown.
  - The magnifier, or Down in the box, goes to the first result, and Enter then opens that template's details. The magnifier
    with no words puts the keyboard in the box, and Escape clears a search.
- **The pictures of the templates.** Each template's tile and detail show a small drawing of the template's kind, made of its
  own masters and drawn with **no words**, in the window of the Quayside Folio frame.
  - They are pictures made once, not drawn by the window. Each template has a recipe in
    `crates/engine/src/template/previews.txt`: a few `drop`, `link`, `line`, `size`, `cell`, `name` and `run` steps, each an
    engine command on the drawing that the template starts with. The five finished BPMN processes have a
    recipe with no step: their pictures are the drawings they start with.
  - The recipe's clock is pinned to 1 March 2027, so calendars, Gantt charts and timelines do not follow the day it runs.
  - `cargo xtask previews` draws every recipe with no text, fits it to 112 by 70 pixels and to 224 by 140, and lays it on the
    frame's paper. It writes one palette PNG of at most 64 colours per template into `crates/ui-egui/previews/`, with the table
    the window builds them from.
  - `cargo xtask previews --check`, a step of `ci`, fails on a picture that is missing or is not what its recipe draws. The
    pictures together are held under 600,000 bytes. The Blank drawing keeps its plain page, and a template with no recipe
    keeps the frame's own diagram.
  - To change one, change the recipe, run `cargo xtask previews`, and commit the recipes, the pictures and the table together.
- A tile opens its detail, with the template's name, description, preview, units and page size.
  `window.templateDetail` opens or closes it.
  - Create makes the drawing in a tab of its own ([Opening a drawing](window.md#opening-a-drawing)), in the units selected. When it is
    refused, the detail stays open with its choices. Close or Escape returns to the gallery.
  - A detail opens on the units of the last drawing made from any template in this run of the program, where the template
    offers them; `file.new`'s answer says them. Before the first, it opens on the system's units.
  - A choice of units that no drawing follows is not kept.
  - A template with `variant_choices` shows a tile for each under its picture, the first marked when the detail opens. A press
    marks one and its name heads the detail, and Create passes it to `file.new`.
- **`File > New` and the drawings made there take the window's language**. The names, texts and
  categories of the tiles, details and kinds of a template are shown in the window's language where a catalog has a row, else
  in English.
  - `file.new {language}` takes a code the window offers (`en`, `de`, `pt-br` and so on) and refuses any other in words that
    list them. Without it the drawing is in English, so a script gives the same drawing on every computer. The window sends the
    language it shows.
  - It is the language of the texts of a finished BPMN process (pools, lanes, tasks, events, gateways, flows), of its page's
    name and alternative text, and of the lane and phase titles of a cross-functional variant. A text with no translation stays
    English. The page takes a translated name only where it is a page name (at most 31 characters), and its alternative text
    has it anyway.
  - The alternative texts of the shapes ("User task"), the steps of a cross-functional variant and the sample drawings stay
    English. A drawing that exists never changes with the window's language: its texts are the person's from the start.
  - `template.list` and `document.inspect` answer in English and add `shown` beside `name` when `language` is given.
- The 100 descriptions are originals held in Rust. Each source-backed variant defines its pages, drawing
  extents and scale, routing, margins, grid, layers, theme, and ordered stencil list.
  - Social Distancing has two pages. A built-in template is written as VSTX and read back through the same reader as a template
    file. The C4 drawing keeps its Letter setup.
  - A template with kinds of its own, the Cross-Functional Flowchart alone, lists `variant_choices` (`[{id, name}]`, the first
    being the template's own drawing), and `file.new {variant}` takes one of their ids.
- A template starts an unsaved drawing: the template's content, with its page setup, styles and theme. The
  session keeps **no file's bytes and no path**, so `file.save` says to use `file.save_as`. The first save is `.diacraft`, or a
  VSDX type written from the model.
  - The drawing is **clean until it is edited**, has no undo step, and is untitled.
  - A template that cannot be started is refused in words and **leaves the open drawing, its history and the stencils as they
    were**. That is a name that is neither a template nor a path, a drawing or stencil in its place, a file that cannot be
    read, or one past a limit of the reader.
  - `template` is judged as an id first: in any case, with spaces and hyphens as underscores, or the template's name. Anything
    else is a path. A word with no `/`, `\` or `.` in it is told it is no template, and is not read as a file.
  - A path is read as `file.open` reads one. **`file.new` and `file.open` inside a batch are refused before any work**: no
    template is made, and no file is read.
  - **The window reads a template file on a thread**, as it reads a file to open. `engine.execute file.new {template: path}` on
    the control channel is answered when the reading ends. A template that is an id is made at once.
- A drawing made by `file.new`, blank or from any template (built-in, `.diacraft-template`, `.vstx`,
  `.vstm` or `.otg`), holds the time it is made, in UTC by the session's clock, as its creation date. The template's own date
  is not carried over.
  - It stays with the drawing, so `DOCCREATION()` shows it, in the computer's time zone, after any later refresh. Every file written from the drawing holds
    it: `created` of `docProps/core.xml` in a VSDX type, `meta:creation-date` in an `.odg`, and the model's date in
    `.diacraft`.
  - The VSDX writer writes the creation date the drawing holds, and the time of the save only for a drawing with no file that
    holds none. `file.open {edit_template: true}` opens the template itself, which keeps the date it holds.
- A template names the built-in stencils it opens in a child `stencils` of DiaCraft's own solution part
  (the part the Snap & Glue options live in). Its attribute `open` lists **built-in stencil ids** (`basic`,
  `flowchart`), separated by `;`, in the order the Shapes window lists them.
  - It is window state, not a ShapeSheet cell. The target app leaves the part alone. Data of a version this build does not read
    is kept as it is and not interpreted.
  - A template **with** the child opens exactly those; an empty list opens none. A template **without** it, as every template
    another application made, opens the stencils a fresh session has. **A list that names stencils and none that can be
    opened** gets those too, not an empty Shapes window.
  - **A name is never followed.** An entry that is not the id of a built-in stencil (a path, a stencil file's `file-1`, a
    repeat) is counted in `stencils.ignored` and in a warning, and nothing is read for it. A template is a file somebody sent,
    and opening what it names would let it choose which files are read.
  - **The stencil windows of the windows part are not read for this either**, as their `Document` is a file path. Only the first
    4 KiB of the text and the first 64 entries are looked at, whatever the attribute holds.
  - **A list that is the stencils a fresh session has is no child**, and a part with nothing else in it is no part. So a
    template with the default stencils is the file it would have been without this rule.
  - A stencil opened from a file stays open when a template narrows the built-in ones, because the session's open files are
    not the drawing's. **A drawing keeps the same list**.
- A drawing keeps the stencils it had open. The list, as a template has it, rides in DiaCraft's part of
  every format that carries it (`.diacraft`, VSDX and `.odg`), so a drawing made from a template carries its template's list.
  - **A save** as `.diacraft`, a VSDX type or an `.odg` writes the built-in stencils open at that moment, when they are not the
    ones the drawing's document implies. The document implies its own list or, with none, the stencils a fresh session has and
    those its masters came from.
  - The list goes into the copy that is written, not into the drawing, which stays as it was: not dirty, no undo step. A list
    that is the stencils a fresh session has takes the child out. So **an unedited save of a drawing whose stencils did not
    change writes the same file**.
  - **`file.open` opens exactly the stencils the file's list names**, by the same rules as a template's. A list that named more
    than the first 64 entries says so in the same warning (`the list of stencils in the file names more than DiaCraft looks
    at`). The answer carries `stencils` (`{open, ignored}`), so the Shapes window shows the first of them.
  - **The read of the file gives its memory back before these stencils are opened.** The drawing is installed and charged by
    then, and each stencil is read under a reservation of its own. So a large bundled stencil opens with the drawing that names
    it, and one that does not fit the memory left is said in the warning while the drawing opens.
  - **A drawing with no list opens the stencils a fresh session has and the built-in stencils its masters came from.** A master
    of a built-in stencil is known by its fixed `BaseID`, which every copy keeps. So an older file, one another program made,
    and an `.odg` whose save wrote no list still have their masters' shapes at hand.
  - The answer carries `stencils` only when that is more than a fresh session has, and a save writes no list for what the
    masters say.
  - **Stencils opened from files are never kept**: a file never names a path, and the session's stencil files stay open. A
    drawing whose DiaCraft data is of a version this build does not read is given no list, and a save with other stencils open
    says they were `not recorded`.
  - **A save takes from the list only what the person closed.** A stencil the drawing names that could not be opened (no
    memory, a damaged file) stays where the list had it, so an unedited save writes the same file.
  - An entry written as an id (letters, digits and hyphens) that names no built-in stencil of this build, such as a later
    release's, is written back too, unless the person closed every stencil. A stencil that was refused and then opened by
    hand, and then closed, leaves the list like any other.
  - **An `.odg` keeps the list too.** A save into the file writes the stencils open at that moment into the copy it splices,
    under the same rules. A drawing saved as an `.odg` from the model writes the stencils opened after its template, not the
    template's list. A template (`.otg`) keeps the behaviour of a template.
- `file.save_as` or `file.save` to a template (`.vstx` or `.vstm`) writes the built-in stencils open at
  that moment into the list in DiaCraft's part, **when they are not the ones the drawing's document implies**.
  - The list goes into **the copy that is written, not into the drawing**, which stays as it was: not dirty, no undo step.
  - **A list that is the stencils a fresh session has takes the child out of the copy**, and the part with it when nothing else
    is in it. So a template opened to be changed and saved again with its stencils as they opened, **whoever made it, is
    written as it was**, with only `docProps/app.xml` rewritten.
  - A template with no list is not given one for nothing, and a template saved after stencils were opened by hand
    (`stencil.open {id}`) has them in its list.
  - **A document whose DiaCraft data is of a version this build does not read** is saved with that data as it was, and the
    stencils are not recorded; the answer's first warning says so. Stencils opened from files are **not kept**, because a
    template never names a path.
  - A drawing made from a template keeps the list it came with in its own document, and is saved with it. Opening that drawing
    does not open the stencils; only a template does.
- A template may put shapes on its page. Cross-Functional Flowchart makes two lanes and one phase by the
  lanes' commands.
  - Organization Chart drops one Executive (`orgchart.executive`) in the middle of the page, an inch below its top edge, before
    the page is written. So the drawing has a chart, the Org Chart tab shows, and there is a manager to drop positions on.
  - The Executive is an instance of a master, so that template holds that one master. Basic Diagram, Basic Flowchart and
    Cross-Functional Flowchart hold none.
  - BPMN Diagram makes one pool with one lane, as a drop of the Pool master does, with that master's texts, Pool
    and Lane. It is 10.4 by 2 inches, from 0.3 inch right of the page's left edge and 5.6 inches above its bottom edge. On an A4
    page it is 9 mm further right and 3 mm lower.
  - The pool is at the top of the page because a lane added after the last one makes it grow downward.
- **Five finished BPMN processes** stand after BPMN Diagram in Flowchart, each a template of its own:
  `bpmn_purchase_request`, `bpmn_employee_onboarding`, `bpmn_help_desk_ticket`, `bpmn_leave_request` and
  `bpmn_customer_complaint`.
  - Each has BPMN Diagram's page, theme and stencil in metric and in US units, and one page with the template's name, in the
    language asked for. None is Featured, and none has an import key.
  - `file.new` draws the content on the empty page by commands, in a session of its own, and installs only a finished drawing.
    The commands are `shape.drop`, `swimlane.insert`, `swimlane.resize`, `shape.size`, `shapedata.set`, `shape.set_text`,
    `connector.reconnect`, `shape.alt_text`, `container.attach_edge` and `page.alt_text`.
  - The drawing order is the pools from the top, then the elements, then the flows. A flow is the stencil's own flow glued to a
    connection point at each end, and its path is the router's, so it is routed again when a shape moves.
  - The drawing is clean, with nothing to undo. Its texts are in the language `file.new` was given, or English.
    Every shape but the flows has a title, and so has the page, so `review.check_accessibility` finds
    nothing.
  - The timer on the edge of a task in Help Desk Ticket is attached to the task (`container.attach_edge`), so it goes with it.
  - A process that cannot be made changes nothing and is refused with "the template `bpmn_leave_request` was not made: " and the
    reason. `variant`, `wizard` and `sample` are refused beside one, as beside any template that has none.
- A template file from another application opens as a template does, and its stencils are those a fresh
  session has. A save that leaves its stencils as they opened gives it no list.
- DiaCraft's own. **Basic Diagram opens Arrow Shapes beside Basic Shapes**, as Basic Shapes holds no
  arrows. Decorative Shapes and Graph and Math Shapes open too. `template.list`, `file.new {template}`, a template saved from
  such a drawing, and the model a Basic Diagram starts with say so.
  - The Basic Flowchart template's stencil holds Start/End, Process, Decision, Subprocess, Document, Data, On-Page Reference
    and Off-Page Reference ([Basic Shapes and Basic Flowchart](stencils.md#basic-shapes-and-basic-flowchart)).
- **No theme is applied to a template that has none.** The engineering, map and floor plan templates have none, and a
  shape dropped on their page follows no style until a theme is applied (`theme.apply`). A shape dropped on Basic Flowchart
  follows Fernwood.
- **In the browser**, `File > New` from a built-in template whose stencil files have not all come waits for them
  first. The window asks for each file the template and its seed's masters need (one that failed, once more).
  - It shows a card, "Loading 3 stencils for Office Layout…", with Cancel (Escape), and runs `file.new` once every one is ready
    or failed. Cancel makes nothing and keeps the drawing on view.
  - A `file.new` that answers `not_loaded`, however it was run (a program, the organization chart's Executive), waits the same
    way for the template's whole list and runs once more.
  - A failed stencil does not stop the drawing: it opens, and shows its failure in the Shapes window. A seed master from it is
    left out, and the warnings say so ("the shape `Executive` was not placed: Organization Chart Shapes could not be loaded:
    …", shown in the status bar). BPMN Diagram opens without its pool in the same way.
  - A finished BPMN process is the exception: with its stencil failed it is refused, and never opened with
    shapes missing.
  - A bundled stencil that failed is "the stencil `Vegetables` was not opened: …", and is not asked for again. The desktop, the
    command line and MCP read the files inside `file.new` and never wait.
- **Opening a drawing in the browser** reads no stencil file: its shapes draw from its own masters. The window then
  fetches the files of the drawing's stencil list, or of the stencils its masters came from when it has none.
  - It fetches one at a time, and only while fewer than four files are on their way, so a tile, a search result or a command
    never waits behind them.
  - A draw.io diagram whose library shapes need a stencil whose file has not come answers `not_loaded` and
    changes nothing. The file, read once from the page's memory, is put back, and the window waits with the same card
    ("Loading 1 stencil for notes.drawio…", Cancel) and opens it again. A stencil that failed leaves those shapes as
    stand-ins.
  - In the first moments of a visit any file, a recovery copy too, waits for the list of the stencils' shapes
    and answers `not_loaded` until it is here. The card says "Loading the list of shapes for
    notes.vsdx…". If the list cannot be had, the file is not opened and the status bar says why; opening it again asks once more.

- **A sample** is `file.new {sample: id}`. `sample.list`, a query that needs no drawing, answers five samples in this
  order: `order_process`, `organization_chart`, `system_overview`, `office_network` and `office_floor_plan`.
  - Each is a command script in `samples/<id>.jsonl`, built into the program. Its first line is the header
    `{"sample": {name, description, stencils}}`, and every other line a step `{command, params}`.
  - That is the form of `diacraft-cli run --commands`, the parameters of `file.new` aside.
  - `file.new {sample}` takes `units` too, and not `template` or `wizard`. It reads the script under the command line's caps:
    100,000 steps, 64 MiB, and 16 MiB a line.
  - It refuses an unknown command and one a sample may not run: `file.*`, `window.*`, `app.*`, `command.batch`, `edit.undo`,
    `edit.redo`, and any `path`.
  - Its script runs in a session of its own, on a blank drawing of the units asked for, or the region's when none is. Only then
    is the drawing made: unsaved, with no file and nothing to undo, and with the script's stencils open.
  - A script that fails changes nothing and names its step, so the drawing on view stays as it was.
  - It answers as `file.new` does, with `sample: {id, name}`, `stencils` and `warnings`.

## Shape reports

Review, Reports, **Shape Reports** opens DiaCraft's own Reports dialog. The report masters of the floor-plan and process
stencils run a report when they are dropped. A report reads the shapes of one class on a page and lists their text and Shape
Data. **Inventory** counts every shape of the page by the name of its master. A run can place the list on the page as a table,
or write it as a CSV file; CSV is the one file type a report writes.

| Report (id) | Class read | Columns after the text |
|---|---|---|
| Inventory (`inventory`) | every shape of the page that comes from a master, and the connectors of the Connector tool | Master Name, Quantity: no text column, a row for each kind |
| Door schedule (`door-schedule`) | `Prop.ShapeType` Door | Door height, Door width, Door open percentage, Fire rating, Door number, Base elevation |
| Window schedule (`window-schedule`) | `Prop.ShapeType` Window | Window height, Window width, Window header height, Window within wall offset, Fire rating, Window number |
| Space report (`space-report`) | `Prop.ShapeType` Space | Name, Space ID, Department, Space use, Phone number, Occupancy, Capacity, Space height, Zones, Calculated area, Base elevation |
| Asset report (`asset-report`) | `Prop.ShapeClass` Asset, or `Prop.ShapeType` Asset, Computer or Printer | Name, Department, Asset number, Serial number, Manufacturer, Product number, Product description, Purchase date, Base elevation |
| Move report (`move-report`) | as the Asset report | Name, Department, Belongs to (read although the masters hold it hidden), Asset number |
| Equipment list (`equipment-list`) | `User.ShapeClass` Equipment | Description, Manufacturer, Material, Model; Displayed Text is the shape's text, else its tag |
| Pipeline list (`pipeline-list`) | `User.ShapeClass` Pipelines | Description, Line Size, Schedule, Design Pressure, Design Temperature, Quantity (1 for each row); Displayed Text is the shape's text, else its tag |
| Valve list (`valve-list`) | `User.ShapeClass` Valve | Description, Line Size, Valve Class, Manufacturer, Model; Displayed Text is the shape's text, else its tag, and nothing for the tag `V-0` |
| Instrument list (`instrument-list`) | `User.ShapeClass` Instrument | Description, Connection Size, Service, Manufacturer, Model, empty until a person adds rows of those names; Displayed Text is the shape's text, else its tag |

- Our rule in part. The ten definitions above are data in one table, Inventory first. Inventory's columns and
  what it counts are the reference's, and so are the columns of the four process lists. The columns of the other five are ours
  and provisional.
  - A class value is compared without the blanks at its ends, in any letter case.
  - The columns are the shape's text (its own or its master's, with the fields' results in place), then the shown Shape Data
    rows of the class, matched by row name in any letter case.
  - **A row a shape holds hidden reads empty**, except the Move report's Belongs to, which the masters keep hidden.
- The Equipment, Pipeline and Instrument lists have the reference's columns, in its order and with its
  labels, and no Tag column. Their keys are `text`, `description`, `manufacturer`, `material`, `model`; `text`, `description`,
  `line_size`, `schedule`, `design_pressure`, `design_temperature`, `quantity`; and `text`, `description`, `connection_size`,
  `service`, `manufacturer`, `model`.
  - Their Displayed Text is always there, in the answer, the placed table and the CSV file. It is the shape's text, or where the
    shape has none, its component tag (`User.PEComponentTag`, such as `E-1`), because a component has no text on drop.
  - The Pipeline list's Quantity is 1 for each row, a row for each pipeline shape. An empty field stays empty: blank in a table,
    and empty in the CSV file, with no dash.
  - **The order of rows.** The rows of all four process lists, the Valve list too, go by Displayed Text, not by the page's
    order, in the answer, the placed table and the CSV file. The order is Inventory's names order, and rows of one Displayed
    Text keep the page's order.
  - Past 500 matches a list keeps the first 500 in this order, so a placed table holds the first 500 records of the CSV file.
    The other reports keep the page's order.
- The Valve list has six columns, in this order and with these labels: **Displayed Text**, Description,
  Line Size, Valve Class, Manufacturer and Model. The keys are `text`, `description`, `line_size`, `valve_class`,
  `manufacturer` and `model`.
  - Displayed Text is the valve's text or, where the valve has none, its tag, such as `V-3`. The tag `V-0` is the tag of a
    valve with no number, so a valve with no text and that tag shows nothing.
  - The column is always there, also when no valve has text. There is no Tag column (the tag stays on the valve) and
    no Valve type column. An empty field stays empty, with no dash, and a placed table leaves it blank.
- **Inventory** counts the shapes of a page that come from a master, and DiaCraft's own connectors, by
  the name of the master. A pipe or a fitting of the Drain, Waste and Vent Fittings stencil counts by its part text.
  - **A kind is the name of the shape's master**: the master's `Name`, else its `NameU`, as plain text. A built-in master whose
    name took a number because another master held it (`Rectangle.1`, in [stencils.md](stencils.md)) counts under
    its own name. Masters of one name share a row, and names that differ in letter case are two rows.
  - **A drain part** counts under its part text, `Prop.Part`: a shape whose `User.DiaCraftPart` is `dwv-pipe` or `dwv-fitting`.
    The text is made plain and cut as a master's name is, so "3 x 3 x 2 in Sanitary Tee, PVC" is a kind of its own, and two parts
    of one text share a row, whatever their master. A part whose text is blank counts by its master's name. A pipe counts by
    pieces; its length is in its Shape Data.
  - **What counts** is a shape the walk of a report reads, top-level or a member of a group, whose `Master` names a master
    of the drawing that has a name. Report tables and deleted-member markers are passed over, and layers are not looked at.
  - **A connector of the Connector tool** (`connector.add`, and the connectors the importers make) counts in the row **Dynamic
    connector**, shared with the instances of every master of that exact name. It is told by its route marker: 1-D, no
    `Master`, no `MasterShape`, `User.DiaCraftRoute` set. A line of the Line tool holds none, and does not count.
  - **A shape with no master's name is not counted**, on the page, in the CSV file and in `matched`. That covers a `Master` the
    drawing does not hold, a master whose two names are empty, a shape drawn with a tool, a group made on the page, a guide, a
    text box and a picture.
  - **A part of a master's instance** (`MasterShape` and no `Master`) is not counted either, so an instance counts once; the
    walk goes on into its members.
  - **Order:** by the lowercase forms, then by the exact text, character by character; a digit is a character, so "16-Point
    Star" comes before "5-Point Star". Quantity is decimal digits, and there is no total row.
  - `report.run` keeps **500 kinds** and says "More than 500 kinds of shape are on the page: the report keeps the first 500.".
    The key `matched` is the shapes counted.
  - The CSV file has the header `Master Name,Quantity`, or `Page,Master Name,Quantity` with `scope: all`, with a record for each
    page and kind and none for a page where nothing counts. A name is guarded as any field and not cut at 160 characters, and a
    Quantity is never guarded.
  - **When nothing counts**, the three messages (`report.run`, and `report.export` for a page and for all pages) add "It counts
    the shapes that come from a master, and connectors." when the walk read at least one shape. The nine other reports keep
    their one sentence.
  - Inventory is not provisional in `report.list`. Its table is the with no title row, named `Inventory.<id>`, and
    the window says "Placed the Inventory: <n> rows." for `<n>` kinds. No report master runs it. `report.run` reads a
    background page only when it is named, and `scope: all` of `report.export` reads every background page.
- Our rule. One walk of the page in document order, a group before its members, top-level shapes and members
  alike. It reads at most **20,000 shapes** and keeps at most **500 rows**: past either, the scan stops, keeps what it has, sets
  `cut`, and says so in `notes`.
  - A process list keeps the first 500 by Displayed Text. A definition holds at most **16 columns**.
  - A cell is **plain text**. Control characters, line and paragraph separators, the object replacement character, U+FFFE and
    U+FFFF become blanks, and the ends are trimmed. A text longer than **160 characters** is cut and ends in an ellipsis.
  - Markup is kept as the characters it is, and never read. A shape whose Shape Data cannot be read whole gives empty cells and
    a note.
- Our rule. The table is **one group on the page's top level**. Its frame member comes first: a white box with
  a line, covering the whole table, because the `.odg` reader takes a group's box from its members. Then come the heading row,
  bold on grey, and a row for each match, **one box per cell holding its text**.
  - Each member's pin and size are numbers in the group's frame. The size comes from the text: 8-point letters, and a
    character taken as 0.6 of that wide. A column is between 0.5 and 2.5 inches, and a cell as tall as its wrapped lines (at
    most 8), in paper inches times the page's drawing units per inch.
  - The group is locked against a resize (`LockWidth`, `LockHeight`, `LockAspect`), and its text stays editable. Its
    `User.DiaCraftReport` holds the report's id, and **a scan passes over such a group and its members**, so a report never
    lists a table.
  - The group is named `<report name>.<id>`. It saves through `.diacraft`, VSDX and `.odg` as any group does.
- Our rule for the table's place. A master whose catalogue entry declares a report is never placed. `shape.drop`
  runs its report on the page and places the table centred at the drop point, in one undo step, and answers the run with
  `master` null.
  - A drop that matches nothing changes nothing, records no undo step, and answers `matched: 0` and the message; the window
    shows the message in the status bar.
  - The window's drag, Ctrl+Enter and every program drop go through the same command, and a programmatic drop opens no dialog.
  - `stencil.list` and `stencil.search` give such a master `report` (the report's id). The window draws its tile from its own
    figure and never runs its report for it, and the sweeps that drop every built-in master pass report masters over.
- Our rule. `report.export` reads as `report.run` reads, with the same definitions, matching and columns. It
  writes one file with the workspace's one CSV writer, which Compare's Save Results uses too.
  - The file is **UTF-8 with the byte order mark** `EF BB BF`. It has a heading record of the columns' labels (a **Page** column
    first for `scope: all`), then a record for each match in the order the scan meets them, **every record ended by CR LF**,
    the last too.
  - **The pages of `scope: all`** are the foreground pages in the drawing's order, then the background pages in theirs. A
    record of a background page names that page, and each of its shapes is read once, not once for each page it is behind.
  - A field is in double quotes when it holds the separator, a double quote, a CR or an LF, or begins or ends with a blank, and
    a quote inside is doubled. Any other field is bare, and an empty one is empty.
  - **A cell is the plain text the table's cell holds, not cut at 160 characters.** It is cut at **32,767 characters**, the most
    a spreadsheet's cell holds, with an ellipsis, and counted. Numbers are not reformatted: a Shape Data value keeps the row's
    own format.
- Our rule. **A field a spreadsheet would run** gets a single quote `'` before it, and is then quoted by the rule
  above. That is a field whose first character after any blanks is `=`, `+`, `-`, `@` or a full-width form of them (U+FF1D,
  U+FF0B, U+FF0D, U+FF20), and that is not a plain number as a whole.
  - A field that begins with a tab, a CR or an LF is guarded too. A plain number (an optional sign, digits with at most one
    decimal point, an optional exponent) such as `-5` or `+3.25` is as it is. The guard's quote counts toward the 32,767.
  - The answer's `notes` says how many fields were so marked and how many were cut, and **a note is never written into the
    file**.
  - **A value of Shape Data longer than 32,768 characters is cut as it is read**, before the writer sees it. No read of a
    value keeps more. The notes say that too: "2 values were longer than 32,768 characters and were cut." Only values that the
    file holds count.
  - **Limits:** at most **20,000 shapes read on a page and 200,000 in all**, **100,000 records**, **16 columns** (and Page) and
    **64 MiB**. Past one the scan stops, the file holds the records kept, `cut` is true, and `notes` names the cap.
  - Each record goes into the writer as it is made, so the rows are never held twice. The command refuses a path of another
    type before anything is read, never writes the drawing's own file, and writes only where `file.export` may: a link is
    refused, and the automation roots in force are kept.
- **The Reports dialog** lists the ten reports by name, Inventory first, and opens on it. The list shows the ten without a scroll
  bar where the window is tall enough. The dialog shows the description and the columns of the one chosen, **Run** and
  **Close**.
  - **Run opens the Run Report step: Select report format.** **Table on the page** is the default: OK calls `report.run` with
    `place` on the page on view, so the table lands at the page's centre as one undo step, is selected, and a notice says what
    was placed.
  - **CSV file** has **Save report as** with **Browse**, a **Separator** of Comma, Semicolon or Tab, and **Pages** of This page
    or All pages.
  - A name typed with no folder goes beside the drawing's file, or in the folder last written to. A name with no type gets
    `.csv`, and another type is refused in words. The drawing's own file is never written.
  - **A file that is there is asked about once**, on the card Export and Save use: "Replace <name>?", **Replace** or
    **Cancel**, over the step, which stays as it was. The system's Save dialog asked already for a file Browse chose with its
    `.csv`, and for no other name. The browser has no such card.
  - **OK writes the file beside the window's thread**, on a copy of the drawing, as Export does. The dialog closes, the status
    bar says "Exporting <name>...", and the window goes on. When the file is written it says "Exported <name>: <n> rows.",
    followed by "The report stopped at a limit." when a cap stopped it, and by the note about values cut.
  - A close of the window meanwhile waits for the file ([Closing while a file is being written](#closing-while-a-file-is-being-written)).
  - **One export is under way at a time**, a picture or a report: a second OK says so in the step, and Export is dim meanwhile.
  - A report that matches nothing, or a file that cannot be written, opens the step again with what was chosen and the words in
    it.
  - A drawing opened meanwhile changes nothing of the report, which is written of the drawing it was asked of. No step opens
    over the drawing on view then: the status bar gives the words, and the banner a failure.
  - The format, separator and pages are kept for the session.
  - Cancel leaves the step. Escape leaves the step, then the dialog. Enter is Run, and OK in the step. In the browser the file
    is made in the engine's memory, after the notice is drawn, and handed over as an export is. There the box holds a file
    name alone. The file may not have that name as typed: a folder is taken off, a long name is cut, and a character that a file
    name cannot hold is replaced. The step then shows the name it will have, and why. `window.shapeReports {run: true}` opens
    the step.

## Recent drawings

The list of recent drawings is the window's and is no engine command. The command line and the MCP server keep none, and the
browser version keeps none and says so on Home, so it has no menu and no bin.

- **Where it lives.** `recent.toml`, apart from `config.toml`, in the platform's folder for state: `$XDG_STATE_HOME/diacraft`
  (an absolute value only) or `~/.local/state/diacraft` on Linux, `%LOCALAPPDATA%\diacraft` on Windows, and
  `~/Library/Application Support/diacraft` on macOS.
  - It sits beside `config.toml` in portable mode and under `DIACRAFT_CONFIG_DIR`. There is **no list at all** under
    `DIACRAFT_NO_PREFS`, an empty `DIACRAFT_CONFIG_DIR`, and a profile in memory.
  - The folder is made `0700`, and the file written `0600` through an atomic write, whole. It is written at most once a second,
    and at once after Remove from list, Clear and a smaller number.
  - Two windows merge their changes by path under `recent.toml.lock`, taken as the settings' own lock is. Where the lock cannot
    be opened, the list is written without it. The list is read again each time the File view opens.
  - The cap of 100 favourites holds for the shared list: a favourite another window's list has no room for is refused, and the
    person is told. A write that fails is tried again after the second a write waits.
  - What waits is merged by path, but a change that a later change depends on is kept. That is a Clear before a mark, a mark
    or unmark before a Clear, or an unmark or removal that frees the place a later mark takes.
  - An opening is kept wherever a later change was made, because only it can have pushed a row off the full list. Two openings
    of one drawing in a row are one change, so the file gets the list the window shows.
  - At most 256 changes wait. Past that, changes of drawings the file never held go first, then openings; removals of drawings
    the file holds go last.
- **What an entry holds:** the path as the system gave it, the time it was last opened or saved (UTC), and the recent and
  favourite flags, as `[[drawing]]` tables with `version = 1`.
  - The file is hostile input, read up to 256 KiB. A larger file, one that is not text, and one that is not TOML is moved aside
    unread as `recent.broken-<time>.toml`: under the lock, only if it is still damaged then, and not while another window holds
    the lock.
  - At most 50 recent entries and 100 favourites are read. An entry whose path is not absolute, is longer than 4,096 bytes,
    holds a control character or repeats an earlier one is dropped. What was dropped is one sentence of the start's notice.
  - A file of a later version is read and never written over. No note names a path of the list.
- **What is recorded:** a drawing the person opens in the window, by the Open dialog, Browse, a row or the file given at the
  start. So is a Save or Save As by the person, of a drawing that has a file and is not a stencil.
  - Not recorded: a drawing never saved, a drawing made from a template, an import that has no file, an export, a print, and
    anything a program does. That covers `file.open`, `file.save` and `file.save_as` through the control channel or the MCP
    server, `window.recent open`, and the input the control channel hands the window.
  - A drawing has one row, its path compared as text, without case on Windows and macOS. Save As puts the path it saved to at
    the top, and keeps the old row.
- **Rows** show the name with its extension, the folder (`~` for the home folder on Linux and macOS), and the time it was last
  opened: the time of day for today, `Yesterday`, else the date (`2026-11-27`), **in the machine's time zone**.
  - The accessible name is the three, in that order. Showing the list reads no drawing's file.
- **Home and the Open page.** Home's Open section has the tabs Recent and Favorites, at most ten rows (fewer when the Options
  number is smaller), and More drawings, which stays at 0.
  - The Open page (`window.backstage {page: "Open"}`, `window.openView`, the rail's Open) has the places Recent, This PC (words
    and Browse) and Browse (the Open dialog). Recent's Drawings tab shows the favourites under a heading of their own, then the
    recent rows up to the number, in a list that scrolls.
  - **The favourites are listed by file name**, ascending, with case ignored. The recent rows are newest first, the same in both
    views, and a drawing opened again comes first in both.
  - **The Options number** caps the recent rows that show in both views, and keeps the rest. The list keeps up to 50 whatever
    it says, and nothing is written to `recent.toml` for it.
  - An empty Recent says `No recent drawings yet.`, and an empty Favorites `No favourites yet. Right-click a recent drawing to
    add it.`.
- **Using a row.** A click or Enter opens the drawing in a tab of its own, on the window's thread for opening. The row of the drawing
  on view only closes the File view, and the row of a drawing in another tab goes to that tab. A drawing open in another DiaCraft
  process is opened here.
  - A missing file fails as an open does, with the words `{name} could not be opened: it is no longer in {folder}. It may
    have been moved, renamed or deleted.` and a **Remove from list** button (`window.recent remove`). The row stays until
    then. Another failure gives the reader's words and keeps the row.
- **Keys.** **Ctrl+O** (Cmd+O) is `window.openView`: the Open page with Recent chosen and the first row focused. **Ctrl+F12**
  (Cmd+F12) is `file.open`'s dialog.
  - KDE Plasma keeps Ctrl+F12 for its own Peek at Desktop by default, so DiaCraft never gets it there. Ctrl+O, then Browse,
    opens the same dialog.
  - Up and Down move between rows, Home and End go to the first and the last, and Enter opens. Shift+F10, the Menu key and
    Delete on a row open or act on the row's menu. In the browser version, Ctrl+O is the page's chooser.
- **A row's menu** opens on a right click on a recent row, or Shift+F10 or the Menu key on the row that has the keyboard. It
  holds **Open**, **Open a copy**, a divider, **Copy path to clipboard** and a divider. Then come **Add to Favorites** (**Remove
  from Favorites** on a favorite), **Remove from list**, **Clear non-favorite items**, a divider, and **Delete file**. There is
  no Share.
  - An entry that cannot run is quiet, and its tip says why. Open and Open a copy are quiet while a file is being opened, Clear
    when every drawing on the list is a favorite, and Delete file in a window that has no bin.
- **Favorites.** A favorite stays on the recent list while it is recent, and is listed under Favorites, by file name with case
  ignored, until it is removed there. That is on Home's Favorites tab, and on the Open page under a Favorites heading above
  the recent rows.
  - The number of recent drawings never caps the favorites. At most 100 favorites: the 101st is refused in words, and nothing
    is added.
- **Remove from list** takes the row off Recent and Favorites, and the list is written at once. The file is not touched.
- **Clear non-favorite items** asks first: "Clear the recent drawings that are not favorites?", with **Clear** and **Cancel**.
  Cancel has the keyboard, so Enter keeps the list, and Escape is Cancel.
  - Clear takes every row that is not a favorite off the list, keeps the favorites, writes the list at once, and cannot be
    undone. No file is touched.
- **Open a copy** is `file.open {path, as_copy: true}`. It reads the file into a drawing that has no file, clean and with
  nothing to undo, which Save As gives a file to; the file is only read.
  - The window names it **Copy of plan.vsdx** until it is saved, and opens it in a tab of its own. It refuses in words while the
    window holds that very file, in any tab, with unsaved changes. Over the control channel the window's `file.open` takes
    `as_copy` too.
- **Copy path to clipboard** puts the path on the clipboard as text, through the window's clipboard for text.
- **The number of recent drawings** is a box on the Advanced page of File, Options, under Display: **Show this number of Recent
  Documents**, with Less and More beside it, 50 at first.
  - **A typed number keeps the longest run of its leading digits that is 50 at most**: 999 gives 9, 51 gives 5, and 120 gives
    12 (ours). A text that is not all digits is refused in words under the box, and the dialog stays open.
  - OK sends `window.recentNumber {count}`; a program gives 0 to 50 exactly. The number is one of the person's settings
    (`[interface] recent_count`), and a window with no settings keeps it for its run.
  - **It sets how many recent rows show, never how many are kept.** Home shows the first ten at most, or fewer when the number
    is smaller, and the Open page shows the number.
  - A number of 0 shows none in either, while Home keeps More drawings and says "The list of recent drawings is turned off in
    Options." It writes nothing to `recent.toml`, a number set back shows the same rows in the same order, and the favourites
    show whatever the number.
- **The title bar's search** lists up to five recent drawings, newest first, before anything is typed.
  With words typed, it lists those whose names hold every word in any case, after its commands and its Search help row.

### Delete file

- **Delete file moves the file to the system's bin.** It asks first: "Move plan.vsdx to the Trash?" (the Recycle Bin on
  Windows), with "It is in {folder}." under it, and **Move to Trash** and **Cancel**. Cancel has the keyboard, and Escape is
  Cancel.
  - The window checks before it asks, and again before it moves or deletes, and refuses in words, doing nothing ("plan.vsdx was
    not deleted: ..."). It refuses when the file has gone from its folder, or a folder or something else that is not a file
    has its name.
  - It also refuses when the file is the drawing open in the window (ours), with a master window or a stencil in front too. So
    it does when another file is on its way to the bin, and when the window has no bin. A program's yes is refused for a file
    outside the [write roots](../control-protocol.md#keeping-files-to-folders).
  - **A bin that cannot take the file warns and asks again**, where the host can tell before it moves anything (on Windows and
    macOS): "plan.vsdx cannot be moved to the Recycle Bin. Delete it permanently?" (the Trash on macOS), "It is in {folder}.",
    "It cannot be moved because {why}.", "It cannot be got back.", with **Delete permanently** and **Cancel**, Cancel by default.
  - Only that yes deletes the file, with the standard library's `remove_file` (a link, not what it leads to; never a folder),
    after the checks are made again. Then the row goes from Recent and Favorites, and the status bar says "plan.vsdx in
    {folder} was permanently deleted."
  - The move runs on a thread of its own. **A move or a delete that fails is a refusal in words** ("plan.vsdx was not deleted:
    ..."), and never leads to the second question: the file and its row stay.
  - Once the file is in the bin, its row goes from Recent and Favorites. There is no undo step: the bin is how the file comes
    back.
  - **Only a person says yes to a permanent delete.** A press of Delete permanently or Delete copy that the control channel's
    input made deletes nothing and says so, and the question stays.
  - Once such input has reached one of those questions, its yes takes a press of the pointer on the button, not a key, and the
    keyboard goes to the other button. A program cannot aim the person's Enter at the delete. There is no command for Delete
    file, so no program call deletes.
- **The desktop's bin** is the `trash` crate's call to each platform's own bin. On Windows it is the shell's
  `ITransferSource::RecycleItem`, which only recycles, and on macOS an AppleScript that asks Finder to delete.
  - On Linux it follows the freedesktop trash rules: the home trash, or the trash of the file's drive. Across drives the file is
    copied into the home trash, then taken from its folder. The adapter turns every error, and a panic, into a refusal.
- **On Windows the adapter decides first.** An error of the crate never leads to the second question, as it may be a permission or
  a busy file. So the adapter looks for a bin that cannot take the file before the crate is asked:

  | The file | What the window does | Why, in its words |
  |---|---|---|
  | on a network path (`\\server\share`, `\\?\UNC\...`), as chosen or once its folder is made whole, a mapped network drive among them | the second question | it is on a network path |
  | named by a device or volume path, or one that does not lead to a drive letter | the second question | its path does not lead to a drive letter |
  | on a path of 260 characters or more | the second question | its path is longer than 259 characters |
  | on a drive whose root holds no `$Recycle.Bin` folder (often a removable drive, and perhaps a drive nothing was ever deleted from) | the second question | no Recycle Bin was found on drive E: |
  | behind a folder that is still a link once the path is made whole, or cannot be read (a volume mounted in a folder) | the second question | a folder in its path leads to another volume |
  | in a folder that cannot be made whole, or the top of a drive | a refusal, with no second question | its folder could not be reached; it is the top of a drive |
  | under a policy that turns the Recycle Bin off (`NoRecycleFiles` 1) | the second question | a policy of this computer turns the Recycle Bin off |
  | on a drive whose bin the current user set to remove files at once (`NukeOnDelete` not 0) | the second question | the Recycle Bin of drive C: is set to remove files at once |
  | larger than the bin of its drive may hold (`MaxCapacity` MB, less 64 KB) | the second question | it is larger than the 16 MB the Recycle Bin of drive C: may hold |
  | any other | the safety copy, then the Recycle Bin | |

- **The current user's Recycle Bin settings** are read last, on the thread of the move, once the file has passed every check
  above. Each value is a `DWORD`.
  - `NoRecycleFiles` is read under `Software\Microsoft\Windows\CurrentVersion\Policies\Explorer`, in `HKEY_CURRENT_USER` and
    `HKEY_LOCAL_MACHINE`.
  - `NukeOnDelete` and `MaxCapacity` (in MB) are read under
    `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{GUID}`, the subkey whose volume path
    (`\\?\Volume{GUID}\`, made whole) is the file's drive root.
  - **A value that is missing or cannot be read says nothing**, and the safety copy and the move follow.
  - Assumed, not measured: that layout, and a MB of 1,048,576 bytes. Also assumed: that Windows makes room in a full bin by
    removing its oldest items and refuses only a file larger than the whole limit, so the bin's present size is not read.
    The bin's own record and the drive's clusters are taken as 64 KB. The `RecycleBinSize` policy, and the default size of a
    bin with no subkey, are not read.
- **The safety copy, on Windows**, covers what the check cannot see: settings that could not be read, a removable drive that
  carries a `$Recycle.Bin` folder from elsewhere, and anything not thought of.
  - Measured on Windows 11 (10.0.26300) with `trash` 5.4.2 called by itself, without the adapter's look. The terminal was in front
    or minimized, and Windows asked nothing in any row:

    | The file | The crate's answer | The file afterwards |
    |---|---|---|
    | on a drive with a bin | all is well | in the Recycle Bin |
    | on a network path (`\\localhost\C$\...`) | an error, 0x8027003A: the Recycle Bin could not be found or is unavailable | in its folder |
    | of 21,600,054 bytes, on a drive whose bin was set to 16 MB | an error, 0x80270037: the item is too large for the Recycle Bin | in its folder |
    | on a drive whose bin was set to remove files at once | an error, 0x80270036: the Recycle Bin is not available on this drive | in its folder |

  - The crate passes `RecycleItem` the flag `TSF_NORMAL` (0) and no window. That flag says nothing about a question. "Display delete
    confirmation dialog" was off on the test's drive, as Windows sets it at first, and what it changes when on was not measured.
  1. Before the move, the file is copied into `deleted-copies` in DiaCraft's folder for state, beside `recent.toml` (on Windows
     `%LOCALAPPDATA%\diacraft\deleted-copies`; beside the settings when they are portable or under `DIACRAFT_CONFIG_DIR`). It is
     never put beside the drawing.
  2. The copy's name is the UTC time, the file's name and eight hex digits of its folder, under 120 characters
     (`20261203T231500Z_plan_1a2b3c4d.vsdx`). A line of `index.txt` there holds the time, the file's full path and the copy's
     name.
  3. The status bar, and the message on the page of the list (which covers the status bar while the File view is open), say "A
     safety copy of plan.vsdx is in {place}." A link is moved with no copy, because what it leads to stays. The safety copy of a
     drawing encrypted with Windows EFS is a plain copy, not encrypted.
  4. A line of `index.txt` is added or taken out under a lock on `index.txt.lock`, as two windows may delete at once. A window
     that cannot have the lock within about a second leaves the line it was to take out, and still adds the line of a copy.
  5. **With no copy there is no move**: "plan.vsdx was not deleted: no safety copy could be made: {reason}." That covers no
     room, no folder, a file that cannot be read, and `DIACRAFT_NO_PREFS`, which gives DiaCraft no folder of its own.
  6. After the move, DiaCraft looks in the Recycle Bin's list for an item that was not there before, deleted at or after the
     move, with the file's name and folder, case ignored. Found: the copy and its line are removed, and the status bar says the
     file was moved to the Recycle Bin.
  7. Not found: "The Recycle Bin did not take plan.vsdx.", "A copy is kept in {place}.", "Delete the copy permanently?", with
     **Delete copy** and **Keep copy**, Keep copy by default. The row goes, because the file is not where it was.
  8. A move that fails with the file still in its folder removes the copy, as nothing was deleted. A move that fails with the
     file gone keeps it and asks as in step 7.
  9. A move that says all is well while something is still at the path (a sync program may have made a file there again) removes
     the copy only when a file there holds the copy's bytes. Otherwise the Recycle Bin's list decides, as in steps 6 and 7.
  10. At start, one line of the status bar says how many copies are left and where. **Nothing deletes a copy without the
      person's yes**: no limit of age or number.
- **On macOS the adapter asks the system first** for the Trash of the file. The file's folder is made whole and the file's name
  is kept, so a link is judged by the folder it is in.

  | The file | What the window does | Why, in its words |
  |---|---|---|
  | on a disk or share for which the system names a Trash | the move: Finder is asked to delete it | |
  | on a disk of this machine that has no Trash folder | the move: Finder is asked to delete it | |
  | on a share, or another disk not of this machine, for which the system names no Trash | the second question | no Trash was found for the disk it is on |
  | in a folder that cannot be made whole | a refusal, with no second question | its folder could not be reached |

  - The question is `NSFileManager`'s `URLForDirectory:inDomain:appropriateForURL:create:error:` for the Trash directory of the
    user's domain, with `create` false: nothing is made. An error goes to the log, cut short, and its words are not shown.
  - A disk of this machine is one whose `NSURLVolumeIsLocalKey` is true. What cannot be read is not shown to be one.
  - Measured on macOS 26.7.3, on disk images in APFS and FAT that had no Trash folder: the question answers "the feature is not
    supported" with `create` false and with `create` true, and makes nothing. After `NSFileManager` moved a file to the Trash of
    that disk, the question answered. Both images were local.
  - Observed on macOS 26.7.3: on a FAT disk image with no `.Trashes` folder, Delete file had Finder make the folder and put the
    file there.
  - Not measured: what Finder does with a file on a share, on a USB stick, in iCloud Drive or on a disk that cannot have a Trash.
- **A move that does not answer is told**, on every system. Once a move has gone a second of the window's time with no answer,
  the status bar and the page of the list show a message. It says `The Recycle Bin has not answered about plan.vsdx yet. A
  safety copy is kept in {place}.`
  - The words are the same on every system, with the bin's own name. The second sentence is left out when no copy was made.
  - The move goes on, and Delete file refuses another file until it ends. Nothing answers or cancels a question of the system. The
    answer to the move, when it comes, ends it as above, in words on the next frame, with no input from the person.
- **No safety copy on macOS or Linux.** Linux's crate takes a file from its folder only once it is in a trash. The crate cannot
  list the Mac's Trash, so the check decides before the move, and nothing is looked for in the Trash after it.
  - After a move with no copy that says all is well, a file still at its path is told: "plan.vsdx was not deleted: the Trash did
    not take it: it is still in its folder." A file another program made there again at once is told the same way.
  - A link is moved with no copy on every system, Windows among them, and the same look follows.
- **No test reaches the person's bin.** The window has a bin only when the app gives it one, and the tests give a folder of
  their own. Windows' check and the safety copy are tested on every platform with Windows-like path strings, temporary folders,
  and a bin and a list of the test's.

## Desktop recovery

The desktop program keeps a recovery copy of each open drawing with unsaved changes, and of each stencil open for editing with
some, so work is not lost when the program ends without saving. The window works the same way over the store of a page:
[Recovery in the browser](#recovery-in-the-browser) says what differs.

- **The interval** is `window.recoveryInterval {minutes}`, a whole number from 0 to 120; 0 writes none, and it is 10 at first.
  It is one of the person's settings (`[interface] recovery_minutes`), set on the Save page of File, Options: its check box
  ticked with the box's number from 1 to 120, or clear for 0.
  - A number past 120 in the settings file is read as 120, and said. Anything else sent is refused in words. A window with no
    settings keeps the number for its run.
- **`window.recover`** opens the Recover drawings card with the copies no running window owns. It is refused in words when there
  are none, as the File view greys its Recover entry.
- **A checkpoint is not a save.** A drawing that has unsaved changes and has changed after its last checkpoint is written as a
  native `.diacraft` copy on a worker thread, an interval after that checkpoint, by the window's clock. A drawing that changes
  when its last checkpoint is older than that is written at once.
  - **Every open drawing has a copy and a deadline, and so has every stencil open for editing in one.** One worker writes them
    in turn: the drawing in front first, then the others in the order of the row, then the stencils. A drawing that goes to the
    back with changes its copy lacks is written at once, and its stencils with it. It is written again only when a program
    changes it.
  - The copy never goes to the drawing's own file. The drawing is not bound to a file, is not marked saved, and gets no undo
    step. A drawing that was not changed is never copied, and an interval of 0 writes none and removes the copy there is.
  - **A master window's changes are in the copy of what its master belongs to**, the drawing or a stencil, whichever document is
    active. They are the window's own until Update. So the copy holds them in one more master at the end, "Box (recovered)", with
    an `ID` and a `UniqueID` of its own. The master and the shapes that use it are as they were, and the open drawing is not
    changed. A drawing or a stencil with no changes of its own has a copy while one of its master windows has some. A window that
    cannot be written, as it has no shape, is left out, and the log says so.
  - The next attempt is asked for when an attempt starts. So one that fails (no slot could be made, or no worker could start)
    is tried again at the next interval, though the window is idle. A worker that could not start leaves the slot, and the
    copy in it, with the window.
  - A failure is said in the status bar with the name of the drawing or the stencil, once until a write of it works or fails for
    another reason. The others are written all the same.
- **Words in an open text box are in the copy.** A copy is due while a box holds words or formats that the drawing does not
  have. It then holds the drawing as leaving the box would leave it.
  - The box stays open, with its cursor, selection, own Undo and input method. The drawing, its Undo list and its star do not
    change.
  - That holds for the box of a shape, a table cell, a connector's label and a master window. A text box that is being made
    adds nothing while it has no words, and a shape whose words are all taken out is kept with none.
  - A command that leaving the box would refuse, as on a locked text, leaves the words out of the copy.
  - A copy follows each change of the words, one an interval at most. A box that is open and unchanged writes nothing again.
  - A value half typed in a pane or a dialog is not in the copy.
- **Where the copies live.** In a `Recovery` folder beside the program's copies folder, in the program's own state folder, never
  the drawing's. One numbered folder for each drawing or stencil holds the copy and its details, and a lock file marks the folder
  live while its window runs. The details are the name, the file it came from, the time, what it is (`kind`: `drawing` or
  `stencil`) and the names of the masters that hold the changes of master windows. Details with no `kind` are a drawing's.
  - The limits are 32 folders, 256 entries in the folder, 64 MB for a drawing, 160 MB in all and 16 KB of details. Only folders
    the store itself lists under its root are ever deleted.
  - A copy that would not fit beside the copies of the open drawings, in this window and others, takes no stale copy away for room
    it would not get. The status bar says "The copies of the drawings that are open need more room than the recovery store gives.
    Save plan.vsdx to keep its changes."
  - **A drawing goes before a stencil.** When the copy of a drawing does not fit, this window lets the copy of a stencil go, the
    last one first, and writes the drawing's 2 seconds later. The same words name the stencil, once.
  - A folder that cannot be read (its marker or its files give an error that is not "not there") is left as it is, and a later
    scan offers it.
  - A scan, a read, a write and a removal wait for the store's lock for 30 seconds at most. A scan that fails is tried again 30
    seconds later, three scans in all, and the failure of the last is said.
- **Opening one.** At start, and with File, Recover Drawings, the card lists the copies no running window owns, newest first.
  Each shows the drawing's name, its file or Never saved, and when the copy was written, told as the recent list tells a time.
  A stencil's row shows its title and the word Stencil before the time, and its tip is the file it had.
  - **Open** reads the copy as an unsaved drawing that the window names `<name> (Recovered)` until it has a file. Its own title,
    the file's Title property, stays as the copy holds it. It has no file, no undo step, and unsaved changes.
  - The next copy of that drawing keeps the name without the word, and so does the card. A drawing that is recovered again says
    it once, in the display language of the window. A name that the person gave is never cut.
  - It opens in a separate tab, and the drawings that are open stay as they are. The blank drawing of the start gives way to it
    while nobody has touched it, so a start that brings back drawings shows no blank drawing beside them.
  - When the copy holds changes of master windows, the status bar says so and names the masters: "Recovered drawing. The changes
    of 1 master window are in the Document Stencil, as Box (recovered)."
  - **Open on a stencil's row** lists the stencil in the drawing in front, open for editing, with its title, no file and unsaved
    changes. Nothing is asked about the drawing, which stays as it is, and so do the stencils that are open. With no drawing
    open, a blank one is made first. The Save dialog of the stencil starts at the file it had, and nothing is written over
    that file before the person says so.
  - A copy whose `kind` this version does not know is listed. Open says "This copy was made by a newer DiaCraft. Open it there.",
    and Discard deletes it.
  - The copy it opens leaves the list, and the card stays open while other copies are left. With 20 drawings open, the card says so
    and the copy stays in the list.
  - The copy stays in the store, locked by the window, until the drawing is saved or closed on purpose. When the drawing changes,
    another copy is written at the next deadline, and then the one it came from is taken away.
  - **Discard** deletes the copy. **Later** closes the card and the copies stay, and a Discard that ends after Later does not
    open it again.
  - A copy that cannot be read is listed as unreadable, and can still be discarded. A copy another window took away while its
    row was shown loses the row when Open or Discard is pressed, and the card closes when it was the last.
- **When a copy is retired.** Save and Save As, a deliberate close of the drawing, another drawing made or opened in its place,
  and closing the window retire the drawing's copy, unless one of its master windows still has changes. A stencil's copy is
  retired when the stencil is saved, is closed or stops being open for editing, and when its drawing is closed. Each copy goes by
  itself, and the others stay. A drawing closed without saving keeps its last version for seven days
  ([`window.recover`](window.md)), with the changes of its master windows in it. No version is kept of a stencil that is closed
  without saving. **The window keeps the copy of what has unsaved changes when no question about it was answered**,
  as after `app.quit`, and the next start offers it.
  - `app.quit` first sends the open text box, as leaving it does, and so does a window that ends with no question at all. No
    copy of a drawing is taken away while its words are only in a box.
  - The window counts the copy as gone at once. A thread of its own writes a marker in the copy's folder, syncs the folder, and
    then takes the files away, so no frame waits for the disk. A copy that cannot be marked is said, and tried again 30 seconds
    later.
  - **Closing the window takes the copies away before the window's end returns**, because the process may end as soon as the
    window does. Every copy is marked first, and then they are taken away. The window waits for the disk, for the store's lock
    and for any removal it began, for 2 seconds at most in all.
  - If the store is still locked then, the window ends all the same, the copies stay marked retired, and the next start removes
    them without offering them. A copy left by an unexpected end stays until it is opened or discarded.

### Recovery in the browser

The page keeps the copies in the browser's own storage ([where, and for how long](../web-app.md#recovery-copies)). The card, the row
of the Save page and the two window commands are the desktop's. These points differ:

- **The interval** is a setting of its own (`[interface] browser_recovery_minutes`), 2 at first. A page ends more easily than a
  program.
- **When a copy is written.** The page has one thread, which makes the copy between two frames.
  - A copy that is due waits for a drag or a dialog to end, one minute at most. It does not wait for a text box, as it holds
    the box's words.
  - Making copies takes a hundredth of the time at most: after one that took 400 ms the next follows 40 s later at the earliest.
  - A page that is hidden or left writes at once every version that no copy holds, and each version once.
  - A page that is left ends what is being typed first, so the copy holds it. A page that is only hidden leaves the box open,
    and its copy holds the words.
- **A copy goes** when the drawing is saved **and** the browser has taken the file. A hand-over that failed keeps it. Don't Save,
  Discard and another drawing in its place take it away. A page left through the browser's own question keeps its copies, as the
  browser does not say what was meant.
- **A drawing open in another tab** is not in the list. When it was opened there after the list was made, Open and Discard say "This
  drawing is open in another tab."
- **A program that stopped** says on its card when its newest copy was written: "DiaCraft kept a recovery copy at 10:42. Reload to
  open it. Changes after that are lost."
- **What is said**, each once for a drawing, and the third row once in a visit:

  | When | Words |
  |---|---|
  | The storage is full, and taking away the oldest copy that no page holds did not help | This browser has no room for a recovery copy of plan.vsdx. Save it to keep your changes. |
  | The copy would be too large | plan.vsdx is too large for a recovery copy in the browser. Save it to keep your changes. |
  | The browser allows no storage | This browser keeps no recovery copies here. Save often. |
  | The write failed for another reason | The recovery copy of plan.vsdx could not be written, with the browser's reason |

- **The card at a start** comes when the page has listed its copies. A drawing that a link brings is opened first, and the card
  stands over it. A file's row has its name with no folder. A copy opened from the card is the drawing's own copy from then on.
- **Clearing the box** takes the copies of the open drawings away at once, and asks about the copies in the list: Remove the
  recovery copies this browser keeps too?
- There are no versions of drawings closed without saving, and a stencil open for editing has no copy. The changes of the
  drawing's own master windows are in its copy.

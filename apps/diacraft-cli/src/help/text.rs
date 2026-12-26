//! The words of the help page of `diacraft-cli`, as a table. `help.rs` lays them out.
//!
//! The text of a piece keeps the line breaks the page has always had, written `\n`: they are the page as a pipe gets it. A terminal gets the same words joined and broken again at
//! its width. A key names a piece (`mcp.headless`): the command description reads the sentences by key, and a catalogue of translations is looked up by the English.
//!
//! The list of types of `convert` below names the types of the VSDX family by their product: the line that holds the list is an exact text of
//! `PRODUCT_USES` in `xtask/src/release/brands.rs`, and of the export allowlist, so it stays one line of this file.

// i18n: Never translate the names of options (--out), of commands and of variables, file types (.vsdx), numbers, or words in backticks.
use diacraft_i18n::n_;
use diacraft_usage::{Entry, Joint, blank, heading, lead, para, para_goes_on, row, synopsis, usage, variable};

/// `diacraft-cli --help`.
#[rustfmt::skip]
pub const PAGE: &[Entry] = &[
    usage("usage", n_!("Usage:"), "diacraft-cli <command> [options]"),
    blank(),
    heading("commands", n_!("Commands:")),
    synopsis("diacraft-cli mcp [--headless | --connect ADDR] [--automation-read-root DIR]... [--automation-write-root DIR]... [--bundled-fonts]"),
    para("mcp.about", 6, n_!("Run the MCP server on standard input and output (JSON-RPC lines; see docs/mcp.md).")),
    row("mcp.headless", 8, "--headless", 24, n_!("a session of its own, with no window")),
    row("mcp.connect", 8, "--connect ADDR", 24, n_!("the running app's control channel, such as 127.0.0.1:7997")),
    row("mcp.automation-read-root", 8, "--automation-read-root DIR", 24, n_!("keep the files the agent's commands read (a drawing, a stencil, a template or a picture) to this folder\n\
        and the folders in it; give it again for more folders. Links and .. are followed before the check, and a\n\
        refusal says so in words. A session of this process only: refused with --connect (the app keeps to the\n\
        roots it was started with: `diacraft --control <port> --automation-read-root DIR`)")),
    row("mcp.automation-write-root", 8, "--automation-write-root DIR", 24, n_!("the same for the files its commands write (a save, an export, a print). A kind with no folder grants no\n\
        access of its kind: give both. With neither flag (and neither variable below) any path you can reach\n\
        may be read and written, as it has been; give / (and a drive's root on Windows) to say so")),
    row("mcp.bundled-fonts", 8, "--bundled-fonts", 24, n_!("the bundled faces alone, for a session of its own (see Fonts below); refused with --connect")),
    para("mcp.note1", 6, n_!("With neither --headless nor --connect, it looks for the app at 127.0.0.1:7997 once and uses it if DiaCraft answers there;\n\
        if nothing does, or another program does, it runs headless. It never drives another program. With a root flag and the app\n\
        answering, it stops (exit status 1) rather than use an app it cannot keep to the roots: give --headless.")),
    para("mcp.note2", 6, n_!("The other commands (run, export, stencil-sheet, report, simulate, document, convert, roundtrip, oracle, compare) read and write the paths you type, and have no roots.")),
    blank(),
    synopsis("diacraft-cli run [--cmd ID [--params JSON] | --commands FILE|-]... [--bundled-fonts]"),
    para("run.about", 6, n_!("Runs commands one after another in a new headless session, printing a JSON line per command:\n\
        {\"step\": N, \"command\": ID, \"result\": ...}. The first command that fails ends the run: it is named on\n\
        standard error and the exit status is 1. No document is open at the start, so begin with --cmd file.new.")),
    row("run.cmd", 8, "--cmd ID", 24, n_!("a command id, such as file.new or page.add")),
    row("run.params", 8, "--params JSON", 24, n_!("a JSON object: the parameters of the --cmd just before it")),
    row("run.commands", 8, "--commands SRC", 24, n_!("a file, or - for standard input, holding steps in one of two forms. A JSON array\n\
        of step objects (16 MiB at most in all), or JSON Lines, a step object on each line\n\
        (16 MiB at most a line). A step object is {\"command\": ID, \"params\": {...}}, and\n\
        \"id\" is accepted in place of \"command\". Every step of every source is read and\n\
        checked before the first one runs.")),
    row("run.bundled-fonts", 8, "--bundled-fonts", 24, n_!("the bundled faces alone (see Fonts below)")),
    para("run.note1", 6, n_!("A run holds at most 100000 steps and 64 MiB of --commands text, all sources together.")),
    blank(),
    synopsis("diacraft-cli commands"),
    para("commands.about", 6, n_!("Print every command, with its parameter doc and whether it can run, as JSON.")),
    blank(),
    synopsis("diacraft-cli oracle FILE... [--json] [--source NAME]"),
    synopsis("diacraft-cli oracle --aggregate REPORTS... [--cap N]"),
    para("oracle.about", 6, n_!("The oracle harness (docs/cli.md): reads each FILE as a drawing package, works its formulas out and compares them with the values and\n\
        errors it saved, never opening it in anything else. It reports its SHA-256, its category, the cell and function names the spec lists and how\n\
        often it uses them, what did not parse, the sizes that confirm the caps, the class of the refusal if it would not open, and the score:\n\
        every cell is compared, left out (with the reason), not calculated, or holds no formula. No formula text and no text content. Every run\n\
        first scores a built document with known-wrong values; when that control fails there is no score and the exit status is 1.")),
    row("oracle.json", 8, "--json", 24, n_!("one line of JSON for each file, in place of a few lines of words")),
    row("oracle.source", 8, "--source NAME", 24, n_!("the repository or host the file came from, kept in the report for the aggregation")),
    row("oracle.aggregate", 8, "--aggregate", 24, n_!("the files are lines of reports printed by --json, and the output is their totals (reports, files, refused, scored,\n\
        cells compared, left out and not calculated) and their score by file, by source, and with each source cut to\n\
        --cap files (default 5). A line that cannot be true stops it.")),
    para("oracle.note1", 6, n_!("A file that cannot be read from disk is named on standard error and the exit status is 1 once the rest are done; a file that is not a\n\
        package is a report with its class, and the exit status is 0.")),
    blank(),
    synopsis("diacraft-cli export FILE --out PATH [--page N] [--dpi N] [--text text|outlines] [--transparent] [--no-simulation] [--no-details] [--drop-unread] [--bundled-fonts] [--part page|content|selection] [--shapes IDS] [--size SIZE] [--colors WORD] [--reduction WORD] [--compression WORD] [--quality N] [--interlace] [--no-interlace] [--progressive] [--background COLOR] [--transparent-color COLOR] [--rotate SIDE] [--flip WAY] [--pages PAGES] [--view AREA] [--color-as-black] [--no-background] [--no-properties] [--no-tags] [--pdf-a] [--minimum-size] [--contents-name TEXT]"),
    para_goes_on("export.about", 6, Joint::Line, n_!("Writes one page of the drawing FILE as a picture, a vector file or a PDF, by the extension of PATH: .png, .jpg, .gif, .tif, .bmp, .emf,\n\
        .wmf, .svg or .pdf. Prints one JSON line: where it wrote, the page, the size, and what was left out or drawn by a stand-in, as the window counts it.\n\
        A PATH ending in .html or .htm writes a web page instead: every page that is not a background (or the one --page names) as\n\
        inline SVG in one file, a list of links to the pages, a closed Shape data table under each page, working links, no script and\n\
        nothing fetched. Its JSON line holds the pages, the links written and refused, and what was left out.")),
    para_goes_on("export.about.2", 6, Joint::Line, n_!("\
        A PATH ending in .pptx writes a presentation instead: a wide slide for each page that is not a background (or for the one --page\n\
        names), its name as the title and the page as a picture under it, with the drawing's document properties. Its shapes, links and\n\
        shape data cannot be used there. Its JSON line holds the slides, the hidden ones among them, and what was left out.\n\
        A PATH ending in .excalidraw writes one page as an Excalidraw scene, and one ending in .excalidraw.png or .excalidraw.svg the picture of\n\
        the page with the scene inside it. What the scene could not keep is in written, and as sentences on standard error.")),
    para_goes_on("export.about.compressed", 6, Joint::Line, n_!("A PATH ending in .emz, .wmz or .svgz holds the .emf, .wmf or .svg file in one gzip stream, with the same choices.")),
    para_goes_on("export.about.pdf", 6, Joint::Line, n_!("\
        With --pages, --view, --part selection or a choice of the PDF, a .pdf is published: its links, a contents list and its properties are in it,\n\
        and a layer is taken by its Print cell. Its pages have no paper, and its JSON line holds the pages and the links written and left out.")),
    para("export.about.3", 6, n_!("\
        A PATH ending in .mmd or .mermaid writes one page (the first, or the one --page names) as a Mermaid flowchart. What the text could\n\
        not keep is in written, and as sentences on standard error.\n\
        A PATH ending in .bpmn writes a BPMN 2.0 process model: every page that holds a BPMN shape (or the one --page names). What the\n\
        file does not hold is in written, and as sentences on standard error. A .bpmn file at PATH that is an earlier form of the model and\n\
        holds what the new file lacks is not replaced unless --drop-unread is given.")),
    row("export.out", 8, "--out PATH", 24, n_!("where to write (replaced if it is there; never the drawing itself). Written whole or not at all.")),
    row("export.page", 8, "--page N", 24, n_!("the page's number, from 1: the pages that are not backgrounds in the file's order, then the background pages (the default is 1; a web page, a presentation and a process model take every page when this is left out)")),
    row("export.dpi", 8, "--dpi N", 24, n_!("the pixels to the inch of a raster picture: PNG, JPG, GIF, TIFF or BMP (96 by default, at most 2400)")),
    row("export.text", 8, "--text MODE", 24, n_!("in an SVG, a PDF or a web page, text (the default: letters as text where the font allows, else outlines) or outlines; not for a presentation")),
    row("export.transparent", 8, "--transparent", 24, n_!("no white paper under the drawing of a PNG, a GIF, an SVG or a PDF (a PDF is then written without the white rectangle)")),
    row("export.no-simulation", 8, "--no-simulation", 24, n_!("a .bpmn file: leave the simulation out")),
    row("export.no-details", 8, "--no-details", 24, n_!("a .bpmn file: leave the Shape Data out")),
    row("export.drop-unread", 8, "--drop-unread", 24, n_!("a .bpmn file: replace a fuller file of the same model, and lose what the new one lacks")),
    row("export.bundled-fonts", 8, "--bundled-fonts", 24, n_!("the bundled faces alone (see Fonts below)")),
    row("export.part", 8, "--part PART", 24, n_!("what a picture is of: page (the default, on its paper), content (the box round every shape) or selection (the shapes named by --shapes)")),
    row("export.shapes", 8, "--shapes IDS", 24, n_!("the IDs of the chosen shapes, with commas between them, such as 1,4,7")),
    row("export.size", 8, "--size SIZE", 24, n_!("the size of a raster picture: WIDTHxHEIGHT in pixels, or with in or cm after it, such as 800x600, 4x2in or 10x5cm")),
    row("export.colors", 8, "--colors WORD", 24, n_!("the colors of a PNG, TIFF or BMP: bilevel, 16, 256, high, true, gray16 or gray256. Of a JPG: rgb, ycc, gray or cmyk")),
    row("export.reduction", 8, "--reduction WORD", 24, n_!("how a PNG, GIF, TIFF or BMP takes fewer colors: none, adaptive, diffusion or halftone")),
    row("export.compression", 8, "--compression WORD", 24, n_!("of a TIFF: none, group3, packbits, group4, lzw or modified_huffman. Of a BMP: none or rle")),
    row("export.quality", 8, "--quality N", 24, n_!("the quality of a JPG, from 0 to 100")),
    row("export.interlace", 8, "--interlace", 24, n_!("an interlaced PNG or GIF")),
    row("export.no-interlace", 8, "--no-interlace", 24, n_!("a PNG or GIF that is not interlaced")),
    row("export.progressive", 8, "--progressive", 24, n_!("a progressive JPG")),
    row("export.background", 8, "--background COLOR", 24, n_!("the background of a raster picture, as #RRGGBB")),
    row("export.transparent-color", 8, "--transparent-color COLOR", 24, n_!("the color of a PNG or GIF that is see-through, as #RRGGBB")),
    row("export.rotate", 8, "--rotate SIDE", 24, n_!("a quarter turn of a raster picture, left or right")),
    row("export.flip", 8, "--flip WAY", 24, n_!("a raster picture mirrored: horizontal, vertical or both")),
    row("export.pages", 8, "--pages PAGES", 24, n_!("a published PDF of pages: all that print, a range such as 2-3, or one such as 2, counted among the pages that print")),
    row("export.view", 8, "--view AREA", 24, n_!("a published PDF of a part of a page: LEFT,BOTTOM,RIGHT,TOP in inches from its lower left corner, cut to the page")),
    row("export.color-as-black", 8, "--color-as-black", 24, n_!("a PDF with every color but white written as black")),
    row("export.no-background", 8, "--no-background", 24, n_!("a PDF without the background pages")),
    row("export.no-properties", 8, "--no-properties", 24, n_!("a PDF without the title, subject, keywords and author of the drawing")),
    row("export.no-tags", 8, "--no-tags", 24, n_!("a PDF without structure tags for accessibility")),
    row("export.pdf-a", 8, "--pdf-a", 24, n_!("a PDF that is an archive file (PDF/A)")),
    row("export.minimum-size", 8, "--minimum-size", 24, n_!("a PDF with fine pictures made smaller, for a smaller file")),
    row("export.contents-name", 8, "--contents-name TEXT", 24, n_!("the name that heads the contents list of a published PDF (the drawing's file name when left out)")),
    para("export.note1", 6, n_!("The file is opened and the page drawn as the window draws it; the grid, rulers and guides are not in the picture. A .drawio, scene JSON,\n\
        legacy XML, DOT, GraphML, BPMN or Mermaid file opens as a new drawing, and an SVG may show as a placeholder: what the open drew plainly or\n\
        left out is in the imported field, by class and count.")),
    blank(),
    synopsis("diacraft-cli stencil-sheet STENCIL --out PATH [--columns N] [--tile N] [--scale N] [--units us|metric] [--no-names] [--transparent] [--bundled-fonts]"),
    para("stencil-sheet.about", 6, n_!("Draws all the shapes of a stencil, each with its name under it, in one PNG picture. STENCIL is the id of a built-in stencil (basic)\n\
        or the path of a stencil file: .vssx, .vssm, .vsx or .diacraft-stencil. The shapes are the ones the Shapes window shows, in its order. Prints one\n\
        JSON line: out, stencil, masters (the number of tiles), width, height, bytes and skipped (the shapes that could not be drawn: each is left as an empty\n\
        frame with its name, with why).")),
    row("stencil-sheet.out", 8, "--out PATH", 24, n_!("the .png to write (replaced if it is there; never the stencil itself). Written whole or not at all.")),
    row("stencil-sheet.columns", 8, "--columns N", 24, n_!("the tiles in a row, from 1 to 40 (8 by default)")),
    row("stencil-sheet.tile", 8, "--tile N", 24, n_!("the side of a tile in pixels, from 32 to 512 (96 by default); the names grow with it")),
    row("stencil-sheet.scale", 8, "--scale N", 24, n_!("draw the picture N times larger, from 1 to 4 (1 by default)")),
    row("stencil-sheet.units", 8, "--units UNITS", 24, n_!("the units of the drawing the shapes are dropped into: us (the default) or metric")),
    row("stencil-sheet.no-names", 8, "--no-names", 24, n_!("no names under the tiles")),
    row("stencil-sheet.transparent", 8, "--transparent", 24, n_!("no white paper behind the shapes and names")),
    row("stencil-sheet.bundled-fonts", 8, "--bundled-fonts", 24, n_!("the bundled faces alone (see Fonts below)")),
    blank(),
    synopsis("diacraft-cli report FILE --list"),
    synopsis("diacraft-cli report FILE --report ID --out PATH [--all-pages | --page N] [--separator comma|semicolon|tab]"),
    para("report.about", 6, n_!("Runs one of the shape reports on the drawing FILE and writes its rows as a CSV file: UTF-8 with a byte order mark, a heading line, CR LF line ends,\n\
        and a double quote round a field that holds the separator, a quote or a line break. A field that a spreadsheet would run as a formula (it begins\n\
        with =, +, -, @ or a tab, and is no plain number) gets a quote before it. Prints one JSON line: the report, the file, its size, the pages and shapes\n\
        read, the rows written and notes. With --list it prints the reports, their columns and the limits instead, and writes nothing.")),
    row("report.list", 8, "--list", 24, n_!("print the reports (id, name, description and columns of each) and the limits, and run none. It goes alone")),
    row("report.report", 8, "--report ID", 24, n_!("the report to run: its id as --list gives it (inventory, asset-report, door-schedule...) or its name")),
    row("report.out", 8, "--out PATH", 24, n_!("the file to write: its name ends in .csv, in any case. Replaced if it is there (never the drawing itself). Written whole or not at all")),
    row("report.all-pages", 8, "--all-pages", 24, n_!("read every page, background pages last, with a Page column first (the default is one page)")),
    row("report.page", 8, "--page N", 24, n_!("read page N, counted as export counts the pages (the default is 1)")),
    row("report.separator", 8, "--separator WORD", 24, n_!("comma (the default), semicolon or tab")),
    para("report.note1", 6, n_!("A report that matches no shape writes no file and says so in the line (message), with the exit status 0. A cell is plain text of at most 32,767\n\
        characters; a file holds at most 100,000 records and 64 MiB, and the line's notes say which limit stopped it.")),
    blank(),
    synopsis("diacraft-cli simulate FILE --list"),
    synopsis("diacraft-cli simulate FILE [--scenario NAME|ID] [--level 1|2|3] [--page N] [--table processes|elements|resources|run] [--out PATH]"),
    para("simulate.about", 6, n_!("Runs the BPMN process on a page of the drawing FILE, as simulation.run does, and prints one of its tables as tab-separated text with a heading line: the\n\
        headings and numbers of the .tsv file of simulation.export, with line feeds and no byte order mark. The length of the run, how it ended and the notes go to\n\
        standard error. FILE is any drawing export opens, a BPMN file among them. A process that cannot run ends with status 1 and says why, one line for each finding\n\
        that stops it (Page-1, Check invoice: ...). A run that ends at a limit ends with status 0 and says so. With --out it writes a file instead and prints one JSON line,\n\
        the answer of simulation.export.")),
    row("simulate.list", 8, "--list", 24, n_!("print the scenarios, one a line: id, level and name, with tabs between them. It goes alone")),
    row("simulate.scenario", 8, "--scenario NAME|ID", 24, n_!("the scenario to run, by its id or its name in any case (the default is the first that holds no results)")),
    row("simulate.level", 8, "--level N", 24, n_!("1 (arrivals and probabilities), 2 (times too) or 3 (resources and costs too) (the default is the scenario's own level, else 1)")),
    row("simulate.page", 8, "--page N", 24, n_!("the page the process starts from, counted as export counts the pages (the default is the first with a start event)")),
    row("simulate.table", 8, "--table WORD", 24, n_!("processes, elements (the default), resources or run; not with an .xlsx file, which holds every table")),
    row("simulate.out", 8, "--out PATH", 24, n_!("the file to write: its name ends in .xlsx, .csv or .tsv, in any case. Replaced if it is there (never the drawing). Written whole or not at all")),
    blank(),
    synopsis("diacraft-cli document FILE --out PATH [--page N]... [--title TEXT] [--subtitle TEXT] [--order flow|name|drawing] [--kinds LIST] [--portrait] [--no-notes] [--black-and-white] [--no-contents] [--no-shape-data] [--used-resources] [--paper a4|letter] [--no-saved]"),
    para("document.about", 6, n_!("Writes the documentation of the BPMN processes of the drawing FILE as one web page (.html, .htm), one PDF or one Word document (.docx): the contents, each page's diagram and\n\
        each element in the order the process flows, with its lane, description, roles and branches. The choices that the drawing keeps are repeated, those given\n\
        here come first, and the drawing is never written. Prints one JSON line: the file, its type and size, the pages told and what was counted.")),
    row("document.out", 8, "--out PATH", 24, n_!("the file to write: its name ends in .html, .htm, .pdf or .docx, in any case. Replaced if it is there (never the drawing). Written whole or not at all")),
    row("document.page", 8, "--page N", 24, n_!("tell page N, counted as export counts the pages; give it again for more pages (the default is every page with a process)")),
    row("document.title", 8, "--title TEXT", 24, n_!("the title, at most 500 characters (the default is the document's title, else the file's name)")),
    row("document.subtitle", 8, "--subtitle TEXT", 24, n_!("the line under the title, at most 500 characters (the default is the document's subject)")),
    row("document.order", 8, "--order WORD", 24, n_!("flow (the default), name or drawing: the order of the elements")),
    row("document.kinds", 8, "--kinds LIST", 24, n_!("activities, gateways, events and data, with a comma between them (the default is all)")),
    row("document.portrait", 8, "--portrait", 24, n_!("upright sheets for the diagrams (the default is landscape)")),
    row("document.no-notes", 8, "--no-notes", 24, n_!("leave out text annotations")),
    row("document.black-and-white", 8, "--black-and-white", 24, n_!("pictures in grays")),
    row("document.no-contents", 8, "--no-contents", 24, n_!("no table of contents")),
    row("document.no-shape-data", 8, "--no-shape-data", 24, n_!("leave out the other Shape Data of each element")),
    row("document.used-resources", 8, "--used-resources", 24, n_!("tell only the resources that an activity names")),
    row("document.paper", 8, "--paper WORD", 24, n_!("a4 or letter (the default goes by the drawing's units)")),
    row("document.no-saved", 8, "--no-saved", 24, n_!("leave the choices kept in the drawing aside")),
    blank(),
    synopsis("diacraft-cli convert FILE --out PATH [--drop-macros] [--drop-objects] [--compressed] [--drop-unread] [--page N] [--dpi N] [--text text|outlines] [--transparent] [--bundled-fonts] [--part page|content|selection] [--shapes IDS] [--size SIZE] [--colors WORD] [--reduction WORD] [--compression WORD] [--quality N] [--interlace] [--no-interlace] [--progressive] [--background COLOR] [--transparent-color COLOR] [--rotate SIDE] [--flip WAY] [--pages PAGES] [--view AREA] [--color-as-black] [--no-background] [--no-properties] [--no-tags] [--pdf-a] [--minimum-size] [--contents-name TEXT]"),
    para_goes_on("convert.about", 6, Joint::Line, n_!("Converts the drawing, stencil or template FILE to another type, by the extension of PATH (in any case), and prints one JSON line: {in, out,\n\
        format, bytes, ...}: in is the type FILE is (told by its bytes), format the type written. A supported scene JSON input reports excalidraw and keeps its import notes in imported.")),
    para_goes_on("convert.about.2", 6, Joint::Line, n_!("\
        FILE may be a Visio 2003-2010 XML Drawing (.vdx), a Visio 2003-2010 XML Stencil (.vsx)\n\
        or a Visio 2003-2010 XML Template (.vtx) too: nothing writes these three, and their import notes are in imported.\n\
        The types written are DiaCraft's own .diacraft, .diacraft-stencil and .diacraft-template,\n\
        the Visio types .vsdx, .vsdm, .vssx, .vssm, .vstx and .vstm, the OpenDocument drawing .odg and template .otg, and the pictures .png, .svg and\n\
        .pdf (also .jpg, .gif, .tif, .bmp, .emf and .wmf), the presentation .pptx, one page as an Excalidraw scene (.excalidraw, .excalidraw.png or .excalidraw.svg), the diagram file .drawio\n\
        (also called .dio), including .drawio.svg and .drawio.png, the BPMN process model .bpmn and the Mermaid flowchart .mmd (also .mermaid). Any other extension is a mistake in the command line (exit status 2, nothing\n\
        written).")),
    para_goes_on("convert.about.compressed", 6, Joint::Line, n_!("A PATH ending in .emz, .wmz or .svgz holds the .emf, .wmf or .svg file in one gzip stream, with the same choices.")),
    para_goes_on("convert.about.3", 6, Joint::Space, n_!("\
        A drawing type is a Save As: FILE is opened (a template as the file itself) and saved by the engine's own file.open and file.save_as, so what the\n\
        engine does not write for this drawing is refused in its words (exit status 1, nothing written, a file that was at PATH left as it was): for\n\
        example a stencil is never saved as an .odg, and a macro project is not written into a VSDX type that allows none. A drawing of a VSDX file is\n\
        saved as an .odg or an .otg, and a drawing of an .odg as a VSDX type: what the file written cannot say rides inside it.")),
    para_goes_on("convert.about.4", 6, Joint::Space, n_!("\
        The line\n\
        of a drawing adds the save's own counts: variant, macros_dropped, parts (kept, rewritten, added, removed: a VSDX save), copied (the entries of\n\
        a .diacraft package copied as they were), carried (what the file carries: classes, document_level, macros, objects and signatures_stale, as the\n\
        engine's save result gives it: never a warning), checked (what the check after the save found, for a save through a model writer: the file is read\n\
        back and compared with the drawing, class by class, as {done, classes: [{class, words, count}], as_values, reason}, and null for a save into\n\
        the drawing's own file), warning_count and warnings (by class word, as roundtrip tells them).")),
    para("convert.about.5", 6, n_!("\
        A .drawio file holds every page, and a\n\
        scene or a flowchart the one --page names. A .bpmn file holds every page with a BPMN shape and has written in the line, and a fuller file of the same\n\
        model at PATH is not replaced unless --drop-unread is given. After the line of any of these, the sentences of what the file could not\n\
        keep go to standard error, one a line.\n\
        A FILE that opens as a new drawing (a .drawio, scene JSON, legacy XML, DOT, GraphML, BPMN or Mermaid file), or an SVG shown as a\n\
        placeholder, has in imported what its open drew plainly or left out, by class and count and with no text of the file, and each class is\n\
        said in a sentence on standard error.")),
    row("convert.drop-macros", 8, "--drop-macros", 24, n_!("a drawing type: leave the macro project out of the file (without it, a type that cannot hold the project refuses the save)")),
    row("convert.drop-objects", 8, "--drop-objects", 24, n_!("a drawing type: leave the embedded objects of the other format out of the file; each shape shows its picture")),
    row("convert.compressed", 8, "--compressed", 24, n_!("a .drawio file: write its pages compressed (plain without it)")),
    row("convert.drop-unread", 8, "--drop-unread", 24, n_!("a .bpmn file: replace a fuller file of the same model, and lose what the new one lacks")),
    para("convert.note1", 6, n_!("A picture, a flowchart or a presentation uses export: the JSON line adds in to export's result. A picture takes the options below and the\n\
        picture choices of export (see --part and those after it). A flowchart or a presentation takes --page and --bundled-fonts of them. For a\n\
        drawing type each is a mistake in the line.")),
    row("convert.out", 8, "--out PATH", 24, n_!("where to write (replaced if it is there; never FILE itself, a link to it included). Written whole or not at all.")),
    row("convert.page", 8, "--page N", 24, n_!("a picture, a scene, a flowchart or a presentation: the page's number, from 1, as export counts it (the default is 1, and every page for a presentation)")),
    row("convert.dpi", 8, "--dpi N", 24, n_!("a raster picture: the pixels to the inch (96 by default, at most 2400)")),
    row("convert.text", 8, "--text MODE", 24, n_!("an SVG or a PDF: text (the default) or outlines")),
    row("convert.transparent", 8, "--transparent", 24, n_!("a PNG, GIF, SVG or PDF: no white paper under the drawing")),
    row("convert.bundled-fonts", 8, "--bundled-fonts", 24, n_!("a picture, a scene, a flowchart or a presentation: the bundled faces alone (see Fonts below)")),
    blank(),
    synopsis("diacraft-cli roundtrip FILE --out PATH [--move DX,DY] [--bundled-fonts]"),
    synopsis("diacraft-cli roundtrip FILE --out PATH --via diacraft [--edit cell|move|retext|delete|add | --move DX,DY] [--bundled-fonts]"),
    para_goes_on("roundtrip.about", 6, Joint::Space, n_!("Opens the drawing, stencil or template FILE (a template as the file itself), optionally moves the first shape of the first page that has\n\
        one, saves it to PATH (the type is PATH's extension), and prints one JSON line of what the save changed: the SHA-256 of FILE, its variant,\n\
        the parts of the two packages (how many are the same bytes; which differ, are new or are gone; whether the content types and the\n\
        relationships say the same; and expected, the time of the save, which every save to PATH writes), whether the file read back equals\n\
        the file read, and with --move the shapes and cells that differ. No\n\
        formula, no value, no text and no name a person made up. A file that does not open is a report with the class of the refusal, and the\n\
        exit status is 0.")),
    para("roundtrip.about.2", 6, n_!("\
        An OpenDocument drawing (.odg, .otg) goes another way: its package is read and written again to PATH (which keeps\n\
        its extension) with every entry copied as it is, and the line says whether every part is the same (parts_identical) and which\n\
        elements differ, by path (element_diff).\n\
        A flat OpenDocument drawing (.fodg, one XML document, told by what the file is) is read, and written again unedited through the flat\n\
        writer, which is the file's own bytes: the line says form flat, what was read, saved and file_identical. PATH must be a .fodg (another\n\
        name is other_type and is not made), and --move is not supported.")),
    row("roundtrip.out", 8, "--out PATH", 24, n_!("where to write (never FILE itself)")),
    row("roundtrip.move", 8, "--move DX,DY", 24, n_!("inches to the right and up, before the save")),
    row("roundtrip.bundled-fonts", 8, "--bundled-fonts", 24, n_!("the bundled faces alone (see Fonts below)")),
    para_goes_on("roundtrip.note1", 6, Joint::Space, n_!("With --via diacraft the file makes the trip through DiaCraft's own format: it is opened, edited if asked, saved as .diacraft (a stencil as\n\
        .diacraft-stencil, a template as .diacraft-template) in a scratch folder that is removed at the end, opened again in a new session, and saved to\n\
        PATH in the format FILE came in (PATH must end in a VSDX type for a VSDX package, or in .odg for an OpenDocument drawing).")),
    para("roundtrip.note1.2", 6, n_!("\
        It prints one JSON\n\
        line: {via, format, input: {sha256, bytes}, opened, edit, diacraft: {bytes}, output: {sha256, bytes}, content: {compared, same, count,\n\
        differences, expected}, model: {same}}. content is the content check (compare --content below) on FILE and PATH, the first 200 differences by\n\
        part, path and kind, and the exact count; expected is the time of the last save, which every Save As writes and which same, count and\n\
        differences leave out; model says whether the file read back equals the drawing that was saved as .diacraft. A leg the engine\n\
        refuses is a report with refusal: {leg, error, words} and the exit status 0, content has compared false and same null, and nothing says same.\n\
        The file's content is never in the line: no formula, value, text or name a person made up.")),
    row("roundtrip.via", 8, "--via diacraft", 23, n_!("the trip through .diacraft (the only value)")),
    row("roundtrip.edit", 8, "--edit KIND", 24, n_!("before the trip, a salted edit of the first shape of the first page that has one: cell (shape.format, line weight 1.23),\n\
        move (shape.move 0.125,0.125), retext (shape.set_text \"salt\"), delete (shape.delete), or add (shape.drop of the master\n\
        rectangle at the page's center). --move DX,DY is the move edit with a delta of your own. Not both, and only with --via")),
    blank(),
    synopsis("diacraft-cli compare FIRST SECOND"),
    synopsis("diacraft-cli compare --content FIRST SECOND"),
    synopsis("diacraft-cli compare --changes OLDER NEWER [--results FILE.csv]"),
    para_goes_on("compare.about", 6, Joint::Line, n_!("Compares two OpenDocument drawings (.odg, .otg) and prints one JSON line: each file's SHA-256 and what its package holds, and what\n\
        differs between them, part by part (parts_identical) and element by element (element_diff), with the rules of roundtrip's line. A file\n\
        that does not open is a report with the class of the refusal, and the exit status is 0. A flat drawing (.fodg) is read, and has no\n\
        parts to compare: parts.comparable is false, with the class flat_not_compared.")),
    para_goes_on("compare.about.2", 6, Joint::Line, n_!("\
        With --content the two files are checked for the same content: every cell, text, picture and property, whatever the order and the spelling in the file, by the lists of their format: two VSDX packages,\n\
        or two OpenDocument drawings (a flat one is compared with a package once it is split the way the reader splits it). The line is {format,\n\
        first: {sha256, bytes}, second: {sha256, bytes}, content: {compared, same, count, differences}}. Two files of different formats are refused\n\
        in words (exit status 1), and so is a .diacraft file, which has no content check of its own. A file that does not open is a report with the\n\
        class of the refusal and the exit status 0.")),
    para_goes_on("compare.about.3", 6, Joint::Line, n_!("\
        With --changes the two files are drawings of any type that open (OLDER, then NEWER) and the line is the answer of the drawing.compare query with NEWER\n\
        as the drawing on view: {this, other, this_is, same, total, counts, items, cut, notes}, each item a change in a page, a shape or the drawing, with its\n\
        words and the values it was and is. Unlike the forms above, that line carries the files' own texts and values. Exit status 0 when both files open,\n\
        whether or not they differ, 1 when a file cannot be read, 2 for a mistake in the line.")),
    para("compare.about.4", 6, n_!("\
        With --results FILE.csv (only with --changes, and the name must end in .csv) the listed changes are also written to that file as CSV, UTF-8 with a byte order mark and\n\
        the header Page,Shape ID,Shape name,Shape text,Kind,Item,Was,Now, one record per item in the order of the line, Was the older file's value and Now the newer one's. The file\n\
        is written whole or not at all, and never through a link; a name that cannot be written is status 1.")),
    blank(),
    synopsis("diacraft-cli completions SHELL [--program diacraft|diacraft-cli]"),
    para("completions.about", 6, n_!("Prints the completion script of a shell on standard output, and nothing else: SHELL is bash, zsh, fish, powershell or elvish. The script completes\n\
        the commands, their options and the values an option takes, the command ids that run --cmd takes (the ones commands lists) and, where a file is read or\n\
        written, the folders and the files of the types that suit it. docs/cli.md says where each shell looks for the script.")),
    row("completions.program", 8, "--program NAME", 24, n_!("the program the script is for: diacraft-cli (the default), or diacraft, the app, which has options of its own")),
    blank(),
    synopsis("diacraft-cli man [--list | PAGE]"),
    para("man.about", 6, n_!("Prints a manual page in the format the man program reads, on standard output: PAGE is diacraft-cli (the default), one of its commands (run, export, and\n\
        so on: the pages diacraft-cli-run and the rest), or diacraft, the app. Read one with `diacraft-cli man | man -l -`.")),
    row("man.list", 8, "--list", 24, n_!("print the names of the pages, the program's first, one on a line, and no page")),
    blank(),
    lead("fonts", n_!("Fonts:"), n_!("`run`, `export`, `stencil-sheet`, `roundtrip` and `convert` to a picture or presentation, and `mcp` for a session of this process (not --connect, and in the default mode only\n\
        once it has chosen the headless session), read the machine's fonts once, at the start and before any command. The commands that measure\n\
        text (a text block that grows with its text) and the exports they draw use that one set, as the window does. --bundled-fonts reads nothing from\n\
        the machine: the bundled faces are the same everywhere, so the numbers and exports of a run can be compared between machines. `oracle` has\n\
        its own rule: it measures in the machine's faces, and leaves out the cells a stand-in face measured.")),
    blank(),
    heading("options", n_!("Options:")),
    row("options.version", 2, "-V, --version", 17, n_!("Print the version and exit")),
    row("options.help", 2, "-h, --help", 17, n_!("Print this help and exit")),
    row("options.color", 2, "--color WHEN", 17, n_!("When to color the help and the messages for a person: auto (the default), always or never. What a program reads is never colored")),
    blank(),
    heading("environment", n_!("Environment:")),
    variable("environment.rust_log", 2, "RUST_LOG", 17, n_!("off, error, warn (the default), info, debug or trace: what is logged to standard error")),
    variable("environment.no_prefs", 2, "DIACRAFT_NO_PREFS", 17, n_!("set to anything (empty too): `run` and `mcp` (a session of their own) read and write none of the person's settings (config.toml,\n\
        the dictionaries); what a run changes is kept in memory until it ends. A script or an agent that must not touch the settings sets it")),
    variable("environment.config_dir", 2, "DIACRAFT_CONFIG_DIR", 17, n_!("the folder of the settings, in place of the platform's (~/.config/diacraft on Linux, ~/Library/Application\n\
        Support/diacraft on macOS, %APPDATA%\\diacraft on Windows); set but empty, as DIACRAFT_NO_PREFS. When it is unset and a file named `portable` is next to the\n\
        program, `config` beside the program instead. `run` and `mcp` (not --connect) share the settings with the window, and say once on standard error what is\n\
        wrong with them (a file that is broken, too big, not text, from a newer build, or not writable)")),
    variable("environment.automation_read_root", 2, "DIACRAFT_AUTOMATION_READ_ROOT", 17, n_!("the folders of --automation-read-root of mcp, a list written as PATH is (: between folders, ; on Windows), when the\n\
        flag is not given")),
    variable("environment.automation_write_root", 2, "DIACRAFT_AUTOMATION_WRITE_ROOT", 17, n_!("the same for --automation-write-root")),
    variable("environment.source_date_epoch", 2, "SOURCE_DATE_EPOCH", 17, n_!("a whole number of seconds: the times written into a drawing come from it, so the same commands give the\n\
        same file (the reproducible-builds convention); unset or not such a number, the system's clock is read")),
    variable("environment.no_color", 2, "NO_COLOR", 17, n_!("set and not empty: no color in the help and the messages, unless --color always says otherwise")),
    variable("environment.clicolor_force", 2, "CLICOLOR_FORCE", 17, n_!("set, not empty and not 0: color even where the output is not a terminal (NO_COLOR still wins)")),
    variable("environment.clicolor", 2, "CLICOLOR", 17, n_!("0: no color on a terminal")),
    variable("environment.term", 2, "TERM", 17, n_!("dumb: no color on a terminal")),
    blank(),
    lead("exit", n_!("Exit status:"), n_!("0 on success, 1 when a step, a connection or a file fails, 2 for a mistake in the command line.")),
];

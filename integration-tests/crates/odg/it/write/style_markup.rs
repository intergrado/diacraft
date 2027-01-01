//! What a save writes for styles and pages is counted before it is put into the part: the new automatic styles, the copies of those the file has and what is added to them, the master pages, the styles and definitions of
//! `office:styles` and the font face declarations. A file can bind a namespace prefix of any size and state a style of any size, and a save can take one of these for each of its shapes and pages.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Row, Section, Shape, Sheet, Style, Text, TextPart, Value};
use diacraft_odg::{Limits, OriginalPackage, Say, WriteError, WriteOptions, Written, write_with};

use crate::ext::carry::repack;
use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{Open, num_of, open, open_bytes, part, shape_mut};
use crate::write::shapes::write_new::{push_shape, rectangle};
use crate::write::splice::write_backgrounds::{background, set_page_size};
use crate::write::splice::write_page_ops::{page_mut, pages_of};

/// The words of a refusal of the styles that a save writes.
const STYLES: &str = "bytes of the styles that a save writes";

/// The words of a refusal of the master pages that a save writes.
const MASTERS: &str = "bytes of the master pages that a save writes";

/// The most bytes of one part, which holds the part once and not many copies of what it holds.
const PART: u64 = 4 * 1024 * 1024;

/// How many shapes, or pages, take a style each.
const MANY: u32 = 16;

/// The words of a refusal of all that a save puts into one part.
const WRITTEN: &str = "bytes that a save writes";

/// A long attribute of no namespace that DiaCraft knows, for a style that a save copies with all it holds.
fn note() -> String {
    format!(" xmlns:x=\"urn:x\" x:note=\"{}\"", "a".repeat(512 * 1024))
}

/// `drawing`, which binds a prefix of `length` letters to the style namespace, under which the styles that a save makes are written, and that prefix.
fn long_prefix(mut drawing: Drawing, length: usize) -> (Open, String) {
    let prefix = "s".repeat(length);
    drawing.ns.push_str(&format!(" xmlns:{prefix}=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\""));
    (open(&drawing), prefix)
}

/// A rectangle named `name` with the attributes `of` and the paragraphs `inside`.
fn rect(name: &str, of: &str, inside: &str) -> String {
    format!("<draw:rect draw:name=\"{name}\"{of} svg:width=\"2cm\" svg:height=\"1cm\" svg:x=\"1cm\" svg:y=\"1cm\">{inside}</draw:rect>")
}

/// The shapes `S0` and on, each with the attributes `of(at)` and the paragraphs `inside(at)`.
fn many(of: impl Fn(u32) -> String, inside: impl Fn(u32) -> String) -> String {
    (0..MANY).map(|at| rect(&format!("S{at}"), &of(at), &inside(at))).collect()
}

/// The shape `S{at}` of the first page.
fn shape(o: &mut Open, at: u32) -> &mut Shape {
    let name = format!("S{at}");
    let id = o.doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some(name.as_str())).unwrap().id;
    shape_mut(&mut o.doc, 0, id)
}

/// Gives the cell `name` of the shape the words `text`, as an edit of a style does.
fn set_text(shape: &mut Shape, name: &str, text: &str) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(text)));
}

/// Gives the cell `name` of row `ix` of the shape's section `section` the value `value`; the section and the row are made when the shape has none.
fn set_in_row(shape: &mut Shape, section: &str, ix: u32, name: &str, value: Value) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let at = sheet.sections.iter().position(|s| s.name.as_str() == section).unwrap_or_else(|| {
        sheet.sections.push(Arc::new(Section::new(section, None)));
        sheet.sections.len() - 1
    });
    let section = Arc::make_mut(&mut sheet.sections[at]);
    let at = section.rows.iter().position(|row| row.ix == Some(ix)).unwrap_or_else(|| {
        section.rows.push(Arc::new(Row { ix: Some(ix), ..Row::default() }));
        section.rows.len() - 1
    });
    Arc::make_mut(&mut section.rows[at]).cells.insert(CellName::new(name), Cell::constant(value));
}

fn number(value: f64) -> Value {
    Value::from_number(value).unwrap()
}

/// Saves the drawing into its own file under the cap `PART` for one part; with `of_file` false, from the model alone.
fn save_from(o: &Open, of_file: bool) -> Result<Written, WriteError> {
    let mut limits = Limits::default();
    limits.container.max_part_bytes = PART;
    let options = WriteOptions { limits, ..WriteOptions::default() };
    write_with(&o.doc, of_file.then_some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options)
}

fn save(o: &Open) -> Result<Written, WriteError> {
    save_from(o, true)
}

/// The part `name` of the file that `o` is saved as.
#[track_caller]
fn saved(o: &Open, name: &str) -> String {
    part(&save(o).unwrap_or_else(|e| panic!("{e}")).bytes, name)
}

#[track_caller]
fn refused_as(saved: Result<Written, WriteError>, words: &str) {
    let Err(WriteError::Limit { what, max }) = saved else { panic!("not refused as a limit: {:?}", saved.map(|saved| saved.bytes.len())) };
    assert_eq!((what, max), (words, PART));
}

#[track_caller]
fn refused(saved: Result<Written, WriteError>) {
    refused_as(saved, STYLES);
}

#[test]
fn the_new_styles_of_many_shapes_are_counted() {
    let (mut o, prefix) = long_prefix(Drawing::a4().page(&many(|_| String::new(), |_| String::new())), 256 * 1024);

    set_text(shape(&mut o, 0), "FillForegnd", "#336699");
    assert_eq!(saved(&o, "content.xml").matches(&format!("<{prefix}:style ")).count(), 1);

    for at in 0..MANY {
        set_text(shape(&mut o, at), "FillForegnd", "#336699");
    }
    refused(save(&o));
}

#[test]
fn the_copies_of_a_shared_graphic_style_are_counted() {
    let style = format!(
        r##"<style:style style:name="gr1" style:family="graphic"{}><style:graphic-properties draw:fill="solid" draw:fill-color="#ff0000"/></style:style>"##,
        note()
    );
    let shapes = many(|_| " draw:style-name=\"gr1\"".to_owned(), |_| String::new());
    let mut o = open(&Drawing::a4().auto(&style).page(&shapes));

    set_text(shape(&mut o, 0), "FillForegnd", "#336699");
    assert_eq!(saved(&o, "content.xml").matches(" x:note=").count(), 2, "the style and its copy");

    for at in 0..MANY {
        set_text(shape(&mut o, at), "FillForegnd", "#336699");
    }
    refused(save(&o));
}

#[test]
fn the_copies_of_a_shared_text_style_are_counted() {
    let style = format!(r#"<style:style style:name="T1" style:family="text"{}><style:text-properties fo:font-size="12pt"/></style:style>"#, note());
    let shapes = many(|_| String::new(), |_| "<text:p>a<text:span text:style-name=\"T1\">b</text:span></text:p>".to_owned());
    let mut o = open(&Drawing::a4().auto(&style).page(&shapes));

    set_in_row(shape(&mut o, 0), "Character", 1, "Size", number(14.0 / 72.0));
    assert_eq!(saved(&o, "content.xml").matches(" x:note=").count(), 2, "the style and its copy");

    // (A size of its own for each, or one copy serves them all.)
    for at in 0..MANY {
        set_in_row(shape(&mut o, at), "Character", 1, "Size", number(f64::from(14 + at) / 72.0));
    }
    refused(save(&o));
}

#[test]
fn the_copies_of_a_shared_list_style_are_counted() {
    let style = format!(
        r#"<text:list-style style:name="L1"{}><text:list-level-style-bullet text:level="1" text:bullet-char="*"><style:list-level-properties text:space-before="0.1cm" text:min-label-width="0.5cm"/></text:list-level-style-bullet></text:list-style>"#,
        note()
    );
    let listed = "<text:list text:style-name=\"L1\"><text:list-item><text:p>a</text:p></text:list-item></text:list>";
    let mut o = open(&Drawing::a4().auto(&style).page(&many(|_| String::new(), |_| listed.to_owned())));

    set_in_row(shape(&mut o, 0), "Paragraph", 0, "BulletStr", Value::from_text("A"));
    assert_eq!(saved(&o, "content.xml").matches(" x:note=").count(), 2, "the style and its copy");

    // (A mark of its own for each, or one copy serves them all.)
    for at in 0..MANY {
        let mark = char::from_u32(u32::from('A') + at).unwrap().to_string();
        set_in_row(shape(&mut o, at), "Paragraph", 0, "BulletStr", Value::from_text(&mark));
    }
    refused(save(&o));
}

#[test]
fn what_is_added_to_the_graphic_styles_of_many_shapes_is_counted() {
    let styles: String = (0..MANY).map(|at| format!("<style:style style:name=\"g{at}\" style:family=\"graphic\"/>")).collect();
    let shapes = many(|at| format!(" draw:style-name=\"g{at}\""), |_| String::new());
    let (mut o, prefix) = long_prefix(Drawing::a4().auto(&styles).page(&shapes), 256 * 1024);

    set_text(shape(&mut o, 0), "FillForegnd", "#336699");
    assert_eq!(saved(&o, "content.xml").matches(&format!("<{prefix}:graphic-properties")).count(), 1);

    for at in 0..MANY {
        set_text(shape(&mut o, at), "FillForegnd", "#336699");
    }
    refused(save(&o));
}

#[test]
fn what_is_added_to_the_text_styles_of_many_shapes_is_counted() {
    let styles: String = (0..MANY).map(|at| format!("<style:style style:name=\"P{at}\" style:family=\"paragraph\"/>")).collect();
    let paragraph = |at: u32| format!("<text:p text:style-name=\"P{at}\">a</text:p>");
    let (mut o, prefix) = long_prefix(Drawing::a4().auto(&styles).page(&many(|_| String::new(), paragraph)), 256 * 1024);

    set_in_row(shape(&mut o, 0), "Paragraph", 0, "HorzAlign", number(2.0));
    assert_eq!(saved(&o, "content.xml").matches(&format!("<{prefix}:paragraph-properties")).count(), 1);

    for at in 0..MANY {
        set_in_row(shape(&mut o, at), "Paragraph", 0, "HorzAlign", number(2.0));
    }
    refused(save(&o));
}

/// A new shape named `name` that hides its words: 8 runs, each of a size of its own.
fn hidden(at: u32) -> Shape {
    let mut shape = rectangle(1000 + at, &format!("H{at}"), (1.0, 1.0, 4.0, 2.0));
    let mut parts = Vec::new();
    for run in 0..8u32 {
        set_in_row(&mut shape, "Character", run, "Size", number(f64::from(10 + 8 * at + run) / 72.0));
        parts.extend([TextPart::Cp(run), TextPart::Chars("a".into())]);
    }
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("HideText"), Cell::constant(number(1.0)));
    shape
}

/// The styles of hidden words stay in the part though the words are not written, so they stay counted. (A save from the model alone makes them.)
#[test]
fn the_styles_of_hidden_words_are_counted() {
    let (mut o, prefix) = long_prefix(Drawing::a4().page(""), 32 * 1024);

    push_shape(&mut o.doc, hidden(0));
    let one = part(&save_from(&o, false).unwrap().bytes, "content.xml");
    assert_eq!(one.matches(&format!("{prefix}:family=\"text\"")).count(), 8, "the styles of the runs");

    for at in 1..4 {
        push_shape(&mut o.doc, hidden(at));
    }
    refused(save_from(&o, false));
}

/// A page on a master page that others name takes a copy of its page layout when its size is changed.
#[test]
fn the_copies_of_a_page_layout_are_counted() {
    let mut drawing = pages_of(MANY as usize);
    drawing.styles_auto = drawing.styles_auto.replacen(" style:name=\"PM1\"", &format!(" style:name=\"PM1\"{}", note()), 1);
    let mut o = open(&drawing);
    let resize = |o: &mut Open, at: u32| {
        let sheet = Arc::make_mut(&mut page_mut(&mut o.doc, at as usize).sheet);
        sheet.cells.get_mut("PageWidth").unwrap().value = Value::from_number(cm(f64::from(30 + at)));
    };

    resize(&mut o, 0);
    resize(&mut o, 1);
    assert!(saved(&o, "styles.xml").matches(" x:note=").count() >= 2, "a layout and its copy");

    for at in 0..MANY {
        resize(&mut o, at);
    }
    refused(save(&o));
}

/// Pages each on a master page and a page layout of its own, the layouts saying no orientation; `in_master` is what each master page holds.
fn own_layouts(in_master: &str) -> Drawing {
    let mut drawing = Drawing::a4();
    for at in 0..MANY {
        drawing.styles_auto.push_str(&format!(
            "<style:page-layout style:name=\"L{at}\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\"/></style:page-layout>"
        ));
        drawing
            .masters
            .push_str(&format!("<style:master-page style:name=\"M{at}\" style:page-layout-name=\"L{at}\">{in_master}</style:master-page>"));
        drawing.pages.push_str(&format!("<draw:page draw:name=\"page{at}\" draw:master-page-name=\"M{at}\"/>"));
    }
    drawing
}

/// An orientation added to the page layout of each of many pages, and of each of many background pages.
#[test]
fn what_is_added_to_the_page_layouts_of_many_pages_is_counted() {
    let turn = |o: &mut Open, at: usize| {
        let sheet = Arc::make_mut(&mut page_mut(&mut o.doc, at).sheet);
        sheet.cells.insert(CellName::new("PrintPageOrientation"), Cell::constant(number(2.0)));
    };
    for in_master in ["", "<draw:rect svg:x=\"1cm\" svg:y=\"1cm\" svg:width=\"2cm\" svg:height=\"1cm\"/>"] {
        let (mut o, prefix) = long_prefix(own_layouts(in_master), 512 * 1024);
        let pages: Vec<usize> = (0..o.doc.pages.len()).filter(|&at| o.doc.pages.get(at).unwrap().background != in_master.is_empty()).collect();
        assert_eq!(pages.len(), MANY as usize, "{in_master}");

        turn(&mut o, pages[0]);
        assert_eq!(saved(&o, "styles.xml").matches(&format!(" {prefix}:print-orientation=")).count(), 1, "{in_master}");

        for &at in &pages[1..] {
            turn(&mut o, at);
        }
        refused(save(&o));
    }
}

/// Background pages of their own sizes take a new page layout each.
#[test]
fn the_new_page_layouts_of_background_pages_are_counted() {
    let (mut o, prefix) = long_prefix(Drawing::a4().page(""), 256 * 1024);
    let add = |o: &mut Open, at: u32| {
        let page = background(&o.doc, 100 + at, &format!("B{at}"), Vec::new());
        o.doc.pages.push(Arc::new(page));
        let last = o.doc.pages.len() - 1;
        set_page_size(&mut o.doc, last, (f64::from(10 + at), 11.0));
    };

    add(&mut o, 0);
    assert_eq!(saved(&o, "styles.xml").matches(&format!("<{prefix}:page-layout ")).count(), 1);

    for at in 1..MANY {
        add(&mut o, at);
    }
    refused(save(&o));
}

/// Pages that each hold a group whose second member names one style, with places of its own.
fn groups(pages: u32) -> Drawing {
    let style = format!(
        r#"<style:style style:name="pos" style:family="graphic"{}><style:graphic-properties diacraft:version="1" diacraft:id="7" diacraft:cells="&lt;Sheet>&lt;Cell N=&quot;PinX&quot; F=&quot;Width*2.5&quot; V=&quot;2.5&quot; U=&quot;IN&quot;/>&lt;/Sheet>"/></style:style>"#,
        note()
    );
    let mut drawing = Drawing::a4().auto(&style);
    for at in 0..pages {
        let width = 1.0 + f64::from(at) / 8.0;
        drawing = drawing.page(&format!(
            "<draw:g><draw:rect svg:x=\"2in\" svg:y=\"2in\" svg:width=\"1in\" svg:height=\"1in\"/><draw:rect draw:style-name=\"pos\" svg:x=\"4in\" svg:y=\"2in\" svg:width=\"{width}in\" svg:height=\"1in\"/></draw:g>"
        ));
    }
    drawing
}

/// The drawing of [`groups`], in which each second member is given a formula for its place.
fn placed_anew(pages: u32) -> Open {
    let mut o = open(&groups(pages));
    for at in 0..pages as usize {
        let group = Arc::make_mut(page_mut(&mut o.doc, at).shapes.get_mut(0).unwrap());
        let member = Arc::make_mut(group.children.get_mut(1).unwrap());
        let pin = num_of(member, "PinX").to_string();
        let sheet = Arc::make_mut(&mut member.sheet);
        sheet.cells.insert(CellName::new("PinX"), Cell::read(Some("Width*2"), Some(&pin), Some("IN"), None, &mut 1_000));
    }
    o
}

/// The members of groups that want their own records of their places take a copy each of the style they share.
#[test]
fn the_copies_of_a_members_style_are_counted() {
    assert_eq!(saved(&placed_anew(2), "content.xml").matches(" x:note=").count(), 2, "the style and its copy");
    refused(save(&placed_anew(MANY)));
}

/// A page that is given a size of its own takes a copy of its master page, with all the master page holds.
#[test]
fn the_copies_of_a_master_page_are_counted() {
    let mut drawing = pages_of(MANY as usize);
    drawing.masters = drawing.masters.replacen(" style:name=\"Default\"", &format!(" style:name=\"Default\"{}", note()), 1);
    let mut o = open(&drawing);
    let resize = |o: &mut Open, at: u32| {
        let sheet = Arc::make_mut(&mut page_mut(&mut o.doc, at as usize).sheet);
        sheet.cells.get_mut("PageWidth").unwrap().value = Value::from_number(cm(f64::from(30 + at)));
    };

    resize(&mut o, 0);
    assert_eq!(saved(&o, "styles.xml").matches(" x:note=").count(), 2, "the master page and its copy");

    for at in 0..MANY {
        resize(&mut o, at);
    }
    refused_as(save(&o), MASTERS);
}

/// Background pages take a new master page each.
#[test]
fn the_new_master_pages_of_background_pages_are_counted() {
    let (mut o, prefix) = long_prefix(Drawing::a4().page(""), 256 * 1024);
    let add = |o: &mut Open, at: u32| {
        let page = background(&o.doc, 100 + at, &format!("B{at}"), Vec::new());
        o.doc.pages.push(Arc::new(page));
    };

    add(&mut o, 0);
    assert_eq!(saved(&o, "styles.xml").matches(&format!("<{prefix}:master-page ")).count(), 1);

    for at in 1..MANY {
        add(&mut o, at);
    }
    refused_as(save(&o), MASTERS);
}

/// `drawing`, whose `styles.xml` alone binds a prefix of `length` letters to the namespace `uri`, and that prefix.
fn long_prefix_in_styles(drawing: &Drawing, uri: &str, length: usize) -> (Open, String) {
    let prefix = "p".repeat(length);
    let bytes =
        repack(&drawing.bytes(), "styles.xml", |xml| xml.replacen(" office:version=", &format!(" xmlns:{prefix}=\"{uri}\" office:version="), 1));
    (open_bytes(bytes), prefix)
}

#[test]
fn the_new_style_sheets_are_counted() {
    let drawing = Drawing::a4().common("<style:style style:name=\"Base\" style:family=\"graphic\"/>").page("");
    let (mut o, prefix) = long_prefix_in_styles(&drawing, "urn:oasis:names:tc:opendocument:xmlns:style:1.0", 256 * 1024);
    let base = o.doc.styles.iter().find(|style| style.name.as_deref() == Some("Base")).unwrap().id;
    let next = o.doc.styles.iter().map(|style| style.id).max().unwrap() + 1;
    let add = |o: &mut Open, at: u32| {
        let sheet = Sheet { links: Links { line: Some(base), fill: Some(base), text: Some(base) }, ..Sheet::default() };
        let name: Arc<str> = Arc::from(format!("N{at}"));
        let style = Style { id: next + at, name: Some(name.clone()), name_u: Some(name), sheet: Arc::new(sheet), ..Style::default() };
        o.doc.styles.push(Arc::new(style));
    };

    add(&mut o, 0);
    assert_eq!(saved(&o, "styles.xml").matches(&format!("<{prefix}:style ")).count(), 1);

    for at in 1..MANY {
        add(&mut o, at);
    }
    refused(save(&o));
}

/// Each line end of its own takes a definition in `office:styles`.
#[test]
fn the_definitions_of_lines_and_fills_are_counted() {
    let drawing = Drawing::a4().page(&many(|_| String::new(), |_| String::new()));
    let (mut o, prefix) = long_prefix_in_styles(&drawing, "urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0", 256 * 1024);
    let end = |o: &mut Open, at: u32| set_text(shape(o, at), "BeginArrow", &(1 + at).to_string());

    end(&mut o, 0);
    assert_eq!(saved(&o, "styles.xml").matches(&format!(" {prefix}:d=")).count(), 1);

    for at in 1..MANY {
        end(&mut o, at);
    }
    refused(save(&o));
}

/// Each bullet in a face that the part does not declare takes a declaration.
#[test]
fn the_new_font_face_declarations_are_counted() {
    let mut drawing = Drawing::a4().page(&many(|_| String::new(), |_| "<text:p>a</text:p>".to_owned()));
    let prefix = "g".repeat(512 * 1024);
    drawing.ns.push_str(&format!(" xmlns:{prefix}=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\""));
    let mut o = open(&drawing);
    let bullet = |o: &mut Open, at: u32| {
        set_in_row(shape(o, at), "Paragraph", 0, "Bullet", number(1.0));
        set_in_row(shape(o, at), "Paragraph", 0, "BulletFont", Value::from_text(&format!("Face{at}")));
    };

    bullet(&mut o, 0);
    assert_eq!(saved(&o, "content.xml").matches(&format!(" {prefix}:font-family=")).count(), 1);

    for at in 1..MANY {
        bullet(&mut o, at);
    }
    refused(save(&o));
}

/// Saves the drawing into its own file under `limits`, and asks that it is refused as a drawing larger than a save can take.
#[track_caller]
fn refused_as_too_large(o: &Open, limits: Limits) {
    let options = WriteOptions { limits, ..WriteOptions::default() };
    let saved = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options);
    let Err(e) = saved else { panic!("saved {} bytes", saved.unwrap().bytes.len()) };
    assert_eq!((e.is_too_large(), e.say()), (true, Say::Room), "{e}");
}

/// The count holds what a save writes, and the part holds what the file had besides: the two together can be larger than a read takes.
#[test]
fn a_part_too_large_with_what_the_file_had_is_said_to_be_too_large() {
    let drawing = Drawing::a4().page(&format!("<!--{}-->{}", "c".repeat(64 * 1024), rect("S0", "", "")));
    let mut o = open(&drawing);
    set_text(shape(&mut o, 0), "FillForegnd", "#336699");

    let mut limits = Limits::default();
    limits.container.max_part_bytes = drawing.content_xml().len() as u64 + 40;
    refused_as_too_large(&o, limits);
}

/// A drawing of three rectangles with long prefixes for the text and the style namespaces, `words` of them given a text of tabs and `fills` another fill.
fn words_and_fills(words: bool, fills: bool) -> Open {
    let mut drawing = Drawing::a4().page(&many(|_| String::new(), |_| String::new()));
    for (letter, namespace) in [("t", "text"), ("s", "style")] {
        let prefix = letter.repeat(300 * 1024);
        drawing.ns.push_str(&format!(" xmlns:{prefix}=\"urn:oasis:names:tc:opendocument:xmlns:{namespace}:1.0\""));
    }
    let mut o = open(&drawing);
    if words {
        shape(&mut o, 0).text = Some(Arc::new(Text { parts: vec![TextPart::Chars("\t\t\t\t\t\t\t\t".into())], ..Text::default() }));
    }
    if fills {
        set_text(shape(&mut o, 1), "FillForegnd", "#336699");
        set_text(shape(&mut o, 2), "FillForegnd", "#993366");
    }
    o
}

/// The words and the styles that a save writes are counted together against what one part holds.
#[test]
fn words_and_styles_are_counted_together() {
    assert!(save(&words_and_fills(true, false)).is_ok());
    assert!(save(&words_and_fills(false, true)).is_ok());

    refused(save(&words_and_fills(true, true)));
}

/// A drawing of an empty page that binds a long prefix to the drawing namespace, under which the elements of new shapes are written, with the new shapes `range`; and that prefix.
fn new_shapes(range: std::ops::Range<u32>) -> (Open, String) {
    let prefix = "d".repeat(64 * 1024);
    let mut drawing = Drawing::a4().page("");
    drawing.ns.push_str(&format!(" xmlns:{prefix}=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\""));
    let mut o = open(&drawing);
    for at in range {
        push_shape(&mut o.doc, rectangle(1000 + at, &format!("R{at}"), (1.0, 1.0, 4.0, 2.0)));
    }
    (o, prefix)
}

/// No count with a reason of its own sees the elements of shapes: what a save puts into a part is counted as a whole.
#[test]
fn the_elements_of_new_shapes_are_counted() {
    for at in 0..MANY {
        let (o, prefix) = new_shapes(at..at + 1);
        assert!(saved(&o, "content.xml").contains(&format!("<{prefix}:custom-shape ")), "shape {at}");
    }

    let (o, _) = new_shapes(0..MANY);
    refused_as(save(&o), WRITTEN);
    refused_as(save_from(&o, false), WRITTEN);
}

/// The paper of a drawing that is drawn a hundred times larger than it is holds longer lengths than the drawing does: the part that fits in the lengths of the drawing is checked again on paper.
#[test]
fn a_scaled_drawing_too_large_on_paper_is_said_to_be_too_large() {
    let drawing = Drawing::a4().page(&many(|_| String::new(), |_| String::new()));
    let mut o = open(&drawing);
    let plain = save_from(&o, false).unwrap().bytes;
    let sheet = Arc::make_mut(&mut page_mut(&mut o.doc, 0).sheet);
    for (name, value) in [("PageScale", 100.0), ("DrawingScale", 1.0)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(number(value)).with_unit("IN"));
    }
    let paper = save_from(&o, false).unwrap().bytes;
    let (plain, paper) = (part(&plain, "content.xml").len() as u64, part(&paper, "content.xml").len() as u64);
    assert!(paper > plain + 16, "{plain} {paper}");

    let mut limits = Limits::default();
    limits.container.max_part_bytes = u64::midpoint(plain, paper);
    let options = WriteOptions { limits, ..WriteOptions::default() };
    let Err(e) = write_with(&o.doc, None, &options) else { panic!("saved") };
    assert_eq!((e.is_too_large(), e.say()), (true, Say::Room), "{e}");
}

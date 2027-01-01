//! A report written as a PDF: read back with the shared
//! reader for the sheets and their words, the bookmarks, the links, the structure tree and the language.

use std::cell::Cell as Count;

use diacraft_doc::{Document, RowKey};
use diacraft_fonts::FontDb;
use diacraft_pdf::ExportError;
use diacraft_pdf::prose::{Pictures, ProseOptions, ProsePdf, ProseWrite, ShapeLink, ShapeLinks, write};
use diacraft_render::Renderer;
use diacraft_render::print::{PrintColor, Sheet};
use diacraft_report::{Align, Anchor, Block, Cell, Column, Link, Picture, Report, Run, Table, TextKind};
use diacraft_testkit::build::ShapeBuilder;
use diacraft_testkit_base::tool;
use kurbo::Rect;

use crate::catalog::{Catalog, Element, LinkFound};
use crate::readback::read_page;
use crate::support::*;

const RULES: &str = "https://example.org/rules";

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

struct Ask {
    max_bytes: usize,
    compress: bool,
    color: PrintColor,
}

/// The drawing of a report's diagram: the part of its page it shows and the links of its shapes.
struct Diagram {
    doc: Document,
    sheets: Vec<Sheet>,
    links: ShapeLinks,
}

impl Default for Ask {
    fn default() -> Ask {
        Ask { max_bytes: usize::MAX, compress: false, color: PrintColor::Color }
    }
}

fn text(kind: TextKind, words: &str) -> Block {
    Block::Text { kind, runs: vec![Run::plain(words)] }
}

fn heading(level: u8, words: &str, id: u32) -> Block {
    text(TextKind::Heading { level, anchor: Some(Anchor::new("r", &[id])), listed: true }, words)
}

fn cell(words: &str) -> Cell {
    Cell { runs: vec![Run::plain(words)] }
}

fn report(blocks: Vec<Block>) -> Report {
    let mut report = Report::default();
    "Order".clone_into(&mut report.title);
    "Contents".clone_into(&mut report.contents_title);
    report.lang = Some("en-US".to_owned());
    report.facts = vec![("Author".to_owned(), "Ana Lima".to_owned())];
    for block in blocks {
        report.push(block).unwrap();
    }
    report
}

/// A page with its diagram, a sentence with a link, a list, a table of 80 rows that goes over sheets and a fourth heading.
fn whole() -> Report {
    let linked = Run { link: Link::address(RULES), ..Run::plain("see the rules") };
    let sentence = vec![Run::plain("Take the order, "), linked, Run::plain(".")];
    let rows = (1..=80).map(|row| vec![cell(&format!("Step {row}")), cell("a value of the row")]).collect();
    let diagram =
        Picture { slot: 0, alt: "The diagram of the order".to_owned(), caption: vec![Run::plain("Diagram")], width: 11.0, height: 6.0, wide: true };
    report(vec![
        heading(1, "Orders", 1),
        text(TextKind::Paragraph, "How an order is taken."),
        Block::Picture(diagram),
        heading(2, "Sales", 2),
        heading(3, "Enter", 3),
        Block::Text { kind: TextKind::Paragraph, runs: sentence },
        text(TextKind::ListItem { level: 0, number: Some(1) }, "Ask for the name"),
        text(TextKind::ListItem { level: 1, number: None }, "Twice."),
        text(TextKind::ListItem { level: 0, number: Some(2) }, "Ask for the address"),
        Block::Table(Table {
            columns: vec![Column { share: 1, align: Align::Left }, Column { share: 3, align: Align::Left }],
            header: vec![cell("Stage"), cell("Meaning")],
            rows,
            row_heads: true,
        }),
        heading(3, "Pay", 4),
        text(TextKind::Paragraph, "Money changes hands."),
    ])
}

/// Two boxes and a note on a page of 4 by 4 inches.
fn drawing() -> Document {
    let note: ShapeBuilder = rect(3, 0.5, 2.5, 3.0, 0.6).cell("FillPattern", "0").cell("LinePattern", "0").text("Draft only").row_cell(
        "Character",
        None,
        RowKey::Ix(0),
        "Size",
        "0.3",
    );
    one_page(vec![rect(1, 0.5, 0.5, 1.0, 1.0), rect(2, 2.0, 0.5, 1.0, 1.0), note])
}

fn drawings() -> Vec<Sheet> {
    vec![Sheet::picture(1, Rect::new(0.4, 0.4, 3.6, 3.4), None)]
}

fn write_of(report: &Report, diagram: &Diagram, renderer: &mut Renderer, ask: &Ask, go_on: &dyn Fn() -> bool) -> Result<ProsePdf, ExportError> {
    let mut pictures = Pictures { renderer, doc: &diagram.doc, sheets: &diagram.sheets, color: ask.color, links: &diagram.links };
    let how = ProseWrite { options: ProseOptions::default(), max_bytes: ask.max_bytes, compress: ask.compress, go_on };
    write(report, &FontDb::bundled(), &mut pictures, &how)
}

fn write_with(report: &Report, renderer: &mut Renderer, ask: &Ask, go_on: &dyn Fn() -> bool) -> Result<ProsePdf, ExportError> {
    write_of(report, &Diagram { doc: drawing(), sheets: drawings(), links: ShapeLinks::new() }, renderer, ask, go_on)
}

fn made(report: &Report) -> ProsePdf {
    write_with(report, &mut Renderer::new(), &Ask::default(), &|| true).expect("writes")
}

/// The words a reader takes from each page.
fn words(pdf: &ProsePdf) -> Vec<String> {
    (0..pdf.sheets).map(|page| read_page(&pdf.bytes, page).taken).collect()
}

fn sizes(pdf: &ProsePdf) -> Vec<(i64, i64)> {
    (0..pdf.sheets).map(|page| read_page(&pdf.bytes, page).size).map(|(w, h)| (w.round() as i64, h.round() as i64)).collect()
}

#[test]
fn the_sheets_are_portrait_then_landscape_for_the_diagram_then_portrait_again() {
    let pdf = made(&whole());
    let sizes = sizes(&pdf);
    assert!(sizes.len() >= 4, "{sizes:?}");
    assert_eq!(&sizes[..4], [(595, 842), (595, 842), (842, 595), (595, 842)], "the contents, the first heading, the diagram, the rest");
    assert!(sizes[4..].iter().all(|size| *size == (595, 842)), "{sizes:?}");
}

#[test]
fn a_paragraph_comes_back_in_the_order_it_is_read() {
    let pdf = made(&whole());
    let all = words(&pdf).concat();
    let at = |words: &str| all.find(words).unwrap_or_else(|| panic!("`{words}` in {all}"));
    assert!(at("How an order is taken.") < at("Take the order, see the rules."), "{all}");
    assert!(at("Take the order") < at("Ask for the name") && at("Ask for the name") < at("Money changes hands."), "{all}");
}

#[test]
fn the_bookmarks_are_the_headings_with_their_numbers_as_a_tree_open_to_the_second_level() {
    let pdf = made(&whole());
    let found = Catalog::open(&pdf.bytes).bookmarks();
    let titles: Vec<(&str, usize, bool)> = found.iter().map(|mark| (mark.words.as_str(), mark.depth, mark.open)).collect();
    assert_eq!(
        titles,
        [("1 Orders", 0, true), ("1.1 Sales", 1, false), ("1.1.1 Enter", 2, false), ("1.1.2 Pay", 2, false)],
        "only a heading with headings under it says whether it is open"
    );
    let words = words(&pdf);
    for mark in &found {
        assert!(words[mark.page].contains(&mark.words), "page {} shows {}: {}", mark.page, mark.words, words[mark.page]);
    }
}

#[test]
fn each_entry_of_the_contents_goes_to_the_sheet_that_shows_its_heading() {
    let pdf = made(&whole());
    let links = Catalog::open(&pdf.bytes).links(0);
    let said: Vec<&str> = links.iter().map(|link| link.words.as_str()).collect();
    assert_eq!(said, ["1 Orders", "1.1 Sales", "1.1.1 Enter", "1.1.2 Pay"]);
    let words = words(&pdf);
    for link in &links {
        let (page, _) = link.page.expect("a jump");
        assert!(words[page].contains(&link.words), "{}: page {page}: {}", link.words, words[page]);
        assert!(link.rect[2] - link.rect[0] > 400.0, "over the whole line: {:?}", link.rect);
    }
}

#[test]
fn an_address_is_a_link_action_over_its_words() {
    let pdf = made(&whole());
    let catalog = Catalog::open(&pdf.bytes);
    let found: Vec<_> = (0..pdf.sheets).flat_map(|page| catalog.links(page)).filter(|link| link.address.is_some()).collect();
    let [link] = found.as_slice() else { panic!("one address: {found:?}") };
    assert_eq!(link.address.as_deref(), Some(RULES));
    assert_eq!(link.words, RULES);
    let width = link.rect[2] - link.rect[0];
    assert!(width > 40.0 && width < 200.0, "over the words of the link: {:?}", link.rect);
}

#[test]
fn the_table_shows_its_header_on_each_sheet_and_tags_it_as_a_head_once() {
    let pdf = made(&whole());
    let pages = words(&pdf).iter().filter(|page| page.contains("Stage") && page.contains("Meaning")).count();
    assert!(pages >= 2, "the header is shown again on each sheet of the table: {pages}");
    let root = Catalog::open(&pdf.bytes).structure();
    let tables = root.named("Table");
    let [table] = tables.as_slice() else { panic!("one table: {}", tables.len()) };
    assert_eq!(table.named("TR").len(), 81, "the header and 80 rows, each row once");
    let column_heads = table.named("TH").iter().filter(|head| head.scope.as_deref() == Some("Column")).count();
    assert_eq!(column_heads, 2, "the header's two cells");
    let row_heads = table.named("TH").iter().filter(|head| head.scope.as_deref() == Some("Row")).count();
    assert_eq!(row_heads, 80, "the first column names its rows");
    assert_eq!(table.named("TD").len(), 80);
}

/// The roles of the children of the document, in order.
fn roles(root: &Element) -> Vec<&str> {
    root.children.iter().flat_map(|document| &document.children).map(|element| element.role.as_str()).collect()
}

#[test]
fn the_structure_tree_reads_the_report_in_order_with_its_lists_and_figure() {
    let pdf = made(&whole());
    let catalog = Catalog::open(&pdf.bytes);
    assert_eq!(catalog.language().as_deref(), Some("en-US"));
    let root = catalog.structure();
    assert_eq!(
        roles(&root),
        ["Title", "P", "H1", "TOC", "H1", "P", "Figure", "Caption", "H2", "H3", "P", "L", "Table", "H3", "P"],
        "the title, the author, the contents, then the report"
    );
    assert_eq!(root.named("TOCI").len(), 4);
    assert!(root.named("TOCI").iter().all(|entry| entry.named("Link").len() == 1), "each entry is a link");
    assert_eq!(root.named("Figure")[0].alt.as_deref(), Some("The diagram of the order"));
    assert_eq!(root.named("Figure")[0].leaves, 1, "the picture alone: the caption is an element of its own");
    assert_eq!(root.named("Caption")[0].leaves, 1);
    let lists = root.named("L");
    assert_eq!(lists.len(), 2, "a list and the list in its first item");
    assert_eq!((root.named("LI").len(), root.named("Lbl").len(), root.named("LBody").len()), (3, 3, 3));
    assert_eq!(lists[0].named("L").len(), 2, "the inner list stands in the body of the first item");
    assert!(root.all().iter().any(|element| element.role == "P" && element.named("Link").len() == 1), "the link of a sentence is in its paragraph");
}

#[test]
fn the_same_report_gives_the_same_bytes() {
    let report = whole();
    let first = made(&report);
    let second = made(&report);
    assert_eq!(first.bytes, second.bytes);
    assert_eq!(first.sheets, second.sheets);
}

#[test]
fn a_file_says_its_title_its_author_and_this_program_and_no_date() {
    let pdf = made(&whole());
    let text = String::from_utf8_lossy(&pdf.bytes).into_owned();
    assert!(text.contains("Order") && text.contains("Ana Lima") && text.contains("DiaCraft"), "the XMP or the information says who");
    assert!(!text.contains("CreationDate") && !text.contains("ModDate") && !text.contains("CreateDate"), "no date");
}

#[test]
fn a_picture_the_report_asks_for_and_was_not_given_is_refused_in_words() {
    let diagram = Picture { slot: 3, alt: String::new(), caption: Vec::new(), width: 1.0, height: 1.0, wide: false };
    let refused = write_with(&report(vec![Block::Picture(diagram)]), &mut Renderer::new(), &Ask::default(), &|| true).unwrap_err();
    assert_eq!(refused.to_string(), "cannot write the file: the report asks for picture 3, and there is no drawing for it among the 1 given");
}

#[test]
fn a_report_that_passes_its_bytes_fails_in_words_and_the_renderers_colour_stays() {
    let mut renderer = Renderer::new();
    renderer.set_print_color(PrintColor::Grayscale);
    let ask = Ask { max_bytes: 2_000, ..Ask::default() };
    let refused = write_with(&whole(), &mut renderer, &ask, &|| true).unwrap_err();
    assert!(matches!(refused, ExportError::TooLarge(_)), "{refused:?}");
    assert!(refused.to_string().contains("the report passed the 2 kilobytes it may hold, at sheet 1 of"), "{refused}");
    assert_eq!(renderer.print_color(), PrintColor::Grayscale);
}

#[test]
fn a_report_that_is_stopped_is_said_so_and_the_renderers_colour_stays() {
    let mut renderer = Renderer::new();
    renderer.set_print_color(PrintColor::Grayscale);
    let refused = write_with(&whole(), &mut renderer, &Ask::default(), &|| false).unwrap_err();
    assert_eq!(refused.to_string(), "cannot write the file: the report was stopped");
    assert_eq!(renderer.print_color(), PrintColor::Grayscale);
    // And stopped at the last time it is asked, when every sheet but the last is written.
    let asked = Count::new(0usize);
    let counted = || {
        asked.set(asked.get() + 1);
        true
    };
    write_with(&whole(), &mut renderer, &Ask::default(), &counted).expect("writes");
    let (most, asked_again) = (asked.get(), Count::new(0usize));
    let all_but_the_last = || {
        asked_again.set(asked_again.get() + 1);
        asked_again.get() < most
    };
    let refused = write_with(&whole(), &mut renderer, &Ask::default(), &all_but_the_last).unwrap_err();
    assert_eq!(refused.to_string(), "cannot write the file: the report was stopped");
    assert_eq!(renderer.print_color(), PrintColor::Grayscale);
}

#[test]
fn a_hostile_report_is_written_all_the_same() {
    let controls: String = (0u8..32).map(char::from).collect();
    let longest = format!("https://example.org/{}", "a".repeat(8_192 - "https://example.org/".len()));
    let linked = Run { link: Link::address(&longest), ..Run::plain("far") };
    assert!(linked.link.is_some(), "an address of 8,192 bytes is one a link takes");
    let tiny = Picture { slot: 0, alt: controls.clone(), caption: vec![Run::plain(controls.as_str())], width: 0.001, height: 0.001, wide: false };
    let mut hostile = report(vec![
        heading(1, &controls, 1),
        Block::Text { kind: TextKind::Paragraph, runs: vec![linked] },
        Block::Picture(tiny),
        heading(2, &"W".repeat(20_000), 2),
    ]);
    hostile.title = controls.clone();
    hostile.facts = vec![(controls.clone(), controls.clone())];
    let pdf = made(&hostile);
    let catalog = Catalog::open(&pdf.bytes);
    let links: Vec<_> = (0..pdf.sheets).flat_map(|page| catalog.links(page)).collect();
    assert!(links.iter().any(|link| link.address.as_deref() == Some(longest.as_str())), "the long address is written whole");
    assert_eq!(catalog.bookmarks().len(), 2);
}

#[test]
fn another_reader_finds_the_words_and_the_structure() {
    if !(tool::is_here("pdftotext") && tool::is_here("pdfinfo")) {
        return;
    }
    let folder = std::env::temp_dir().join(format!("diacraft-prose-pdf-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    let file = folder.join("report.pdf");
    let pdf = write_with(&whole(), &mut Renderer::new(), &Ask { compress: true, ..Ask::default() }, &|| true).expect("writes");
    std::fs::write(&file, &pdf.bytes).expect("written");
    let text = std::process::Command::new("pdftotext").arg(&file).arg("-").output().expect("pdftotext runs");
    let structure = std::process::Command::new("pdfinfo").args(["-struct"]).arg(&file).output().expect("pdfinfo runs");
    let words = String::from_utf8_lossy(&text.stdout).into_owned();
    let tree = String::from_utf8_lossy(&structure.stdout).into_owned();
    println!("pdftotext ({}):\n{words}\npdfinfo -struct ({}):\n{tree}", text.status, structure.status);
    // A scratch folder that cannot be removed is left for the system's own clean-up.
    let _ = std::fs::remove_dir_all(&folder);
    assert!(text.status.success() && structure.status.success());
    assert!(words.contains("How an order is taken.") && words.contains("1.1.1 Enter"), "{words}");
    assert!(tree.contains("H1") && tree.contains("Table"), "{tree}");
}

/// A rectangle of one colour with no outline.
fn block(id: u32, x: f64, y: f64, w: f64, h: f64, colour: &str) -> ShapeBuilder {
    rect(id, x, y, w, h).cell("FillForegnd", colour).cell("LinePattern", "0")
}

/// Two tasks and a gateway: red, green and blue.
fn steps() -> Vec<ShapeBuilder> {
    vec![block(1, 0.5, 0.5, 1.0, 0.75, "#FF0000"), block(2, 2.5, 0.5, 1.0, 0.75, "#00FF00"), block(3, 1.5, 2.0, 0.75, 0.75, "#0000FF")]
}

/// The link from a shape to the heading of the section `id`, saying `name`.
fn to_element(id: u32, name: &str) -> ShapeLink {
    ShapeLink { href: format!("#element-1-{id}"), title: name.to_owned(), words_alone: false }
}

fn link_to(href: &str, title: &str) -> ShapeLink {
    ShapeLink { href: href.to_owned(), title: title.to_owned(), words_alone: false }
}

fn links_of(found: &[(u32, ShapeLink)]) -> ShapeLinks {
    let mut links = ShapeLinks::new();
    for (shape, link) in found {
        links.set_link(1, *shape, link.clone());
    }
    links
}

fn step_links() -> ShapeLinks {
    links_of(&[(1, to_element(1, "Take")), (2, to_element(2, "Check")), (3, to_element(3, "Ship"))])
}

/// The part of a page of 4 by 4 inches that `drawings` shows.
fn small_diagram(shapes: Vec<ShapeBuilder>, links: ShapeLinks) -> Diagram {
    Diagram { doc: one_page(shapes), sheets: drawings(), links }
}

/// The diagram, and then the sections of the three steps, each on a sheet of its own.
fn sections(width: f64, height: f64, wide: bool) -> Report {
    let diagram = Picture { slot: 0, alt: "The diagram".to_owned(), caption: Vec::new(), width, height, wide };
    let mut blocks = vec![Block::Picture(diagram)];
    for (id, name) in [(1, "Take"), (2, "Check"), (3, "Ship")] {
        let anchor = Some(Anchor::new("element", &[1, id]));
        blocks.push(text(TextKind::Heading { level: 1, anchor, listed: true }, name));
        blocks.extend((0..60).map(|_| text(TextKind::Paragraph, "One line.")));
    }
    report(blocks)
}

fn made_of(report: &Report, diagram: &Diagram) -> ProsePdf {
    write_of(report, diagram, &mut Renderer::new(), &Ask::default(), &|| true).expect("writes")
}

/// The first sheet that shows a path of `colour`.
fn sheet_with(pdf: &ProsePdf, colour: [u8; 3]) -> usize {
    (0..pdf.sheets).find(|page| !read_page(&pdf.bytes, *page).with_colour(colour).is_empty()).expect("the diagram")
}

/// The box of what the path of `colour` on `page` paints, in points from the top left.
fn painted(pdf: &ProsePdf, page: usize, colour: [u8; 3]) -> Rect {
    read_page(&pdf.bytes, page).with_colour(colour).first().expect("a path").bbox
}

/// The link annotations of `page` with their boxes in points from the top left.
fn annotations(pdf: &ProsePdf, page: usize) -> Vec<(Rect, LinkFound)> {
    let height = read_page(&pdf.bytes, page).size.1;
    let found = Catalog::open(&pdf.bytes).links(page);
    found
        .into_iter()
        .map(|link| {
            let [left, low, right, high] = link.rect.map(f64::from);
            (Rect::new(left, height - high, right, height - low), link)
        })
        .collect()
}

/// Whether every edge of `a` is within a point of the edge of `b`.
fn near(a: Rect, b: Rect) -> bool {
    [a.x0 - b.x0, a.y0 - b.y0, a.x1 - b.x1, a.y1 - b.y1].iter().all(|off| off.abs() <= 1.0)
}

fn said(found: &[(Rect, LinkFound)]) -> Vec<&str> {
    found.iter().map(|(_, link)| link.words.as_str()).collect()
}

#[test]
fn a_shape_of_a_diagram_is_a_link_over_its_shape_to_the_sheet_of_its_section() {
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(steps(), step_links()));
    let sheet = sheet_with(&pdf, RED);
    let found = annotations(&pdf, sheet);
    assert_eq!(found.len(), 3, "{found:?}");
    let marks = Catalog::open(&pdf.bytes).bookmarks();
    let mut reached = Vec::new();
    for (colour, name) in [(RED, "Take"), (GREEN, "Check"), (BLUE, "Ship")] {
        let (rect, link) = found.iter().find(|(_, link)| link.words == name).expect(name);
        assert!(near(*rect, painted(&pdf, sheet, colour)), "{name}: {rect:?}");
        let (page, _) = link.page.expect("a jump");
        let mark = marks.iter().find(|mark| mark.words.ends_with(name)).expect("a heading");
        assert_eq!(page, mark.page, "{name} goes to the sheet that shows its heading");
        reached.push(page);
    }
    assert!(reached[0] < reached[1] && reached[1] < reached[2], "{reached:?}");
    assert_eq!(pdf.links_dropped, 0);
}

#[test]
fn a_diagram_on_a_turned_sheet_and_made_smaller_keeps_each_link_over_its_shape() {
    let shapes = vec![block(1, 1.0, 1.0, 4.0, 3.0, "#FF0000"), block(2, 10.0, 1.0, 4.0, 3.0, "#00FF00"), block(3, 6.0, 6.0, 3.0, 3.0, "#0000FF")];
    let doc = base().page(1, shapes.into_iter().fold(page(16.0, 10.0), |page, shape| page.shape(shape))).build();
    let sheets = vec![Sheet::picture(1, Rect::new(0.0, 0.0, 16.0, 10.0), None)];
    let pdf = made_of(&sections(16.0, 10.0, true), &Diagram { doc, sheets, links: step_links() });
    let sheet = sheet_with(&pdf, RED);
    let size = read_page(&pdf.bytes, sheet).size;
    assert!(size.0 > size.1, "a sheet on its side: {size:?}");
    assert!(painted(&pdf, sheet, RED).width() < 4.0 * 72.0, "the diagram is made smaller");
    let found = annotations(&pdf, sheet);
    for (colour, name) in [(RED, "Take"), (GREEN, "Check"), (BLUE, "Ship")] {
        let (rect, _) = found.iter().find(|(_, link)| link.words == name).expect(name);
        assert!(near(*rect, painted(&pdf, sheet, colour)), "{name}: {rect:?}");
    }
}

#[test]
fn the_link_of_a_shape_that_the_picture_cuts_is_cut_with_it() {
    let shapes = vec![block(1, 0.5, 0.5, 1.0, 0.75, "#FF0000"), block(2, 3.0, 0.5, 1.0, 0.75, "#00FF00")];
    let links = links_of(&[(1, to_element(1, "Take")), (2, to_element(2, "Check"))]);
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(shapes, links));
    let sheet = sheet_with(&pdf, RED);
    // The picture shows the page from x = 0.4 to 3.6 inches. The red shape, from 0.5 to 1.5, says where an inch of the page stands on the sheet.
    let whole = painted(&pdf, sheet, RED);
    let per_inch = whole.width();
    let origin = whole.x0 - 0.5 * per_inch;
    let found = annotations(&pdf, sheet);
    let (rect, _) = found.iter().find(|(_, link)| link.words == "Check").expect("its link");
    assert!((rect.x0 - (origin + 3.0 * per_inch)).abs() <= 1.0, "{rect:?}");
    assert!((rect.x1 - (origin + 3.6 * per_inch)).abs() <= 1.0, "it ends where the picture does: {rect:?}");
}

#[test]
fn a_link_to_a_section_the_report_does_not_hold_or_to_an_address_a_click_does_not_follow_is_left_out_and_counted() {
    let links = links_of(&[(1, to_element(1, "Take")), (2, to_element(9, "Left out")), (3, link_to("javascript:alert(1)", "No"))]);
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(steps(), links));
    assert_eq!(said(&annotations(&pdf, sheet_with(&pdf, RED))), ["Take"]);
    assert_eq!(pdf.links_dropped, 2);
}

#[test]
fn a_shape_that_links_to_an_address_is_a_link_action_over_it() {
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(steps(), links_of(&[(2, link_to(RULES, "Rules"))])));
    let sheet = sheet_with(&pdf, RED);
    let found = annotations(&pdf, sheet);
    let [(rect, link)] = found.as_slice() else { panic!("one link: {found:?}") };
    assert_eq!((link.address.as_deref(), link.words.as_str()), (Some(RULES), "Rules"));
    assert!(near(*rect, painted(&pdf, sheet, GREEN)), "{rect:?}");
}

#[test]
fn the_link_of_a_member_lies_over_the_link_of_its_group() {
    let group =
        shape_at(10, 0.5, 0.5, 3.0, 2.0).group().child(block(11, 0.25, 0.25, 1.0, 0.5, "#FF0000")).child(block(12, 1.75, 1.0, 1.0, 0.5, "#00FF00"));
    let links = links_of(&[(10, to_element(1, "Take")), (11, to_element(2, "Check"))]);
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(vec![group], links));
    let sheet = sheet_with(&pdf, RED);
    let found = annotations(&pdf, sheet);
    assert_eq!(said(&found), ["Take", "Check"], "the group's first, so that the member's lies over it");
    let (red, green) = (painted(&pdf, sheet, RED), painted(&pdf, sheet, GREEN));
    assert!(near(found[0].0, red.union(green)), "{:?}", found[0].0);
    assert!(near(found[1].0, red), "{:?}", found[1].0);
}

#[test]
fn a_pool_is_a_link_over_its_name_alone() {
    let frame = rect(1, 0.5, 0.5, 3.0, 2.0).text("Orders");
    let inside = block(2, 0.75, 0.75, 0.5, 0.5, "#FF0000");
    let links = links_of(&[(1, ShapeLink { words_alone: true, ..to_element(1, "Take") })]);
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(vec![frame, inside], links));
    let sheet = sheet_with(&pdf, RED);
    let found = annotations(&pdf, sheet);
    let [(rect, _)] = found.as_slice() else { panic!("one link: {found:?}") };
    // The red square, 0.5 inch, stands 0.25 inch inside the frame's lower left corner.
    let red = painted(&pdf, sheet, RED);
    let per_inch = red.width() / 0.5;
    let low = red.y1 + 0.25 * per_inch;
    let frame = Rect::new(red.x0 - 0.25 * per_inch, low - 2.0 * per_inch, red.x0 + 2.75 * per_inch, low);
    assert!(rect.width() < 0.6 * frame.width() && rect.height() < 0.5 * frame.height(), "{rect:?} in {frame:?}");
    assert!(!rect.contains(red.center()), "a click beside the name is no click on the pool: {rect:?}");
    let glyphs = read_page(&pdf.bytes, sheet).glyphs;
    let name: Vec<_> = glyphs.iter().filter(|glyph| frame.contains(glyph.origin)).collect();
    assert_eq!(name.len(), 6, "the six letters of the name");
    assert!(name.iter().all(|glyph| rect.inflate(1.0, 1.0).contains(glyph.origin)), "over the name: {rect:?}");
}

#[test]
fn the_figure_holds_a_link_for_each_of_its_shapes() {
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(steps(), step_links()));
    let root = Catalog::open(&pdf.bytes).structure();
    let figures = root.named("Figure");
    let [figure] = figures.as_slice() else { panic!("one figure: {}", figures.len()) };
    assert_eq!(figure.named("Link").len(), 3);
    assert_eq!(figure.leaves, 1, "and its picture");
}

#[test]
fn a_report_without_a_picture_is_the_same_file_whatever_the_table_names() {
    let plain = report(vec![heading(1, "Orders", 1), text(TextKind::Paragraph, "How.")]);
    let named = made_of(&plain, &small_diagram(steps(), step_links()));
    let empty = made_of(&plain, &small_diagram(steps(), ShapeLinks::new()));
    assert_eq!(named.bytes, empty.bytes);
    assert_eq!((named.links_dropped, empty.links_dropped), (0, 0));
    // A picture none of whose shapes is named is the same too.
    let report = sections(3.2, 3.0, false);
    let unnamed = made_of(&report, &small_diagram(steps(), links_of(&[(99, to_element(1, "Take"))])));
    assert_eq!(unnamed.bytes, made_of(&report, &small_diagram(steps(), ShapeLinks::new())).bytes);
}

#[test]
fn hostile_links_and_a_picture_of_a_thousandth_of_an_inch_are_written_all_the_same() {
    let controls: String = (0u8..32).map(char::from).collect();
    let longest = format!("https://example.org/{}", "a".repeat(8_192 - "https://example.org/".len()));
    let links =
        links_of(&[(1, link_to(&longest, &controls)), (2, link_to("#element-1-2", &controls)), (3, link_to(&format!("#{controls}"), &controls))]);
    let pdf = made_of(&sections(3.2, 3.0, false), &small_diagram(steps(), links.clone()));
    let found = annotations(&pdf, sheet_with(&pdf, RED));
    assert!(found.iter().any(|(_, link)| link.address.as_deref() == Some(longest.as_str())), "the long address is written whole");
    assert!(found.iter().all(|(_, link)| !link.words.contains(|c: char| c.is_control())), "{:?}", said(&found));
    assert!(said(&found).contains(&"2 Check"), "a link with no name says its heading: {:?}", said(&found));
    assert_eq!(pdf.links_dropped, 1, "an address of control characters names no place");

    let tiny = made_of(&sections(0.001, 0.001, false), &small_diagram(steps(), links));
    assert!(tiny.sheets > 0);
}

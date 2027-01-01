//! The report the tests write and the pictures it asks for.

use diacraft_docx::{Options, Paper, PngPictures, write};
use diacraft_report::{Align, Anchor, Block, Cell, Column, Link, Picture, Report, Run, Style, Table, TextKind};

/// A picture of 64 by 32 pixels: a light box with a dark edge and a slanted line.
pub const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x20,
    0x08, 0x02, 0x00, 0x00, 0x00, 0x2d, 0xff, 0xe9, 0xd3, 0x00, 0x00, 0x00, 0x9c, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0xdd, 0xd8, 0xbb, 0x0d, 0x80,
    0x40, 0x0c, 0x03, 0x50, 0xf6, 0x60, 0xff, 0xb1, 0x68, 0x19, 0x80, 0x09, 0xa0, 0x42, 0x08, 0x9d, 0xee, 0x93, 0x4b, 0x62, 0xfb, 0x2c, 0x17, 0x91,
    0xbb, 0xd7, 0x66, 0xdb, 0xc5, 0xb3, 0x2d, 0x02, 0x38, 0xce, 0xeb, 0x9d, 0x9e, 0x5b, 0xa2, 0x7f, 0xc0, 0x77, 0x95, 0x60, 0x94, 0x01, 0x42, 0x8c,
    0x1a, 0x40, 0x82, 0xd1, 0x06, 0x90, 0x33, 0x7a, 0x01, 0xb4, 0x8c, 0x31, 0x00, 0x21, 0xc3, 0x02, 0xa0, 0x62, 0xd8, 0x01, 0x24, 0x8c, 0x59, 0x00,
    0x9c, 0xe1, 0x03, 0x00, 0x32, 0x3c, 0x01, 0x10, 0x86, 0x3f, 0x20, 0x99, 0x11, 0x05, 0x48, 0x63, 0xc4, 0x02, 0x12, 0x18, 0x19, 0x80, 0x50, 0x46,
    0x1e, 0x20, 0x88, 0x91, 0x0d, 0x70, 0x67, 0x60, 0x00, 0x8e, 0x0c, 0x24, 0xc0, 0x85, 0x81, 0x07, 0x4c, 0x32, 0x58, 0x00, 0x66, 0x06, 0x17, 0xc0,
    0xc0, 0x60, 0x04, 0x0c, 0x31, 0x78, 0x01, 0x9d, 0x0c, 0x76, 0x40, 0x93, 0xa1, 0x01, 0xa8, 0x30, 0x94, 0x00, 0x45, 0xc6, 0x5a, 0xcf, 0x5d, 0xdd,
    0xdc, 0xf2, 0x42, 0x70, 0x70, 0x72, 0x02, 0x2f, 0x75, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// The pictures of a report: the same for every slot, or a refusal. It remembers the slots asked for.
#[derive(Default)]
pub struct Pictures {
    pub asked: Vec<u32>,
    pub refusal: Option<String>,
}

impl PngPictures for Pictures {
    fn png(&mut self, slot: u32) -> Result<Vec<u8>, String> {
        self.asked.push(slot);
        self.refusal.clone().map_or_else(|| Ok(PNG.to_vec()), Err)
    }
}

/// The options of a writing on A4 with no limit of its own.
pub fn options(go_on: &dyn Fn() -> bool) -> Options<'_> {
    Options { paper: Paper::A4, max_bytes: usize::MAX, go_on }
}

/// The document of `report`.
pub fn written(report: &Report) -> Vec<u8> {
    write(report, &mut Pictures::default(), &options(&|| true)).unwrap()
}

pub fn text(report: &mut Report, kind: TextKind, runs: Vec<Run>) {
    report.push(Block::Text { kind, runs }).unwrap();
}

pub fn words(report: &mut Report, kind: TextKind, words: &str) {
    text(report, kind, vec![Run::plain(words)]);
}

/// A listed heading of `level` with the anchor `r-{id}`.
pub fn heading(report: &mut Report, level: u8, title: &str, id: u32) {
    words(report, TextKind::Heading { level, anchor: Some(Anchor::new("r", &[id])), listed: true }, title);
}

fn styled(words: &str, style: Style) -> Run {
    Run { style, ..Run::plain(words) }
}

fn linked(words: &str, link: Option<Link>) -> Run {
    Run { link, ..Run::plain(words) }
}

fn cell(words: &str) -> Cell {
    Cell { runs: vec![Run::plain(words)] }
}

fn picture(slot: u32, alt: &str, caption: &str, wide: bool) -> Block {
    let caption = if caption.is_empty() { Vec::new() } else { vec![Run::plain(caption)] };
    let (width, height) = if wide { (10.0, 5.0) } else { (4.0, 2.0) };
    Block::Picture(Picture { slot, alt: alt.to_owned(), caption, width, height, wide })
}

fn front(report: &mut Report) {
    "Order process".clone_into(&mut report.title);
    "How an order is handled".clone_into(&mut report.subtitle);
    "Contents".clone_into(&mut report.contents_title);
    report.lang = Some("en-GB".to_owned());
    report.facts = vec![("Author".to_owned(), "A. Person".to_owned())];
}

/// The first chapter: every kind of run, a quotation, code and a list with a further paragraph and a level under it.
fn chapter_of_text(report: &mut Report) {
    heading(report, 1, "Order handling", 1);
    let sentence = vec![
        Run::plain("An order is "),
        styled("checked", Style { bold: true, ..Style::default() }),
        styled(" priced", Style { italic: true, ..Style::default() }),
        styled(" faxed", Style { strike: true, ..Style::default() }),
        styled(" pack()", Style { code: true, ..Style::default() }),
        linked(" the list", Link::address("https://example.org/list")),
        linked(" the steps", Some(Link::anchor(Anchor::new("r", &[2])))),
    ];
    text(report, TextKind::Paragraph, sentence);
    words(report, TextKind::Quote, "Check twice, send once.");
    words(report, TextKind::Code, "let total = price * count;\nship(total);");
    words(report, TextKind::ListItem { level: 0, number: Some(1) }, "Receive the order");
    words(report, TextKind::ListMore { level: 0 }, "Stamp the time it came.");
    words(report, TextKind::ListItem { level: 1, number: None }, "By mail or by phone");
    words(report, TextKind::ListItem { level: 0, number: Some(2) }, "Price the order");
}

/// The second chapter: a table, a heading without a number and a picture on a page turned on its side.
fn chapter_of_figures(report: &mut Report) {
    heading(report, 2, "Steps", 2);
    let columns = vec![Column { share: 1, align: Align::Left }, Column { share: 3, align: Align::Right }];
    let rows = vec![vec![cell("Price"), cell("User task")], vec![cell("Ship"), cell("Service task")]];
    let header = vec![cell("Step"), cell("Kind")];
    report.push(Block::Table(Table { columns, header, rows, row_heads: true })).unwrap();
    words(report, TextKind::Heading { level: 3, anchor: None, listed: false }, "A note");
    words(report, TextKind::Paragraph, "The steps run in order.");
    heading(report, 2, "The picture", 3);
    report.push(picture(0, "The process", "Figure of the process", true)).unwrap();
}

/// A report with a block of every kind.
pub fn sample() -> Report {
    let mut report = Report::default();
    front(&mut report);
    chapter_of_text(&mut report);
    chapter_of_figures(&mut report);
    heading(&mut report, 1, "After the order", 4);
    words(&mut report, TextKind::ListItem { level: 0, number: Some(5) }, "The fifth thing");
    report.push(Block::Rule).unwrap();
    report.push(picture(1, "A small part", "", false)).unwrap();
    words(&mut report, TextKind::Paragraph, "The end.");
    report
}

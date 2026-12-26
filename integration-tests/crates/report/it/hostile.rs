//! What the report refuses and what it writes safely, whatever it is given.

use std::cell::RefCell;

use diacraft_report::html::{self, Options, Pictures};
use diacraft_report::limits::{MAX_BLOCKS, MAX_CELLS, MAX_PICTURES, MAX_TEXT_BYTES};
use diacraft_report::{Align, Anchor, Block, Cell, Column, Error, Link, Picture, Report, Run, Style, Table, TextKind};
use proptest::prelude::{ProptestConfig, Strategy, any, prop_oneof, proptest};

/// The markup of every picture: one small inline drawing.
struct Drawing;

/// Records what it is asked for, and answers with markup of `length` bytes.
struct Asked<'a> {
    asked: &'a RefCell<Vec<(u32, usize)>>,
    length: usize,
}

impl Pictures for Drawing {
    fn markup(&mut self, _slot: u32, _room: usize) -> Result<String, String> {
        Ok("<svg></svg>".to_owned())
    }
}

impl Pictures for Asked<'_> {
    fn markup(&mut self, slot: u32, room: usize) -> Result<String, String> {
        self.asked.borrow_mut().push((slot, room));
        if slot == 9 {
            return Err("no picture for this page".to_owned());
        }
        Ok(format!("<svg>{}</svg>", "x".repeat(self.length)))
    }
}

fn paragraph(runs: Vec<Run>) -> Block {
    Block::Text { kind: TextKind::Paragraph, runs }
}

fn linked(text: &str, link: Option<Link>) -> Run {
    Run { text: text.to_owned(), style: Style::default(), link }
}

/// A report with exactly `room` bytes of text left.
fn with_room(room: usize) -> Report {
    let mut report = Report::default();
    report.push(paragraph(vec![Run::plain("a".repeat(MAX_TEXT_BYTES - room))])).unwrap();
    report
}

fn picture(alt: &str, caption: Vec<Run>) -> Block {
    Block::Picture(Picture { slot: 0, alt: alt.to_owned(), caption, width: 1.0, height: 1.0, wide: false })
}

fn table(columns: usize, header: bool, rows: usize) -> Block {
    let header = if header { vec![Cell::default(); columns] } else { Vec::new() };
    Block::Table(Table { columns: vec![Column::default(); columns], header, rows: vec![Vec::new(); rows], row_heads: false })
}

#[test]
fn the_200_000th_block_fits_and_the_next_does_not() {
    let mut report = Report::default();
    for _ in 0..MAX_BLOCKS {
        report.push(Block::Rule).unwrap();
    }
    assert_eq!(report.push(Block::Rule), Err(Error::TooManyBlocks));
    assert_eq!(report.blocks().len(), MAX_BLOCKS);
}

#[test]
fn every_text_of_a_block_counts_against_64_mib() {
    let address = "https://a.b/cccccccccccccccccc";
    let link = Link::address(address).unwrap();
    // Each block holds 40 bytes of text.
    let forty = "b".repeat(40);
    let blocks = [
        paragraph(vec![Run::plain(&forty[..])]),
        paragraph(vec![linked(&forty[..40 - address.len()], Some(link))]),
        paragraph(vec![linked("", Some(Link::anchor(Anchor::new(&forty, &[]))))]),
        picture(&forty, Vec::new()),
        picture(&forty[..20], vec![Run::plain(&forty[..20])]),
        Block::Table(Table {
            columns: vec![Column::default(); 2],
            header: vec![Cell { runs: vec![Run::plain(&forty[..30])] }],
            rows: vec![vec![Cell::default(), Cell { runs: vec![Run::plain(&forty[..10])] }]],
            row_heads: false,
        }),
    ];
    for block in blocks {
        let mut full = with_room(40);
        full.push(block.clone()).unwrap();
        assert_eq!(full.push(paragraph(vec![Run::plain("x")])), Err(Error::TooMuchText), "{block:?}");
        assert_eq!(with_room(39).push(block.clone()), Err(Error::TooMuchText), "{block:?}");
    }
}

#[test]
fn the_millionth_cell_fits_and_the_next_does_not() {
    let mut report = Report::default();
    report.push(table(10, true, MAX_CELLS / 10 - 1)).unwrap();
    assert_eq!(report.push(table(1, false, 1)), Err(Error::TooManyCells));
    assert_eq!(report.push(table(1, true, 0)), Err(Error::TooManyCells));
    assert_eq!(Report::default().push(table(10, true, MAX_CELLS / 10)), Err(Error::TooManyCells));
    assert_eq!(Report::default().push(table(1, false, MAX_CELLS + 1)), Err(Error::TooManyCells));
}

#[test]
fn the_2_000th_picture_fits_and_the_next_does_not() {
    let mut report = Report::default();
    for _ in 0..MAX_PICTURES {
        report.push(picture("", Vec::new())).unwrap();
    }
    assert_eq!(report.push(picture("", Vec::new())), Err(Error::TooManyPictures));
}

/// Text that tries to break out of its place: markup, quotes, scripts, addresses, controls and noncharacters.
fn hostile_text() -> impl Strategy<Value = String> {
    let fixed = [
        "<",
        ">",
        "\"",
        "'",
        "&",
        "<script>",
        "</p>",
        "-->",
        " onclick=x",
        "javascript:x",
        "https://a.b/",
        "\u{fffe}",
        "\u{ffff}",
        "\n",
        "\r\n",
        "\u{0}",
        "\u{b}",
        "\u{85}",
        " ",
        "a",
    ];
    let piece = prop_oneof![proptest::sample::select(fixed.to_vec()).prop_map(str::to_owned), any::<char>().prop_map(String::from)];
    proptest::collection::vec(piece, 0..8).prop_map(|pieces| pieces.concat())
}

/// A report that puts `texts` in every place a text stands.
fn hostile_report(texts: &[String]) -> Report {
    let at = |i: usize| texts[i % texts.len()].clone();
    let link = Link::address(&format!("https://a.b/{}", at(9))).or_else(|| Link::address(&at(9)));
    let linked_run = Run { text: at(8), style: Style { bold: true, italic: true, strike: true, code: true }, link };
    let runs = vec![Run::plain(at(6)), linked_run.clone()];
    let cell = |i: usize| Cell { runs: vec![Run::plain(at(i)), linked_run.clone()] };
    let text = |kind: TextKind| Block::Text { kind, runs: runs.clone() };
    let mut report = Report::default();
    report.title = at(0);
    report.subtitle = at(1);
    report.lang = Some(at(2));
    report.contents_title = at(3);
    report.facts = vec![(at(4), at(5))];
    let anchor = Some(Anchor::new(&at(7), &[1]));
    for block in [
        text(TextKind::Heading { level: 1, anchor, listed: true }),
        text(TextKind::Paragraph),
        text(TextKind::Heading { level: 3, anchor: None, listed: true }),
        text(TextKind::Heading { level: 2, anchor: None, listed: false }),
        text(TextKind::Quote),
        text(TextKind::Code),
        text(TextKind::ListItem { level: 2, number: Some(7) }),
        text(TextKind::ListMore { level: 1 }),
        Block::Table(Table {
            columns: vec![Column { share: 1, align: Align::Right }; 2],
            header: vec![cell(10)],
            rows: vec![vec![cell(11)]],
            row_heads: true,
        }),
        Block::Picture(Picture { slot: 0, alt: at(12), caption: runs.clone(), width: 1.0, height: 1.0, wide: true }),
        Block::Rule,
    ] {
        report.push(block).unwrap();
    }
    report
}

fn write_page(report: &Report, pictures: &mut dyn Pictures, max_bytes: usize, go_on: &dyn Fn() -> bool) -> Result<String, Error> {
    html::write(report, pictures, &Options { max_bytes, go_on }).map(|bytes| String::from_utf8(bytes).unwrap())
}

fn unescaped(value: &str) -> String {
    value.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// Checks the attributes of one tag: none starts with `on`, and every `href` is one a link could hold.
fn check_attributes(mut attributes: &str) {
    while !attributes.trim().is_empty() {
        let (name, rest) = attributes.trim_start().split_once("=\"").expect("an attribute has a value in double quotes");
        let (value, rest) = rest.split_once('"').expect("a value ends");
        assert!(!name.to_ascii_lowercase().starts_with("on"), "{name}");
        assert!(!name.contains(char::is_whitespace), "{name}");
        if name == "href" {
            let href = unescaped(value);
            match href.strip_prefix('#') {
                Some(anchor) => {
                    assert!(!anchor.is_empty() && anchor.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{href}");
                }
                None => assert!(Link::address(&href).is_some(), "{href:?}"),
            }
        }
        attributes = rest;
    }
}

/// Walks the tags of a page: each opened is closed in turn, there is no `script`, and no text holds a character that could start or end markup.
fn check_page(page: &str) {
    for c in page.chars() {
        assert!(matches!(c, '\t' | '\n' | '\r') || !(c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}')), "{c:?}");
    }
    let mut open: Vec<&str> = Vec::new();
    let mut rest = page.strip_prefix("<!DOCTYPE html>\n").expect("a doctype");
    while let Some((before, after)) = rest.split_once('<') {
        if open.last() != Some(&"style") {
            assert!(!before.contains(['>', '"', '\'']), "{before:?}");
        }
        let (tag, after) = after.split_once('>').expect("a tag ends");
        assert!(!tag.contains('<'), "{tag}");
        rest = after;
        if let Some(name) = tag.strip_prefix('/') {
            assert_eq!(open.pop(), Some(name), "tags are closed in turn");
            continue;
        }
        let (name, attributes) = tag.split_once(' ').unwrap_or((tag, ""));
        assert_ne!(name.to_ascii_lowercase(), "script");
        check_attributes(attributes);
        if !["meta", "br", "hr", "img", "col"].contains(&name) {
            open.push(name);
        }
    }
    assert!(open.is_empty(), "{open:?}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn any_text_gives_a_page_of_balanced_tags_with_nothing_that_runs(texts in proptest::collection::vec(hostile_text(), 13)) {
        let page = write_page(&hostile_report(&texts), &mut Drawing, usize::MAX, &|| true).unwrap();
        check_page(&page);
    }
}

/// The text of a description with a script, a script address, a web address and a picture, as the runs it is read into.
#[test]
fn a_script_tag_in_a_text_shows_as_characters_and_a_script_address_is_no_link() {
    let runs = vec![
        Run::plain("See <script>alert(1)</script> "),
        linked("a", Link::address("javascript:x")),
        Run::plain(" "),
        linked("b", Link::address("https://example.org")),
        Run::plain(" plan"),
    ];
    let mut report = Report::default();
    report.push(paragraph(runs)).unwrap();
    let page = write_page(&report, &mut Drawing, usize::MAX, &|| true).unwrap();
    check_page(&page);
    assert!(
        page.contains("See &lt;script&gt;alert(1)&lt;/script&gt; a <a href=\"https://example.org\" rel=\"noopener noreferrer\">b</a> plan"),
        "{page}"
    );
    assert!(!page.to_ascii_lowercase().contains("<script"));
}

#[test]
fn a_file_never_passes_max_bytes() {
    let report = hostile_report(&["<\"&é>".to_owned()]);
    let full = write_page(&report, &mut Drawing, usize::MAX, &|| true).unwrap();
    assert_eq!(write_page(&report, &mut Drawing, full.len(), &|| true).unwrap(), full);
    for max_bytes in [0, 1, 100, full.len() / 2, full.len().saturating_sub(1)] {
        assert_eq!(write_page(&report, &mut Drawing, max_bytes, &|| true), Err(Error::TooLarge), "{max_bytes}");
    }
}

fn with_pictures(slots: &[u32]) -> Report {
    let mut report = Report::default();
    for &slot in slots {
        report.push(Block::Picture(Picture { slot, alt: String::new(), caption: Vec::new(), width: 1.0, height: 1.0, wide: false })).unwrap();
    }
    report
}

#[test]
fn a_stop_after_the_second_picture_ends_the_writing_before_the_third_is_asked_for() {
    let asked = RefCell::new(Vec::new());
    let go_on = || asked.borrow().len() < 2;
    let result = write_page(&with_pictures(&[1, 2, 3]), &mut Asked { asked: &asked, length: 1 }, usize::MAX, &go_on);
    assert_eq!(result, Err(Error::Stopped));
    assert_eq!(asked.borrow().iter().map(|(slot, _)| *slot).collect::<Vec<_>>(), [1, 2]);
}

#[test]
fn a_stop_is_asked_for_after_each_thousand_blocks() {
    for (blocks, expected) in [(999, true), (1_000, false)] {
        let mut report = Report::default();
        for _ in 0..blocks {
            report.push(Block::Rule).unwrap();
        }
        let result = write_page(&report, &mut Drawing, usize::MAX, &|| false);
        assert_eq!(result.is_ok(), expected, "{blocks} blocks: {result:?}");
        if !expected {
            assert_eq!(result, Err(Error::Stopped));
        }
    }
}

#[test]
fn the_room_a_picture_is_told_is_what_still_fits_and_a_larger_one_fails() {
    let asked = RefCell::new(Vec::new());
    let report = with_pictures(&[1]);
    let page = write_page(&report, &mut Asked { asked: &asked, length: 10 }, 100_000, &|| true).unwrap();
    assert_eq!(asked.borrow().as_slice(), [(1, 100_000 - page.find("<svg>").unwrap())]);
    let too_long = write_page(&report, &mut Asked { asked: &asked, length: 100_000 }, 100_000, &|| true);
    assert_eq!(too_long, Err(Error::TooLarge));
}

#[test]
fn a_picture_the_caller_cannot_give_ends_the_writing_in_its_words() {
    let asked = RefCell::new(Vec::new());
    let result = write_page(&with_pictures(&[9]), &mut Asked { asked: &asked, length: 1 }, usize::MAX, &|| true);
    assert_eq!(result, Err(Error::Picture("no picture for this page".to_owned())));
}

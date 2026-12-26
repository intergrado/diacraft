//! Whatever characters, links, levels and shapes of tables a report holds, the writer gives a package that holds together and reads back.

use craft_wordmodel::Paragraph;
use diacraft_opc::xml::parse;
use diacraft_opc::{Limits, Package};
use diacraft_report::{Align, Anchor, Block, Cell, Column, Link, Picture, Report, Run, Style, Table, TextKind};
use proptest::prelude::*;

use crate::sample::{words, written};

/// A text of any characters: controls, bidi marks without their partner and what XML cannot hold come more often than chance gives them.
fn text() -> impl Strategy<Value = String> {
    let chosen = vec![
        '&', '<', '>', '"', '\'', ']', ' ', '\t', '\n', '\r', '\u{c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202e}', '\u{2066}', '\u{2069}',
        '\u{2028}', '\u{fffc}', '\u{fffe}', '\u{ffff}',
    ];
    let character = prop_oneof![4 => any::<char>(), 2 => proptest::char::range('\0', '\u{9f}'), 3 => prop::sample::select(chosen)];
    prop::collection::vec(character, 0..60).prop_map(String::from_iter)
}

fn anchor() -> impl Strategy<Value = Anchor> {
    (0..4_u32).prop_map(|id| Anchor::new("r", &[id]))
}

fn link() -> impl Strategy<Value = Option<Link>> {
    prop_oneof![
        2 => Just(None),
        1 => text().prop_map(|text| Link::address(&format!("https://{text}"))),
        1 => anchor().prop_map(|anchor| Some(Link::anchor(anchor))),
    ]
}

fn run() -> impl Strategy<Value = Run> {
    (text(), any::<(bool, bool, bool, bool)>(), link()).prop_map(|(text, (bold, italic, strike, code), link)| Run {
        text,
        style: Style { bold, italic, strike, code },
        link,
    })
}

fn runs() -> impl Strategy<Value = Vec<Run>> {
    prop::collection::vec(run(), 0..4)
}

fn kind() -> impl Strategy<Value = TextKind> {
    prop_oneof![
        Just(TextKind::Paragraph),
        (1..=9_u8, any::<bool>(), prop::option::of(anchor())).prop_map(|(level, listed, anchor)| TextKind::Heading { level, anchor, listed }),
        Just(TextKind::Quote),
        Just(TextKind::Code),
        (0..=8_u8, prop::option::of(any::<u32>())).prop_map(|(level, number)| TextKind::ListItem { level, number }),
        (0..=8_u8).prop_map(|level| TextKind::ListMore { level }),
    ]
}

fn table() -> impl Strategy<Value = Block> {
    let column = (0..5_u16, prop::sample::select(vec![Align::Left, Align::Center, Align::Right])).prop_map(|(share, align)| Column { share, align });
    let row = || prop::collection::vec(runs().prop_map(|runs| Cell { runs }), 0..4);
    (prop::collection::vec(column, 0..4), row(), prop::collection::vec(row(), 0..4), any::<bool>()).prop_map(
        |(columns, mut header, mut rows, row_heads)| {
            // A row longer than the columns is refused by the report.
            header.truncate(columns.len());
            rows.iter_mut().for_each(|row| row.truncate(columns.len()));
            Block::Table(Table { columns, header, rows, row_heads })
        },
    )
}

fn picture() -> impl Strategy<Value = Block> {
    (any::<u32>(), text(), runs(), 0.001..1000.0_f64, 0.001..1000.0_f64, any::<bool>())
        .prop_map(|(slot, alt, caption, width, height, wide)| Block::Picture(Picture { slot, alt, caption, width, height, wide }))
}

fn block() -> impl Strategy<Value = Block> {
    prop_oneof![
        6 => (kind(), runs()).prop_map(|(kind, runs)| Block::Text { kind, runs }),
        1 => table(),
        1 => picture(),
        1 => Just(Block::Rule),
    ]
}

fn any_of_a_report() -> impl Strategy<Value = Report> {
    let fronts = (text(), text(), text(), prop::option::of(text()), prop::collection::vec((text(), text()), 0..3), any::<bool>());
    (fronts, prop::collection::vec(block(), 0..24)).prop_map(|((title, subtitle, contents_title, lang, facts, without_contents), blocks)| {
        let mut report = Report::default();
        (report.title, report.subtitle, report.contents_title) = (title, subtitle, contents_title);
        (report.lang, report.facts, report.without_contents) = (lang, facts, without_contents);
        for block in blocks {
            report.push(block).unwrap();
        }
        report
    })
}

/// Every part of XML parses and the shared reader takes the file.
fn holds_together(bytes: &[u8]) {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    for name in package.parts().filter(|name| name.ends_with(".xml") || name.ends_with(".rels")) {
        parse(package.part(name).unwrap()).unwrap_or_else(|why| panic!("{name}: {why}"));
    }
    craft_docx::read(bytes).unwrap();
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 200, .. ProptestConfig::default() })]

    #[test]
    fn any_report_gives_a_package_that_reads_back(report in any_of_a_report()) {
        holds_together(&written(&report));
    }
}

#[test]
fn a_run_of_100000_characters_of_every_kind_of_trouble_is_written_whole() {
    let long: String = "word \u{200f}<&>\u{fffe}\u{1}".chars().cycle().take(100_000).collect();
    let mut report = Report::default();
    words(&mut report, TextKind::Paragraph, &long);
    let bytes = written(&report);
    holds_together(&bytes);
    let document = craft_docx::read(&bytes).unwrap();
    let kept: String = long.chars().filter(|c| !matches!(c, '\u{1}' | '\u{fffe}')).collect();
    let texts: Vec<String> = document.body.iter().filter_map(|block| block.as_para()).map(Paragraph::plain_text).collect();
    assert!(texts.contains(&kept), "{} paragraphs, none holds the run", texts.len());
}

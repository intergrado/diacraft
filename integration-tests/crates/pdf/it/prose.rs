//! A report laid out on sheets of paper, through the crate's public names, in the bundled faces.

use std::time::Instant;

use diacraft_fonts::{Cover, FontDb, is_ignorable};
use diacraft_pdf::prose::{Item, LinkTo, Paper, Part, Plan, ProseError, ProseOptions, Sheet, plan, sheets};
use diacraft_report::{Align, Anchor, Block, Cell, Column, Link, Picture, Report, Run, Style, Table, TextKind};
use diacraft_text::{Note, PlacedGlyph};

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
    for block in blocks {
        report.push(block).unwrap();
    }
    report
}

/// `report` on sheets of A4.
fn on_paper(report: &Report) -> (Plan, Vec<Sheet>) {
    let (db, options) = (FontDb::bundled(), ProseOptions::default());
    let plan = plan(report, &db, &options, &|| true).unwrap();
    let mut given = Vec::new();
    let sink = &mut |sheet| {
        given.push(sheet);
        Ok(())
    };
    sheets(report, &db, &options, &plan, &|| true, sink).unwrap();
    (plan, given)
}

/// What each text of `sheet` is, and its words.
fn words(sheet: &Sheet) -> Vec<(Part, String)> {
    let texts = sheet.items.iter().filter_map(|item| match item {
        Item::Text { laid, source, tag, .. } => {
            let line = |line: &diacraft_text::Line| source.chars().skip(line.chars.start).take(line.chars.len()).collect::<String>();
            Some((tag.part, laid.lines.iter().map(line).collect::<String>()))
        }
        _ => None,
    });
    texts.collect()
}

/// A report with a block of every kind: a page with its diagram, a pool, and a task with its documentation and its table.
fn every_kind() -> Report {
    let link = |words: &str, link: Option<Link>| Run { link, ..Run::plain(words) };
    let bold = Run { style: Style { bold: true, ..Style::default() }, ..Run::plain("before noon") };
    let sentence = vec![Run::plain("Take the order "), bold, link(", see the rules", Link::address("https://example.org/rules")), Run::plain(".")];
    let rows = vec![
        vec![cell("Kind"), cell("User Task")],
        vec![cell("Goes to"), Cell { runs: vec![link("Pay", Some(Link::anchor(Anchor::new("r", &[4]))))] }],
    ];
    let columns = vec![Column { share: 1, align: Align::Left }, Column { share: 3, align: Align::Left }];
    let diagram =
        Picture { slot: 0, alt: "The page".to_owned(), caption: vec![Run::plain("Diagram of the page")], width: 11.0, height: 6.0, wide: true };
    report(vec![
        heading(1, "Orders", 1),
        text(TextKind::Paragraph, "How an order is taken."),
        Block::Picture(diagram),
        heading(2, "Sales", 2),
        heading(3, "Enter", 3),
        Block::Text { kind: TextKind::Paragraph, runs: sentence },
        text(TextKind::ListItem { level: 0, number: Some(1) }, "Ask for the name"),
        text(TextKind::ListMore { level: 0 }, "and the address."),
        text(TextKind::ListItem { level: 1, number: None }, "Twice."),
        text(TextKind::Quote, "The customer is waiting."),
        text(TextKind::Code, "total = 3 * 4"),
        Block::Rule,
        Block::Table(Table { columns, header: vec![cell("Name"), cell("Value")], rows, row_heads: true }),
        heading(3, "Pay", 4),
    ])
}

#[test]
fn a_report_with_every_kind_of_block_stands_on_paper_in_the_order_it_is_read() {
    let (plan, sheets) = on_paper(&every_kind());
    let shown: Vec<(Part, String)> = sheets.iter().flat_map(words).filter(|(part, _)| *part != Part::Decoration).collect();
    let entry = |words: &str| (Part::ContentsEntry, words.to_owned());
    let said = |part: Part, words: &str| (part, words.to_owned());
    let mark = |level: u8, number: Option<u32>, words: &str| (Part::ItemMark { level, number }, words.to_owned());
    let want = vec![
        said(Part::Title, "Order"),
        said(Part::Heading(1), "Contents"),
        entry("1  Orders"),
        entry("2"),
        entry("1.1  Sales"),
        entry("4"),
        entry("1.1.1  Enter"),
        entry("4"),
        entry("1.1.2  Pay"),
        entry("4"),
        said(Part::Heading(1), "1 Orders"),
        said(Part::Paragraph, "How an order is taken."),
        said(Part::Caption, "Diagram of the page"),
        said(Part::Heading(2), "1.1 Sales"),
        said(Part::Heading(3), "1.1.1 Enter"),
        said(Part::Paragraph, "Take the order before noon, see the rules."),
        mark(0, Some(1), "1."),
        said(Part::ItemBody { level: 0 }, "Ask for the name"),
        said(Part::ItemBody { level: 0 }, "and the address."),
        mark(1, None, "\u{2022}"),
        said(Part::ItemBody { level: 1 }, "Twice."),
        said(Part::Quote, "The customer is waiting."),
        said(Part::Code, "total = 3 * 4"),
        said(Part::Head { row: 0, column: 0 }, "Name"),
        said(Part::Head { row: 0, column: 1 }, "Value"),
        said(Part::Head { row: 1, column: 0 }, "Kind"),
        said(Part::Cell { row: 1, column: 1 }, "User Task"),
        said(Part::Head { row: 2, column: 0 }, "Goes to"),
        said(Part::Cell { row: 2, column: 1 }, "Pay"),
        said(Part::Heading(3), "1.1.2 Pay"),
    ];
    assert_eq!(shown, want);
    let links: Vec<LinkTo> =
        sheets[3].items.iter().filter_map(|item| if let Item::Link { to, .. } = item { Some(to.clone()) } else { None }).collect();
    assert_eq!(links, [LinkTo::Address("https://example.org/rules".to_owned()), LinkTo::Anchor(Anchor::new("r", &[4]))]);
    assert_eq!(plan.places.values().map(|place| place.sheet).collect::<Vec<_>>(), [2, 4, 4, 4]);
}

#[test]
fn a_wide_picture_between_two_sections_stands_on_a_landscape_sheet_between_portrait_ones() {
    let (plan, sheets) = on_paper(&every_kind());
    let sizes: Vec<(f64, f64)> = sheets.iter().map(|sheet| ((sheet.width * 25.4).round(), (sheet.height * 25.4).round())).collect();
    assert_eq!(sizes, [(210.0, 297.0), (210.0, 297.0), (297.0, 210.0), (210.0, 297.0)], "the contents, then portrait, landscape, portrait");
    assert_eq!((plan.sheets, sheets.iter().map(|sheet| sheet.number).collect::<Vec<_>>()), (4, vec![1, 2, 3, 4]));
    let Some(Item::Picture { slot: 0, rect, tag }) = sheets[2].items.iter().find(|item| matches!(item, Item::Picture { .. })) else {
        panic!("a picture")
    };
    assert_eq!((tag.block, tag.part), (2, Part::Figure), "the block says what the picture shows");
    assert!(rect.x0 >= 0.8 - 1e-9 && rect.x1 <= sheets[2].width - 0.8 + 1e-9 && rect.y1 < sheets[2].height - 0.8, "{rect:?}");
    assert!((rect.width() / rect.height() - 11.0 / 6.0).abs() < 1e-9);
}

#[test]
fn everything_stands_inside_the_margins_of_its_sheet() {
    let mut blocks = Vec::new();
    for id in 0..30 {
        blocks.push(heading(1 + u8::try_from(id % 4).unwrap(), &"A heading of many words ".repeat(1 + id as usize % 9), id));
        blocks.push(text(TextKind::Paragraph, &"Words of a paragraph, one after another. ".repeat(3 * id as usize)));
        let rows = (0..id).map(|row| vec![cell(&"a cell ".repeat(row as usize)), cell("x")]).collect();
        blocks.push(Block::Table(Table {
            columns: vec![Column::default(); 2],
            header: vec![cell("Name"), cell("Value")],
            rows,
            row_heads: id % 2 == 0,
        }));
        blocks.push(Block::Picture(Picture {
            slot: id,
            alt: String::new(),
            caption: Vec::new(),
            width: 3.0,
            height: f64::from(id + 1),
            wide: id % 7 == 0,
        }));
    }
    let (_, sheets) = on_paper(&report(blocks));
    assert!(sheets.len() > 30);
    for sheet in &sheets {
        let (right, bottom) = (sheet.width - 0.8 + 1e-6, sheet.height - 0.8 + 1e-6);
        for item in &sheet.items {
            let held = match item {
                Item::Text { laid, at, tag, .. } if tag.block != usize::MAX => {
                    laid.lines.iter().all(|line| at.x + line.x >= 0.8 - 1e-6 && at.x + line.x + line.width <= right && at.y - line.bottom <= bottom)
                }
                Item::Fill { rect, .. } | Item::Stroke { rect, .. } | Item::Picture { rect, .. } => {
                    rect.x0 >= 0.8 - 1e-6 && rect.x1 <= right && rect.y1 <= bottom
                }
                _ => true,
            };
            assert!(held, "on sheet {}: {item:?}", sheet.number);
        }
    }
}

#[test]
fn letters_that_a_bundled_face_holds_are_drawn_whatever_their_script() {
    let db = FontDb::bundled();
    let samples = [("Japanese", "注文を確認する"), ("Arabic", "مراجعة الطلب"), ("Devanagari", "आदेश की जाँच करें"), ("Greek", "Έλεγχος")];
    let mut held = Vec::new();
    for (script, sample) in samples {
        let (_, sheets) = on_paper(&report(vec![text(TextKind::Paragraph, sample)]));
        let missing = sheets[0]
            .items
            .iter()
            .any(|item| matches!(item, Item::Text { laid, .. } if laid.notes.iter().any(|note| matches!(note, Note::MissingGlyphs { .. }))));
        let known = sample.chars().filter(|c| !is_ignorable(*c)).all(|c| matches!(db.covering_checked(&[c]), Cover::Found(_)));
        assert_eq!(missing, !known, "{script}: a missing letter is said, and one that a face holds is not missing");
        if known {
            held.push(script);
        }
    }
    assert!(held.contains(&"Arabic") && held.contains(&"Greek"), "every build carries faces for these: {held:?}");
}

#[test]
fn a_report_of_more_sheets_than_allowed_ends_in_words_and_no_sheet_is_given() {
    let long = report((0..200).map(|_| text(TextKind::Paragraph, &"word ".repeat(200))).collect());
    let db = FontDb::bundled();
    let five = ProseOptions { max_sheets: 5, ..ProseOptions::default() };
    let refused = plan(&long, &db, &five, &|| true).unwrap_err();
    assert_eq!(refused.to_string(), "the report takes more than 5 sheets of paper; leave out some of its pages or elements");
    let whole = plan(&long, &db, &ProseOptions::default(), &|| true).unwrap();
    assert!(whole.sheets > 20);
    let mut given = 0;
    let sink = &mut |_| {
        given += 1;
        Ok(())
    };
    assert_eq!(sheets(&long, &db, &five, &whole, &|| true, sink), Err(ProseError::TooManySheets { most: 5 }));
    assert_eq!(given, 0);
}

#[test]
fn a_letter_sheet_and_its_margin_are_as_asked() {
    let (db, options) = (FontDb::bundled(), ProseOptions { paper: Paper::Letter, margin: 1.5, ..ProseOptions::default() });
    let short = report(Vec::new());
    let found = plan(&short, &db, &options, &|| true).unwrap();
    let mut given = Vec::new();
    let sink = &mut |sheet| {
        given.push(sheet);
        Ok(())
    };
    sheets(&short, &db, &options, &found, &|| true, sink).unwrap();
    let [sheet] = given.as_slice() else { panic!("one sheet: {}", given.len()) };
    assert_eq!((sheet.width, sheet.height), (8.5, 11.0));
    let Some(Item::Text { laid, at, .. }) = sheet.items.first() else { panic!("the title") };
    assert!((at.x - 1.5).abs() < 1e-9 && (at.y - laid.lines[0].top - 1.5).abs() < 1e-9, "{at:?}");
}

#[test]
fn a_hostile_report_is_laid_out_all_the_same() {
    let controls: String = (0u8..32).map(char::from).collect();
    let picture = |width: f64, height: f64| {
        Block::Picture(Picture { slot: 1, alt: String::new(), caption: vec![Run::plain(controls.as_str())], width, height, wide: false })
    };
    let many = Table {
        columns: vec![Column { share: u16::MAX, align: Align::Right }; 63],
        header: Vec::new(),
        rows: vec![vec![cell("words in a narrow cell"); 63]; 2],
        row_heads: true,
    };
    let mut hostile = report(vec![
        text(TextKind::Paragraph, &controls),
        text(TextKind::Code, &"\n".repeat(3_000)),
        text(TextKind::ListItem { level: 8, number: Some(u32::MAX) }, "\u{202e}\u{2067}abc\u{0}"),
        picture(1e-300, 1e300),
        picture(1e300, 1e-300),
        picture(0.001, 0.001),
        Block::Table(many),
        Block::Table(Table::default()),
        text(TextKind::Paragraph, &"\u{301}".repeat(40_000)),
        Block::Text { kind: TextKind::Paragraph, runs: vec![Run::default(); 40_000] },
        heading(9, &"W".repeat(20_000), 1),
    ]);
    hostile.title = controls.clone();
    hostile.lang = Some("x".repeat(5_000));
    hostile.facts = vec![(controls.clone(), controls.clone()), ("W".repeat(5_000), String::new())];
    let (plan, sheets) = on_paper(&hostile);
    assert_eq!(plan.sheets, sheets.len());
    let finite = |rect: &kurbo::Rect| [rect.x0, rect.y0, rect.x1, rect.y1].iter().all(|side| side.is_finite());
    assert!(sheets.iter().flat_map(|sheet| &sheet.items).all(|item| match item {
        Item::Text { at, .. } => at.x.is_finite() && at.y.is_finite(),
        Item::Fill { rect, .. } | Item::Stroke { rect, .. } | Item::Picture { rect, .. } => finite(rect),
        Item::Link { rects, .. } => rects.iter().all(finite),
        Item::Destination { y, .. } => y.is_finite(),
    }));
}

#[test]
#[ignore = "says how long a report of several hundred sheets takes and what its fullest sheet holds; run it alone and look"]
fn what_a_very_long_report_costs() {
    let mut blocks = Vec::new();
    for id in 0..1_000 {
        blocks.push(heading(if id % 50 == 0 { 1 } else { 2 }, &format!("Element {id}"), id));
        blocks.push(text(TextKind::Paragraph, &"What a person does at this element, in words. ".repeat(20)));
        let rows = (0..8).map(|row| vec![cell(&format!("Row {row}")), cell(&"value ".repeat(20))]).collect();
        blocks.push(Block::Table(Table { columns: vec![Column::default(); 2], header: Vec::new(), rows, row_heads: true }));
    }
    let long = report(blocks);
    let (db, options) = (FontDb::bundled(), ProseOptions::default());
    let begun = Instant::now();
    let found = plan(&long, &db, &options, &|| true).unwrap();
    let planned = begun.elapsed();
    let mut fullest = 0;
    let sink = &mut |sheet: Sheet| {
        let of_item = |item: &Item| match item {
            Item::Text { laid, source, .. } => {
                let runs = laid.lines.iter().flat_map(|line| &line.runs);
                source.len() + runs.map(|run| run.glyphs.len() * size_of::<PlacedGlyph>() + size_of::<diacraft_text::GlyphRun>()).sum::<usize>()
            }
            _ => size_of::<Item>(),
        };
        fullest = fullest.max(sheet.items.iter().map(of_item).sum::<usize>());
        Ok(())
    };
    sheets(&long, &db, &options, &found, &|| true, sink).unwrap();
    println!("{} sheets: planned in {planned:?}, both passes in {:?}; the fullest sheet holds {} KiB", found.sheets, begun.elapsed(), fullest / 1024);
    assert!(found.sheets > 500);
}

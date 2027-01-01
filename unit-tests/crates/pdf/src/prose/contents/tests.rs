use diacraft_report::Anchor;

use super::*;
use crate::prose::{ProseOptions, Sheet};
use crate::test_support::{heading, on_paper, paragraph, report, texts};

/// The entries of the contents on `sheets`: the text at the left and the number at the right of each.
fn entries(sheets: &[Sheet]) -> Vec<(String, String)> {
    let shown: Vec<String> =
        sheets.iter().flat_map(texts).filter(|text| text.tag.part == Part::ContentsEntry).map(|text| text.lines.concat()).collect();
    shown.chunks(2).map(|pair| (pair[0].clone(), pair[1].clone())).collect()
}

#[test]
fn an_entry_the_plan_and_the_sheet_name_one_number_for_each_of_two_hundred_headings() {
    let mut blocks = Vec::new();
    for id in 0..200 {
        blocks.push(heading(if id % 20 == 0 { 1 } else { 2 }, &format!("Section {id}"), id));
        blocks.push(paragraph(&"Some words of this section. ".repeat(1 + id as usize % 40)));
    }
    let mut long = report(blocks);
    long.contents_title = "Contents".to_owned();
    let (plan, sheets) = on_paper(&long, &ProseOptions::default());
    let entries = entries(&sheets);
    assert_eq!((entries.len(), plan.places.len()), (200, 200));
    let arrives = |anchor: &Anchor| {
        let found = |item: &Item| matches!(item, Item::Destination { anchor: here, .. } if here == anchor);
        sheets.iter().filter(|sheet| sheet.items.iter().any(found)).map(|sheet| sheet.number).collect::<Vec<_>>()
    };
    for (id, (heading, number)) in (0..200).zip(&entries) {
        let anchor = Anchor::new("h", &[id]);
        assert!(heading.ends_with(&format!("  Section {id}")), "{heading}");
        assert_eq!(*number, plan.places[&anchor].sheet.to_string(), "the entry of {heading}");
        assert_eq!(arrives(&anchor), [plan.places[&anchor].sheet], "the sheet of {heading}");
    }
    assert_eq!(entries[21].0, "2.1  Section 21");
    let first = plan.places[&Anchor::new("h", &[0])].sheet;
    assert_eq!(first, 6, "the contents of two hundred lines stand on five sheets before the first section");
}

#[test]
fn an_entry_is_one_line_that_goes_to_its_heading_and_a_long_one_is_cut() {
    let mut long = report(vec![heading(1, &"A very long heading ".repeat(40), 1), heading(2, "Short", 2)]);
    long.contents_title = "Contents".to_owned();
    let (_, sheets) = on_paper(&long, &ProseOptions::default());
    let found = entries(&sheets);
    assert!(found[0].0.starts_with("1  A very long heading") && found[0].0.ends_with('\u{2026}'), "{}", found[0].0);
    assert_eq!(found[1], ("1.1  Short".to_owned(), "2".to_owned()));
    let shown: Vec<_> = texts(&sheets[0]).into_iter().filter(|text| text.tag.part == Part::ContentsEntry).collect();
    let (cut, number) = (&shown[0], &shown[1]);
    assert_eq!((cut.laid.lines.len(), cut.tag), (1, number.tag), "both belong to one entry");
    assert!(cut.corner().0 + cut.laid.size.width < number.corner().0, "the number stands clear of the heading");
    assert!((number.corner().0 + number.laid.size.width - (sheets[0].width - 0.8)).abs() < 1e-6, "and ends at the right");
    let links: Vec<_> =
        sheets[0].items.iter().filter_map(|item| if let Item::Link { rects, to } = item { Some((rects, to)) } else { None }).collect();
    let anchors: Vec<_> = links.iter().map(|(_, to)| (*to).clone()).collect();
    assert_eq!(anchors, [1, 2].map(|id| LinkTo::Anchor(Anchor::new("h", &[id]))));
    assert!(links.iter().all(|(rects, _)| rects.len() == 1 && (rects[0].width() - (sheets[0].width - 1.6)).abs() < 1e-6), "over the whole line");
}

#[test]
fn a_report_without_a_listed_heading_has_no_contents() {
    let mut short = report(vec![paragraph("Words.")]);
    short.title = "Order".to_owned();
    short.contents_title = "Contents".to_owned();
    let (_, sheets) = on_paper(&short, &ProseOptions::default());
    let shown: Vec<(Part, String)> = texts(&sheets[0]).iter().map(|text| (text.tag.part, text.lines.concat())).collect();
    assert_eq!(shown, [(Part::Title, "Order".to_owned()), (Part::Paragraph, "Words.".to_owned())]);
}

#[test]
fn the_front_holds_the_title_the_subtitle_the_facts_and_then_the_contents() {
    let mut whole = report(vec![heading(1, "Page 1", 1)]);
    whole.title = "Order".to_owned();
    whole.subtitle = "How an order is taken".to_owned();
    whole.contents_title = "Contents".to_owned();
    whole.facts = vec![("Author".to_owned(), "A. Clerk".to_owned()), ("Version".to_owned(), "2".to_owned())];
    let (_, sheets) = on_paper(&whole, &ProseOptions::default());
    let shown: Vec<(usize, Part, String)> = texts(&sheets[0]).iter().map(|text| (text.tag.block, text.tag.part, text.lines.concat())).collect();
    let want = [
        (1, Part::Title, "Order"),
        (2, Part::Subtitle, "How an order is taken"),
        (3, Part::Paragraph, "Author"),
        (3, Part::Paragraph, "A. Clerk"),
        (4, Part::Paragraph, "Version"),
        (4, Part::Paragraph, "2"),
        (5, Part::Heading(1), "Contents"),
        (6, Part::ContentsEntry, "1  Page 1"),
        (6, Part::ContentsEntry, "2"),
    ];
    assert_eq!(shown, want.map(|(block, part, text)| (block, part, text.to_owned())), "no number of a block of the report is used");
    assert_eq!(texts(&sheets[1])[0].lines, ["1 Page 1"], "the report begins on a sheet of its own");
}

#[test]
fn a_sheet_shows_the_title_and_its_number_at_the_foot_but_the_first() {
    let mut long = report((0..3).map(|id| heading(1, "Page", id)).collect());
    long.title = "Order".to_owned();
    let (_, sheets) = on_paper(&long, &ProseOptions::default());
    let feet = |sheet: &Sheet| {
        let texts = texts(sheet);
        let feet = texts.iter().filter(|text| text.tag == Tag { block: usize::MAX, part: Part::Decoration });
        feet.map(|text| (text.lines.concat(), text.corner().1 > sheet.height - 0.8)).collect::<Vec<_>>()
    };
    let foot = |number: &str| vec![("Order".to_owned(), true), (number.to_owned(), true)];
    assert_eq!(sheets.iter().map(feet).collect::<Vec<_>>(), [vec![], foot("2 / 4"), foot("3 / 4"), foot("4 / 4")]);
}

#[test]
fn a_report_that_asks_for_no_contents_has_none_and_its_headings_keep_their_numbers() {
    let mut plain = report(vec![heading(1, "Page 1", 1), heading(2, "Pool", 2)]);
    plain.title = "Order".to_owned();
    plain.contents_title = "Contents".to_owned();
    plain.without_contents = true;
    let (plan, sheets) = on_paper(&plain, &ProseOptions::default());
    let shown: Vec<String> = sheets.iter().flat_map(texts).map(|text| text.lines.concat()).collect();
    assert!(entries(&sheets).is_empty() && !shown.contains(&"Contents".to_owned()), "{shown:?}");
    assert!(["Order", "1 Page 1", "1.1 Pool"].iter().all(|line| shown.iter().any(|text| text == line)), "{shown:?}");
    assert_eq!(plan.places.len(), 2, "a link still finds each of them");
}

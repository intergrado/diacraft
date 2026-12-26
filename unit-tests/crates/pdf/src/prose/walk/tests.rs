use diacraft_report::Link;

use super::*;
use crate::prose::{Item, ProseOptions, Sheet};
use crate::test_support::{Text, heading, on_paper, paragraph, report, text, texts};

fn picture(width: f64, height: f64, wide: bool, caption: &str) -> Block {
    let caption = if caption.is_empty() { Vec::new() } else { vec![Run::plain(caption)] };
    Block::Picture(Picture { slot: 7, alt: String::new(), caption, width, height, wide })
}

fn item(level: u8, number: Option<u32>, words: &str) -> Block {
    text(TextKind::ListItem { level, number }, words)
}

fn on_sheets(blocks: Vec<Block>) -> Vec<Sheet> {
    on_paper(&report(blocks), &ProseOptions::default()).1
}

/// The rectangles of the pictures on `sheet`.
fn pictures(sheet: &Sheet) -> Vec<kurbo::Rect> {
    sheet.items.iter().filter_map(|item| if let Item::Picture { rect, slot: 7, .. } = item { Some(*rect) } else { None }).collect()
}

/// How far each text of `sheet` with a part that `of` takes begins from the left margin.
fn starts(sheet: &Sheet, of: impl Fn(Part) -> bool) -> Vec<f64> {
    texts(sheet).iter().filter(|text| of(text.tag.part)).map(|text| ((text.corner().0 - 0.8) * 1_000.0).round() / 1_000.0).collect()
}

#[test]
fn a_mark_stands_before_its_text_and_each_level_a_quarter_inch_further_in() {
    let sheets = on_sheets(vec![item(0, None, "a"), item(1, Some(12), "b"), text(TextKind::ListMore { level: 1 }, "more"), item(2, None, "c")]);
    let marks: Vec<(Part, String)> = texts(&sheets[0])
        .iter()
        .filter(|text| matches!(text.tag.part, Part::ItemMark { .. }))
        .map(|text| (text.tag.part, text.lines.concat()))
        .collect();
    let mark = |level: u8, number: Option<u32>, text: &str| (Part::ItemMark { level, number }, text.to_owned());
    assert_eq!(marks, [mark(0, None, "\u{2022}"), mark(1, Some(12), "12."), mark(2, None, "\u{2022}")]);
    assert_eq!(starts(&sheets[0], |part| matches!(part, Part::ItemMark { .. })), [0.0, 0.25, 0.5]);
    let bodies = starts(&sheets[0], |part| matches!(part, Part::ItemBody { .. }));
    assert_eq!((bodies[0], bodies[3]), (0.25, 0.75));
    assert!(bodies[1] >= 0.5 && bodies[1] == bodies[2], "a further paragraph stands under the text of its item: {bodies:?}");
}

#[test]
fn a_wide_number_pushes_its_text_and_does_not_run_into_it() {
    let sheets = on_sheets(vec![item(0, Some(u32::MAX), "a")]);
    let all = texts(&sheets[0]);
    let (mark, body): (&Text<'_>, &Text<'_>) = (&all[0], &all[1]);
    assert!(mark.corner().0 + mark.laid.size.width < body.corner().0);
}

#[test]
fn a_text_that_reads_from_right_to_left_begins_at_the_right_with_its_mark() {
    let arabic = "\u{645}\u{631}\u{62d}\u{628}\u{627}";
    let sheets = on_sheets(vec![paragraph(arabic), item(0, None, arabic)]);
    let ends: Vec<f64> = texts(&sheets[0]).iter().map(|text| sheets[0].width - 0.8 - text.corner().0 - text.laid.size.width).collect();
    assert!(ends[0].abs() < 1e-6 && ends[1].abs() < 1e-6 && (ends[2] - 0.25).abs() < 1e-6, "the paragraph, the mark, the item: {ends:?}");
}

#[test]
fn a_heading_shows_its_number_and_a_listed_one_of_level_1_starts_a_sheet() {
    let own = text(TextKind::Heading { level: 1, anchor: None, listed: false }, "Own");
    let sheets = on_sheets(vec![heading(1, "Page", 1), paragraph("Words."), own, heading(2, "Pool", 2), heading(1, "Page", 3)]);
    let shown: Vec<Vec<String>> = sheets
        .iter()
        .map(|sheet| texts(sheet).iter().filter(|text| matches!(text.tag.part, Part::Heading(_))).map(|text| text.lines.concat()).collect())
        .collect();
    assert_eq!(shown, [vec![], vec!["1 Page", "Own", "1.1 Pool"], vec!["2 Page"]], "the first sheet has the contents alone");
}

#[test]
fn a_picture_is_enlarged_to_half_as_much_again_at_the_most_and_made_smaller_to_fit() {
    let small = pictures(&on_sheets(vec![picture(2.0, 1.0, false, "")])[0])[0];
    assert!((small.width() - 3.0).abs() < 1e-9 && (small.height() - 1.5).abs() < 1e-9, "{small:?}");
    let sheets = on_sheets(vec![picture(40.0, 10.0, false, "")]);
    let broad = pictures(&sheets[0])[0];
    assert!((broad.x0 - 0.8).abs() < 1e-9 && (broad.x1 - (sheets[0].width - 0.8)).abs() < 1e-9, "{broad:?}");
    assert!((broad.width() / broad.height() - 4.0).abs() < 1e-9, "its proportions stay");
}

#[test]
fn a_tall_picture_leaves_room_for_the_heading_above_and_the_text_under_it() {
    let sheets = on_sheets(vec![paragraph("Words."), heading(2, "Pool", 1), picture(10.0, 90.0, false, "The pool")]);
    let sheet = &sheets[2];
    assert_eq!(sheets.len(), 3, "the contents, the words, and what stands together");
    assert_eq!(texts(sheet).iter().map(|text| text.lines.concat()).collect::<Vec<_>>()[..2], ["1.1 Pool", "The pool"]);
    let rect = pictures(sheet)[0];
    let all = texts(sheet);
    assert!(all[0].bottom() <= rect.y0 && rect.y1 <= all[1].corner().1 && all[1].bottom() <= sheet.height - 0.8 + 1e-6, "{rect:?}");
    assert!(rect.height() > 9.0, "and takes the rest: {rect:?}");
}

#[test]
fn a_wide_picture_has_a_turned_sheet_with_the_headings_above_and_the_text_under_it() {
    let blocks =
        vec![heading(1, "Page", 1), heading(2, "Diagram", 2), picture(12.0, 6.0, true, "The page"), paragraph("Words."), picture(1.0, 1.0, true, "")];
    let sheets = on_sheets(blocks);
    assert_eq!(sheets.iter().map(|sheet| sheet.width > sheet.height).collect::<Vec<_>>(), [false, true, false, true]);
    let shown: Vec<String> = texts(&sheets[1]).iter().map(|text| text.lines.concat()).collect();
    assert_eq!(shown[..3], ["1 Page", "1.1 Diagram", "The page"]);
    assert_eq!(pictures(&sheets[1]).len(), 1);
    assert_eq!(texts(&sheets[2])[0].lines, ["Words."]);
}

#[test]
fn a_page_of_its_own_above_another_is_not_turned_with_it() {
    let sheets = on_sheets(vec![heading(1, "One", 1), heading(1, "Two", 2), picture(12.0, 6.0, true, ""), picture(12.0, 6.0, true, "")]);
    assert_eq!(sheets.iter().map(|sheet| sheet.width > sheet.height).collect::<Vec<_>>(), [false, false, true, true]);
}

#[test]
fn code_a_quotation_and_a_line_have_what_marks_them() {
    let fills = |block: Block| {
        let sheets = on_sheets(vec![block]);
        let all = sheets[0].items.iter().filter_map(|item| if let Item::Fill { rect, color } = item { Some((*rect, *color)) } else { None });
        all.collect::<Vec<_>>()
    };
    let width = 210.0 / 25.4 - 1.6;
    let [(code, shade)] = fills(text(TextKind::Code, "a\nb"))[..] else { panic!("one shade") };
    assert_eq!(shade, SHADE);
    assert!((code.width() - width).abs() < 1e-9 && (code.height() - 28.0 / 72.0 - 2.0 * CODE_PADDING).abs() < 1e-6, "{code:?}");
    let [(quote, line)] = fills(text(TextKind::Quote, "a\nb"))[..] else { panic!("one line") };
    assert_eq!(line, LINE);
    assert!((quote.width() - QUOTE_LINE).abs() < 1e-9 && (quote.height() - 28.0 / 72.0).abs() < 1e-6, "{quote:?}");
    let [(rule, _)] = fills(Block::Rule)[..] else { panic!("one line") };
    assert!((rule.width() - width).abs() < 1e-9 && rule.height() < 0.02, "{rule:?}");
}

#[test]
fn a_link_lies_over_its_words_on_the_sheet() {
    let runs = vec![Run::plain("Go to "), Run { link: Link::address("https://example.org"), ..Run::plain("the site") }];
    let sheets = on_sheets(vec![paragraph("One line."), Block::Text { kind: TextKind::Paragraph, runs }]);
    let rects = sheets[0].items.iter().find_map(|item| if let Item::Link { rects, .. } = item { Some(rects.clone()) } else { None }).unwrap();
    let all = texts(&sheets[0]);
    let (left, top) = all[1].corner();
    assert_eq!(rects.len(), 1);
    assert!((rects[0].y0 - top).abs() < 1e-9 && (rects[0].y1 - all[1].bottom()).abs() < 1e-9, "{rects:?} against {top}");
    assert!((rects[0].x1 - left - all[1].laid.size.width).abs() < 1e-9 && rects[0].x0 > left + 0.3);
}

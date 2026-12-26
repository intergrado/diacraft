use diacraft_fonts::FontDb;
use diacraft_report::{Anchor, Run as Stretch, Style as Marks};

use super::*;
use crate::prose::ProseOptions;
use crate::prose::pieces::Pieces;
use crate::test_support::words_of;

const BODY: Setting = Setting { role: Role::Body, align: Align::Left, leftward: false };

/// `runs` laid out in lines of `width` inches in the bundled faces.
fn set(runs: &[Stretch], width: f64) -> Words {
    let db = FontDb::bundled();
    let style = Style::of(&db, &ProseOptions::default());
    lay(&style, &Pieces::new("", runs, 1_000).next().unwrap(), BODY, Some(width))
}

fn linked(text: &str, to: &str) -> Stretch {
    Stretch { link: Link::address(to), ..Stretch::plain(text) }
}

fn lines(words: &Words) -> Vec<String> {
    words.laid.lines.iter().map(|line| words_of(line, &words.source)).collect()
}

#[test]
fn a_link_that_wraps_gives_a_rectangle_for_each_of_its_lines_and_none_for_the_words_before_it() {
    let runs = [Stretch::plain("Before it "), linked("the link goes on to the next line", "https://example.org/a"), Stretch::plain(" and ends.")];
    let words = set(&runs, 2.2);
    let found = words.links(&words.laid);
    let [(to, rects)] = found.as_slice() else { panic!("one link: {found:?}") };
    assert_eq!(*to, LinkTo::Address("https://example.org/a".to_owned()));
    assert_eq!(rects.len(), 2, "{:?}", lines(&words));
    let glyphs = words.laid.lines.iter().flat_map(|line| line.runs.iter().flat_map(move |run| run.glyphs.iter().map(move |glyph| (line, glyph))));
    let of_link = 10..10 + "the link goes on to the next line".chars().count();
    let (mut inside, mut outside) = (0, 0);
    for (line, glyph) in glyphs {
        let middle = kurbo::Point::new(glyph.x + glyph.advance / 2.0, (line.top + line.bottom) / 2.0);
        let held = rects.iter().any(|rect| rect.contains(middle));
        assert_eq!(held, of_link.contains(&glyph.chars.start), "the glyph of character {}", glyph.chars.start);
        if held { inside += 1 } else { outside += 1 }
    }
    assert!(inside > 20 && outside > 10, "{inside} glyphs in the link and {outside} outside it");
}

#[test]
fn a_link_of_two_styles_is_one_and_two_links_side_by_side_are_two() {
    let bold = Stretch { style: Marks { bold: true, ..Marks::default() }, ..linked("bold", "https://example.org/a") };
    let runs = [linked("a ", "https://example.org/a"), bold, linked("other", "https://example.org/b")];
    let words = set(&runs, 6.0);
    let found = words.links(&words.laid);
    assert_eq!(found.iter().map(|(_, rects)| rects.len()).collect::<Vec<_>>(), [1, 1]);
    assert!((found[0].1[0].x1 - found[1].1[0].x0).abs() < 1e-9, "the second begins where the first ends: {found:?}");
}

#[test]
fn a_link_inside_the_report_keeps_its_place() {
    let runs = [Stretch { link: Some(Link::anchor(Anchor::new("r", &[3]))), ..Stretch::plain("Pay") }];
    let words = set(&runs, 6.0);
    assert_eq!(words.links(&words.laid)[0].0, LinkTo::Anchor(Anchor::new("r", &[3])));
}

#[test]
fn a_bold_run_inside_a_sentence_stays_in_one_line_with_its_neighbours() {
    let bold = Stretch { style: Marks { bold: true, ..Marks::default() }, ..Stretch::plain("total") };
    let words = set(&[Stretch::plain("Check the "), bold, Stretch::plain(" of the order.")], 6.0);
    assert_eq!(lines(&words), ["Check the total of the order."]);
    let runs = &words.laid.lines[0].runs;
    let heavy: Vec<bool> = runs.iter().map(|run| run.embolden > 0.0 || run.face.is_bold()).collect();
    assert_eq!(heavy, [false, true, false]);
    let baseline = words.laid.lines[0].baseline;
    assert!(runs.iter().flat_map(|run| &run.glyphs).all(|glyph| (glyph.y - baseline).abs() < 1e-9), "all letters stand on one baseline");
}

#[test]
fn a_line_feed_breaks_a_line_and_one_at_the_end_does_not() {
    let words = set(&[Stretch::plain("one\ntwo\r\n"), Stretch::plain("three\n")], 6.0);
    assert_eq!(lines(&words), ["one", "two", "three"]);
    assert_eq!(words.source, "one\u{2028}two\u{2028}three");
    assert_eq!(set(&[Stretch::plain(" \n ")], 6.0).lines(), 2, "blanks and a line feed are text here");
    assert_eq!(set(&[], 6.0).lines(), 1, "an empty text takes a line");
}

#[test]
fn every_line_is_as_tall_as_the_next_whatever_its_letters() {
    let code = Stretch { style: Marks { code: true, ..Marks::default() }, ..Stretch::plain("code\n") };
    let words = set(&[Stretch::plain("text\n"), code, Stretch::plain("\n\u{645}\u{631}\u{62d}\u{628}\u{627}")], 6.0);
    let heights: Vec<f64> = words.laid.lines.iter().map(|line| line.height * 72.0).collect();
    assert!(heights.len() == 4 && heights.iter().all(|height| (height - 14.0).abs() < 1e-9), "{heights:?}");
}

#[test]
fn a_part_holds_its_lines_where_they_were_and_what_was_said_goes_with_the_first() {
    let mut words = set(&[Stretch::plain("one\ntwo\nthree")], 6.0);
    words.laid.notes = vec![diacraft_text::Note::MarksCut];
    let part = words.part(1..9).unwrap();
    assert_eq!(part.lines.iter().map(|line| words_of(line, &words.source)).collect::<Vec<_>>(), ["two", "three"]);
    assert_eq!(part.lines[0].top, words.laid.lines[1].top);
    assert!((part.size.height * 72.0 - 28.0).abs() < 1e-9);
    assert_eq!((part.notes.len(), words.part(0..1).unwrap().notes.len()), (0, 1));
    assert!(words.part(3..9).is_none());
}

#[test]
fn a_text_reads_as_its_first_letter_does() {
    let leftward = |text: &str| reads_leftward(&Pieces::new("1.2 ", &[Stretch::plain(text)], 1_000).next().unwrap());
    assert!(leftward("\u{645}\u{631}\u{62d}\u{628}\u{627} DiaCraft"), "Arabic after a number");
    assert!(!leftward("DiaCraft \u{645}\u{631}\u{62d}\u{628}\u{627}"));
    assert!(!leftward("1 / 2"), "a text without a letter");
}

#[test]
fn a_line_that_is_too_long_ends_with_an_ellipsis_inside_its_room() {
    let db = FontDb::bundled();
    let style = Style::of(&db, &ProseOptions::default());
    let short = one_line(&style, "Check the\norder", Role::Body, 2.0);
    assert_eq!((short.source.as_str(), short.lines()), ("Check the order", 1));
    let long = one_line(&style, &"Check the order and the customer ".repeat(100), Role::Body, 2.0);
    assert!(long.source.starts_with("Check the") && long.source.ends_with('\u{2026}'), "{}", long.source);
    assert_eq!(long.lines(), 1);
    assert!(long.width() <= 2.0 && long.width() > 1.7, "{} inches", long.width());
    assert_eq!(one_line(&style, "Check", Role::Body, 0.01).source, "\u{2026}", "no room but for the sign that something was cut");
}

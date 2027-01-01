use std::sync::Arc;

use diacraft_doc::{OdfLinkPlace, OdfLinks, OdfParagraph, OdfRun, OdfText, RawAttrs, RawElement, Text, TextPart, stamp_characters};

use super::*;

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// A text of `parts` with a link round the characters `from..to` of the paragraph `at`, as a reader left it.
fn linked(parts: Vec<TextPart>, at: u32, (from, to): (u32, u32)) -> Text {
    let attrs = RawAttrs::from_pairs([("xlink:href", "https://example.org/")]);
    let link = RawElement { name: Arc::from("text:a"), attrs, children: Vec::new() };
    let run = OdfRun { from: 0, to: 1, element: Some(Arc::new(link)), ..OdfRun::default() };
    let mut text = Text { parts, ..Text::default() };
    let places = vec![OdfLinkPlace { paragraph: 0, run: 0, at, from, to }];
    let list = OdfLinks { characters: stamp_characters(&text), lost: 0, places };
    text.ext.make_mut().odf =
        OdfText { paragraphs: vec![OdfParagraph { runs: vec![run], ..OdfParagraph::default() }], links: Some(Arc::new(list)), ..OdfText::default() };
    text
}

#[test]
fn a_character_inside_a_link_is_covered_and_one_outside_is_not() {
    let text = linked(vec![chars("see the page")], 0, (4, 7));
    assert!(covers(&text, 4, 5));
    assert!(covers(&text, 6, 7));
    assert!(!covers(&text, 3, 4));
    assert!(!covers(&text, 7, 8));
    assert!(covers(&text, 0, 12));
}

#[test]
fn a_field_before_a_link_counts_in_the_paragraph_but_not_for_the_editor() {
    // The paragraph is `a XYlink`; the editor shows `a link`.
    let parts = vec![chars("a "), TextPart::Fld { ix: 0, text: Arc::from("XY") }, chars("link")];
    let text = linked(parts, 0, (4, 8));
    assert!(covers(&text, 2, 3));
    assert!(covers(&text, 5, 6));
    assert!(!covers(&text, 1, 2));
    assert!(!covers(&text, 6, 7));
}

#[test]
fn a_link_stands_in_its_own_paragraph() {
    let text = linked(vec![chars("ab\ncd")], 1, (0, 2));
    assert!(covers(&text, 3, 4));
    assert!(covers(&text, 4, 5));
    assert!(!covers(&text, 0, 2));
    assert!(!covers(&text, 2, 3));
}

#[test]
fn a_text_with_no_link_covers_nothing() {
    let text = Text { parts: vec![chars("plain")], ..Text::default() };
    assert!(!covers(&text, 0, 5));
}

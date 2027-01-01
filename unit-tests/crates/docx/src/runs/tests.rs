use diacraft_report::{Anchor, Link, Outline, Report};

use super::*;

fn none() -> Bookmarks {
    Bookmarks::of(&Report::default(), &Outline::default())
}

#[test]
fn line_ends_are_line_feeds_and_control_characters_are_left_out() {
    assert_eq!(clean("a\r\nb\rc\u{c}d\te\u{0}\u{e}f\ng"), "a\nb\ncd\tef\ng");
}

#[test]
fn an_address_is_an_underlined_link() {
    let run = Run { link: Link::address("https://example.org/"), ..Run::plain("here") };
    let spans = inlines(&[Run::plain(""), run], Look::default(), &none());
    let [Inline::Text(words, fmt)] = spans.as_slice() else { panic!("{spans:?}") };
    assert_eq!(words, "here");
    assert_eq!(fmt.link.as_deref(), Some("https://example.org/"));
    assert!(fmt.underline && fmt.color == Some(LINK));
}

#[test]
fn a_link_to_no_heading_keeps_its_words_and_no_link() {
    let run = Run { link: Some(Link::anchor(Anchor::new("r", &[9]))), ..Run::plain("there") };
    let spans = inlines(&[run], Look { bold: true, size: Some(13.0) }, &none());
    let [Inline::Text(words, fmt)] = spans.as_slice() else { panic!("{spans:?}") };
    assert_eq!(words, "there");
    assert!(fmt.link.is_none() && !fmt.underline && fmt.color.is_none());
    assert!(fmt.bold && fmt.size == Some(13.0));
}

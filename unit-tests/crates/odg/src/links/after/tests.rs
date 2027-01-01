use diacraft_doc::TextPart;

use super::super::tests::{found, listing, text};
use super::*;

/// The text that `text` is once its characters are `now`, with the links as the edit settles them.
fn edited(text: &Text, now: &str) -> Text {
    let mut next = text.clone();
    next.parts = vec![TextPart::Chars(Arc::from(now))];
    let links = links_after(text, &next, &mut 0);
    next.ext.make_mut().odf.links = links;
    next
}

/// The links of `text` by name, each with the characters it stands round.
fn shown(text: &Text) -> Vec<String> {
    let model = model_paragraphs(text, &mut 0).unwrap();
    let of = |(name, paragraph, from, to): (String, usize, usize, usize)| {
        format!("{name}@{paragraph}:{}", model.paras[paragraph].chars.chars().skip(from).take(to - from).collect::<String>())
    };
    found(text).into_iter().map(of).collect()
}

fn list(text: &Text) -> Option<&OdfLinks> {
    text.ext.get().unwrap().odf.links.as_deref()
}

/// One text and one edit after another, with the links that stand after each. What leaves the file's paragraphs as they were leaves no list.
#[test]
fn the_links_follow_each_edit() {
    let read = text(&[("See this page first", &[(4, 13)]), ("two now", &[(0, 3)])], "See this page first\ntwo now");
    assert_eq!(links_after(&read, &read, &mut 0), None);
    let before = edited(&read, "Now see this page first\ntwo now");
    assert_eq!(shown(&before), ["0.0@0:this page", "1.0@1:two"]);
    let after = edited(&before, "Now see this page last\ntwo now");
    assert_eq!(shown(&after), ["0.0@0:this page", "1.0@1:two"]);
    let inside = edited(&after, "Now see this good page last\ntwo now");
    assert_eq!(shown(&inside), ["0.0@0:this good page", "1.0@1:two"]);
    let divided = edited(&inside, "Now see this good\n page last\ntwo now");
    assert_eq!(shown(&divided), ["0.0@0:this good", "0.0@1: page", "1.0@2:two"]);
    let joined = edited(&divided, "Now see this good page last\ntwo now");
    assert_eq!(list(&joined), list(&inside), "the parts are one link again");
    let back = edited(&joined, "See this page first\ntwo now");
    assert_eq!(list(&back), None, "a text that is what was read holds no list");
}

/// What is typed for a line break that divided a link is inside the link, and so is what is typed for letters on both sides of the break. Only an edit that reaches out of the link leaves its parts.
#[test]
fn what_is_typed_for_a_line_break_in_a_link_is_of_the_link() {
    let read = text(&[("See this page first", &[(4, 13)]), ("two now", &[(0, 3)])], "See this page first\ntwo now");
    let divided = edited(&read, "See this\npage first\ntwo now");
    assert_eq!(shown(&divided), ["0.0@0:this", "0.0@1:page", "1.0@2:two"]);
    for (now, link) in [
        ("See this web page first\ntwo now", "this web page"),
        ("See this-page first\ntwo now", "this-page"),
        ("See thispage first\ntwo now", "thispage"),
        ("See thorge first\ntwo now", "thorge"),
    ] {
        assert_eq!(shown(&edited(&divided, now)), [format!("0.0@0:{link}"), "1.0@1:two".to_owned()], "{now:?}");
    }
    let again = edited(&divided, "See this page first\ntwo now");
    assert_eq!(list(&again), None, "the space typed again: the text is what was read");
    let thrice = edited(&divided, "See this\n\npa\nge first\ntwo now");
    assert_eq!(shown(&thrice), ["0.0@0:this", "0.0@2:pa", "0.0@3:ge", "1.0@4:two"]);
    assert_eq!(shown(&edited(&thrice, "See this home page first\ntwo now")), ["0.0@0:this home page", "1.0@1:two"]);
    assert_eq!(shown(&edited(&divided, "See that\npage first\ntwo now")), ["0.0@0:that", "0.0@1:page", "1.0@2:two"], "the break is there still");
    assert_eq!(shown(&edited(&divided, "See this and that\ntwo now")), ["0.0@0:this", "1.0@1:two"], "the edit goes on after the link");
}

/// A letter typed and taken away gives everything back, also where it took the link with it for a while.
#[test]
fn what_is_typed_and_taken_away_leaves_no_list() {
    let read = text(&[("See this page", &[(4, 13)])], "See this page");
    assert_eq!(list(&edited(&edited(&read, "See this pages"), "See this page")), None);
    let without = edited(&read, "See");
    assert_eq!((shown(&without), list(&without).unwrap().lost), (vec![], 0));
    assert_eq!(list(&edited(&without, "See this page")), None);
}

/// A link whose characters were taken out is no lost one; one whose text was replaced is, until its words are there again.
#[test]
fn what_is_lost_is_counted() {
    let read = text(&[("See this page", &[(4, 13)]), ("two", &[(0, 3)])], "See this page\ntwo");
    let gone = edited(&read, "See this page");
    assert_eq!((shown(&gone), list(&gone).unwrap().lost), (vec!["0.0@0:this page".to_owned()], 0));
    let replaced = edited(&read, "Other words\nof another text");
    assert_eq!((shown(&replaced), list(&replaced).unwrap().lost), (vec![], 2));
    let still = edited(&replaced, "Other words\nof another text yet");
    assert_eq!(list(&still).unwrap().lost, 2);
    let half = edited(&still, "See this page\nof another text yet");
    assert_eq!((shown(&half), list(&half).unwrap().lost), (vec!["0.0@0:this page".to_owned()], 1));
}

/// Two paragraphs of the same words with another link each: taking the first out leaves the link of the second.
#[test]
fn a_paragraph_of_the_same_words_keeps_its_own_link() {
    let read = text(&[("here", &[(0, 4)]), ("and", &[]), ("here", &[(0, 4)])], "here\nand\nhere");
    let left = edited(&read, "and\nhere");
    assert_eq!(shown(&left), ["2.0@1:here"]);
    let typed = edited(&read, "here\nhere");
    assert_eq!(shown(&typed), ["0.0@0:here", "2.0@1:here"]);
}

/// A list made for the characters that the text has is left as it is, and so is one of a text whose markup is not that of the text before.
#[test]
fn what_is_settled_is_left() {
    let of = |now: &str| text(&[("one two", &[(0, 3)])], now);
    let listed = listing(of("one or two"), 0, &[(0, 0, 0, 0, 3)]);
    assert_eq!(links_after(&of("one two"), &listed, &mut 0).as_deref(), list(&listed));
    let other = text(&[("other", &[(0, 5)])], "one two");
    let mut next = listed.clone();
    next.parts = vec![TextPart::Chars(Arc::from("one of two"))];
    assert_eq!(links_after(&other, &next, &mut 0).as_deref(), list(&next));
    assert_eq!(links_after(&other, &Text::default(), &mut 0), None);
}

/// The steps are linear in the text and its links.
#[test]
fn an_edit_of_a_text_of_many_links_takes_linear_steps() {
    let steps = |words: usize| {
        let characters = "link word ".repeat(words);
        let links: Vec<(u32, u32)> = (0..words).map(|n| (u32::try_from(n * 10).unwrap(), u32::try_from(n * 10 + 4).unwrap())).collect();
        let read = text(&[(&characters, &links)], &characters);
        let mut next = read.clone();
        next.parts = vec![TextPart::Chars(Arc::from(format!("x{characters}")))];
        let mut steps = 0;
        let list = links_after(&read, &next, &mut steps).unwrap();
        assert_eq!(list.places.len(), words);
        steps
    };
    let (few, many) = (steps(1_000), steps(10_000));
    assert!(many <= few * 11, "{few} steps for 1,000 links, {many} for 10,000");
}

//! How many steps a text takes to be matched with the reasons of a catalog.

use super::*;

/// The steps of `text` with the row whose English is `source`; `None` when the row has one way for each place of its words.
fn steps(source: &str, text: &str) -> Option<usize> {
    Branching::of(source).map(|row| row.steps(text))
}

/// Whether `text` takes at most [`MAX_REASON_STEPS`] to match.
fn is_bounded(messages: &Messages, text: &str) -> bool {
    messages.steps(text) <= MAX_REASON_STEPS
}

#[test]
fn a_row_with_one_piece_of_words_after_its_places_is_not_counted() {
    assert_eq!(steps("the page is gone", "x"), None);
    assert_eq!(steps("no page is called {name}", "x"), None);
    assert_eq!(steps("the page {name} is gone", "x"), None);
}

#[test]
fn the_steps_are_the_ways_to_part_a_text_among_the_places() {
    let row = "not moved: {a}, {b}, {c}";
    assert_eq!(steps(row, "not moved: x, y, z"), Some(2 + 4));
    assert_eq!(steps(row, "moved: x, y, z"), Some(0), "the text does not begin as the row does");
    assert_eq!(steps(row, "not moved: x"), Some(0));
    assert_eq!(steps("{a}--{b}--{c}", "----"), Some(3 + 9), "words that lie over each other are tried too");
}

#[test]
fn a_brace_written_twice_is_a_brace_of_the_words() {
    assert_eq!(steps("{a} {{ {b} }} is gone", "x { y } is gone"), Some(1 + 1));
}

#[test]
fn a_text_that_repeats_the_words_of_a_row_with_many_places_is_past_the_steps() {
    let messages = Messages::read("de", "\tPage\tSeite\n@msg\tnot moved: {a}, {b}, {c}, {d}\tnicht bewegt: {a}, {b}, {c}, {d}\n");
    let repeated = |times: usize| format!("not moved: x{}", ", x".repeat(times));
    assert!(is_bounded(&messages, &repeated(20)));
    assert!(!is_bounded(&messages, &repeated(200)));
    assert!(is_bounded(&messages, &repeated(2_000)), "a text this long is looked up by an exact row alone");
}

#[test]
fn both_forms_of_a_count_are_counted() {
    let row = "@msgplural\t{n} of {a}, {b}, {c} is gone|{n} of {a}, {b}, {c} are gone\tx {n} {a} {b} {c}|y {n} {a} {b} {c}\n";
    let messages = Messages::read("de", row);
    assert!(messages.branching.get().is_none(), "nothing is read before the first lookup");
    assert!(is_bounded(&messages, "2 of a, b, c are gone"));
    assert_eq!(messages.branching.get().map(Vec::len), Some(2));
}

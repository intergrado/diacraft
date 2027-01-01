use super::*;
use crate::autocorrect::Quotes;

const MARKS: Quotes = Quotes { open: '“', close: '”', open_inner: '‘', close_inner: '’', after_open: None, before_close: None };

fn draft(before: &str, paragraph_start: bool) -> Draft {
    Draft::of(&Typed { before, after: "", paragraph_start, language: "en-US", quotes: MARKS }).expect("a character was typed")
}

fn text(draft: &Draft) -> String {
    draft.text().iter().collect()
}

#[test]
fn a_draft_that_nothing_changed_gives_no_fix() {
    assert_eq!(draft("the ", true).into_fix(), None);
    assert!(Draft::of(&Typed { before: "", after: "x", paragraph_start: true, language: "en-US", quotes: MARKS }).is_none(), "nothing was typed");
}

#[test]
fn a_fix_holds_the_least_change_and_makes_the_text_of_the_draft() {
    let mut changed = draft("so teh ", true);
    changed.replace(3..6, "the");
    assert_eq!(text(&changed), "so the ");
    let fix = changed.into_fix().expect("a fix");
    assert_eq!(fix, Fix { from: 4, to: 6, text: "he".into(), superscript: None }, "the letter that stays is no part of it");
    assert_eq!(fix.applied_to("so teh "), "so the ");
}

#[test]
fn two_changes_give_one_fix_from_the_first_to_the_last() {
    let mut changed = draft("teh ", true);
    changed.replace(0..3, "the");
    changed.replace(0..1, "T");
    assert_eq!(changed.into_fix(), Some(Fix { from: 0, to: 3, text: "The".into(), superscript: None }));
}

#[test]
fn a_change_moves_the_end_and_the_raised_letters_after_it() {
    let mut changed = draft("a -- 1st ", true);
    changed.raise(6..8);
    changed.replace(2..4, "–");
    assert_eq!(changed.end(), 7);
    assert_eq!(changed.typed_text(), [' ']);
    assert_eq!(changed.into_fix(), Some(Fix { from: 2, to: 4, text: "–".into(), superscript: Some((5, 7)) }));
}

#[test]
fn letters_that_are_only_raised_are_the_text_of_the_fix() {
    let mut changed = draft("1st ", true);
    changed.raise(1..3);
    let fix = changed.into_fix().expect("a fix");
    assert_eq!(fix, Fix { from: 1, to: 3, text: "st".into(), superscript: Some((1, 3)) });
    assert_eq!(fix.applied_to("1st "), "1st ");
}

#[test]
fn a_range_outside_the_text_changes_nothing() {
    let mut same = draft("ab ", true);
    for (start, end) in [(2, 9), (9, 9), (2, 1)] {
        same.replace(start..end, "x");
    }
    assert_eq!(text(&same), "ab ");
}

#[test]
fn a_long_text_is_cut_and_its_fix_counts_from_the_start_of_the_whole() {
    let long = format!("{}teh ", "é ".repeat(MAX_BEFORE_CHARS));
    let mut cut = draft(&long, true);
    assert_eq!(cut.text().len(), MAX_BEFORE_CHARS);
    assert!(!cut.opens_paragraph(), "its start is not in it");
    let end = cut.end();
    cut.replace(end - 3..end, "the");
    let fix = cut.into_fix().expect("a fix");
    assert_eq!(fix.applied_to(&long), format!("{}the ", "é ".repeat(MAX_BEFORE_CHARS)));
}

#[test]
fn a_word_begins_after_a_space_a_bracket_a_dash_and_an_opening_mark_but_not_after_an_apostrophe() {
    for (before, at, begins) in [
        ("word ", 0, true),
        ("a word ", 2, true),
        ("(word ", 1, true),
        ("a–word ", 2, true),
        ("“word ", 1, true),
        ("‘“word ", 2, true),
        ("don’t ", 4, false),
        ("a.b ", 2, false),
        ("a/b ", 2, false),
    ] {
        assert_eq!(draft(before, true).begins_word(at), begins, "{before:?} {at}");
    }
    assert!(!draft("word ", false).begins_word(0), "the word may begin before the text given");
    assert!(!draft("“word ", false).begins_word(1), "and so may the one before the mark");
}

#[test]
fn the_word_at_the_end_is_its_letters() {
    for (before, start) in [("a word ", 2), ("a1b ", 2), ("don’t ", 4), ("12 ", 2), ("e\u{301}te\u{301} ", 0), (" ", 0)] {
        assert_eq!(draft(before, true).word_start(), start, "{before:?}");
    }
}

use super::*;

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

fn field() -> TextPart {
    TextPart::Fld { ix: 0, text: Arc::from("7") }
}

/// The words of `parts`, and the whole text once an edit has made them `made`.
#[track_caller]
fn check(parts: Vec<TextPart>, words: Vec<TextPart>, made: Vec<TextPart>, whole: Vec<TextPart>) {
    let ends = TextEnd::of(&parts);
    assert_eq!(ends.words, words);
    assert_eq!(ends.around(made), whole);
}

#[test]
fn the_last_line_feed_is_no_word_and_stays_through_an_edit() {
    check(vec![chars("one\n")], vec![chars("one")], vec![chars("two")], vec![chars("two\n")]);
    check(vec![chars("one\n\n")], vec![chars("one\n")], vec![chars("one\nx")], vec![chars("one\nx\n")]);
}

#[test]
fn a_mark_in_a_run_of_its_own_keeps_its_marker_and_what_is_behind_it() {
    let (first, second) = (TextPart::Cp(0), TextPart::Cp(1));
    let parts = vec![first.clone(), chars("one"), second.clone(), chars("\n"), TextPart::Cp(2)];
    let made = vec![first.clone(), chars("onex"), second.clone()];
    let whole = vec![first.clone(), chars("onex"), second.clone(), chars("\n"), TextPart::Cp(2)];
    check(parts, vec![first, chars("one"), second], made, whole);
}

#[test]
fn a_text_that_an_edit_ends_with_a_line_feed_gets_a_mark_behind_it() {
    check(vec![chars("one")], vec![chars("one")], vec![chars("one\n")], vec![chars("one\n\n")]);
    check(vec![chars("one")], vec![chars("one")], vec![chars("onex")], vec![chars("onex")]);
}

#[test]
fn a_text_of_which_nothing_is_left_has_no_mark_and_a_field_ends_a_text_as_a_letter_does() {
    check(vec![TextPart::Cp(0), chars("one\n")], vec![TextPart::Cp(0), chars("one")], vec![TextPart::Cp(0)], vec![TextPart::Cp(0)]);
    check(vec![field(), chars("\n")], vec![field()], vec![field()], vec![field(), chars("\n")]);
    check(vec![chars("one\n"), field()], vec![chars("one\n"), field()], vec![chars("one\nx"), field()], vec![chars("one\nx"), field()]);
}

#[test]
fn the_place_behind_the_mark_is_the_one_before_it() {
    let marked = TextEnd::of(&[chars("one\n")]);
    assert_eq!([0, 3, 4, 5].map(|at| marked.place(at)), [0, 3, 3, 5]);
    assert_eq!(TextEnd::of(&[chars("one")]).place(4), 4, "a text without a mark");
    assert_eq!((lengths(&[chars("one\n")]), lengths(&[chars("one")]), lengths(&[chars("\n")])), ((3, 4), (3, 3), (0, 1)));
}

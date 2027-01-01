use super::super::Typed;
use super::*;

fn fix(from: usize, to: usize, text: &str, superscript: Option<(usize, usize)>) -> Fix {
    Fix { from, to, text: text.to_owned(), superscript }
}

/// The text `text`, typed in an empty box, and its correction `fix`, asked for by the last letter.
fn corrected(text: &str, fix: &Fix) -> Option<Correction> {
    let mut typed = Typed::of("");
    let count = text.chars().count();
    typed.follow(text, Some(count));
    let before = State { text: Arc::from(text), pieces: typed.pieces.clone() };
    Correction::of(before, fix, count, Letter::New(count))
}

/// `state` with the letters `start..end` gone and `count` letters in their place, numbered from 100.
fn changed(state: &State, start: usize, end: usize, count: usize) -> State {
    let text: String = state.text.chars().take(start).chain(std::iter::repeat_n('x', count)).chain(state.text.chars().skip(end)).collect();
    State { text: Arc::from(text), pieces: replaced(&state.pieces, Stretch { start, end, count }, Letter::New(100)) }
}

#[test]
fn a_correction_is_in_force_until_one_of_its_letters_changes() {
    let correction = corrected("a teh ", &fix(2, 5, "The", None)).unwrap();
    let after = &correction.after;
    assert_eq!((&*correction.before.text, &*after.text), ("a teh ", "a The "));
    assert!(correction.stands_in(after) && !correction.stands_in(&correction.before));
    for (start, end, count, stands) in [(0, 0, 1, true), (0, 2, 0, true), (2, 2, 1, true), (5, 5, 1, true), (5, 6, 0, true)] {
        assert_eq!(correction.stands_in(&changed(after, start, end, count)), stands, "beside it: {start}..{end} by {count}");
    }
    for (start, end, count) in [(2, 3, 1), (3, 3, 1), (4, 5, 0), (0, 6, 0)] {
        assert!(!correction.stands_in(&changed(after, start, end, count)), "in it: {start}..{end} by {count}");
    }
}

#[test]
fn letters_raised_are_in_force_while_they_are_raised() {
    let correction = corrected("1st ", &fix(1, 3, "st", Some((1, 3)))).unwrap();
    assert!(correction.only_raises());
    assert!(correction.stands_in(&correction.after) && !correction.stands_in(&correction.before));
    let raised: Vec<(usize, bool)> = correction.after.pieces.iter().map(|piece| (piece.count, piece.format.is_some())).collect();
    assert_eq!(raised, [(1, false), (2, true), (1, false)]);
    // One that changes letters and raises some is in force with them all.
    let correction = corrected("1ST ", &fix(1, 3, "st", Some((1, 3)))).unwrap();
    assert!(!correction.only_raises());
    assert!(!correction.stands_in(&changed(&correction.after, 2, 3, 1)));
}

/// A correction that puts nothing in the text is known by the character that asked for it.
#[test]
fn a_correction_that_only_takes_letters_out_stands_with_the_character_behind_them() {
    let correction = corrected("a uh ", &fix(1, 4, "", None)).unwrap();
    assert_eq!(&*correction.after.text, "a ");
    assert!(correction.stands_in(&correction.after));
    assert!(!correction.stands_in(&changed(&correction.after, 1, 2, 0)));
}

#[test]
fn a_correction_that_changes_nothing_is_none() {
    assert!(corrected("The ", &fix(0, 3, "The", None)).is_none());
}

/// The word is the letters themselves: another word that reads the same is not it.
#[test]
fn the_same_word_corrected_again_is_known() {
    let first = corrected("a teh ", &fix(2, 5, "The", None)).unwrap();
    // The space goes and a comma comes: the letters of the word are the same ones.
    let typed_again = State { text: Arc::from("a teh,"), ..changed(&first.before, 5, 6, 1) };
    let again = |before: State, fix: &Fix| Correction::of(before, fix, 6, Letter::New(200)).unwrap();
    assert!(again(typed_again, &fix(2, 5, "The", None)).is_again(&first));
    assert!(!again(first.before.clone(), &fix(2, 5, "Tea", None)).is_again(&first), "another correction");
    let retyped = State { text: Arc::from("a teh "), ..changed(&first.before, 4, 5, 1) };
    assert!(!again(retyped, &fix(2, 5, "The", None)).is_again(&first), "a letter of it was typed again");
    // A quotation mark is asked for by itself: there is no word to know it by.
    let quote = corrected("\"", &fix(0, 1, "\u{201c}", None)).unwrap();
    assert!(!quote.is_again(&quote));
}

/// The first letter of a sentence is a correction of the whole word up to the caret.
#[test]
fn a_word_is_known_from_its_first_letter_to_the_character_that_asked() {
    let first = corrected("the ", &fix(0, 1, "T", None)).unwrap();
    let longer = State { text: Arc::from("they "), ..changed(&first.before, 3, 3, 1) };
    let correction = Correction::of(longer, &fix(0, 1, "T", None), 5, Letter::New(200)).unwrap();
    assert!(!correction.is_again(&first));
}

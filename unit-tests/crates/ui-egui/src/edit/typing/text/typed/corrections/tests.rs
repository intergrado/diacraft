use diacraft_engine::draw::RangeFormat;
use diacraft_engine::formatting::{Position, TextFormat};

use super::super::tests::{Dice, changed};
use super::super::{Changes, with_letters};
use super::*;
use crate::edit::typing::text::storable;

/// The letters of a text, and whether each is raised.
type Letters = Vec<(char, bool)>;

fn fix(from: usize, to: usize, text: &str) -> Fix {
    Fix { from, to, text: text.to_owned(), superscript: None }
}

/// The correction of the ordinal whose two letters stand at `at`, which are `letters`.
fn ordinal(at: usize, letters: &str) -> Fix {
    Fix { from: at, to: at + 2, text: letters.to_owned(), superscript: Some((at, at + 2)) }
}

/// Types `text` at the end.
fn type_on(typed: &mut Typed, text: &str) {
    let now = format!("{}{text}", typed.text());
    typed.follow(&now, Some(now.chars().count()));
}

/// The box of `texts`, typed one after the other, with each word corrected that `fix` is given for.
fn typed_with(original: &str, texts: &[(&str, Option<Fix>)]) -> Typed {
    let mut typed = Typed::of(original);
    for (text, fix) in texts {
        type_on(&mut typed, text);
        if let Some(fix) = fix {
            assert!(typed.correct(fix, typed.text().chars().count()), "{text:?}");
        }
    }
    typed
}

/// `letters` with `changes` made to them as the engine does it: letters put in have the format of the first they go in place of, else of the one before them, else of the first there is.
fn make(letters: &mut Letters, changes: &Changes) {
    let shown: String = letters.iter().map(|(letter, _)| letter).collect();
    assert!(changes.are_of(&shown), "a step begins with the text the one before it leaves: {shown:?}");
    let (edits, formats) = changes.on(&shown);
    for edit in edits.iter().rev() {
        let home = if edit.start < edit.end { edit.start } else { edit.start.saturating_sub(1) };
        let raised = letters.get(home).is_some_and(|(_, raised)| *raised);
        drop(letters.splice(edit.start..edit.end, edit.text.chars().map(|letter| (letter, raised))));
    }
    for RangeFormat { start, end, format } in formats {
        for (_, raised) in &mut letters[*start..*end] {
            *raised = format.position == Some(Position::Superscript);
        }
    }
}

/// The letters of the box as a file holds them.
fn letters_of(typed: &Typed) -> Letters {
    let state = typed.state().stored();
    let raised = state.pieces.iter().flat_map(|piece| std::iter::repeat_n(piece.format.is_some(), piece.count));
    state.text.chars().zip(raised).collect()
}

fn plain(text: &str) -> Letters {
    text.chars().map(|letter| (letter, false)).collect()
}

/// The text after each step of the edit, and whether the step is a correction.
fn texts(typed: &Typed) -> Vec<(bool, String)> {
    let mut letters = plain(&typed.original);
    let mut out = Vec::new();
    for step in typed.steps() {
        make(&mut letters, &step.changes);
        out.push((step.corrects, letters.iter().map(|(letter, _)| letter).collect()));
    }
    out
}

fn steps(list: &[(bool, &str)]) -> Vec<(bool, String)> {
    list.iter().map(|(corrects, text)| (*corrects, (*text).to_owned())).collect()
}

/// The ranges that are raised.
fn raised(typed: &Typed) -> Vec<(usize, usize)> {
    typed.changes().formats().iter().map(|range| (range.start, range.end)).collect()
}

// ---- the steps -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn each_correction_is_a_step_above_what_was_typed_before_it() {
    let mut typed = typed_with("", &[("teh ", Some(fix(0, 3, "The"))), ("adn ", Some(fix(4, 7, "and")))]);
    let mut expected = steps(&[(false, "teh "), (true, "The "), (false, "The adn "), (true, "The and ")]);
    assert_eq!(texts(&typed), expected);
    type_on(&mut typed, "x");
    expected.push((false, "The and x".to_owned()));
    assert_eq!(texts(&typed), expected);
}

#[test]
fn with_nothing_corrected_there_are_no_steps_of_their_own() {
    assert!(typed_with("old ", &[("text ", None)]).steps().is_empty());
}

#[test]
fn two_corrections_at_one_character_are_two_steps() {
    let mut typed = typed_with("", &[("1st teh ", Some(fix(4, 7, "the")))]);
    assert!(typed.correct(&ordinal(1, "st"), 4));
    assert_eq!(texts(&typed), steps(&[(false, "1st teh "), (true, "1st the "), (true, "1st the ")]));
}

#[test]
fn a_correction_changed_since_is_what_the_person_typed() {
    let mut typed = typed_with("", &[("teh ", Some(fix(0, 3, "The"))), ("adn ", Some(fix(4, 7, "and")))]);
    typed.follow("Them and ", Some(4));
    assert_eq!(texts(&typed).len(), 5, "a letter behind the word is not in it");
    typed.follow("Tem and ", Some(1));
    assert_eq!(texts(&typed), steps(&[(false, "The adn "), (true, "The and "), (false, "Tem and ")]));
    typed.follow("Tem nd ", Some(4));
    assert!(typed.steps().is_empty());
}

#[test]
fn the_oldest_correction_past_the_most_is_sent_as_typed() {
    let mut typed = Typed::of("");
    for count in 0..=MOST_CORRECTIONS {
        type_on(&mut typed, "a ");
        assert!(typed.correct(&fix(2 * count, 2 * count + 1, "b"), 2 * count + 2));
    }
    let texts = texts(&typed);
    assert_eq!(texts.len(), 2 * MOST_CORRECTIONS);
    assert_eq!(texts[0], (false, "b a ".to_owned()), "the first word is as it was corrected");
    assert_eq!(texts.last().unwrap().1, typed.text());
}

/// A letter put before a bold one would come out bold: the edit is then one step, which says the format of every letter.
#[test]
fn an_edit_the_steps_would_format_otherwise_is_one_step() {
    let bold = TextFormat { bold: Some(true), ..TextFormat::default() };
    let mut typed = typed_with("", &[("x", None)]);
    typed.format_letters(0, 1, &bold);
    typed.follow("x teh ", Some(6));
    typed.pieces = with_letters(&typed.pieces, 1, 6, |piece| piece.with(None));
    typed.refresh();
    assert!(typed.correct(&fix(2, 5, "the"), 6));
    assert_eq!(typed.steps().len(), 2);
    typed.follow("yx the ", Some(1));
    assert!(typed.steps().is_empty());
}

// ---- taken back ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_correction_taken_back_is_not_made_again_until_the_word_changes() {
    let mut typed = typed_with("", &[("teh ", Some(fix(0, 3, "The")))]);
    typed.step("teh ", true);
    typed.settle(Some(4));
    assert!(typed.steps().is_empty());
    typed.follow("teh", Some(3));
    typed.follow("teh,", Some(4));
    assert!(!typed.correct(&fix(0, 3, "The"), 4), "the same letters");
    assert_eq!(typed.text(), "teh,");
    typed.follow("te,", Some(2));
    typed.follow("teh,", Some(3));
    assert!(typed.correct(&fix(0, 3, "The"), 4), "a letter of it is another");
}

/// The box shows a text from long ago: the correction it was made of is known however many letters came since.
#[test]
fn a_correction_is_taken_back_after_any_number_of_letters() {
    let mut typed = typed_with("", &[("teh ", Some(fix(0, 3, "The")))]);
    for _ in 0..300 {
        type_on(&mut typed, "x");
    }
    for (text, count) in [("The ", 2), ("teh ", 0), ("The ", 2)] {
        typed.step(text, true);
        typed.settle(Some(4));
        assert_eq!(typed.steps().len(), count, "{text:?}");
    }
}

#[test]
fn letters_are_raised_lowered_and_raised_again() {
    let mut typed = typed_with("the ", &[("1st ", Some(ordinal(5, "st")))]);
    assert_eq!((typed.text(), raised(&typed)), ("the 1st ", vec![(5, 7)]));
    assert!(!typed.raise_again(), "nothing was taken back");
    assert!(typed.lower());
    assert_eq!((typed.text(), raised(&typed)), ("the 1st ", vec![]));
    assert!(!typed.lower() && !typed.correct(&ordinal(5, "st"), 8), "it stays as the person has it");
    assert!(typed.raise_again());
    assert_eq!(raised(&typed), [(5, 7)]);
    // Something typed since is taken back first, by the box itself.
    type_on(&mut typed, "x");
    assert!(!typed.lower());
}

/// The letters of the shape itself can be raised, and the text is then another though it reads the same.
#[test]
fn a_letter_of_the_shape_that_is_raised_is_a_change() {
    let mut typed = typed_with("1st", &[(" ", Some(ordinal(1, "st")))]);
    typed.follow("1st", Some(3));
    assert!(typed.changed());
    assert_eq!((typed.changes().on("1st").0.len(), raised(&typed)), (0, vec![(1, 3)]));
}

// ---- any edit ------------------------------------------------------------------------------------------------------------------------------

/// One thing that happens in the box: letters typed or taken out, a correction, or a text of before brought back.
fn happens(dice: &mut Dice, typed: &mut Typed, alphabet: &str, texts: &[String]) {
    let count = typed.text().chars().count();
    match dice.up_to(5) {
        0 => {
            typed.step(&texts[dice.up_to(texts.len() - 1)], true);
            typed.settle(None);
        }
        1 | 2 if count > 0 => {
            let caret = 1 + dice.up_to(count - 1);
            let to = dice.up_to(caret);
            let from = dice.up_to(to);
            let text = dice.word("XYZ", 2);
            let end = from + text.chars().count();
            let superscript = (dice.up_to(1) == 0 && end > from).then_some((from, end));
            typed.correct(&Fix { from, to, text, superscript }, caret);
        }
        _ => {
            let (now, caret) = changed(dice, typed.text(), alphabet);
            typed.follow(&now, Some(caret));
        }
    }
}

/// Whatever is typed, corrected, changed and taken back: the steps made one after the other on the text the box opened on come to the text of the box, each letter raised that is raised there.
#[test]
fn the_steps_of_any_edit_made_in_order_give_the_text_of_the_box() {
    let mut dice = Dice(102);
    let mut in_steps = 0;
    for case in 0..3_000 {
        // Few letters, so that many places look alike, and now and then one that a file cannot hold.
        let alphabet = if case % 3 == 0 { "ab \u{1b}" } else { "ab " };
        let original = dice.word("ab ", 6);
        let mut typed = Typed::of(&original);
        let mut texts = vec![original.clone()];
        for _ in 0..dice.up_to(12) {
            happens(&mut dice, &mut typed, alphabet, &texts);
            texts.push(typed.text().to_owned());
            let mut whole = plain(&original);
            make(&mut whole, typed.changes());
            assert_eq!(whole, letters_of(&typed), "case {case}: {texts:?}");
            assert_eq!(typed.changes().text(), storable(typed.text()));
            let steps = typed.steps();
            if steps.is_empty() {
                continue;
            }
            in_steps += 1;
            let mut letters = plain(&original);
            for step in &steps {
                make(&mut letters, &step.changes);
            }
            assert_eq!(letters, letters_of(&typed), "case {case}: {texts:?}");
        }
    }
    assert!(in_steps > 1_000, "{in_steps} edits had steps");
}

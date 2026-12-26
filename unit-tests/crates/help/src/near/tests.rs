//! The one edit of a typed word: which words get the rule, and what each edit finds.

use super::*;
use crate::fold::{Casing, fold};

fn near(typed: &str) -> NearWord<'_> {
    NearWord::of(typed).unwrap_or_else(|| panic!("`{typed}` gets the rule"))
}

#[test]
fn a_word_of_five_letters_gets_the_rule_and_one_of_four_does_not() {
    assert!(NearWord::of("bild").is_none());
    assert!(NearWord::of("bilds").is_some());
    assert!(NearWord::of("").is_none());
}

#[test]
fn a_word_with_a_digit_or_a_character_of_a_language_with_no_spaces_gets_none() {
    for typed in ["prnt1", "12345", "h2osm", "図形を結合", "ぐるーぷか", "グループ化", "print図", "ｸﾞﾙｰﾌﾟ"] {
        assert!(NearWord::of(typed).is_none(), "{typed}");
    }
}

/// Folding takes a Hangul syllable apart into its jamo; the vowel and the final sign count no letter, so a syllable is one.
#[test]
fn a_korean_word_counts_its_syllables() {
    let four = fold("가나다라", Casing::Standard);
    let five = fold("가나다라마", Casing::Standard);
    assert!(four.chars().count() >= 8, "folding took the syllables apart: {four:?}");
    assert!(NearWord::of(&four).is_none());
    assert!(NearWord::of(&five).is_some());
    // As typed, without folding, a syllable is one character.
    assert!(NearWord::of("가나다라").is_none());
    assert!(NearWord::of("가나다라마").is_some());
}

#[test]
fn one_jamo_changed_in_a_korean_word_is_one_edit_and_the_first_syllable_is_never_edited() {
    let typed = fold("페이지선정", Casing::Standard);
    let word = fold("페이지설정", Casing::Standard);
    assert!(near(&typed).is(&word), "a final sign changed");
    // The first letter is the first syllable, which a missing or added final sign changes.
    let typed = fold("간나다라마", Casing::Standard);
    let word = fold("가나다라마", Casing::Standard);
    assert!(!near(&typed).is(&word) && !near(&typed).starts(&word));
    assert!(!near(&word).is(&typed) && !near(&word).starts(&typed));
}

#[test]
fn each_of_the_four_edits_at_the_second_place_in_the_middle_and_at_the_end() {
    let word = "connectors";
    let changed = ["cxnnectors", "connxctors", "connectorx"];
    let added = ["cxonnectors", "connxectors", "connectorsx"];
    let left_out = ["cnnectors", "connctors", "connectrs"];
    let swapped = ["cnonectors", "connetcors", "connectosr"];
    for typed in changed.into_iter().chain(added).chain(left_out).chain(swapped) {
        assert!(near(typed).is(word), "{typed} is {word}");
        assert!(near(typed).starts(word), "{typed} starts {word}");
    }
}

/// A letter left out at the very end is one edit for the whole word, and no edit for its start: the typed word is an exact start of it, which the exact test has already.
#[test]
fn a_word_that_needs_no_edit_is_not_near() {
    assert!(near("connecto").is("connector"));
    assert!(!near("connecto").starts("connector"));
    assert!(!near("print").is("print") && !near("print").starts("print"));
    assert!(!near("conne").starts("connector"));
    // Swapping two letters that are the same is no edit.
    assert!(!near("letter").is("letter"));
}

#[test]
fn a_typed_word_is_near_the_start_of_a_word() {
    assert!(near("conect").starts("connector"), "one letter left out of `connect`");
    assert!(near("conect").is("connect"));
    assert!(!near("conect").is("connector"));
    assert!(near("pirnt").starts("print") && near("pirnt").is("print"));
    assert!(near("plumbng").is("plumbing"));
    assert!(near("dimond").is("diamond"));
}

#[test]
fn the_first_letter_is_never_edited_and_two_edits_are_too_many() {
    for typed in ["xonnector", "onnector", "xconnector", "ocnnector", "cxnnxctor", "cnnetor"] {
        assert!(!near(typed).is("connector") && !near(typed).starts("connector"), "{typed}");
    }
    assert!(!near("review").starts("preview"));
    assert!(!near("rectang").is("rectangle"), "two letters short");
}

#[test]
fn accents_and_full_width_letters_are_compared_as_folding_leaves_them() {
    let typed = fold("ÉCRNA", Casing::Standard);
    let word = fold("Écran", Casing::Standard);
    assert!(near(&typed).is(&word));
    let typed = fold("ｐｉｒｎｔ", Casing::Standard);
    assert!(near(&typed).is("print"));
}

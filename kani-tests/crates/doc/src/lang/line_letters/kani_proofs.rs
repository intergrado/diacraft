//! Kani proof of which characters are Japanese or Chinese letters (`is_ideograph`, `is_kana`).
//!
//! **Not proved here:** the language that a run of them gets (`missing_language`, `given_to`), which hangs on the first subtags of two tags. That a style of any five
//! bytes keeps its run exactly for three languages took 152 seconds. What a drawing's tag of any five bytes gives, and which letters a text of any one character
//! has (`LineLetters::of`), did not end in 200, and one of these proofs took 21 GB. A unit test goes over every kind of run, of style and of drawing.

use super::{is_ideograph, is_kana};

/// For **every** character: none is both an ideograph and a kana, and none of ASCII and none of Hangul (its syllables, its letters and those of half width) is
/// either. So a text in English or in Korean gets no language of its own.
#[kani::proof]
fn no_character_is_an_ideograph_and_a_kana_and_hangul_is_neither() {
    let c: char = kani::any();
    assert!(!(is_ideograph(c) & is_kana(c)));
    let hangul =
        matches!(c, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{A960}'..='\u{A97F}' | '\u{AC00}'..='\u{D7FF}' | '\u{FFA0}'..='\u{FFDC}');
    assert!(!((c.is_ascii() | hangul) & (is_ideograph(c) | is_kana(c))));
    kani::cover!(is_ideograph(c), "an ideograph");
    kani::cover!(is_kana(c), "a kana");
}

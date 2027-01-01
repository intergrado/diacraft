//! Kani proofs of the word that says by what the lines of a drawing are measured ([`LineMeasure::word`], [`LineMeasure::from_word`]).

use super::*;

/// The word of each measure reads as that measure, and only the size has none.
#[kani::proof]
#[kani::unwind(6)]
fn the_word_of_a_measure_reads_as_that_measure() {
    let measure = if kani::any() { LineMeasure::Font } else { LineMeasure::Size };
    assert!(LineMeasure::from_word(measure.word()) == measure);
    assert!(measure.word().is_none() == !measure.is_font());
    kani::cover!(measure.is_font(), "by the font");
    kani::cover!(!measure.is_font(), "by the size");
}

/// Of every word of up to five bytes one says the font, and every other says the size. (A longer word is as long as none that is known.)
#[kani::proof]
#[kani::unwind(7)]
fn one_word_says_the_font_and_every_other_the_size() {
    let raw: [u8; 5] = kani::any();
    let length: usize = kani::any();
    kani::assume(length <= raw.len());
    let Some(bytes) = raw.get(..length) else { return };
    let Ok(word) = std::str::from_utf8(bytes) else { return };
    let measure = LineMeasure::from_word(Some(word));
    assert!(measure.is_font() == matches!(bytes, b"font"));
    kani::cover!(measure.is_font(), "the word that says the font");
    kani::cover!((length == 4) & !measure.is_font(), "a word as long as it");
    kani::cover!(length == 0, "an empty word");
    kani::cover!((length == 5) & !raw[0].is_ascii(), "a word that begins with a character of more than one byte");
}

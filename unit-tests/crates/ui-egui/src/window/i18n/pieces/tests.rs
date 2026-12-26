//! The words around the boxes of a sentence.

use super::around;

/// The pieces as borrowed words, which read shorter in the assertions.
fn said(pieces: &(String, Vec<(usize, String)>)) -> (&str, Vec<(usize, &str)>) {
    (&pieces.0, pieces.1.iter().map(|(n, words)| (*n, words.as_str())).collect())
}

#[test]
fn the_words_around_the_boxes_come_in_the_order_of_the_sentence() {
    let pieces = around("Fit to {across} sheets across by {down} down", &["across", "down"]);
    assert_eq!(said(&pieces), ("Fit to", vec![(0, "sheets across by"), (1, "down")]));
}

#[test]
fn a_translation_may_put_the_boxes_in_another_order_and_a_box_first() {
    let pieces = around("{down} ↓ × {across} →", &["across", "down"]);
    assert_eq!(said(&pieces), ("", vec![(1, "↓ ×"), (0, "→")]));
}

#[test]
fn a_box_the_sentence_lacks_comes_last_so_that_it_is_not_lost() {
    let pieces = around("Pages: {first}", &["first", "last"]);
    assert_eq!(said(&pieces), ("Pages:", vec![(0, ""), (1, "")]));
}

#[test]
fn a_sentence_with_no_place_is_all_lead() {
    let pieces = around("No boxes here", &[]);
    assert_eq!(said(&pieces), ("No boxes here", Vec::new()));
}

#[test]
fn a_sentence_the_pseudo_language_marks_has_each_piece_marked() {
    let pieces = around("⟦Fit to {across} sheets across by {down} down⟧", &["across", "down"]);
    assert_eq!(said(&pieces), ("⟦Fit to⟧", vec![(0, "⟦sheets across by⟧"), (1, "⟦down⟧")]));
}

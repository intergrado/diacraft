//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

/// The line of the things of `kinds` (count, kind) that no shape shows, 2048 bytes in all.
fn shown_by_none(kinds: &[(usize, usize)]) -> String {
    let mut counts = [0; 5];
    for &(count, kind) in kinds {
        counts[kind] = count;
    }
    unshown_line(&counts, 2048).unwrap_or_default()
}

#[test]
fn the_line_of_one_kind_is_the_words_of_its_count() {
    let one = |n| shown_by_none(&[(n, PICTURE)]);
    assert_eq!(one(1), "1 picture that no shape shows (2 KB). It is saved with the drawing.");
    assert_eq!(one(2), "2 pictures that no shape shows (2 KB). They are saved with the drawing.");
    assert_eq!(one(1000), "1000 pictures that no shape shows (2 KB). They are saved with the drawing.");
    assert_eq!(unshown_line(&[0; 5], 0), None);
    assert_eq!(shown_by_none(&[(1, DOCUMENT)]), "1 embedded document that no shape shows (2 KB). It is saved with the drawing.");
    assert_eq!(shown_by_none(&[(2, CONTROL)]), "2 controls that no shape shows (2 KB). They are saved with the drawing.");
    assert_eq!(shown_by_none(&[(1, LINK)]), "1 linked file address that no shape shows (2 KB). It is saved with the drawing.");
    assert_eq!(shown_by_none(&[(2, FILL)]), "2 fill pictures that no shape shows (2 KB). They are saved with the drawing.");
}

#[test]
fn the_line_of_several_kinds_is_the_words_of_their_counts() {
    assert_eq!(
        shown_by_none(&[(1, DOCUMENT), (2, PICTURE), (1, FILL)]),
        "1 embedded document, 2 pictures and 1 fill picture that no shape shows (2 KB). They are saved with the drawing."
    );
}

#[test]
fn the_line_of_the_fills_that_a_style_keeps_is_the_words_of_the_count() {
    let kept = |n| styled_line(n, 0);
    assert_eq!(kept(1), "1 fill picture that only a named style uses (0 bytes). It is saved with the drawing.");
    assert_eq!(kept(1000), "1000 fill pictures that only a named style uses (0 bytes). They are saved with the drawing.");
}

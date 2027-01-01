//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

#[test]
fn the_note_of_blank_formula_cells_is_the_words_of_the_count() {
    assert_eq!(notes(0), Vec::<String>::new());
    assert_eq!(notes(1), ["1 formula cell had no saved result and was read as blank"]);
    assert_eq!(notes(2), ["2 formula cells had no saved result and were read as blank"]);
    assert_eq!(notes(1000), ["1000 formula cells had no saved result and were read as blank"]);
}

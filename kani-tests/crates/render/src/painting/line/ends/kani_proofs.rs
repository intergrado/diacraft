//! Kani proof of the table of line ends (`art`).

use super::art;

/// `art` of **every** number: a mark exactly for the 45 line ends 1 to 45, none for 0, for a number below it and past 45. A mark has a piece at the least, and the
/// shaft stops between its tip and six units back. The bound is the most pieces of a mark, a disc and three crossbars, and one.
#[kani::proof]
#[kani::unwind(5)]
fn a_number_has_a_mark_exactly_from_one_to_forty_five() {
    let number: i64 = kani::any();
    let Some(mark) = art(number) else {
        assert!(!(1..=45).contains(&number));
        return;
    };
    assert!((1..=45).contains(&number));
    assert!(!mark.pieces.is_empty());
    assert!((0.0..=6.0).contains(&mark.stop));
    // Forgotten and not dropped: the drop walks the pieces of 45 marks, each a list of lists.
    std::mem::forget(mark);
    kani::cover!(number == 45, "the last mark");
}

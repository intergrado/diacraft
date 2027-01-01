//! Kani proof of `line_end_outline`: for **every** number, which have an outline with arcs and what an outline is made of. The circles of the arcs
//! are worked out later (`outline.rs`), with angles that Kani only bounds; the unit tests hold them to the table.

use super::{LineEndSide, line_end_outline};

/// `line_end_outline` of any number is an outline exactly for 5, 6, 7, 8, 17, 18 and 19, and each has an arc. 7 is open and has two sides; the other
/// six are closed, have three, and the last one ends where the first began. (The markers of an `.odg` take outlines of two and of three sides and no
/// others, so none of the seven is without a marker.) The bound is the three sides and one.
#[kani::proof]
#[kani::unwind(4)]
fn exactly_seven_numbers_have_an_outline_with_arcs() {
    let number: i64 = kani::any();
    let Some(outline) = line_end_outline(number) else {
        assert!(!matches!(number, 5..=8 | 17..=19));
        return;
    };
    assert!(matches!(number, 5..=8 | 17..=19));
    assert!(outline.sides.iter().any(|side| matches!(side, LineEndSide::Arc { .. })));
    assert!(outline.closed == (number != 7));
    assert!(outline.sides.len() == if outline.closed { 3 } else { 2 });
    let Some(LineEndSide::Line { to } | LineEndSide::Arc { to, .. }) = outline.sides.last().copied() else { unreachable!("an outline has sides") };
    assert!((to == outline.start) == outline.closed);
    kani::cover!(number == 7, "the open one");
    kani::cover!(number == 19, "the last number with arcs");
}

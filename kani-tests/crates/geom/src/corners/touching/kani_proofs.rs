//! Kani proof harness for the search of the circle that rounds a corner beside a curve: how much of its sides a corner may take.
//!
//! **Not proved here:** that Newton's steps settle, and on which circle (products and roots of five unknown numbers; the unit tests hold arcs, waves, horns and free curves to 1e-6), and how the
//! places of a path's corners are cut out of its curves (`Outline::kept`, lists of a length that follows from the numbers).
use super::*;

/// A length: from the shortest that a segment has to more than any page holds.
fn any_length() -> f64 {
    let length: f64 = kani::any();
    kani::assume((super::super::NO_LENGTH..=1.0e9).contains(&length));
    length
}

/// [`share`] for any two sides: a corner takes no more than half of either, so what the two corners of one side take is no more than the side, whatever lies past them.
#[kani::proof]
fn the_corners_at_both_ends_of_a_side_never_overlap() {
    let (before, side, after) = (any_length(), any_length(), any_length());
    let (first, second) = (share(before, side), share(side, after));
    assert!((first >= 0.0) & (second >= 0.0));
    assert!(first + second <= side);
    kani::cover!(first + second == side);
}

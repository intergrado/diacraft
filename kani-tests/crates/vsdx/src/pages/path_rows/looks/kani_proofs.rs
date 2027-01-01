//! Kani proof of the looks that one save has for its paths.

use super::*;

/// [`Looks::take`] from **every** number of looks that is left, and from none: it says yes just while there are as many as are asked for, takes no more than those, and once it has said no it says no for ever,
/// also to a caller that asks for none. So a save that has given up on the paths never writes a part of the change.
#[kani::proof]
fn once_the_looks_are_used_up_none_is_ever_left() {
    let left: Option<usize> = kani::any();
    let (wanted, more): (usize, usize) = kani::any();
    let looks = Looks(Cell::new(left));
    let is_met = looks.take(wanted);
    assert!(is_met == left.is_some_and(|left| wanted <= left));
    assert!(looks.are_left() == is_met);
    assert!(!is_met | (looks.0.get() == left.and_then(|left| left.checked_sub(wanted))));
    let is_met_again = looks.take(more);
    assert!(is_met | !is_met_again);
    assert!(is_met | !looks.are_left());
    kani::cover!(is_met & (left == Some(wanted)), "the last look");
    kani::cover!(!is_met & left.is_some(), "one look too few");
    kani::cover!(is_met & is_met_again, "looks for both");
}

//! The walk upward through what holds a shape ends for every table of holders, one that holds itself or a ring among them.
//!
//! **What follows from [`met`].** A shape goes on the way only when the walk has not met it and has met no more than 64 others, so at most 65 are met, each once. Each turn of the walk reads one place
//! more of the list of a shape on the way, or puts that shape down at the end of its list. So the turns are at most the places of 65 lists and 65 more, whatever the table is.
//!
//! **Not proved here:** the walk itself, whose two lists have a length that the solver does not know: tables of two shapes with two holders each, and of three with one, ran out of 32 GB. A unit test goes
//! over every table of four shapes that name any of the four, and one over the chains round 64 holders.

use super::{MAX_STEPS, Met, met};

/// Any holder that the walk comes to, after any number of shapes: it goes on the way just when it is neither put down nor on the way and there is room for it. One that is on the way stops the walk, and
/// one that is put down never does.
#[kani::proof]
fn a_shape_is_met_once_and_no_more_than_the_most() {
    let (is_down, is_on_way, count): (bool, bool, usize) = (kani::any(), kani::any(), kani::any());
    kani::assume(!(is_down && is_on_way)); // A shape is put down when it leaves the way.
    let what = met(is_down, is_on_way, count);
    assert!((what == Met::New) == (!is_down && !is_on_way && count <= MAX_STEPS));
    assert!((what == Met::Before) == is_down);
    // With the one that goes on the way the walk has met 65 at the most.
    assert!(what != Met::New || count + 1 <= 65);
    kani::cover!((what == Met::New) & (count == 64), "the last that has room");
    kani::cover!((what == Met::Stop) & (count == 65) & !is_on_way, "one too many");
    kani::cover!((what == Met::Stop) & (count == 1), "a shape that holds itself");
    kani::cover!((what == Met::Before) & (count == usize::MAX), "one that was put down, after any number");
}

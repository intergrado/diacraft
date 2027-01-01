//! Kani proof of which walks along a stretch are drawn where a path runs over itself (`shows`).
//!
//! **Not proved here:** the walk itself (`pieces`). It counts the stretches in a hash map, which Kani does not carry. A test beside it goes over every path of up to six steps among four places.

use super::shows;

/// `shows` for **any** number of walks counted, two or more, and four walks one after another: no walk but the first is drawn, that of a line always, and that of a fill exactly where the walks are
/// an odd number, for then the fill lies on one side of the stretch alone. A later walk finds the count as the second one does, so four stand for any number.
#[kani::proof]
#[kani::unwind(5)]
fn a_stretch_walked_more_than_once_is_drawn_once_by_a_line_and_by_a_fill_that_it_is_an_edge_of() {
    let (counted, filled): (usize, bool) = (kani::any(), kani::any());
    // `pieces` keeps the stretches that are walked more than once.
    kani::assume(counted > 1);
    let mut times = counted;
    for walk in 0..4 {
        let due = walk == 0 && (!filled || counted % 2 == 1);
        assert!(shows(&mut times, filled) == due);
    }
    kani::cover!(filled & (counted == 2), "a bridge between two parts of a fill");
    kani::cover!(filled & (counted == 3), "an edge of a fill that is walked three times");
    kani::cover!(!filled & (counted == 2), "a line there and back");
}

//! Kani proofs of how many places are tried to part a text among the pieces of words of a row (`places_tried`): no count goes round, so a text that repeats a row's words is never taken for one that
//! costs little.

use super::places_tried;

/// Three pieces of words that stand in the text **any** number of times: nothing is tried after a piece that does not stand in it, and otherwise there are at least as many places as each piece has.
/// A product or a sum past the largest number stays there.
#[kani::proof]
#[kani::unwind(5)]
fn the_places_tried_never_go_round() {
    let counts: [usize; 3] = kani::any();
    let got = places_tried(counts.into_iter());
    let stands = counts.iter().take_while(|count| **count > 0).count();
    assert!((got == 0) == (stands == 0));
    for count in counts.iter().take(stands) {
        assert!(got >= *count);
    }
    kani::cover!((stands == 3) & (got == usize::MAX), "a count past the largest number");
    kani::cover!(stands == 1, "a second piece that does not stand in the text");
}

/// Three pieces that stand in the text up to 15 times each: the places of the first, those of the second once for each of the first, and those of the third once for each way before it.
#[kani::proof]
#[kani::unwind(5)]
fn the_places_tried_are_those_of_each_piece_for_each_way_before_it() {
    let few = || usize::from(kani::any::<u8>() & 15);
    let (a, b, c) = (few(), few(), few());
    let got = places_tried([a, b, c].into_iter());
    assert!(got == a + a * b + a * b * c);
    kani::cover!(got == 15 + 225 + 3_375, "the most ways");
    kani::cover!((a > 0) & (b == 0) & (c > 0), "a second piece that does not stand in the text");
}

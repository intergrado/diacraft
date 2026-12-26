//! Kani proof of the search for an `ID` that no shape of a page has ([`least_free`]; `docs/commands/file.md`, a shape that repeats an `ID` gets one of its own).
//!
//! Which `ID`s are taken is any answer to each question, so any set. **Not proved here:** `PageIds`, which keeps them in a set, and the number it begins from.

use std::cell::Cell;

use super::least_free;

/// The most `ID`s that are taken before a free one is met: two put the search past the last number from either side of it.
const MOST_TAKEN: u32 = 2;

/// From **every** number a search begins at, for any `ID`s taken: the `ID` given is one that is not taken, is neither 0 nor the greatest number of all, and is the first from there on. Only where
/// every number from there to the last is taken is it a smaller one, the least that is free. It asks for no number twice, so it never goes round.
#[kani::proof]
#[kani::unwind(5)]
fn the_id_given_is_the_first_that_is_free_and_past_the_last_number_the_least() {
    let next: u32 = kani::any();
    kani::assume(next > 0); // `PageIds` begins at one more than a number, and never wraps
    let (asked, last, last_taken) = (Cell::new(0_u32), Cell::new(0_u32), Cell::new(true));
    let past_the_last = u32::MAX - next; // how many numbers there are from `next` to the one before the greatest
    let is_taken = |id: &u32| {
        let turn = asked.get();
        let expected = if turn < past_the_last { next + turn } else { 1 + (turn - past_the_last) };
        assert!(*id == expected && *id != 0 && *id != u32::MAX);
        assert!(turn < past_the_last || *id < next);
        let taken = turn < MOST_TAKEN && kani::any();
        asked.set(turn + 1);
        last.set(*id);
        last_taken.set(taken);
        taken
    };
    let got = least_free(next, is_taken);
    // No more than two are taken here, and there are more numbers than that.
    assert!(got == Some(last.get()) && !last_taken.get());
    kani::cover!((asked.get() == 3) & (last.get() == 1) & (next == u32::MAX - 2), "the last two numbers are taken");
    kani::cover!((next == u32::MAX) & (last.get() == 3), "no number is left past the greatest, and the two least are taken");
    kani::cover!((asked.get() == 1) & (last.get() == next), "the first number is free");
}

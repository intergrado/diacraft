//! Kani proofs of what a read has once it gives items back ([`Counts::with_given_back`]).
//!
//! One step from any counts that a read can have. A read begins with nothing taken and all of the room, and what it takes goes from the room to what is taken (`Reader::take_items`), so that the two
//! together stay what it began with: with the step here that holds after any number of steps. `any_sequence.rs` of the unit tests goes through whole sequences on a reader.

use super::*;
use crate::report::ReadWork;

/// **A read has the room that it began with and never more, and gives back no more than it took**, for every limit and every number that is given back: what is taken and the room stay the limit
/// together, all that is given back stays within the limit too, so that no more than twice the limit is ever taken, and the most given back at once is what a save sets aside for the read.
#[kani::proof]
fn what_is_given_back_is_room_again_and_no_more_than_the_limit_in_all() {
    let max_items: usize = kani::any();
    let before = Counts { taken: kani::any(), room: kani::any(), given_back: kani::any(), most_at_once: kani::any() };
    // Its reason: a read begins so, and each charge and each step here leaves it so.
    kani::assume(before.room <= max_items && before.taken == (max_items - before.room) as u64);
    // Its reason: it begins with 0 and is what the step here leaves.
    kani::assume(before.given_back <= max_items as u64);
    let n: usize = kani::any();
    let after = before.with_given_back(n, max_items);
    let back = (n as u64).min(before.taken).min(max_items as u64 - before.given_back);
    assert!((after.taken == before.taken - back) & (after.room == before.room + back as usize));
    assert!((after.room <= max_items) & (after.taken + after.room as u64 == max_items as u64));
    assert!((after.given_back == before.given_back + back) & (after.given_back <= max_items as u64));
    assert!(u128::from(after.taken) + u128::from(after.given_back) <= 2 * max_items as u128);
    assert!((after.most_at_once >= before.most_at_once) & (after.most_at_once >= back));
    assert!((after.most_at_once == before.most_at_once) | (after.most_at_once == back));
    let of_the_read = ReadWork { most_items_given_back: after.most_at_once, ..ReadWork::default() }.cost();
    assert!(of_the_read.transient_bytes() == after.most_at_once.saturating_mul(crate::read::ITEM_BYTES as u64));
    kani::cover!((back == n as u64) & (n > 0) & (after.taken > 0), "all that is said is given back");
    kani::cover!((back < n as u64) & (after.taken == 0) & (back > 0), "more is said than was taken");
    kani::cover!((back < n as u64) & (after.taken > 0) & (back > 0), "the last that a read gives back");
    kani::cover!((back == 0) & (n > 0) & (before.taken > 0), "nothing is given back any more");
    kani::cover!((after.most_at_once == back) & (back > before.most_at_once), "the most at once so far");
}

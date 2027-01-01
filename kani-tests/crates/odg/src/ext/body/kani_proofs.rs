//! Kani proof of what a decode is charged ([`charge_of`]).

use super::*;

/// [`charge_of`] for **every** state that a decode can end in: the larger of its steps and of the items that hold what it left, and so never less than what is held. A decode that was refused is charged all that it took.
#[kani::proof]
fn a_decode_is_charged_the_larger_of_its_steps_and_of_what_it_left() {
    let before = Budget::new(kani::any(), kani::any(), u64::MAX / 2);
    let (mut after, ended): (Budget, bool) = (before.clone(), kani::any());
    let (steps, taken, let_go): (u64, u64, u64) = kani::any();
    // Its reason: a charge that does not fit is refused and takes nothing.
    kani::assume((steps <= before.items) & (taken <= before.bytes));
    // Its reason: only bytes that were taken are let go of ([`Budget::lets_go_of`]).
    kani::assume(let_go <= taken);
    (after.items, after.bytes) = (before.items - steps, before.bytes - taken);
    after.lets_go_of(let_go);
    let held = if ended { taken - let_go } else { taken };
    let (told, items) = charge_of(&before, &after, ended);
    assert!(told == steps);
    // The fewest items that hold it.
    let holding = held / ITEM_BYTES as u64 + u64::from(held % ITEM_BYTES as u64 > 0);
    assert!((items >= steps) & (items >= holding) & ((items == steps) | (items == holding)));
    kani::cover!((items > steps) & (steps > 0), "more memory than steps");
    kani::cover!((items == steps) & (held > 0), "more steps than memory");
    kani::cover!(!ended & (let_go > 0), "a decode that was refused is charged all that it took");
}

//! Kani proofs of what the lookups of one text may take together ([`Budget`]): never more than the constants, whatever is asked for and in whatever order.

use super::{Budget, MAX_REASON_STEPS, MOST_LOOKUPS};

/// A budget with **any** numbers left, and three requests for any numbers of steps, with a lookup before each as `Parts::say` takes it: each request is met exactly when so many are left, a refused
/// one takes nothing, and what is left and what was taken are together what there was. Any number left stands for every request made before, so three requests stand for any number of them.
#[kani::proof]
#[kani::unwind(4)]
fn what_a_text_takes_and_what_is_left_are_together_what_there_was() {
    let (lookups, steps): (usize, usize) = (kani::any(), kani::any());
    let budget = Budget::new();
    budget.lookups.set(lookups);
    budget.steps.set(steps);
    let (mut looked, mut walked) = (0_u128, 0_u128);
    let (mut met, mut refused) = (false, false);
    for _ in 0..3 {
        let due = budget.lookups.get() > 0;
        assert!(budget.take_lookup() == due);
        looked += u128::from(due);
        let (n, left): (usize, usize) = (kani::any(), budget.steps.get());
        let taken = budget.take_steps(n);
        assert!(taken == (n <= left));
        if taken {
            walked += n as u128;
        } else {
            assert!(budget.steps.get() == left);
        }
        met |= taken & (n > 0);
        refused |= !taken;
        assert!(budget.lookups.get() as u128 + looked == lookups as u128);
        assert!(budget.steps.get() as u128 + walked == steps as u128);
    }
    kani::cover!(met & refused, "steps taken and a request past what is left");
    kani::cover!((looked == 2) & (budget.lookups.get() == 0), "a lookup past the last");
    kani::cover!((walked == steps as u128) & (steps > 0), "a budget that is used to the last step");
}

/// The budget of one text begins at the constants, so by the proof above no text takes more.
#[kani::proof]
fn the_budget_of_a_text_begins_at_the_constants() {
    let budget = Budget::new();
    assert!(budget.lookups.get() == MOST_LOOKUPS && budget.steps.get() == MAX_REASON_STEPS);
}

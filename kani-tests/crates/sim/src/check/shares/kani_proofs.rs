//! The shares of the flows out of an element: each from nothing to all, and together the whole when some flow has none of its own.
//!
//! **Not the whole, as the rule has it:** flows that all have a share keep what a person gave them. Whether that adds up to 1 after an exclusive gateway is what the check of the
//! probabilities tells, and it stops the run. After an inclusive one each flow is taken by itself.

use super::given;

/// The flows of a harness: one more than two, so that two may lack a share beside one that has it, and two may have one beside one that lacks it.
const FLOWS: usize = 3;

/// Three flows with any probability, one that is no number, below 0 or without end among them: each share is from 0 to 1. A flow that takes no probability has all tokens.
#[kani::proof]
#[kani::unwind(5)]
fn every_share_is_from_nothing_to_all() {
    let asked: [Option<Option<f64>>; FLOWS] = kani::any();
    let shares = given(&asked);
    assert!(shares.len() == FLOWS);
    for at in 0..FLOWS {
        assert!(shares[at] >= 0.0 && shares[at] <= 1.0);
        assert!(asked[at].is_some() || shares[at] == 1.0);
    }
    kani::cover!(asked[0].flatten().is_some_and(f64::is_nan), "a probability that is no number");
    kani::cover!(asked[1].is_none(), "a flow that is always taken");
}

/// Three flows whose probabilities are steps of a 1,024th, so that their sum is exact: when one flow at least has none and the others leave something or nothing, all shares together are 1 but for the
/// rounding of the division. Each that is given stays as it is, 0 among them, and those without one have the same.
#[kani::proof]
#[kani::unwind(5)]
fn the_shares_are_the_whole_when_a_flow_has_none_of_its_own() {
    let steps: [u16; FLOWS] = kani::any();
    let is_set: [bool; FLOWS] = kani::any();
    let (mut asked, mut set, mut open) = ([None; FLOWS], 0_u32, 0_u32);
    for at in 0..FLOWS {
        // A probability is at most 1.
        kani::assume(steps[at] <= 1_024);
        asked[at] = Some(is_set[at].then_some(f64::from(steps[at]) / 1_024.0));
        if is_set[at] {
            set += u32::from(steps[at]);
        } else {
            open += 1;
        }
    }
    let shares = given(&asked);
    let mut sum = 0.0;
    for at in 0..FLOWS {
        assert!(!is_set[at] || shares[at] == f64::from(steps[at]) / 1_024.0);
        sum += shares[at];
    }
    if open > 0 && set <= 1_024 {
        assert!(sum > 0.999_999_999 && sum < 1.000_000_001);
    }
    if open > 0 && set > 1_024 {
        // Those that are given are more than the whole: nothing is left.
        assert!(is_set[0] || shares[0] == 0.0);
    }
    kani::cover!((open == 3) & (set == 0), "no flow has a probability");
    kani::cover!((open == 1) & (set == 0) & is_set[0] & is_set[1], "two probabilities of 0");
    kani::cover!((open == 2) & (set == 1_024), "nothing is left for two");
    kani::cover!((open == 1) & (set > 1_024), "more than the whole");
}

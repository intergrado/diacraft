//! Which of the three ways of counting places a file is read in, for every number of lanes and steps that each puts where they belong.

use super::{Counted, best};

/// The way that is chosen has as many lanes and steps in place as any other, and of those that have as many it is the standard's, then the one that moves the lanes alone. No sum overflows.
#[kani::proof]
fn the_way_of_counting_with_most_in_place_is_chosen_and_the_first_in_a_tie() {
    let scores: [(usize, usize); 3] = kani::any();
    let most = usize::MAX as u128;
    let total = |(lanes, steps): (usize, usize)| (lanes as u128 + steps as u128).min(most);
    let (page, lanes, steps) = (total(scores[0]), total(scores[1]), total(scores[2]));
    let chosen = best(scores);
    match chosen {
        Counted::FromPage => {
            assert!(page >= lanes && page >= steps);
        }
        Counted::LanesFromPool => {
            assert!(lanes > page && lanes >= steps);
        }
        Counted::StepsFromLane => {
            assert!(steps > page && steps > lanes);
        }
    }
    kani::cover!((chosen == Counted::FromPage) & (page == lanes), "the standard's in a tie");
    kani::cover!((chosen == Counted::LanesFromPool) & (lanes == steps), "the lanes alone in a tie");
    kani::cover!(chosen == Counted::StepsFromLane, "the lanes and the steps");
    kani::cover!((page == most) & (steps == most), "sums past what a count holds");
}

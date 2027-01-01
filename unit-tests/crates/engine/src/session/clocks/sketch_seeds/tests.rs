//! The source of new sketch seeds: the range it draws from, and the seed it never gives.

use std::collections::HashSet;

use super::{SketchSeeds, pick};

/// The whole numbers a seed may be.
fn is_a_seed(seed: f64) -> bool {
    seed.fract() == 0.0 && (1.0..=65_535.0).contains(&seed)
}

#[test]
fn a_hundred_thousand_draws_are_seeds_and_never_the_one_held() {
    for held in [0.0, 1.0, 100.0, 100.5, 65_535.0, 70_000.0, -3.0, f64::NAN] {
        let mut source = SketchSeeds::from_state(7);
        for _ in 0..100_000 {
            let seed = source.next(held);
            assert!(is_a_seed(seed), "{seed} for {held}");
            assert!(seed != held.trunc(), "{seed} is the one held, {held}");
        }
    }
}

/// The draws below the span pick every seed once but the one held, at both ends of the range and with none held.
#[test]
fn every_seed_but_the_one_held_has_a_draw_of_its_own() {
    for (held, span) in [(1.0, 65_534_u64), (65_535.0, 65_534), (0.0, 65_535)] {
        let picked: HashSet<u64> = (0..span).map(|draw| pick(draw, held).to_bits()).collect();
        assert_eq!(u64::try_from(picked.len()).unwrap(), span, "{held}: as many seeds as draws");
        assert!(!picked.contains(&held.to_bits()), "{held}: the one held is not picked");
        for end in [1.0, 2.0, 65_534.0, 65_535.0] {
            assert_eq!(picked.contains(&f64::to_bits(end)), end != held, "{end} with {held} held");
        }
    }
}

#[test]
fn a_source_gives_the_same_numbers_from_the_same_state_and_others_from_another() {
    let draws = |state| {
        let mut source = SketchSeeds::from_state(state);
        [source.next(0.0), source.next(0.0), source.next(0.0)]
    };
    assert_eq!(draws(1), draws(1));
    assert_ne!(draws(1), draws(2));
}

#[test]
fn a_source_that_keeps_says_so() {
    assert!(SketchSeeds::from_state(0).draws());
    assert!(!SketchSeeds::keeping().draws());
}

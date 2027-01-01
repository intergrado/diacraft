//! Kani harnesses for the running numbers of a sketch, the sides a stroke takes and the steps of an arc, for every seed, ID and
//! angle. `Numbers::start` with every ID gives every state a sequence can be in.

use super::numbers::Numbers;
use super::steps;
use super::strokes::sides_of_stroke;

/// Every number of a sequence is below 2^30, so none of the arithmetic on them overflows.
#[kani::proof]
fn every_number_of_a_sketch_is_below_2_to_the_30() {
    let (seed, id): (u16, u32) = (kani::any(), kani::any());
    let mut numbers = Numbers::start(seed, id);
    assert!(numbers.draw() < 1 << 30);
    assert!(numbers.draw() < 1 << 30);
    kani::cover!((seed == u16::MAX) & (id == u32::MAX), "the largest seed and ID");
}

/// A stroke takes one to four sides, or all of a path with line ends, and no more than are left, whatever the numbers.
#[kani::proof]
fn a_stroke_takes_one_to_four_sides_and_no_more_than_are_left() {
    let mut numbers = Numbers::start(kani::any(), kani::any());
    let left: usize = kani::any();
    kani::assume(left >= 1);
    let headed: bool = kani::any();
    let taken = sides_of_stroke(&mut numbers, left, headed);
    assert!(taken >= 1 && taken <= left);
    assert!(if headed { taken == left } else { taken <= 4 });
    kani::cover!(taken == 4, "four sides");
    kani::cover!((taken == 1) & (left > 4), "one side of many");
    kani::cover!((taken == left) & (left == 2), "fewer than the numbers ask");
    kani::cover!(headed & (left > 4), "a long path with line ends");
}

/// An arc has 3 to 107 steps for every amount from 0 to 25 and every angle, one that is not a number among them.
#[kani::proof]
fn an_arc_has_3_to_107_steps_for_every_angle() {
    let amount: u8 = kani::any();
    kani::assume(amount <= 25);
    let sweep: f64 = kani::any();
    let got = steps::of_turn(amount, sweep, kani::any());
    assert!((3..=107).contains(&got));
    kani::cover!(got == 3, "the fewest");
    kani::cover!(got == 107, "the most");
    kani::cover!(sweep.is_nan(), "no angle");
}

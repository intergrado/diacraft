//! Kani harnesses of the small rules by which a ring that crosses itself is filled in bands.
//!
//! **No number that is none reaches a triangle.** Every point of a triangle goes through `Fill::point`, which takes finite points alone and pays for each from the work that is left; `Fill` holds a
//! map and lists, which Kani cannot follow. Proved are the two rules that make points, `crossing` and `corner`, and the two that hold the work and the sides.
//!
//! That a crossing lies on both sides is a law of eight numbers and a quotient, which has no answer; the unit test
//! `every_two_sides_of_a_grid_cross_where_the_ends_of_each_lie_to_both_sides_of_the_other` goes over a grid.

use super::*;

/// Any number within `most` of 0.
fn within(most: f64) -> f64 {
    let number: f64 = kani::any();
    kani::assume(number.abs() <= most);
    number
}

/// [`opposite`] for **every** two numbers, the infinite ones and one that is none too: only for one above and one below 0, whichever comes first.
#[kani::proof]
fn two_turns_are_opposite_only_above_and_below_nothing() {
    let (one, other): (f64, f64) = (kani::any(), kani::any());
    let apart = opposite(one, other);
    assert!(apart == opposite(other, one));
    assert!(!apart || (one != 0.0 && other != 0.0 && !one.is_nan() && !other.is_nan() && one.is_sign_negative() != other.is_sign_negative()));
    assert!(apart || !(one > 0.0) || !(other < 0.0));
    kani::cover!(apart & (one == f64::INFINITY), "a turn past every number");
}

/// [`spend`] for **every** work left and every amount: the work never grows and never goes below nothing, and it falls by just the amount where it was there.
#[kani::proof]
fn work_only_falls_and_by_what_was_asked() {
    let (had, amount): (usize, usize) = (kani::any(), kani::any());
    let mut work = had;
    let paid = spend(&mut work, amount);
    assert!(paid == (had >= amount));
    assert!(if paid { had - work == amount && work <= had } else { work == had });
    kani::cover!(paid & (work == 0) & (amount > 0), "the last of the work");
    kani::cover!(!paid, "too little left");
}

/// [`corner`] on **every** side of a ring of three corners within 10^150, at every height: a finite point, there only where the side is not level, and at the height where the side begins its very corner.
#[kani::proof]
#[kani::unwind(4)]
fn a_corner_of_a_band_is_a_point_or_there_is_none() {
    let most = 1.0e150;
    let ring = [(within(most), within(most)), (within(most), within(most)), (within(most), within(most))];
    let edge: usize = kani::any();
    kani::assume(edge <= 3);
    let y = within(most);
    let got = corner(&ring, edge, y);
    if edge == 3 {
        assert!(got.is_none());
        return;
    }
    let (a, b) = (ring[edge], ring[(edge + 1) % 3]);
    assert!(got.is_some() == (a.1 != b.1));
    if let Some(p) = got {
        assert!(p.0.is_finite() && p.1.is_finite());
        assert!(y != a.1 || (p.0 == a.0 && p.1 == a.1));
        kani::cover!((y > a.1) & (y > b.1), "a height past the side");
    }
    kani::cover!(got.is_none(), "a level side");
}

/// [`crossing`] of **every** two sides between places of whole numbers from -128 to 127: a finite point or none, and none where the two have a corner in common.
#[kani::proof]
fn two_sides_cross_at_a_point_or_nowhere() {
    let place = || (f64::from(kani::any::<i8>()), f64::from(kani::any::<i8>()));
    let (a, b, c, d) = (place(), place(), place(), place());
    let got = crossing(a, b, c, d);
    assert!(got.is_none_or(|p| p.0.is_finite() && p.1.is_finite()));
    assert!(a != c || got.is_none());
    kani::cover!(got.is_some(), "two sides that cross");
}

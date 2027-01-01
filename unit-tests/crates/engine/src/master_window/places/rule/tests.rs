//! The rule of what the shapes of an instance become when its master changes, on numbers alone.

use diacraft_doc::Cell;

use super::super::{CELLS, HEIGHT, Held, Member, WIDTH};
use super::*;

/// The places of `PinX` and `PinY` in a member's cells.
const PIN_X: usize = 0;
const PIN_Y: usize = 1;

/// A member with these numbers as ties.
fn boxed(pin_x: f64, pin_y: f64, width: f64, height: f64) -> Member {
    let mut member = Member::default();
    for (at, n) in [(PIN_X, pin_x), (PIN_Y, pin_y), (WIDTH, width), (HEIGHT, height)] {
        member.cells[at] = Some(Held::Tie(n));
    }
    member
}

#[test]
fn the_factor_is_the_largest_members_and_a_group_fitted_anew_is_not_larger() {
    assert_eq!(factor([(2.0, 4.0), (0.5, 0.5)].into_iter(), 1.0), 2.0);
    assert_eq!(factor([(0.25, 0.25), (2.0, 2.0)].into_iter(), 1.4), 1.0);
    assert_eq!(factor([(0.0, 0.0)].into_iter(), 1.5), 1.5, "no member with a length");
}

#[test]
fn the_shift_is_the_number_most_members_share() {
    assert_eq!(shift([(0.75, 2.0), (-0.25, 0.5), (0.75, 0.5)].into_iter()), 0.75);
    assert_eq!(shift([(0.0, 2.0), (0.0005, 0.5)].into_iter()), 0.0, "two within a thousandth are one number");
    assert_eq!(shift(std::iter::empty::<(f64, f64)>()), 0.0, "no member, no shift");
}

#[test]
fn two_numbers_as_frequent_are_ordered_by_the_longest_member() {
    assert_eq!(shift([(0.75, 2.0), (-0.25, 0.5)].into_iter()), 0.75);
    assert_eq!(shift([(-0.25, 0.5), (0.75, 2.0)].into_iter()), 0.75);
    assert_eq!(shift([(0.75, 0.5), (-0.25, 2.0)].into_iter()), -0.25);
}

#[test]
fn a_member_of_a_group_that_keeps_its_box_takes_the_new_drop_times_the_factor() {
    let now = boxed(9.0, 9.0, 9.0, 9.0);
    let new = boxed(1.75, 0.5, 0.25, 0.25);
    assert_eq!(scaled(&now, &new, (2.0, 1.0)), boxed(3.5, 0.5, 0.5, 0.25));
}

#[test]
fn a_changed_place_takes_the_new_drop_times_the_factor_plus_the_shift() {
    let now = boxed(0.5625, 0.5, 0.25, 0.25);
    let old = boxed(0.25, 0.5, 0.25, 0.25);
    let new = boxed(0.5, 0.5, 0.25, 0.25);
    let changed = [true; CELLS.len()];
    assert_eq!(placed(&now, Some(&old), &new, (1.0, 1.0), (0.75, 0.0), Some(&changed)), boxed(1.25, 0.5, 0.25, 0.25));
}

#[test]
fn a_place_the_master_did_not_change_keeps_a_hand_place_and_gains_what_the_box_gained() {
    let now = boxed(0.5625, 0.5, 0.5, 0.25);
    let old = boxed(0.25, 0.5, 0.25, 0.25);
    let new = boxed(0.5, 0.5, 0.25, 0.25);
    let changed = [false; CELLS.len()];
    assert_eq!(placed(&now, Some(&old), &new, (1.0, 1.0), (0.75, 0.0), Some(&changed)), boxed(0.8125, 0.5, 0.5, 0.25));
    assert_eq!(placed(&now, Some(&old), &new, (2.0, 1.0), (0.0, 0.0), Some(&changed)), boxed(1.0625, 0.5, 0.5, 0.25));
}

#[test]
fn a_changed_length_takes_the_new_drop_times_the_factor_and_an_unchanged_one_stays() {
    let now = boxed(0.25, 0.5, 0.5, 0.25);
    let old = boxed(0.25, 0.5, 0.25, 0.25);
    let new = boxed(0.25, 0.5, 0.125, 0.25);
    let mut changed = [false; CELLS.len()];
    changed[WIDTH] = true;
    assert_eq!(placed(&now, Some(&old), &new, (2.0, 1.0), (0.0, 0.0), Some(&changed)), boxed(0.25, 0.5, 0.25, 0.25));
}

#[test]
fn a_formula_of_a_persons_own_is_never_written_over() {
    let mut now = boxed(0.5, 0.5, 0.5, 0.5);
    now.cells[PIN_X] = Some(Held::Formula(Box::new(Cell::inches(0.5)), 0.5));
    let new = boxed(1.5, 0.5, 0.5, 0.5);
    let changed = [true; CELLS.len()];
    let got = placed(&now, Some(&now), &new, (1.0, 1.0), (0.0, 0.0), Some(&changed));
    assert_eq!(got.cells[PIN_X], now.cells[PIN_X]);
}

#[test]
fn a_shape_of_a_persons_own_moves_with_the_frame_and_keeps_its_size() {
    assert_eq!(carried(&boxed(1.0, 0.5, 0.5, 0.5), (0.25, 0.0)), boxed(1.25, 0.5, 0.5, 0.5));
}

#[test]
fn the_middle_of_a_group_stays_its_middle_and_any_other_local_pin_stays() {
    assert_eq!(local_pin(1.0, 2.0, 3.0), Some(1.5));
    assert_eq!(local_pin(2.0, 2.0, 3.0), None);
    assert_eq!(local_pin(0.6, 2.0, 3.0), None);
}

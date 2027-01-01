//! What a part chooses as it joins, each choice alone.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use super::*;

const RIGHT: Point = (1.0, 0.0);
const LEFT: Point = (-1.0, 0.0);
const UP: Point = (0.0, 1.0);
const DOWN: Point = (0.0, -1.0);

/// A list of the places `from` to `to` for the run and its branch, and of 0 to 5 for a small end.
fn list(from: usize, to: usize) -> impl Fn(SizeRow, usize) -> bool {
    move |row, at| if row == SizeRow::Small { at <= 5 } else { (from..=to).contains(&at) }
}

/// End 1 and 2 are of the run's size, 3 and 4 of the branch's, and end 2 of a reducer is its small one.
#[test]
fn the_size_of_an_end_is_the_runs_the_branchs_or_the_small_ends() {
    assert_eq!([1, 2, 3, 4].map(|n| row_of("double-wye", n)), [SizeRow::Size, SizeRow::Size, SizeRow::Branch, SizeRow::Branch]);
    assert_eq!([1, 2].map(|n| row_of("reducer", n)), [SizeRow::Size, SizeRow::Small]);
    assert_eq!([1, 2].map(|n| row_of("quarter-bend", n)), [SizeRow::Size, SizeRow::Size]);
    let drawn = Drawn { run: 4, second: 2 };
    assert_eq!([SizeRow::Size, SizeRow::Branch, SizeRow::Small].map(|row| size_at(row, drawn)), [4, 2, 2]);
}

#[test]
fn an_inlet_takes_the_outlet_of_the_new_part_and_an_outlet_its_inlet() {
    assert_eq!(own_end(Role::Inlet, &[1, 2, 3]), Some(1));
    assert_eq!(own_end(Role::Outlet, &[1, 2, 3]), Some(2));
    // A part with one end uses it, and one whose inlet looks at the reader joins by the first end it has.
    assert_eq!((own_end(Role::Inlet, &[1]), own_end(Role::Outlet, &[1])), (Some(1), Some(1)));
    assert_eq!(own_end(Role::Outlet, &[3, 4]), Some(3));
    assert_eq!(own_end(Role::Outlet, &[]), None);
}

/// The turn is the one after which the two ends look at each other, and a quarter turn is exact.
#[test]
fn the_turn_makes_two_ends_look_at_each_other() {
    assert_eq!((turn(LEFT, RIGHT), turn(RIGHT, RIGHT), turn(RIGHT, UP), turn(RIGHT, DOWN)), (0.0, PI, -FRAC_PI_2, FRAC_PI_2));
    let slanted = (FRAC_1_SQRT_2, FRAC_1_SQRT_2);
    for (own, other) in [(UP, slanted), (slanted, LEFT), (slanted, slanted), (DOWN, (0.6, -0.8))] {
        let (sin, cos) = turn(own, other).sin_cos();
        let now = (own.0 * cos - own.1 * sin, own.0 * sin + own.1 * cos);
        assert!((now.0 + other.0).abs() < 1e-12 && (now.1 + other.1).abs() < 1e-12, "{own:?} against {other:?}: {now:?}");
    }
}

/// By the parts of the vectors.
#[test]
fn the_side_is_chosen_whose_inlets_look_up_and_whose_outlet_looks_down() {
    // A quarter bend by its outlet on a branch that looks to the right: swapped, its inlet looks up.
    assert!(swapped(false, RIGHT, RIGHT, &[(Role::Inlet, UP)]));
    // One that is swapped already stays so.
    assert!(swapped(true, LEFT, RIGHT, &[(Role::Inlet, UP)]));
    // The same bend by its inlet on an outlet: its own outlet looks down on the side that is away from the other part.
    assert!(swapped(false, UP, RIGHT, &[(Role::Outlet, RIGHT)]));
    assert!(!swapped(false, UP, LEFT, &[(Role::Outlet, RIGHT)]));
    // A wye by its outlet on an inlet that looks up, and a combination by its inlet on an outlet that looks down, stand alike on both sides: they stay as they are.
    let branch = (FRAC_1_SQRT_2, FRAC_1_SQRT_2);
    for now in [false, true] {
        assert_eq!(swapped(now, DOWN, UP, &[(Role::Inlet, UP), (Role::Inlet, branch)]), now);
        assert_eq!(swapped(now, UP, DOWN, &[(Role::Outlet, DOWN), (Role::Inlet, RIGHT)]), now);
        assert_eq!(swapped(now, DOWN, UP, &[]), now, "a cap has one end");
    }
}

/// The size goes to the row of the end that joins.
#[test]
fn a_part_takes_the_size_of_the_other_end_in_the_row_of_its_own() {
    let drawn = Drawn { run: 3, second: 2 };
    assert_eq!(rows_taken(SizeRow::Size, 4, drawn, false, list(0, 6)), Some(vec![(SizeRow::Size, 4)]));
    assert_eq!(rows_taken(SizeRow::Branch, 1, drawn, false, list(0, 6)), Some(vec![(SizeRow::Branch, 1)]));
    // A branch joined to an end larger than the run raises the run.
    assert_eq!(rows_taken(SizeRow::Branch, 5, drawn, false, list(0, 6)), Some(vec![(SizeRow::Branch, 5), (SizeRow::Size, 5)]));
    // The branch keeps its row where the run gets smaller.
    assert_eq!(rows_taken(SizeRow::Size, 1, drawn, false, list(0, 6)), Some(vec![(SizeRow::Size, 1)]));
    assert_eq!(drawn_after(drawn, &[(SizeRow::Size, 1)], false), Drawn { run: 1, second: 1 }, "it is drawn at the run's size");
    assert_eq!(drawn_after(drawn, &[(SizeRow::Branch, 5), (SizeRow::Size, 5)], false), Drawn { run: 5, second: 5 });
}

/// A reducer whose small end is no longer the smaller takes the next size at its other end.
#[test]
fn a_reducer_keeps_its_small_end_the_smaller() {
    let drawn = Drawn { run: 3, second: 2 };
    let list = || list(1, 6);
    assert_eq!(rows_taken(SizeRow::Size, 2, drawn, true, list()), Some(vec![(SizeRow::Size, 2), (SizeRow::Small, 1)]));
    assert_eq!(rows_taken(SizeRow::Size, 4, drawn, true, list()), Some(vec![(SizeRow::Size, 4)]));
    assert_eq!(rows_taken(SizeRow::Small, 3, drawn, true, list()), Some(vec![(SizeRow::Small, 3), (SizeRow::Size, 4)]));
    assert_eq!(rows_taken(SizeRow::Small, 5, drawn, true, list()), Some(vec![(SizeRow::Small, 5), (SizeRow::Size, 6)]));
    assert_eq!(rows_taken(SizeRow::Small, 0, drawn, true, list()), Some(vec![(SizeRow::Small, 0)]));
    assert_eq!(drawn_after(drawn, &[(SizeRow::Size, 2)], true), Drawn { run: 2, second: 1 });
}

/// A size that a list lacks is not taken, nor is one that would need another the part does not have.
#[test]
fn a_size_that_the_part_does_not_have_is_not_taken() {
    let drawn = Drawn { run: 2, second: 2 };
    assert_eq!(rows_taken(SizeRow::Size, 5, drawn, false, list(1, 4)), None);
    assert_eq!(rows_taken(SizeRow::Size, 0, drawn, false, list(1, 4)), None);
    assert_eq!(rows_taken(SizeRow::Branch, 5, drawn, false, list(1, 4)), None);
    assert_eq!(rows_taken(SizeRow::Size, 0, drawn, true, list(1, 6)), None);
    assert_eq!(rows_taken(SizeRow::Small, 6, drawn, true, list(1, 6)), None);
}

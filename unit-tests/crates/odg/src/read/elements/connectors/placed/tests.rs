use super::*;

#[test]
fn a_turn_counts_as_the_nearest_quarter_and_half_way_as_the_one_below_it() {
    for (degrees, quarters) in [
        (0.0, 0),
        (30.0, 0),
        (45.0, 0),
        (45.1, 1),
        (90.0, 1),
        (100.0, 1),
        (135.0, 1),
        (135.1, 2),
        (180.0, 2),
        (225.0, 2),
        (225.1, 3),
        (270.0, 3),
        (315.0, 3),
        (315.1, 0),
        (359.0, 0),
        (-1.0, 0),
        (-45.0, 3),
        (-90.0, 3),
        (-180.0, 2),
        (450.0, 1),
        (-1000.0, 1),
    ] {
        assert_eq!(quarter_turns(f64::to_radians(degrees)), quarters, "{degrees} degrees");
    }
}

/// The nine places a copy of a drawing holds an angle at, and a sum of such angles, do not take a turn past half way.
#[test]
fn a_rounded_half_way_turn_counts_as_the_exact_one() {
    for (degrees, quarters) in [(45.0, 0), (135.0, 1), (225.0, 2), (315.0, 3)] {
        let exact = f64::to_radians(degrees);
        for off in [-2e-9, -1e-15, 1e-15, 5e-10, 2e-9] {
            assert_eq!(quarter_turns(exact + off), quarters, "{degrees} degrees and {off} radians");
        }
    }
}

#[test]
fn a_turn_that_is_no_number_is_none() {
    for turn in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(quarter_turns(turn), 0, "{turn}");
    }
}

/// The rows are the shape's own top, left, bottom and right, and an id is a side of the page: 0 the top, 1 the right, 2 the bottom, 3 the left.
#[test]
fn a_quarter_turn_takes_each_side_to_the_next_after_the_flips() {
    let ids = |across: (bool, bool), quarters: u32| [0, 1, 2, 3].map(|row| Placed { beside: false, across, quarters }.id(row));
    assert_eq!(ids((false, false), 0), [0, 3, 2, 1]);
    assert_eq!(ids((false, false), 1), [3, 2, 1, 0], "the top faces left");
    assert_eq!(ids((false, false), 2), [2, 1, 0, 3]);
    assert_eq!(ids((false, false), 3), [1, 0, 3, 2], "the top faces right");
    assert_eq!(ids((true, false), 1), [3, 0, 1, 2], "the left, flipped to the right, faces up");
    assert_eq!(ids((false, true), 1), [1, 2, 3, 0]);
}

use super::*;

/// An activity 2 wide and 1 high.
const TASK: Outline = Outline { width: 2.0, height: 1.0 };

fn at(side: Side, along: f64) -> Spot {
    Spot { side, along, off: 0.0 }
}

fn is_near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

#[test]
fn a_place_is_counted_from_the_left_or_the_bottom_end_of_its_side() {
    for (side, wanted) in [(Side::Left, (0.0, 0.25)), (Side::Right, (2.0, 0.25)), (Side::Top, (0.25, 1.0)), (Side::Bottom, (0.25, 0.0))] {
        assert_eq!(TASK.place(at(side, 0.25)), wanted, "{side:?}");
        assert_eq!(TASK.spot(wanted, side), at(side, 0.25), "and back, {side:?}");
    }
}

#[test]
fn a_place_past_an_end_of_its_side_is_at_that_end() {
    assert_eq!(TASK.place(at(Side::Right, 3.0)), (2.0, 1.0));
    assert_eq!(TASK.place(at(Side::Top, -1.0)), (0.0, 1.0));
    let none = Outline { width: -1.0, height: 0.0 };
    assert_eq!(none.place(at(Side::Bottom, 0.5)), (0.0, 0.0), "a side with no length");
}

#[test]
fn a_place_outside_the_line_keeps_its_distance_from_the_line() {
    for side in Side::ALL {
        let spot = Spot { side, along: 0.5, off: 0.05 };
        let back = TASK.spot(TASK.place(spot), side);
        assert!((back.off - 0.05).abs() < 1e-9 && (back.along - 0.5).abs() < 1e-9, "{side:?}: {back:?}");
        assert!((TASK.distance(TASK.place(spot)) - 0.05).abs() < 1e-9, "{side:?}");
    }
}

#[test]
fn the_nearest_side_is_the_one_the_point_is_at_and_the_favoured_one_at_a_corner() {
    for side in Side::ALL {
        assert_eq!(TASK.nearest(TASK.place(at(side, 0.4)), None).side, side);
    }
    let corner = (2.0, 1.0);
    for side in [Side::Right, Side::Top] {
        assert_eq!(TASK.nearest(corner, Some(side)).side, side, "both sides end there");
    }
    assert_eq!(TASK.nearest(corner, Some(Side::Left)).side, Side::Right, "a side that is farther off is not favoured");
}

#[test]
fn the_distance_is_that_from_the_line_inside_and_outside_and_from_the_corner_beyond_it() {
    assert!((TASK.distance((1.0, 0.5)) - 0.5).abs() < 1e-9, "the middle of the activity");
    assert!((TASK.distance((2.3, 0.5)) - 0.3).abs() < 1e-9, "beside it");
    assert!((TASK.distance((2.3, 1.4)) - 0.5).abs() < 1e-9, "past the corner");
    assert!(TASK.distance((0.7, 1.0)) < 1e-9, "on the line");
}

#[test]
fn a_place_on_a_side_is_as_far_along_it_when_the_activity_has_another_size() {
    let wide = Outline { width: 4.0, height: 3.0 };
    let spot = TASK.nearest((1.5, 1.0), None);
    assert!(is_near(wide.place(spot), (1.5, 3.0)), "as far from the left end of the top");
    let small = Outline { width: 1.0, height: 1.0 };
    assert!(is_near(small.place(spot), (1.0, 1.0)), "at the end of a side that is shorter than that");
}

use super::*;

/// A box of 4 by 2 with its lower left corner at the origin.
const BOX: Quad = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)];
const FAR: P = (9.0, 1.0);

#[test]
fn a_point_within_a_quarter_of_a_side_leaves_by_the_nearest_one() {
    assert_eq!(side_of(&BOX, (0.3, 1.0), FAR), Some(Dir::Left));
    assert_eq!(side_of(&BOX, (3.7, 1.0), FAR), Some(Dir::Right));
    assert_eq!(side_of(&BOX, (2.0, 0.2), FAR), Some(Dir::Down));
    assert_eq!(side_of(&BOX, (2.0, 1.8), FAR), Some(Dir::Up));
    // At a quarter is within.
    let tall: Quad = [(0.0, 0.0), (4.0, 0.0), (4.0, 8.0), (0.0, 8.0)];
    assert_eq!(side_of(&tall, (1.0, 4.0), FAR), Some(Dir::Left));
    // Within a quarter of the left side and not of the top, which is nearer: the left side. A Semi-ellipse's point.
    let flat: Quad = [(0.0, 0.0), (2.0, 0.0), (2.0, 0.5), (0.0, 0.5)];
    assert_eq!(side_of(&flat, (0.3, 0.36), FAR), Some(Dir::Left));
    // Within a quarter of both: the nearer one.
    assert_eq!(side_of(&flat, (0.3, 0.4), FAR), Some(Dir::Up));
}

#[test]
fn a_point_farther_in_or_not_inside_has_no_side() {
    assert_eq!(side_of(&BOX, (2.0, 1.0), FAR), None, "the middle");
    assert_eq!(side_of(&BOX, (1.1, 1.0), FAR), None, "past a quarter of every side");
    assert_eq!(side_of(&BOX, (0.0, 1.0), FAR), None, "on a side");
    assert_eq!(side_of(&BOX, (-0.5, 1.0), FAR), None, "outside");
    assert_eq!(side_of(&BOX, (f64::NAN, 1.0), FAR), None);
    assert_eq!(side_of(&[(0.0, 0.0); 4], (0.0, 0.0), FAR), None, "a box of no area");
}

#[test]
fn at_one_distance_the_side_that_faces_the_other_end_more_is_taken() {
    // As near the left side as the bottom.
    assert_eq!(side_of(&BOX, (0.3, 0.3), (-5.0, 0.0)), Some(Dir::Left));
    assert_eq!(side_of(&BOX, (0.3, 0.3), (0.0, -5.0)), Some(Dir::Down));
}

/// Asserts that the line from `at` along `way` leaves the box of `corners` at `want`, a hair past the side at most.
#[track_caller]
fn assert_meets(corners: &Quad, at: P, way: Dir, want: P) {
    let got = meet(corners, at, way).expect("a place on a side");
    assert!(distance_squared(got, want) < 1.0e-14, "{got:?}, {want:?}");
}

#[test]
fn the_side_and_where_it_is_met_turn_and_flip_with_the_box() {
    // The box turned a quarter turn to the left about the origin: its left side is now below.
    let turned: Quad = [(0.0, 0.0), (0.0, 4.0), (-2.0, 4.0), (-2.0, 0.0)];
    assert_eq!(side_of(&turned, (-1.0, 0.3), FAR), Some(Dir::Down));
    assert_meets(&turned, (-1.0, 0.3), Dir::Down, (-1.0, 0.0));
    // Flipped: the corners go the other way round.
    let flipped: Quad = [(4.0, 0.0), (0.0, 0.0), (0.0, 2.0), (4.0, 2.0)];
    assert_eq!(side_of(&flipped, (0.3, 1.0), FAR), Some(Dir::Left));
    assert_meets(&flipped, (0.3, 1.0), Dir::Left, (0.0, 1.0));
}

#[test]
fn a_line_from_inside_meets_the_box_along_its_way() {
    assert_meets(&BOX, (0.3, 1.0), Dir::Left, (0.0, 1.0));
    assert_meets(&BOX, (0.3, 1.0), Dir::Right, (4.0, 1.0));
    assert!(meet(&BOX, (0.3, 1.0), Dir::Left).is_some_and(|met| met.0 < 0.0), "not inside the box by any rounding");
    assert_eq!(meet(&BOX, (-1.0, 1.0), Dir::Left), None, "not inside");
}

#[test]
fn the_glued_point_goes_in_front_of_the_route_and_the_side_between_is_no_corner() {
    let mut points = vec![(0.0, 1.0), (-1.0, 1.0), (-1.0, 3.0), (4.0, 3.0)];
    joined(&mut points, [(0.3, 1.0), (4.0, 2.7)], [Some((0.0, 1.0)), Some((4.0, 3.0))]);
    assert_eq!(points, [(0.3, 1.0), (-1.0, 1.0), (-1.0, 3.0), (4.0, 3.0), (4.0, 2.7)]);
    // A route that turns at once at the side keeps it as a corner.
    let mut points = vec![(0.0, 1.0), (0.0, 3.0), (4.0, 3.0)];
    joined(&mut points, [(0.3, 1.0), (4.0, 3.0)], [Some((0.0, 1.0)), None]);
    assert_eq!(points, [(0.3, 1.0), (0.0, 1.0), (0.0, 3.0), (4.0, 3.0)]);
}

#[test]
fn a_route_that_starts_elsewhere_than_its_side_is_left_as_it_is() {
    let mut points = vec![(2.0, 2.0), (2.0, 3.0)];
    joined(&mut points, [(0.3, 1.0), (2.0, 3.0)], [Some((0.0, 1.0)), None]);
    assert_eq!(points, [(2.0, 2.0), (2.0, 3.0)]);
}

#[test]
fn a_route_is_seen_from_its_sides() {
    let route = [(0.3, 1.0), (-1.0, 1.0), (-1.0, 3.0)];
    assert_eq!(from_sides(&route, [Some((0.0, 1.0)), None]), [(0.0, 1.0), (-1.0, 1.0), (-1.0, 3.0)]);
    assert_eq!(from_sides(&route, [None, None]), route);
}

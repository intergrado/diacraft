//! The ways that an end on a line may leave it by, and what of a route lies on a line.

use super::*;

/// The ways of an end at `at` on the one piece `path`, whose point faces no way.
fn ways(path: &[P], at: P) -> Vec<Dir> {
    LineEnd::new(&[path.to_vec()], at, None, 1.0).ways
}

#[test]
fn a_leg_is_left_by_its_two_sides() {
    assert_eq!(ways(&[(0.0, 0.0), (0.0, 4.0)], (0.0, 1.0)), [Dir::Right, Dir::Left], "upright");
    assert_eq!(ways(&[(0.0, 0.0), (4.0, 0.0)], (1.0, 0.0)), [Dir::Up, Dir::Down], "level");
    assert_eq!(ways(&[(0.0, 0.0), (2.0, 0.0), (4.0, 0.0)], (2.0, 0.0)), [Dir::Up, Dir::Down], "at a point between two legs of one line");
}

#[test]
fn a_corner_is_left_by_its_two_outer_sides_and_an_open_end_by_three() {
    let path = [(0.0, 0.0), (2.0, 0.0), (2.0, 3.0)];
    assert_eq!(ways(&path, (2.0, 0.0)), [Dir::Right, Dir::Down]);
    assert_eq!(ways(&path, (0.0, 0.0)), [Dir::Up, Dir::Left, Dir::Down]);
    assert_eq!(ways(&path, (2.0, 3.0)), [Dir::Right, Dir::Up, Dir::Left]);
}

/// One across for every four along is where a way no longer follows the line.
#[test]
fn a_slanted_line_is_left_by_every_way_that_does_not_follow_it() {
    let at = (0.0, 0.0);
    assert_eq!(ways(&[(-4.0, -4.0), (4.0, 4.0)], at), WAYS);
    assert_eq!(ways(&[(-4.0, -1.0), (4.0, 1.0)], at), WAYS, "on the bound");
    assert_eq!(ways(&[(-4.0, -0.9), (4.0, 0.9)], at), [Dir::Up, Dir::Down], "nearly level");
    assert_eq!(ways(&[(0.9, -4.0), (-0.9, 4.0)], at), [Dir::Right, Dir::Left], "nearly upright");
}

#[test]
fn a_point_that_faces_a_way_is_left_that_way() {
    let end = LineEnd::new(&[vec![(0.0, 0.0), (0.0, 4.0)]], (0.0, 1.0), Some(Dir::Up), 1.0);
    assert_eq!(end.ways, [Dir::Up]);
    assert_eq!(end.legs, [((0.0, 0.0), (0.0, 4.0))]);
}

/// A crossing of a line with itself leaves no way free, and so every way.
#[test]
fn every_way_is_free_where_no_way_is_and_where_the_line_is_not() {
    let cross = [vec![(-1.0, 0.0), (1.0, 0.0)], vec![(0.0, -1.0), (0.0, 1.0)]];
    assert_eq!(LineEnd::new(&cross, (0.0, 0.0), None, 1.0).ways, WAYS);
    assert_eq!(ways(&[(0.0, 0.0), (0.0, 4.0)], (0.5, 1.0)), WAYS, "beside the line");
    assert_eq!(LineEnd::new(&[], (0.0, 0.0), None, 1.0), LineEnd { ways: WAYS.to_vec(), legs: Vec::new() });
}

#[test]
fn a_place_within_a_hundredth_of_an_inch_on_paper_is_on_the_line() {
    let path = [vec![(0.0, 0.0), (0.0, 400.0)]];
    assert_eq!(LineEnd::new(&path, (0.5, 100.0), None, 100.0).ways, [Dir::Right, Dir::Left]);
    assert_eq!(LineEnd::new(&path, (0.5, 100.0), None, 1.0).ways, WAYS);
}

#[test]
fn a_path_of_no_numbers_or_no_length_gives_ways_and_never_stops() {
    for path in [vec![(f64::NAN, 0.0), (1.0, f64::INFINITY)], vec![(1.0, 1.0), (1.0, 1.0)], vec![(f64::MAX, 0.0), (-f64::MAX, 0.0)], vec![(0.0, 0.0)]]
    {
        assert!(!ways(&path, (1.0, 1.0)).is_empty(), "{path:?}");
        assert!(!ways(&path, (f64::NAN, 1.0)).is_empty(), "{path:?}");
    }
}

#[test]
fn the_legs_kept_are_level_or_upright_and_at_most_as_many_as_a_route_is_held_off() {
    let stairs: Vec<P> = (0..200u32).map(|i| (f64::from(i.div_ceil(2)), f64::from(i / 2))).collect();
    let end = LineEnd::new(&[stairs, vec![(0.0, 0.0), (3.0, 5.0)]], (0.0, 0.0), None, 1.0);
    assert_eq!(end.legs.len(), MAX_LEGS);
    assert!(LineEnd::new(&[vec![(0.0, 0.0), (3.0, 5.0)]], (0.0, 0.0), None, 1.0).legs.is_empty(), "a slanted leg");
}

#[test]
fn what_lies_on_a_line_is_measured_and_what_crosses_it_is_counted() {
    let line = [((2.0, 0.0), (2.0, 4.0))];
    assert_eq!(length_along(&[(2.0, 6.0), (2.0, 3.0), (5.0, 3.0)], &line), 1.0);
    assert_eq!(length_along(&[(2.5, 6.0), (2.5, 3.0), (5.0, 3.0)], &line), 0.0, "beside it");
    assert_eq!(length_along(&[(0.0, 1.0), (4.0, 1.0)], &line), 0.0, "across it");
    assert_eq!(crossings(&[(0.0, 1.0), (4.0, 1.0)], &line), 1);
    assert_eq!(crossings(&[(0.0, 1.0), (2.0, 1.0)], &line), 0, "an end on it");
    assert_eq!(crossings(&[(2.0, 6.0), (2.0, 3.0)], &line), 0, "along it");
}

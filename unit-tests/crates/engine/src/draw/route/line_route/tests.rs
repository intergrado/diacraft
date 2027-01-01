//! The first path of a connector with an end on a line, by the facts of its two ends alone.

use super::*;
use crate::draw::line_end::LineEnd;

/// A line that goes straight up.
const UPRIGHT: [P; 2] = [(0.0, 0.0), (0.0, 6.0)];

/// An end at `at` on the line `path`.
fn on(path: &[P], at: P) -> EndFacts {
    EndFacts { line: Some(LineEnd::new(&[path.to_vec()], at, None, 1.0)), ..EndFacts::default() }
}

fn facing(dir: Dir) -> EndFacts {
    EndFacts { dir: Some(dir), ..EndFacts::default() }
}

fn lengths() -> Lengths {
    Lengths::of_quarter_inches(1.0, (0.0, 0.0))
}

fn path(ends: [P; 2], facts: [&EndFacts; 2]) -> (Vec<P>, [Option<Dir>; 2]) {
    line_route(ends, facts, None, &lengths()).unwrap()
}

#[test]
fn a_line_is_met_straight_from_either_side() {
    let end = on(&UPRIGHT, (0.0, 3.0));
    assert_eq!(path([(4.0, 3.0), (0.0, 3.0)], [&facing(Dir::Left), &end]), (vec![(4.0, 3.0), (0.0, 3.0)], [Some(Dir::Left), Some(Dir::Right)]));
    assert_eq!(path([(-4.0, 3.0), (0.0, 3.0)], [&facing(Dir::Right), &end]), (vec![(-4.0, 3.0), (0.0, 3.0)], [Some(Dir::Right), Some(Dir::Left)]));
}

/// The line starts half an inch under the shape: the route turns off before it, and comes in from the side.
#[test]
fn a_route_from_a_shape_in_line_with_the_line_goes_beside_it() {
    let (route, ways) = path([(0.0, 6.5), (0.0, 3.0)], [&facing(Dir::Down), &on(&UPRIGHT, (0.0, 3.0))]);
    assert_eq!(route, [(0.0, 6.5), (0.0, 6.25), (0.25, 6.25), (0.25, 3.0), (0.0, 3.0)]);
    assert_eq!(ways, [Some(Dir::Down), Some(Dir::Right)]);
}

/// The leg of the line that comes in from the right at its foot is not crossed when the way on the left is as short.
#[test]
fn of_two_ways_alike_the_one_that_crosses_the_line_less_is_taken() {
    let line = [(4.0, 2.0), (0.0, 2.0), (0.0, 6.0)];
    let (route, ways) = path([(0.0, 0.0), (0.0, 4.0)], [&facing(Dir::Up), &on(&line, (0.0, 4.0))]);
    assert_eq!(ways[1], Some(Dir::Left), "{route:?}");
    assert_eq!(crossings(&route, &[(line[0], line[1]), (line[1], line[2])]), 0, "{route:?}");
}

#[test]
fn a_free_end_goes_with_the_fewest_corners() {
    let (route, ways) = path([(2.0, 4.5), (0.0, 3.0)], [&EndFacts::default(), &on(&UPRIGHT, (0.0, 3.0))]);
    assert_eq!(route, [(2.0, 4.5), (2.0, 3.0), (0.0, 3.0)]);
    assert_eq!(ways, [Some(Dir::Down), Some(Dir::Right)]);
}

#[test]
fn the_shape_at_the_other_end_is_gone_round() {
    // The point of the shape faces away from the line: the way goes round the shape, and not through it.
    let shape = EndFacts { dir: Some(Dir::Right), quad: Some([(2.0, 2.5), (4.0, 2.5), (4.0, 3.5), (2.0, 3.5)]), ..EndFacts::default() };
    let (route, _) = path([(4.0, 3.0), (0.0, 3.0)], [&shape, &on(&UPRIGHT, (0.0, 3.0))]);
    assert!(!crosses(&route, (4.0, 3.0), Some(Dir::Right), (0.0, 3.0), Some(Dir::Right), shape.quad.as_ref(), None), "{route:?}");
    assert_eq!((route.first(), route.last()), (Some(&(4.0, 3.0)), Some(&(0.0, 3.0))));
}

#[test]
fn no_path_is_made_for_ends_on_no_line_at_one_place_or_at_no_place() {
    let (free, end) = (EndFacts::default(), on(&UPRIGHT, (0.0, 3.0)));
    assert!(line_route([(1.0, 1.0), (0.0, 3.0)], [&free, &free], None, &lengths()).is_none());
    assert!(line_route([(0.0, 3.0), (0.0, 3.0)], [&free, &end], None, &lengths()).is_none());
    assert!(line_route([(f64::NAN, 3.0), (0.0, 3.0)], [&free, &end], None, &lengths()).is_none());
    assert!(line_route([(1.0, f64::INFINITY), (0.0, 3.0)], [&free, &end], None, &lengths()).is_none());
}

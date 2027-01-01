use kurbo::BezPath;

use super::*;
use crate::draw::route::Dir;

/// Two boxes of 2 by 1, the second below the first and to its right.
const ABOVE: Box2 = ((0.0, 5.0), (2.0, 6.0));
const BELOW: Box2 = ((5.0, 1.0), (7.0, 2.0));

const DOWN: Sides = Sides { begin: Dir::Down, end: Dir::Up, joint: Joint::Z };

fn points_at(places: &[P]) -> Vec<ConnectionPoint> {
    (0..).zip(places).map(|(index, at)| ConnectionPoint { index, x: at.0, y: at.1, dir_x: 0.0, dir_y: 0.0 }).collect()
}

/// The triangle of box `of` that stands on its bottom side.
fn triangle((lo, hi): Box2) -> Vec<BezPath> {
    let mut path = BezPath::new();
    path.move_to(lo);
    path.line_to((hi.0, lo.1));
    path.line_to(((lo.0 + hi.0) / 2.0, hi.1));
    path.close_path();
    vec![path]
}

/// [`super::on_sides`] for two shapes of which each side that is asked for has `spots`, on their boxes.
fn placed(sides: &Sides, spots: [Spot; 2], points: [&[ConnectionPoint]; 2], routed: bool) -> Option<(P, P)> {
    on_sides([ABOVE, BELOW], sides, spots, points, [Edge::Box; 2], routed)
}

fn at(places: &[P]) -> Spot {
    Spot::At(places.to_vec())
}

#[test]
fn of_the_places_that_two_sides_have_the_pair_with_the_shortest_way_is_taken() {
    assert_eq!(placed(&DOWN, [at(&[(1.0, 5.0)]), at(&[(6.0, 2.0)])], [&[], &[]], true), Some(((1.0, 5.0), (6.0, 2.0))));
    // Along the legs 0.5 in less from the right one.
    assert_eq!(placed(&DOWN, [at(&[(1.0, 5.0), (1.5, 5.0)]), at(&[(6.0, 2.0)])], [&[], &[]], true), Some(((1.5, 5.0), (6.0, 2.0))));
    // All four ways are 8 in along the legs: the one with the least way across the page.
    assert_eq!(placed(&DOWN, [at(&[(1.0, 5.0), (1.5, 5.5)]), at(&[(6.0, 2.0), (5.5, 1.5)])], [&[], &[]], true), Some(((1.5, 5.5), (5.5, 1.5))));
}

#[test]
fn a_shape_with_points_but_none_on_the_side_offers_those_not_on_the_side_facing_away() {
    let points = points_at(&[(0.5, 6.0), (2.0, 5.5)]);
    let below = || at(&[(6.0, 2.0)]);
    assert_eq!(placed(&DOWN, [Spot::NoPoint, below()], [&points, &[]], true), Some(((2.0, 5.5), (6.0, 2.0))));
    // With those of the side facing away alone nothing is found.
    assert_eq!(placed(&DOWN, [Spot::NoPoint, below()], [&points[..1], &[]], true), None);
    // A connector of a file that DiaCraft does not route keeps to the nearest places.
    assert_eq!(placed(&DOWN, [Spot::NoPoint, below()], [&points, &[]], false), None);
}

#[test]
fn an_end_on_a_slope_stands_where_the_way_to_the_middle_of_the_side_leaves_the_shape() {
    let drawn = triangle(BELOW);
    let level = Sides { begin: Dir::Right, end: Dir::Left, joint: Joint::Z };
    let spots = [at(&[(2.0, 5.5)]), Spot::NotDrawn];
    let (begin, end) = on_sides([ABOVE, BELOW], &level, spots, [&[], &[]], [Edge::Box, Edge::Paths(&drawn)], true).unwrap();
    assert!(begin == (2.0, 5.5) && (end.0 - 5.5).abs() < 1.0e-9 && (end.1 - 1.5).abs() < 1.0e-9, "{begin:?} .. {end:?}");
}

#[test]
fn the_way_to_a_corner_ends_on_it_or_on_the_outline_before_it() {
    assert_eq!(corner(ABOVE, middle(BELOW)), (2.0, 5.0));
    assert_eq!(corner(BELOW, middle(ABOVE)), (5.0, 2.0));
    assert_eq!(exit(Edge::Box, ABOVE, (2.0, 5.0)), Some((2.0, 5.0)));
    // The slope of the triangle from (5, 1) to (6, 2) meets the way from (6, 1.5) to (5, 2) a third of the way there.
    let drawn = triangle(BELOW);
    let on = exit(Edge::Paths(&drawn), BELOW, (5.0, 2.0)).unwrap();
    assert!((on.0 - (6.0 - 1.0 / 3.0)).abs() < 1.0e-9 && (on.1 - (1.5 + 1.0 / 6.0)).abs() < 1.0e-9, "{on:?}");
    assert_eq!(exit(Edge::Box, ABOVE, middle(ABOVE)), None);
}

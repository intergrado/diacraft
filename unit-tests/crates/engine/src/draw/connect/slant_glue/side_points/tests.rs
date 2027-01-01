use Dir::{Down, Left, Right, Up};

use super::*;

/// A box 1.6 by 0.75 round (2.4, 5.75).
const BOX: Box2 = ((1.6, 5.375), (3.2, 6.125));

/// The middles of the two sides, where no two ways are as short and so they say nothing.
const MIDDLES: [P; 2] = [(0.0, 0.0); 2];

/// The place in the box at the shares `across` and `up` of it.
fn share((across, up): P) -> P {
    (1.6 + 1.6 * across, 5.375 + 0.75 * up)
}

#[test]
fn a_place_is_on_the_side_it_stands_at_and_one_by_a_corner_on_the_left_or_the_right_one() {
    for (at, side) in [
        // The eight points of a Rounded Rectangle.
        ((0.0, 0.5), Left),
        ((1.0, 0.5), Right),
        ((0.5, 0.0), Down),
        ((0.5, 1.0), Up),
        ((0.03, 0.94), Left),
        ((0.97, 0.94), Right),
        ((0.03, 0.06), Left),
        ((0.97, 0.06), Right),
        // The corners themselves, and places on the line of the top near one.
        ((0.0, 1.0), Left),
        ((1.0, 0.0), Right),
        ((0.05, 1.0), Up),
        ((0.2, 1.0), Up),
        // Inside the box, near one side and near two of them.
        ((0.5, 0.8), Up),
        ((0.2, 0.05), Down),
        ((0.05, 0.2), Left),
        // Beside the box.
        ((1.2, 0.5), Right),
        ((0.5, -0.3), Down),
    ] {
        assert_eq!(side_at(BOX, share(at)), Some(side), "{at:?}");
    }
    for at in [(0.5, 0.5), (0.3, 0.3), (0.26, 0.74), (f64::NAN, 0.5), (0.5, f64::INFINITY)] {
        assert_eq!(side_at(BOX, share(at)), None, "{at:?}");
    }
}

fn point(index: u32, at: P) -> ConnectionPoint {
    let (x, y) = share(at);
    ConnectionPoint { index, x, y, dir_x: 0.0, dir_y: 0.0 }
}

#[test]
fn a_shape_whose_points_all_stand_well_inside_it_offers_none() {
    let corners = [share((0.0, 0.0)), share((1.0, 0.0)), share((1.0, 1.0)), share((0.0, 1.0))];
    let turned = corners.map(|(x, y)| (y, -x));
    let (middle, side) = (point(0, (0.5, 0.5)), point(1, (0.5, 0.9)));
    for (points, offers) in [(vec![middle], false), (vec![middle, side], true), (vec![], false), (vec![point(0, (0.25, 0.25))], false)] {
        assert_eq!(offers_a_point(&corners, &points), offers, "{points:?}");
        let there: Vec<ConnectionPoint> = points.iter().map(|p| ConnectionPoint { x: p.y, y: -p.x, ..*p }).collect();
        assert_eq!(offers_a_point(&turned, &there), offers, "turned: {points:?}");
    }
    // A shape with no box has nothing to stand inside of.
    assert!(offers_a_point(&[(1.0, 1.0); 4], &[middle]));
}

#[test]
fn a_point_that_faces_along_its_side_or_past_the_box_is_on_the_side_it_stands_at() {
    for (at, (dir_x, dir_y), side) in [
        // In the middle of a side, along it.
        ((0.0, 0.5), (0.0, 1.0), Some(Left)),
        ((1.0, 0.5), (0.0, -3.0), Some(Right)),
        ((0.5, 0.0), (1.0, 0.0), Some(Down)),
        // Beside the box, with a way that runs past it.
        ((0.7, -0.2), (-1.0, 0.0), Some(Right)),
        ((0.3, 1.2), (-1.0, 0.0), Some(Left)),
        ((1.2, 1.0), (0.0, -1.0), Some(Up)),
        ((-0.2, 0.1), (0.0, 1.0), Some(Down)),
        // Out of its side, into the shape, and on a slant.
        ((0.0, 0.5), (-1.0, 0.0), None),
        ((0.5, 1.0), (0.0, -1.0), None),
        ((0.0, 0.5), (0.5, 1.0), None),
        // At a corner, inside the box, and outside it with a way that crosses it.
        ((0.0, 1.0), (0.0, 1.0), None),
        ((0.1, 0.5), (0.0, 1.0), None),
        ((1.2, 0.5), (-1.0, 0.0), None),
    ] {
        let given = ConnectionPoint { dir_x, dir_y, ..point(0, at) };
        assert_eq!(beside_its_way(BOX, &given, Dir::from_vector(dir_x, dir_y).unwrap()), side, "{at:?} facing {dir_x}, {dir_y}");
    }
}

#[test]
fn a_point_stands_before_another_where_it_is_farther_out_by_as_much_as_it_is_aside() {
    for (one, before) in [((3.0, 0.0), true), ((2.9, 0.0), true), ((3.1, 0.0), false), ((0.0, 0.0), true), ((-3.0, 0.0), true), ((0.0, 3.5), false)] {
        assert_eq!(stands_before(one, (0.0, 3.0), Down), before, "{one:?}");
    }
    assert!(stands_before((5.0, 1.0), (4.0, 2.0), Right) && !stands_before((4.0, 2.0), (5.0, 1.0), Right));
}

#[test]
fn of_ways_as_short_along_the_legs_the_one_with_the_least_way_across_is_taken() {
    // Both are 4 from the origin along the legs.
    assert_eq!(shortest_pair([&[(4.0, 0.0), (3.0, 1.0)], &[(0.0, 0.0)]], [(4.0, 0.0), (0.0, 0.0)]), Some(((3.0, 1.0), (0.0, 0.0))));
    assert_eq!(shortest_pair([&[(1.0, 3.0), (0.0, 4.0)], &[(0.0, 0.0)]], MIDDLES), Some(((0.0, 4.0), (0.0, 0.0))));
}

#[test]
fn the_shortest_way_is_measured_along_the_legs_and_the_first_of_equals_is_taken() {
    // In a straight line (3, 3) is nearer to the origin than (0, 5), and along the legs farther.
    assert_eq!(shortest_pair([&[(3.0, 3.0), (0.0, 5.0)], &[(0.0, 0.0)]], MIDDLES), Some(((0.0, 5.0), (0.0, 0.0))));
    // Both are 1 along the legs, 1 across and as near the middles.
    assert_eq!(shortest_pair([&[(1.0, 0.0), (-1.0, 0.0)], &[(0.0, 0.0)]], MIDDLES), Some(((1.0, 0.0), (0.0, 0.0))));
    assert_eq!(shortest_pair([&[(-1.0, 0.0), (1.0, 0.0)], &[(0.0, 0.0)]], MIDDLES), Some(((-1.0, 0.0), (0.0, 0.0))));
    assert_eq!(shortest_pair([&[], &[(0.0, 0.0)]], MIDDLES), None);
    assert_eq!(shortest_pair([&[(f64::NAN, 0.0)], &[(0.0, 0.0)]], MIDDLES), None);
}

#[test]
fn of_ways_as_short_the_one_whose_ends_are_nearest_the_middles_together_is_taken() {
    // Three places on each of two level sides that face each other, 0.25 apart, the middle one first, in the middle or last.
    let (below, above) = ([0.75, 0.5, 0.25].map(|x| (x, 0.0)), [0.25, 0.5, 0.75].map(|x| (x, 2.0)));
    let pair = |by: f64| {
        let above = above.map(|(x, y)| (x + by, y));
        let (p, q) = shortest_pair([&below, &above], [(0.5, 0.0), (0.5 + by, 2.0)]).unwrap();
        (p.0, q.0 - by)
    };
    for (by, want) in [(0.0, (0.5, 0.5)), (0.25, (0.75, 0.5)), (-0.25, (0.5, 0.75)), (0.5, (0.75, 0.25)), (-0.5, (0.25, 0.75))] {
        assert_eq!(pair(by), want, "{by} to the side");
    }
}

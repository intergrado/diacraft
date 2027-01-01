use super::*;
use crate::draw::route::EPS;
use crate::draw::style::route_style_of;

/// A box 1 by 0.75 whose middle is at (4.5, 6).
const A: Quad = [(4.0, 5.625), (5.0, 5.625), (5.0, 6.375), (4.0, 6.375)];

/// The four middles of the sides of [`A`] with the way out of each.
const SIDES: [(P, Dir); 4] = [((4.0, 6.0), Dir::Left), ((4.5, 5.625), Dir::Down), ((5.0, 6.0), Dir::Right), ((4.5, 6.375), Dir::Up)];

/// 1.5 by 1 in, the centre at the origin.
const B: Quad = [(-0.75, -0.5), (0.75, -0.5), (0.75, 0.5), (-0.75, 0.5)];

fn turning(code: u8) -> Turning {
    Turning { style: route_style_of(f64::from(code)), is_curved: false, upright: Axis::Y, avenue: 0.375, per_inch: 1.0 }
}

fn lengths() -> Lengths {
    Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125))
}

#[test]
fn a_line_between_two_free_places_has_another_way_and_one_from_a_right_angles_point_has_none() {
    let (b, e) = ((6.0, 5.0), (3.0, 6.0));
    let (first, other) = between_free(b, e, &turning(1), &lengths());
    assert_eq!((first[1], other.map(|path| path[1])), ((6.0, 6.0), Some((3.0, 5.0))), "upright first, else level first");
    let (first, other) = between_free(b, e, &turning(6), &lengths());
    assert_eq!((first[1], other.map(|path| path[1])), ((5.8125, 5.0), Some((3.1875, 5.0))), "near the begin, else near the end");
    let (first, other) = between_free(b, e, &turning(4), &lengths());
    assert_eq!((first[1], other), ((3.1875, 5.0), None), "an organization chart's stands near the end already");
    let held = Held { at: (5.0, 6.0), way: Dir::Right, quad: Some(&A), is_whole: false, is_to_centre: false };
    assert_eq!(from_held(&held, (7.0, 5.0), false, &turning(1), &lengths()), Some((vec![(5.0, 6.0), (7.0, 6.0), (7.0, 5.0)], None)));
    // An end with no box to go round has no way of this rule to a place behind it.
    assert_eq!(from_held(&Held { quad: None, ..held }, (3.0, 5.0), false, &turning(1), &lengths()), None);
}

#[test]
fn the_simple_styles_that_name_their_first_leg_and_a_trees_keep_their_row() {
    let bend_of = |code| between_free((0.0, 0.0), (3.0, 2.0), &turning(code), &lengths()).0;
    assert_eq!(bend_of(21), [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0)]);
    assert_eq!(bend_of(22), [(0.0, 0.0), (0.0, 2.0), (3.0, 2.0)]);
    assert_eq!(bend_of(7), [(0.0, 0.0), (1.5, 0.0), (1.5, 2.0), (3.0, 2.0)]);
    let whole = Held { at: (4.5, 5.625), way: Dir::Down, quad: Some(&A), is_whole: true, is_to_centre: false };
    let line = |code, is_curved| from_held(&whole, (4.8, 4.0), false, &Turning { is_curved, ..turning(code) }, &lengths()).unwrap().0;
    // Under a whole shape: near the end, a slant, and a curve along legs that turn half way.
    assert_eq!(line(21, false), [(4.5, 5.625), (4.5, 4.1875), (4.8, 4.1875), (4.8, 4.0)]);
    assert_eq!(line(7, false), [(4.5, 5.625), (4.8, 4.0)]);
    assert_eq!(line(7, true), [(4.5, 5.625), (4.5, 4.8125), (4.8, 4.8125), (4.8, 4.0)]);
}

#[test]
fn a_free_place_that_a_rounding_puts_off_the_line_to_the_other_end_is_reached_by_one_leg() {
    for off in [2.0e-9, -5.0e-7, 0.9e-6] {
        for code in [1, 3, 5, 6, 7, 17, 21, 22] {
            for (b, e, way) in [((5.0, 6.0), (8.0, 6.0 + off), Dir::Right), ((4.5, 6.375), (4.5 + off, 9.0), Dir::Up)] {
                assert_eq!(between_free(b, e, &turning(code), &lengths()), (vec![b, e], None), "{code}, two free places {off} off");
                let held = Held { at: b, way, quad: Some(&A), is_whole: false, is_to_centre: false };
                assert_eq!(from_held(&held, e, false, &turning(code), &lengths()), Some((vec![b, e], None)), "{code}, from a point, {off} off");
                assert_eq!(from_held(&held, e, true, &turning(code), &lengths()), Some((vec![e, b], None)), "{code}, to a point, {off} off");
            }
        }
    }
}

/// What is wrong with a line from `b` to `e`, if anything.
fn fault(points: &[P], b: P, e: P) -> Option<&'static str> {
    let is_square = |leg: &[P]| (leg[0].0 - leg[1].0).abs() < EPS || (leg[0].1 - leg[1].1).abs() < EPS;
    if points.first() != Some(&b) || points.last() != Some(&e) {
        return Some("does not join its ends");
    }
    if points.len() > super::super::MAX_POINTS {
        return Some("has too many points");
    }
    if !points.windows(2).all(is_square) {
        return Some("has a slanted leg");
    }
    (crate::draw::route::flaws(points) > 0).then_some("has a leg of no length or runs back over itself")
}

#[test]
fn a_line_between_two_free_places_at_every_distance_joins_them_by_level_and_upright_legs() {
    let b = (4.0, 6.0);
    let pages = [lengths(), Lengths::of_turns(1.0, (1.0, 1.0), (0.25, 0.25))];
    let mut lines = 0_u32;
    for code in 0..=22 {
        for (page, upright) in pages.iter().flat_map(|page| [Axis::X, Axis::Y].map(|upright| (page, upright))) {
            let turning = Turning { upright, ..turning(code) };
            for (x, y) in (-20..=20).flat_map(|x| (-20..=20).map(move |y| (x, y))).filter(|place| *place != (0, 0)) {
                let e = (b.0 + f64::from(x) / 16.0, b.1 + f64::from(y) / 16.0);
                let (first, other) = between_free(b, e, &turning, page);
                for path in [Some(&first), other.as_ref()].into_iter().flatten() {
                    assert_eq!(fault(path, b, e), None, "{code}, upright along {upright:?}, to {e:?}: {path:?}");
                    assert_eq!(path.len() == 2, x == 0 || y == 0, "{code}, upright along {upright:?}, to {e:?}: {path:?}");
                    lines += 1;
                }
            }
        }
    }
    assert!(lines > 150_000, "{lines}");
}

#[test]
fn a_line_between_a_side_of_a_shape_and_a_free_place_at_every_distance_leaves_by_the_side_and_goes_round_the_shape() {
    let page = lengths();
    let (mut round, mut ahead) = (0_u32, 0_u32);
    for (code, upright) in [1, 3, 4, 5, 6, 7, 17, 21, 22].into_iter().flat_map(|code| [Axis::X, Axis::Y].map(|upright| (code, upright))) {
        let turning = Turning { upright, is_curved: true, ..turning(code) };
        for (at, way) in SIDES {
            for (x, y) in (-12..=20).flat_map(|x| (-12..=18).map(move |y| (4.0 + f64::from(x) / 8.0, 5.625 + f64::from(y) / 8.0))) {
                let free = (x, y);
                let is_in_line = beside(at, free, run_of(way)) < EPS;
                let is_inside = x > 4.0 && x < 5.0 && y > 5.625 && y < 6.375;
                if super::super::near(at, free) {
                    continue;
                }
                for (is_whole, is_begin_free) in [(false, false), (false, true), (true, false), (true, true)] {
                    let held = Held { at, way, quad: Some(&A), is_whole, is_to_centre: false };
                    let (first, other) = from_held(&held, free, is_begin_free, &turning, &page).unwrap();
                    for mut path in [Some(first), other].into_iter().flatten() {
                        if is_begin_free {
                            path.reverse();
                        }
                        let what = format!(
                            "{code}, upright along {upright:?}, {way:?} to {free:?}, whole {is_whole}, a free begin {is_begin_free}: {path:?}"
                        );
                        assert_eq!(fault(&path, at, free), None, "{what}");
                        // Straight back into the shape, or out by the way of the side.
                        let is_straight_in = is_inside && is_in_line && path.len() == 2;
                        assert!(is_straight_in || dot(sub(path[1], at), way.vector()) > 0.0, "does not leave by its way: {what}");
                        assert!(is_inside || crate::draw::route_clear::clear(&path, &[&A], 0.0), "goes through the shape: {what}");
                    }
                    let is_behind = dot(sub(free, at), way.vector()) <= ON_EDGE;
                    if is_behind { round += 1 } else { ahead += 1 }
                }
            }
        }
    }
    assert!(round > 30_000 && ahead > 30_000, "{round} round, {ahead} ahead");
}

/// A point of a frame, or a way, with the two axes changed over.
fn over((x, y): P) -> P {
    (y, x)
}

fn way_over(way: Dir) -> Dir {
    match way {
        Dir::Down => Dir::Left,
        Dir::Up => Dir::Right,
        Dir::Left => Dir::Down,
        Dir::Right => Dir::Up,
    }
}

/// The path from the point `at` of the shape `quad`, which faces `way`, to a place in it, in a frame in which `upright` stands upright on the page: to its glued centre, or to a free place.
fn path_into(quad: &Quad, (at, way): (P, Dir), to: P, is_to_centre: bool, upright: Axis, code: u8) -> Vec<P> {
    let held = Held { at, way, quad: Some(quad), is_whole: false, is_to_centre };
    let line = |is_begin_free| from_held(&held, to, is_begin_free, &Turning { upright, ..turning(code) }, &lengths()).unwrap();
    let ((path, other), (mut back, _)) = (line(false), line(true));
    back.reverse();
    assert_eq!((&back, other), (&path, None), "drawn the other way it is the same");
    assert_eq!(fault(&path, at, to), None, "{code}, upright along {upright:?}, {way:?} to {to:?}: {path:?}");
    path
}

/// That a line from a point of [`B`] into it runs along `path` with every style, and in a frame that lies on its side along the same with the axes changed over.
fn assert_path(way: Dir, is_to_centre: bool, path: &[P]) {
    let (at, to) = (path[0], path[path.len() - 1]);
    for code in 0..=22 {
        assert_eq!(path_into(&B, (at, way), to, is_to_centre, Axis::Y, code), path, "{code}, {way:?} to {to:?}");
        let lying: Vec<P> = path.iter().copied().map(over).collect();
        assert_eq!(
            path_into(&B.map(over), (over(at), way_over(way)), over(to), is_to_centre, Axis::X, code),
            lying,
            "{code}, {way:?} to {to:?}, on its side"
        );
    }
}

#[test]
fn the_glued_centre_of_its_own_shape_is_reached_from_below_round_the_shape_and_straight_from_the_bottom() {
    assert_path(Dir::Down, true, &[(0.0, -0.5), (0.0, 0.0)]);
    assert_path(Dir::Up, true, &[(0.0, 0.5), (0.0, 0.6875), (0.9375, 0.6875), (0.9375, -0.6875), (0.0, -0.6875), (0.0, 0.0)]);
    assert_path(Dir::Left, true, &[(-0.75, 0.0), (-0.9375, 0.0), (-0.9375, -0.6875), (0.0, -0.6875), (0.0, 0.0)]);
    assert_path(Dir::Right, true, &[(0.75, 0.0), (0.9375, 0.0), (0.9375, -0.6875), (0.0, -0.6875), (0.0, 0.0)]);
}

#[test]
fn a_free_place_in_its_own_shape_is_reached_by_the_side_that_the_line_left_and_straight_where_the_two_are_in_line() {
    assert_path(Dir::Left, false, &[(-0.75, 0.0), (-0.875, 0.0), (-0.875, 0.3), (0.3, 0.3)]);
    assert_path(Dir::Right, false, &[(0.75, 0.0), (0.875, 0.0), (0.875, 0.3), (-0.3, 0.3)]);
    assert_path(Dir::Up, false, &[(0.0, 0.5), (0.0, 0.625), (-0.3, 0.625), (-0.3, 0.2)]);
    assert_path(Dir::Down, false, &[(0.0, -0.5), (0.0, -0.625), (-0.3, -0.625), (-0.3, -0.2)]);
    assert_path(Dir::Down, false, &[(0.0, -0.5), (0.0, -0.625), (0.5, -0.625), (0.5, 0.3)]);
    for to in [(0.0, 0.0), (0.3, 0.0), (-0.6, 0.0)] {
        assert_path(Dir::Left, false, &[(-0.75, 0.0), to]);
        assert_path(Dir::Right, false, &[(0.75, 0.0), to]);
    }
    for to in [(0.0, 0.0), (0.0, 0.25), (0.0, -0.25)] {
        assert_path(Dir::Up, false, &[(0.0, 0.5), to]);
        assert_path(Dir::Down, false, &[(0.0, -0.5), to]);
    }
}

/// That a line on `page` from a point of [`B`] into it runs along `path`, and in a frame that lies on its side along the same with the axes changed over.
fn assert_path_on(page: &Lengths, way: Dir, is_to_centre: bool, path: &[P]) {
    let (at, to) = (path[0], path[path.len() - 1]);
    let held = Held { at, way, quad: Some(&B), is_whole: false, is_to_centre };
    assert_eq!(from_held(&held, to, false, &turning(1), page), Some((path.to_vec(), None)), "{way:?} to {to:?}");
    let quad = B.map(over);
    let held = Held { at: over(at), way: way_over(way), quad: Some(&quad), ..held };
    let lying: Vec<P> = path.iter().copied().map(over).collect();
    let turning = Turning { upright: Axis::X, ..turning(1) };
    assert_eq!(from_held(&held, over(to), false, &turning, &page.changed_over()), Some((lying, None)), "{way:?} to {to:?}, on its side");
}

#[test]
fn a_line_to_a_free_place_in_its_own_shape_runs_the_pages_connector_to_shape_off_it() {
    // At most a third of the space between shapes, and each axis by its own cells.
    let page = Lengths::of_turns(1.0, (0.75, 0.75), (0.4, 0.4));
    assert_path_on(&page, Dir::Left, false, &[(-0.75, 0.0), (-1.0, 0.0), (-1.0, 0.3), (0.3, 0.3)]);
    let page = Lengths::of_turns(1.0, (0.375, 0.75), (0.0625, 0.125));
    assert_path_on(&page, Dir::Left, false, &[(-0.75, 0.0), (-0.8125, 0.0), (-0.8125, 0.3), (0.3, 0.3)]);
    assert_path_on(&page, Dir::Up, false, &[(0.0, 0.5), (0.0, 0.625), (0.3, 0.625), (0.3, 0.3)]);
}

#[test]
fn a_line_to_the_glued_centre_of_its_own_shape_runs_half_the_space_between_shapes_off_it_on_each_axis() {
    let page = Lengths::of_turns(1.0, (0.75, 0.375), (0.125, 0.125));
    assert_path_on(&page, Dir::Left, true, &[(-0.75, 0.0), (-1.125, 0.0), (-1.125, -0.6875), (0.0, -0.6875), (0.0, 0.0)]);
    assert_path_on(&page, Dir::Up, true, &[(0.0, 0.5), (0.0, 0.6875), (1.125, 0.6875), (1.125, -0.6875), (0.0, -0.6875), (0.0, 0.0)]);
}

#[test]
fn a_line_into_a_turned_shape_stays_outside_it_up_to_its_last_leg_and_never_runs_back_over_itself() {
    let page = lengths();
    let mut lines = 0_u32;
    for degrees in [10.0_f64, 30.0, 45.0, 60.0, 80.0] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let turned = |(x, y): P| (x * cos - y * sin, x * sin + y * cos);
        let quad: Quad = B.map(turned);
        let (left, bottom, right, top) = extent(&quad);
        for (at, out) in [((0.0, -0.5), (0.0, -1.0)), ((0.75, 0.0), (1.0, 0.0)), ((0.0, 0.5), (0.0, 1.0)), ((-0.75, 0.0), (-1.0, 0.0))] {
            let facing = turned(out);
            let (at, way) = (turned(at), Dir::from_vector(facing.0, facing.1).unwrap());
            let places = (-9..=9).flat_map(|x| (-9..=9).map(move |y| (f64::from(x) / 10.0, f64::from(y) / 10.0)));
            for (to, is_to_centre) in std::iter::once(((0.0, 0.0), true)).chain(places.map(|place| (place, false))) {
                if !(is_to_centre || holds(&quad, to)) || dot(sub(to, at), way.vector()) > ON_EDGE {
                    continue;
                }
                for upright in [Axis::X, Axis::Y] {
                    let path = path_into(&quad, (at, way), to, is_to_centre, upright, 1);
                    let past = if is_to_centre { page.jog.0 } else { page.node.0 } - ON_EDGE;
                    let is_outside = |leg: &[P]| {
                        let (a, b) = (leg[0], leg[1]);
                        a.0.max(b.0) <= left - past || a.0.min(b.0) >= right + past || a.1.max(b.1) <= bottom - past || a.1.min(b.1) >= top + past
                    };
                    let what = format!("turned by {degrees}, from {at:?} to {to:?}, upright along {upright:?}: {path:?}");
                    assert!(path[1..path.len() - 1].windows(2).all(is_outside), "{what}");
                    lines += 1;
                }
            }
        }
    }
    assert!(lines > 1_000, "{lines}");
}

#[test]
fn a_line_to_a_place_beside_a_shape_that_stands_on_a_corner_goes_round_it() {
    // A square turned by 45 degrees, whose upper right side has a point in its middle that faces up: the place is straight under the point beside the lower right side, outside the shape and within
    // its height.
    let diamond: Quad = [(4.0, 5.0), (5.0, 6.0), (4.0, 7.0), (3.0, 6.0)];
    let path = |to| path_into(&diamond, ((4.5, 6.5), Dir::Up), to, false, Axis::Y, 1);
    assert_eq!(path((4.5, 5.25)), [(4.5, 6.5), (4.5, 6.6875), (5.1875, 6.6875), (5.1875, 5.25), (4.5, 5.25)]);
    assert_eq!(path((4.5, 5.75)), [(4.5, 6.5), (4.5, 5.75)], "a place in it is reached straight");
}

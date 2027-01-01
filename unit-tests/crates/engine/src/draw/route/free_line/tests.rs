use Dir::{Down, Left, Right, Up};

use super::*;

/// Every way a frame may have the page's right and its down.
const FRAMES: [[Dir; 2]; 8] = [[Right, Down], [Right, Up], [Left, Down], [Left, Up], [Up, Left], [Up, Right], [Down, Left], [Down, Right]];

/// The lines of a page of `per_inch` drawing units to an inch with an average shape size of 0.25 in and `between` inches between shapes, with a color scheme or without one.
fn on_page(per_inch: f64, between: P, has_scheme: bool) -> FreeLine {
    let on_paper = |(x, y): P| (x * per_inch, y * per_inch);
    FreeLine::new(per_inch, (on_paper((0.25, 0.25)), on_paper(between)), has_scheme, [Right, Down])
}

/// [`on_page`] with a color scheme.
fn line(per_inch: f64, between: P) -> FreeLine {
    on_page(per_inch, between, true)
}

/// The route on a US page with a color scheme and the usual spacing from the origin to `e`.
fn route(e: P) -> Vec<P> {
    line(1.0, (0.375, 0.375)).route((0.0, 0.0), e).0
}

fn near(got: &[P], want: &[P]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9)
}

/// Whether the one bend from the origin to `e` goes across the page first.
fn is_level_first(e: P) -> bool {
    let path = route(e);
    assert_eq!(path.len(), 3, "{e:?}: {path:?}");
    path[1] == (e.0, 0.0)
}

/// What is wrong with a line from `b` to `e`, if anything: an end that is not its own, a leg that is not level or upright, one of no length, or one that runs back over the last.
fn fault(points: &[P], b: P, e: P) -> Option<&'static str> {
    let legs: Vec<P> = points.windows(2).map(|leg| sub(leg[1], leg[0])).collect();
    if points.first() != Some(&b) || points.last() != Some(&e) {
        Some("does not join its ends")
    } else if legs.iter().any(|leg| leg.0 != 0.0 && leg.1 != 0.0) {
        Some("has a slanted leg")
    } else if legs.iter().any(|leg| leg.0 == 0.0 && leg.1 == 0.0) {
        Some("has a leg of no length")
    } else {
        // Of two legs that are level or upright one runs along the other or across it.
        legs.windows(2).any(|legs| dot(legs[0], legs[1]) != 0.0).then_some("goes on or runs back along one line")
    }
}

#[test]
fn a_long_level_line_steps_down_and_a_long_upright_one_to_the_right_either_way() {
    for way in [1.0, -1.0] {
        for length in [0.25, 0.5, 0.625] {
            assert_eq!(route((way * length, 0.0)), [(0.0, 0.0), (way * length, 0.0)], "{length} level");
            assert_eq!(route((0.0, way * length)), [(0.0, 0.0), (0.0, way * length)], "{length} upright");
        }
        for length in [0.63, 1.0, 9.0] {
            let to = way * length;
            assert_eq!(route((to, 0.0)), [(0.0, 0.0), (0.0, -0.1875), (to, -0.1875), (to, 0.0)], "{length} level");
            assert_eq!(route((0.0, to)), [(0.0, 0.0), (0.1875, 0.0), (0.1875, to), (0.0, to)], "{length} upright");
        }
    }
}

#[test]
fn a_step_is_half_the_space_between_shapes_and_on_a_page_with_a_scheme_no_less_than_0_176_in() {
    // The step down goes by the space up and down, and how long a level line runs straight by the one across. The same for an upright line with the two changed over.
    for (between, step, longest) in [((0.3, 0.6), 0.3, 0.55), ((1.0, 0.375), 0.1875, 1.25), ((0.375, 0.2), 0.176, 0.625)] {
        let page = line(1.0, between);
        assert!(near(&page.route((0.0, 0.0), (2.0, 0.0)).0, &[(0.0, 0.0), (0.0, -step), (2.0, -step), (2.0, 0.0)]), "{between:?}");
        assert_eq!([longest, longest + 0.01].map(|x| page.route((0.0, 0.0), (x, 0.0)).0.len()), [2, 4], "{between:?}");
        let turned = line(1.0, (between.1, between.0));
        assert!(near(&turned.route((0.0, 0.0), (0.0, 2.0)).0, &[(0.0, 0.0), (step, 0.0), (step, 2.0), (0.0, 2.0)]), "{between:?}");
        assert_eq!([longest, longest + 0.01].map(|y| turned.route((0.0, 0.0), (0.0, y)).0.len()), [2, 4], "{between:?}");
    }
    let plain = on_page(1.0, (0.2, 0.1), false);
    assert_eq!(plain.route((0.0, 0.0), (2.0, 0.0)).0[1], (0.0, -0.05));
    assert_eq!(plain.route((0.0, 0.0), (0.0, 2.0)).0[1], (0.1, 0.0));
}

#[test]
fn on_a_page_without_a_scheme_a_long_line_a_hair_off_its_way_has_its_long_leg_first() {
    let plain = on_page(1.0, (0.375, 0.375), false);
    for off in [0.001, 0.02, 0.117, 0.118] {
        for way in [1.0, -1.0] {
            assert_eq!(plain.route((0.0, 0.0), (2.0 * way, off)).0[1], (2.0 * way, 0.0), "{off} off level");
            assert_eq!(plain.route((0.0, 0.0), (off, 2.0 * way)).0[1], (0.0, 2.0 * way), "{off} off upright");
        }
    }
}

#[test]
fn a_line_that_is_nearly_level_or_upright_and_long_has_its_short_leg_first() {
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        // Nearly level: up first. A little more, and the long leg across comes first.
        let nearly_level = [0.02, 0.117, 0.118, 0.3, 0.625].map(|up| is_level_first((2.0 * x, up * y)));
        assert_eq!(nearly_level, [false, false, true, true, true], "{x}, {y}");
        // Nearly upright: across first. A little more, and it is up first, as everywhere else.
        let nearly_upright = [0.02, 0.117, 0.118, 0.3, 0.625].map(|across| is_level_first((across * x, 2.0 * y)));
        assert_eq!(nearly_upright, [true, true, false, false, false], "{x}, {y}");
    }
}

#[test]
fn a_bend_goes_across_first_where_it_alone_is_long_across() {
    for (e, want) in [
        ((0.62, 0.3), false),
        ((0.63, 0.3), true),
        ((2.0, 0.62), true),
        ((2.0, 0.63), false),
        ((2.0, 2.0), false),
        ((0.3, 0.3), false),
        // Too short to be nearly level or nearly upright.
        ((0.5, 0.05), false),
        ((0.05, 0.5), false),
    ] {
        assert_eq!(is_level_first(e), want, "{e:?}");
    }
}

#[test]
fn where_a_shape_stands_in_the_way_the_other_way_round_is_tried() {
    let page = line(1.0, (0.375, 0.375));
    assert_eq!(page.route((0.0, 0.0), (2.0, 0.0)).1.unwrap()[1], (0.0, 0.1875), "a level line above");
    assert_eq!(page.route((0.0, 0.0), (0.0, 2.0)).1.unwrap()[1], (-0.1875, 0.0), "an upright one on the left");
    assert_eq!(page.route((0.0, 0.0), (2.0, 2.0)).1.unwrap()[1], (2.0, 0.0), "the other bend");
    assert_eq!(page.route((0.0, 0.0), (0.5, 0.0)).1, None);
}

#[test]
fn on_a_page_drawn_to_scale_every_length_is_one_on_paper() {
    let (small, large) = (line(1.0, (0.375, 0.375)), line(4.0, (0.375, 0.375)));
    for e in [(0.62, 0.0), (0.63, 0.0), (0.0, 1.0), (2.0, 0.11), (2.0, 0.12), (2.0, 0.63), (0.11, -2.0), (1.0, 1.0)] {
        let want: Vec<P> = small.route((0.0, 0.0), e).0.iter().map(|p| (4.0 * p.0, 4.0 * p.1)).collect();
        assert!(near(&large.route((0.0, 0.0), (4.0 * e.0, 4.0 * e.1)).0, &want), "{e:?}");
    }
}

#[test]
fn every_line_joins_its_ends_by_level_and_upright_legs_and_is_the_same_in_every_frame() {
    let offs = [0.0, 0.02, 0.06, 0.09, 0.11, 0.117, LEAST_LEG, 0.118, 0.3, 0.624, 0.625, 0.63, 0.7, 2.0];
    let pages = [
        (1.0, (0.25, 0.25), (0.375, 0.375)),
        (1.0, (0.25, 0.5), (0.5, 0.2)),
        (48.0, (12.0, 12.0), (18.0, 18.0)),
        (1.0, (0.03, 0.03), (0.05, 0.05)),
        (1.0 / 25.4, (0.01, 0.01), (0.02, 0.02)),
    ];
    let b = (3.0, 6.0);
    let mut lines = 0_u32;
    for ((per_inch, size, between), has_scheme) in pages.into_iter().flat_map(|page| [(page, true), (page, false)]) {
        let page = FreeLine::new(per_inch, (size, between), has_scheme, [Right, Down]);
        let ends = offs.iter().flat_map(|x| offs.iter().map(move |y| (*x, *y))).flat_map(|(x, y)| [(x, y), (-x, y), (x, -y), (-x, -y)]);
        for off in ends.filter(|off| *off != (0.0, 0.0)) {
            let e = (b.0 + off.0 * per_inch, b.1 + off.1 * per_inch);
            let (first, other) = page.route(b, e);
            let what = format!("{per_inch} to the inch, {size:?} and {between:?}, a scheme {has_scheme}, to {e:?}: {first:?}, else {other:?}");
            let is_in_line = off.0 == 0.0 || off.1 == 0.0;
            match (&first[..], &other) {
                ([_, _], None) => assert!(is_in_line, "{what}"),
                ([_, one, _], Some(two)) => {
                    assert!(!is_in_line && [*one, two[1]].iter().all(|at| *at == (e.0, b.1) || *at == (b.0, e.1)) && *one != two[1], "{what}")
                }
                ([_, one, _, _], Some(two)) => {
                    // The step is as long the other way round: half of the space, and with a scheme no shorter than the least.
                    let (out, back) = (sub(*one, b), sub(two[1], b));
                    assert!(is_in_line && (out.0 + back.0).abs() < 1.0e-9 && (out.1 + back.1).abs() < 1.0e-9, "{what}");
                    let half = if off.1 == 0.0 { between.1 } else { between.0 } / 2.0;
                    let want = if has_scheme { half.max(0.176 * per_inch) } else { half };
                    assert!((out.0.max(-out.1) - want).abs() < 1.0e-9, "{what}");
                }
                _ => panic!("{what}"),
            }
            for path in [Some(&first), other.as_ref()].into_iter().flatten() {
                assert_eq!(fault(path, b, e), None, "{what}");
                lines += 1;
            }
            for frame in FRAMES {
                // A place of the page in the frame, whose right and down it has `x` along and `y` against.
                let ((rx, ry), (dx, dy)) = (frame[0].vector(), frame[1].vector());
                let there = |(x, y): P| (x * rx - y * dx, x * ry - y * dy);
                let (turned, turned_other) = FreeLine::new(per_inch, (size, between), has_scheme, frame).route(there(b), there(e));
                let on_page = |path: &[P]| path.iter().copied().map(there).collect::<Vec<P>>();
                assert!(near(&turned, &on_page(&first)), "{what}, in {frame:?}: {turned:?}");
                assert_eq!(turned_other.is_some(), other.is_some(), "{what}, in {frame:?}");
                assert!(turned_other.is_none_or(|path| near(&path, &on_page(other.as_deref().unwrap()))), "{what}, in {frame:?}");
            }
        }
    }
    assert!(lines > 5_000, "{lines}");
}

#[test]
fn a_line_that_a_rounding_puts_off_its_level_steps_as_a_level_one_by_legs_that_are_level_and_upright() {
    let page = line(1.0, (0.375, 0.375));
    for off in [1.0e-9, 2.0e-9, -5.0e-7, 0.9e-6] {
        let (b, e) = ((0.0, 6.0), (2.0, 6.0 + off));
        let (path, other) = page.route(b, e);
        assert_eq!((path.len(), fault(&path, b, e), fault(&other.unwrap(), b, e)), (4, None, None), "level, {off} off: {path:?}");
        let (b, e) = ((6.0, 0.0), (6.0 + off, 2.0));
        let (path, other) = page.route(b, e);
        assert_eq!((path.len(), fault(&path, b, e), fault(&other.unwrap(), b, e)), (4, None, None), "upright, {off} off: {path:?}");
        assert_eq!(page.route((6.0, 0.0), (6.0 + off, 0.5)), (vec![(6.0, 0.0), (6.0 + off, 0.5)], None), "a short one");
    }
}

#[test]
fn at_a_limit_a_line_goes_by_the_same_side_of_it_wherever_it_stands() {
    let page = line(1.0, (0.375, 0.375));
    for at in (0..1_100).map(|n| f64::from(n) / 100.0) {
        // As a cell keeps a sum: to nine places.
        let kept = |v: f64| (v * 1.0e9).round() / 1.0e9;
        let b = (1.0, at);
        // Just two thirds of the least step off is not nearly level, and just as long as the page allows is not long.
        assert_eq!(page.route(b, (3.0, kept(at + LEAST_LEG))).0[1], (3.0, at), "{LEAST_LEG} in off from {at}");
        assert_eq!(page.route((at, 1.0), (kept(at + LEAST_LEG), 3.0)).0[1], (at, 3.0), "{LEAST_LEG} in off from {at}, upright");
        assert_eq!(page.route((at, 1.0), (kept(at + 0.625), 1.0)).0.len(), 2, "0.625 in long from {at}");
        assert_eq!(page.route(b, (1.0, kept(at + 0.625))).0.len(), 2, "0.625 in long from {at}, upright");
        // So a line 0.625 in long up and down alone is not long there, and one across the page is.
        assert_eq!(page.route(b, (3.0, kept(at + 0.625))).0[1], (3.0, at), "0.625 in up from {at}");
    }
}

#[test]
fn on_a_page_with_next_to_no_space_the_shorter_leg_of_a_line_that_is_nearly_both_comes_first() {
    // Shapes of 0.03 in and 0.05 in between them: a line of 0.09 in is long.
    let page = FreeLine::new(1.0, ((0.03, 0.03), (0.05, 0.05)), true, [Right, Down]);
    for (e, corner) in [((0.11, 0.1), (0.0, 0.1)), ((0.1, 0.11), (0.1, 0.0)), ((-0.11, 0.1), (0.0, 0.1)), ((0.1, 0.1), (0.1, 0.0))] {
        assert_eq!(page.route((0.0, 0.0), e).0[1], corner, "{e:?}");
    }
}

#[test]
fn the_two_ways_of_a_page_are_square_to_each_other_in_a_group_turned_by_any_angle() {
    let turned = |degrees: f64, flip: f64| {
        let (sin, cos) = (-degrees).to_radians().sin_cos();
        // The page's right and its down, as `Pose::down_vector` has them.
        [(flip * cos, sin), (flip * sin, -cos)]
    };
    for degrees in 0..360 {
        for flip in [1.0, -1.0] {
            let [right, down] = turned(f64::from(degrees), flip);
            let found = ways(right, down);
            assert!(found[0].horizontal() != found[1].horizontal(), "{degrees}, {flip}: {found:?}");
            assert_eq!(Some(found[1]), Dir::from_vector(down.0, down.1), "{degrees}, {flip}");
            if degrees % 90 != 45 {
                assert_eq!(Some(found[0]), Dir::from_vector(right.0, right.1), "{degrees}, {flip}");
            }
            assert!(dot(found[0].vector(), right) > 0.0, "{degrees}, {flip}: {found:?}");
        }
    }
    assert_eq!(ways((1.0, 0.0), (0.0, -1.0)), [Right, Down], "in no group");
    assert_eq!(ways((f64::NAN, f64::NAN), (f64::NAN, f64::NAN)), [Right, Down]);
}

#[test]
fn in_a_group_turned_by_a_quarter_the_step_goes_the_ways_of_the_page() {
    // The page's right is the frame's up, and its down the frame's right.
    let page = FreeLine::new(1.0, ((0.25, 0.25), (0.6, 0.3)), true, [Up, Right]);
    assert!(near(&page.route((0.0, 0.0), (0.0, 2.0)).0, &[(0.0, 0.0), (0.176, 0.0), (0.176, 2.0), (0.0, 2.0)]), "a level line on the page");
    assert!(near(&page.route((0.0, 0.0), (2.0, 0.0)).0, &[(0.0, 0.0), (0.0, 0.3), (2.0, 0.3), (2.0, 0.0)]), "an upright one");
    assert_eq!(page.route((0.0, 0.0), (0.3, 2.0)).0[1], (0.0, 2.0), "across the page first");
    // A group turned the other way round.
    let page = FreeLine::new(1.0, ((0.25, 0.25), (0.6, 0.3)), true, [Down, Left]);
    assert!(near(&page.route((0.0, 0.0), (0.0, 2.0)).0, &[(0.0, 0.0), (-0.176, 0.0), (-0.176, 2.0), (0.0, 2.0)]), "a level line on the page");
}

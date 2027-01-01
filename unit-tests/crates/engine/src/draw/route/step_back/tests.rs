use Dir::{Down, Left, Right, Up};

use super::*;
use crate::draw::route::lengths::{LEAST_LEG, LEAST_STEP};

/// The lengths of a page with 0.375 in between shapes and 0.125 in from connector to shape.
fn lengths() -> Lengths {
    Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125))
}

/// The box of 1 by 0.75 whose middle is at `at`.
fn quad((x, y): P) -> Quad {
    [(x - 0.5, y - 0.375), (x + 0.5, y - 0.375), (x + 0.5, y + 0.375), (x - 0.5, y + 0.375)]
}

#[track_caller]
fn assert_near(got: Option<Vec<P>>, want: &[P]) {
    let got = got.unwrap();
    assert!(
        got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9),
        "{got:?}, want {want:?}"
    );
}

#[test]
fn a_last_leg_that_is_too_short_is_made_half_the_space_between_shapes_long() {
    let (a, b) = (quad((3.0, 5.0)), quad((5.0, 5.6)));
    let got = step_back([(3.5, 5.1875), (4.75, 5.225)], [Right, Down], [Some(&a), Some(&b)], &lengths());
    assert_near(got, &[(3.5, 5.1875), (4.3125, 5.1875), (4.3125, 5.0375), (4.75, 5.0375), (4.75, 5.225)]);
    // The nearest point may stand past the edge of the other box.
    let got = step_back([(3.5, 5.35), (4.75, 5.225)], [Right, Down], [Some(&a), Some(&b)], &lengths());
    assert_near(got, &[(3.5, 5.35), (4.3125, 5.35), (4.3125, 5.0375), (4.75, 5.0375), (4.75, 5.225)]);
}

#[test]
fn a_first_leg_that_is_too_short_is_the_mirror_image() {
    let (a, b) = (quad((5.0, 5.0)), quad((3.0, 5.6)));
    let got = step_back([(4.75, 5.375), (3.5, 5.4125)], [Up, Right], [Some(&a), Some(&b)], &lengths());
    assert_near(got, &[(4.75, 5.375), (4.75, 5.5625), (4.3125, 5.5625), (4.3125, 5.4125), (3.5, 5.4125)]);
}

#[test]
fn where_the_gap_is_narrow_the_step_stands_in_the_middle_of_it() {
    let (a, b) = (quad((3.0, 5.0)), quad((4.25, 5.6)));
    let got = step_back([(3.5, 5.1875), (4.0, 5.225)], [Right, Down], [Some(&a), Some(&b)], &lengths());
    assert_near(got, &[(3.5, 5.1875), (3.625, 5.1875), (3.625, 5.0375), (4.0, 5.0375), (4.0, 5.225)]);
}

#[test]
fn legs_that_are_long_enough_and_ways_that_meet_at_no_corner_step_nowhere() {
    let (a, b) = (quad((3.0, 5.0)), quad((5.0, 5.5)));
    // A last leg of exactly what a line asks for past its turn, and one a rounding shorter.
    for foot in [5.125, 5.125 - 1.0e-9] {
        assert_eq!(step_back([(3.5, 5.0), (5.0, foot)], [Right, Down], [Some(&a), Some(&b)], &lengths()), None, "{foot}");
    }
    assert_eq!(step_back([(3.5, 5.0), (4.5, 5.0)], [Right, Left], [Some(&a), Some(&b)], &lengths()), None);
    assert_eq!(step_back([(3.5, 5.1875), (4.75, 5.225)], [Right, Down], [Some(&a), None], &lengths()), None, "no box to go round");
}

#[test]
fn a_step_joins_the_two_ends_by_five_places_and_makes_the_short_leg_long_enough_from_every_side() {
    let of = quad((0.0, 0.0));
    let sides = [((0.5, 0.0), Right), ((0.0, 0.375), Up), ((-0.5, 0.0), Left), ((0.0, -0.375), Down)];
    let places = || (-20..=20).flat_map(|x| (-16..=16).map(move |y| (f64::from(x) / 8.0, f64::from(y) / 8.0)));
    let is_level = |leg: &[P]| (leg[0].1 - leg[1].1).abs() < 1.0e-12;
    let mut steps = 0_u32;
    // On the last page, one with a color scheme, both lengths are the least there are.
    let pages = [
        (lengths(), 0.1875, 0.125),
        (Lengths::of_turns(1.0, (1.0, 1.0), (0.0625, 0.0625)), 0.5, 0.0625),
        (Lengths::of_turns(1.0, (0.2, 0.2), (0.05, 0.05)).no_less_than(LEAST_STEP), LEAST_STEP, LEAST_LEG),
    ];
    for (page, half, least) in pages {
        for ((on_box, by), way) in sides.into_iter().flat_map(|side| [Right, Up, Left, Down].map(|way| (side, way))) {
            for free in places() {
                // Into the side of the box, and the same line the other way round, out of it.
                let into = step_back([free, on_box], [way, by], [None, Some(&of)], &page);
                let out_of = step_back([on_box, free], [by, way], [Some(&of), None], &page);
                let what = format!("from {free:?} by {way:?} to {on_box:?}, left by {by:?}: {into:?} and back {out_of:?}");
                let corner = if way.horizontal() { (on_box.0, free.1) } else { (free.0, on_box.1) };
                let is_short = |from, way| ahead(from, way, corner) < least;
                if way.horizontal() == by.horizontal() || !(is_short(on_box, by) || is_short(free, way)) {
                    assert_eq!((into, out_of), (None, None), "{what}");
                    continue;
                }
                // The other end has no box: a leg that is too short there alone takes no step, and one that is too short at both ends steps back before the end.
                let Some(path) = into else { continue };
                assert_eq!((path[0], path[4], path.len()), (free, on_box, 5), "{what}");
                assert!(path.windows(3).all(|legs| is_level(&legs[..2]) != is_level(&legs[1..])), "{what}");
                assert!(path.windows(2).all(|leg| crate::draw::route::distance(leg[0], leg[1]) > 0.0), "{what}");
                assert!((ahead(on_box, by, path[3]) - half).abs() < 1.0e-12, "{what}");
                assert!(ahead(free, way, path[1]) > 0.0, "{what}");
                if !is_short(free, way) {
                    assert_eq!(out_of, Some(path.into_iter().rev().collect()), "{what}");
                }
                steps += 1;
            }
        }
    }
    assert!(steps > 1_000, "{steps}");
}

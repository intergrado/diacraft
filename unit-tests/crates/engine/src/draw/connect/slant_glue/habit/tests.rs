use Dir::{Down, Left, Right, Up};

use super::*;
use crate::draw::style::route_style_of;

/// A box 1 by 0.6 whose middle is at (`x`, `y`).
fn boxed(x: f64, y: f64) -> Box2 {
    ((x - 0.5, y - 0.3), (x + 0.5, y + 0.3))
}

/// A page of `per_inch` drawing units to an inch with the spacing of a new US page.
fn page(per_inch: f64) -> PageLengths {
    let leg = (0.125 * per_inch, 0.125 * per_inch);
    PageLengths { per_inch, leg, pitch: (0.625 * per_inch, 0.625 * per_inch), spacing: None }
}

/// How a line of style `code` joins a box at the origin to one whose middle is at `to`, on a page of one drawing inch to an inch on paper.
fn join(code: u8, to: (f64, f64), points: bool) -> Option<Join> {
    Habit::of(route_style_of(f64::from(code))).join(boxed(0.0, 0.0), boxed(to.0, to.1), [points, points], &page(1.0))
}

fn sides(begin: Dir, end: Dir, joint: Joint) -> Option<Join> {
    Some(Join::Sides(Sides { begin, end, joint }))
}

/// `join` with x and y changed over.
fn turned(join: Option<Join>) -> Option<Join> {
    let way = |dir| match dir {
        Dir::Right => Dir::Up,
        Dir::Up => Dir::Right,
        Dir::Left => Dir::Down,
        Dir::Down => Dir::Left,
    };
    join.map(|join| match join {
        Join::Sides(of) => Join::Sides(Sides { begin: way(of.begin), end: way(of.end), joint: of.joint }),
        other => other,
    })
}

#[test]
fn boxes_apart_along_the_flow_are_joined_by_the_sides_that_face_each_other_along_it() {
    // Far apart along the flow, on a slant, over each other with the middles off, and lined up.
    for (codes, joint) in [([5, 12], Joint::Z), ([3, 10], Joint::Z), ([7, 14], Joint::Slant), ([17, 19], Joint::Z)] {
        for code in codes {
            for to in [(2.0, -2.0), (0.3, -2.0), (-4.0, -0.9)] {
                assert_eq!(join(code, to, false), sides(Down, Up, joint), "{code} {to:?}");
                assert_eq!(join(code, (to.0, -to.1), true), sides(Up, Down, joint), "{code} {to:?} up");
            }
            assert_eq!(join(code, (0.0, -2.0), true), sides(Down, Up, Joint::InLine), "{code}");
        }
    }
}

#[test]
fn a_level_flow_is_the_upright_one_with_the_axes_changed_over() {
    // Boxes whose two sides are of one length, so that the change of the axes changes nothing else.
    let square = |x: f64, y: f64| ((x - 0.5, y - 0.5), (x + 0.5, y + 0.5));
    let by = |code: u8, x: f64, y: f64, points| Habit::of(route_style_of(f64::from(code))).join(square(0.0, 0.0), square(x, y), points, &page(1.0));
    for (upright, level) in [(3, 4), (10, 11), (5, 6), (12, 13), (7, 8), (14, 15), (17, 18), (19, 20)] {
        for points in [[false, false], [true, false], [true, true]] {
            for (x, y) in [(2.0, -2.0), (2.0, 1.1), (0.4, 2.0), (-2.0, 0.4), (3.0, 0.0), (2.0, 1.0), (0.4, 0.4)] {
                assert_eq!(turned(by(upright, x, y, points)), by(level, y, x, points), "{upright} and {level} at ({x}, {y})");
            }
        }
    }
}

#[test]
fn boxes_that_share_a_stretch_of_the_flow_are_joined_by_their_other_two_sides() {
    // Beside each other on a flow that runs down, their middles off by 0.3 in.
    for (code, with_points, without) in
        [(5, Joint::Z, Joint::Stretch), (3, Joint::Z, Joint::Stretch), (7, Joint::Slant, Joint::Slant), (17, Joint::Z, Joint::Z)]
    {
        assert_eq!(join(code, (2.0, 0.3), true), sides(Right, Left, with_points), "{code}");
        assert_eq!(join(code, (-2.0, 0.3), false), sides(Left, Right, without), "{code}");
        assert_eq!(join(code, (2.0, 0.0), true), sides(Right, Left, Joint::InLine), "{code}");
    }
    // One shape with a point is enough.
    let one = Habit::of(route_style_of(5.0)).join(boxed(0.0, 0.0), boxed(2.0, 0.3), [false, true], &page(1.0));
    assert_eq!(one, sides(Right, Left, Joint::Z));
}

#[test]
fn a_flowchart_joins_boxes_close_together_along_the_flow_by_one_bend_and_no_other_style_does() {
    // 0.2 in apart down the page, and apart across; past a quarter of an inch and where the boxes are over each other there is no bend.
    assert_eq!(join(5, (2.0, -0.8), false), sides(Down, Left, Joint::Bend));
    assert_eq!(join(12, (-2.0, 0.8), true), sides(Up, Right, Joint::Bend));
    assert_eq!(join(5, (2.0, -0.85), false), sides(Down, Left, Joint::Bend));
    assert_eq!(join(5, (2.0, -0.86), false), sides(Down, Up, Joint::Z));
    assert_eq!(join(5, (0.4, -0.8), false), sides(Down, Up, Joint::Z));
    // Touching along the flow is close too.
    assert_eq!(join(5, (2.0, -0.6), false), sides(Down, Left, Joint::Bend));
    // An organization chart's has five legs up to the same quarter of an inch.
    assert_eq!(
        [0.6, 0.8, 0.85, 0.86].map(|down| join(3, (2.0, -down), false)),
        [Joint::FiveLegs, Joint::FiveLegs, Joint::FiveLegs, Joint::Z].map(|joint| sides(Down, Up, joint))
    );
    assert_eq!(join(17, (2.0, -0.8), false), sides(Down, Up, Joint::Z));
    // Over each other by less than a tenth of the shorter sides, 0.12 in, and by more.
    assert_eq!([0.9, 0.85].map(|across| join(5, (across, -0.8), true)), [sides(Down, Left, Joint::Bend), sides(Down, Up, Joint::Z)]);
    // Level with each other by less than that: one bend along the flow first for a flowchart, five legs for an organization chart and a simple style, and with more across the flow.
    for (code, joined) in [(5, sides(Down, Left, Joint::Bend)), (3, sides(Down, Up, Joint::FiveLegs)), (17, sides(Down, Up, Joint::FiveLegs))] {
        assert_eq!(join(code, (2.0, -0.5), true), joined, "{code}");
        assert_eq!(join(code, (2.0, -0.45), true), sides(Right, Left, Joint::Z), "{code}");
    }
    assert_eq!(join(7, (2.0, -0.8), false), sides(Down, Up, Joint::Slant));
    // The gap is one on paper: at fifty drawing inches to an inch, 9 are close and 14 are not.
    let big = |gap: f64| {
        let (a, b) = (((0.0, 0.0), (50.0, 30.0)), ((100.0, -30.0 - gap), (150.0, -gap)));
        Habit::of(route_style_of(5.0)).join(a, b, [false, false], &page(50.0))
    };
    assert_eq!(big(9.0), sides(Down, Left, Joint::Bend));
    assert_eq!(big(14.0), sides(Down, Up, Joint::Z));
}

#[test]
fn level_first_and_upright_first_take_one_bend_on_a_slant_and_a_z_side_by_side() {
    assert_eq!(join(21, (2.0, -2.0), false), sides(Right, Up, Joint::Bend));
    assert_eq!(join(22, (2.0, -2.0), false), sides(Down, Left, Joint::Bend));
    assert_eq!(join(21, (-2.0, 0.7), true), sides(Left, Down, Joint::Bend));
    assert_eq!(join(22, (-2.0, 0.7), true), sides(Up, Right, Joint::Bend));
    for code in [21, 22] {
        assert_eq!(join(code, (0.3, -2.0), false), sides(Down, Up, Joint::Z), "{code}, one above the other");
        assert_eq!(join(code, (2.0, 0.3), false), sides(Right, Left, Joint::Z), "{code}, side by side");
        assert_eq!(join(code, (2.0, 0.0), true), sides(Right, Left, Joint::InLine), "{code}, in line");
        // Level with each other, or one over the other, by 0.1 in, which is less than a tenth of the two shorter sides together: one bend.
        let bend = |level, upright| {
            if code == 21 { sides(level, upright, Joint::Bend) } else { sides(Dir::opposite(upright), Dir::opposite(level), Joint::Bend) }
        };
        assert_eq!(join(code, (2.0, -0.5), true), bend(Right, Up), "{code}, level by 0.1 in");
        assert_eq!(join(code, (-0.9, 2.0), true), bend(Left, Down), "{code}, one over the other by 0.1 in");
    }
}

#[test]
fn a_straight_line_goes_from_corner_to_corner_or_through_the_stretch_and_one_between_the_centres_always_along_them() {
    assert_eq!(join(2, (2.0, -2.0), true), Some(Join::Corners));
    assert_eq!(join(2, (2.0, 0.6), false), Some(Join::Corners), "touching up and down");
    assert_eq!(join(2, (2.0, 0.3), false), sides(Right, Left, Joint::Stretch));
    assert_eq!(join(2, (2.0, 0.3), true), sides(Right, Left, Joint::Slant));
    assert_eq!(join(2, (2.0, 0.0), true), sides(Right, Left, Joint::InLine));
    for to in [(2.0, -2.0), (2.0, 0.3), (0.0, 2.0)] {
        assert_eq!(join(16, to, true), Some(Join::Centres), "{to:?}");
    }
}

#[test]
fn right_angles_and_a_network_go_by_where_the_boxes_stand() {
    for code in [0, 1, 9, 23] {
        for (to, points) in [((2.0, -2.0), true), ((2.0, -0.7), false), ((2.0, 0.2), true), ((0.8, 2.0), true), ((2.0, 0.2), false)] {
            let (a, b) = (boxed(0.0, 0.0), boxed(to.0, to.1));
            let want = slant_sides(a, b, &page(1.0)).or_else(|| share_sides(a, b, [points, points])).map(Join::Sides);
            assert!(want.is_some());
            assert_eq!(join(code, to, points), want, "{code} {to:?}");
        }
    }
}

#[test]
fn boxes_that_overlap_or_touch_at_a_corner_and_numbers_that_are_not_ones_are_joined_by_no_style() {
    for code in 0..=22 {
        for to in [(0.4, 0.2), (1.0, 0.6), (1.0, 0.2), (0.0, 0.0), (f64::NAN, 2.0), (2.0, f64::INFINITY)] {
            assert_eq!(join(code, to, true), None, "{code} {to:?}");
        }
    }
}

#[test]
fn the_line_drawn_the_other_way_takes_the_same_two_sides_and_its_middle_leg_changes_ends() {
    for code in [2, 3, 4, 5, 6, 7, 8, 17, 18, 21, 22] {
        let habit = Habit::of(route_style_of(f64::from(code)));
        for to in [(2.0, -2.0), (0.3, 1.5), (-2.0, 0.3)] {
            let (a, b) = (boxed(0.0, 0.0), boxed(to.0, to.1));
            let (Some(Join::Sides(there)), Some(Join::Sides(back))) =
                (habit.join(a, b, [true; 2], &page(1.0)), habit.join(b, a, [true; 2], &page(1.0)))
            else {
                continue;
            };
            assert_eq!(there.joint, back.joint, "{code} {to:?}");
            if there.joint != Joint::Bend {
                assert_eq!((there.begin, there.end), (back.end, back.begin), "{code} {to:?}");
            }
        }
    }
}

#[test]
fn an_end_on_a_whole_shape_goes_to_the_side_its_style_takes_toward_a_free_place() {
    // A box 1 by 0.6 round the origin. The side as the begin of a line on it, and as its end.
    let toward = |code: u8, place: (f64, f64)| {
        [true, false].map(|is_begin| Habit::of(route_style_of(f64::from(code))).toward(boxed(0.0, 0.0), place, is_begin, 1.0))
    };
    let both = |side| [Some(side); 2];
    for code in [0, 1, 9] {
        // On a slant the upright leg comes first past three eighths of an inch, and where the place is close both ways.
        assert_eq!(toward(code, (3.0, -0.8)), [Some(Down), Some(Right)], "{code}");
        assert_eq!(toward(code, (3.0, -0.6)), [Some(Right), Some(Down)], "{code}, 0.3 in lower");
        assert_eq!(toward(code, (0.7, 0.5)), [Some(Up), Some(Right)], "{code}, 0.2 in off both ways");
        assert_eq!((toward(code, (-3.0, 0.2)), toward(code, (0.2, 3.0))), (both(Left), both(Up)), "{code}, in line with a side");
    }
    // A style with a flow leaves and enters along it, but beside the shape.
    for code in [5, 12, 3, 10, 17, 19, 7, 14] {
        assert_eq!((toward(code, (3.0, -0.8)), toward(code, (0.2, 0.35)), toward(code, (3.0, 0.1))), (both(Down), both(Up), both(Right)), "{code}");
    }
    for code in [6, 13, 4, 11, 18, 20, 8, 15] {
        assert_eq!((toward(code, (3.0, -0.8)), toward(code, (0.2, -2.0))), (both(Right), both(Down)), "{code}");
    }
    assert_eq!(toward(21, (3.0, -2.0)), [Some(Right), Some(Down)]);
    assert_eq!(toward(22, (3.0, -0.4)), [Some(Down), Some(Right)]);
    // Straight styles, a place in the box, and one that is no place.
    for code in 0..=22 {
        for place in [(0.2, 0.1), (0.5, 0.3), (f64::NAN, 2.0), (2.0, f64::INFINITY)] {
            assert_eq!(toward(code, place), [None; 2], "{code} {place:?}");
        }
    }
    assert!([2, 16].iter().all(|code| toward(*code, (3.0, 1.0)) == [None; 2]));
}

#[test]
fn a_small_box_that_stands_whole_beside_a_large_one_takes_the_side_that_faces_it() {
    let large = ((-2.0, -1.75), (2.0, 1.75));
    let small = |y: f64| ((4.0, y - 0.1875), (4.375, y + 0.1875));
    let turn = |of: Box2| ((of.0.1, of.0.0), (of.1.1, of.1.0));
    let by = |code: u8, a, b| Habit::of(route_style_of(f64::from(code))).join(a, b, [true, true], &page(1.0));
    for code in [3, 4, 5, 6, 10, 11, 12, 13, 17, 18, 19, 20, 21, 22] {
        for (off, joint) in [(0.0, Joint::InLine), (0.3, Joint::Z), (-1.0, Joint::Z), (1.5625, Joint::Z)] {
            assert_eq!(by(code, large, small(off)), sides(Right, Left, joint), "{code}, {off} off the middle");
            assert_eq!(by(code, small(off), large), sides(Left, Right, joint), "{code}, {off} off the middle, from the small one");
            assert_eq!(by(code, turn(large), turn(small(off))), sides(Up, Down, joint), "{code}, {off} off the middle, over it");
        }
    }
    // One that stands past the corner by half of itself shares too short a stretch, and the line turns.
    for code in [3, 5, 10, 12, 17, 19, 21, 22] {
        assert_ne!(by(code, large, small(1.75)), sides(Right, Left, Joint::Z), "{code}");
    }
}

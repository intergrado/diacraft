//! Kani harnesses of the four points of a line between two ends ahead of each other ([`four_points`]), for ends in sixteenths within 8 of the origin on a blank page.
//!
//! [`tidy`](super::tidy) makes a list as long as the points it keeps, which Kani does not hold. A stand-in gives the points as they are, and the harness proves that there is nothing to drop: no two
//! points in a row are one, and each corner is one. The unit tests go over the same grid with the real one.
//!
//! **Not proved here:** [`round`](super::round) and [`back`](super::back), which choose among lists. The unit tests go over a grid of boxes.

use super::*;
use crate::draw::style::{Flow, RouteStyle};

/// A line that leaves by `$way` to an end a sixteenth or more ahead and at any height, near either end or half way, with a style that may keep its turn or one that does not: four points from the
/// begin to the end, each leg level or upright, the middle one between the two ends and on neither, the first leaving by the way and the last coming in by it.
macro_rules! four_points_join_the_ends {
    ($name:ident, $way:expr, $style:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        #[kani::stub(crate::draw::route::tidy, as_they_are)]
        fn $name() {
            let (x, y): (i8, i8) = (kani::any(), kani::any());
            let (ahead, beside): (u8, i8) = (kani::any(), kani::any());
            kani::assume(ahead > 0);
            let way: Dir = $way;
            let units = |v: i32| f64::from(v) / 16.0;
            let (x, y, ahead, beside) = (i32::from(x), i32::from(y), i32::from(ahead), i32::from(beside));
            let to = match way {
                Dir::Right => (x + ahead, y + beside),
                Dir::Left => (x - ahead, y + beside),
                Dir::Up => (x + beside, y + ahead),
                Dir::Down => (x + beside, y - ahead),
            };
            let (b, e) = ((units(x), units(y)), (units(to.0), units(to.1)));
            let turning = Turning { style: $style, is_curved: false, upright: Axis::Y, avenue: 0.375, per_inch: 1.0 };
            let lengths = Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125));
            let points = four_points(b, way, e, any_near(), any_stand(), &turning, &lengths);
            assert!(points.len() == 4);
            assert!(points[0] == b && points[3] == e);
            let along = |p: P| if way.horizontal() { p.0 } else { p.1 };
            let across = |p: P| if way.horizontal() { p.1 } else { p.0 };
            assert!(across(points[1]) == across(b) && across(points[2]) == across(e) && along(points[1]) == along(points[2]));
            let is_forward = matches!(way, Dir::Right | Dir::Up);
            let leg = along(points[1]);
            assert!(if is_forward { leg > along(b) && leg < along(e) } else { leg < along(b) && leg > along(e) });
            kani::cover!(leg == (along(b) + along(e)) / 2.0, "half way");
            kani::cover!((beside == 0) & (ahead == 255), "two ends in line, far apart");
        }
    };
}

four_points_join_the_ends!(four_points_to_the_right_join_the_ends, Dir::Right, RouteStyle::RightAngle);
four_points_join_the_ends!(four_points_to_the_left_join_the_ends, Dir::Left, RouteStyle::OrgChart(Flow::LeftToRight));
four_points_join_the_ends!(four_points_upward_join_the_ends, Dir::Up, RouteStyle::Simple(Flow::BottomToTop));
four_points_join_the_ends!(four_points_downward_join_the_ends, Dir::Down, RouteStyle::Flowchart(Flow::TopToBottom));

/// The last leg of the line between two whole shapes is as long as [`Turning::last_leg`] tells before the line is made, for a line that leaves by `$way` to an end a sixteenth or more ahead and at any height, between
/// two shapes that stand anywhere. The line is the one of [`four_points`] near the end that the style names.
macro_rules! the_last_leg_is_as_long_as_told {
    ($name:ident, $way:expr, $style:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        #[kani::stub(crate::draw::route::tidy, as_they_are)]
        fn $name() {
            let (ahead, beside, room, side): (u8, i8, i8, u8) = (kani::any(), kani::any(), kani::any(), kani::any());
            kani::assume(ahead > 0);
            let way: Dir = $way;
            let units = |v: i32| f64::from(v) / 16.0;
            let (ahead, beside) = (i32::from(ahead), i32::from(beside));
            let to = match way {
                Dir::Right => (ahead, beside),
                Dir::Left => (-ahead, beside),
                Dir::Up => (beside, ahead),
                Dir::Down => (beside, -ahead),
            };
            let turning = Turning { style: $style, is_curved: false, upright: Axis::Y, avenue: 0.375, per_inch: 1.0 };
            let lengths = Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125));
            let stand = Stand { room: f64::from(room) / 16.0, side: f64::from(side) / 16.0 };
            let near = turning.near(run_of(way), stand, true);
            let points = four_points((0.0, 0.0), way, (units(to.0), units(to.1)), near, Some(stand), &turning, &lengths);
            assert!(points.len() == 4);
            let along = |p: P| if way.horizontal() { p.0 } else { p.1 };
            let drawn = (along(points[3]) - along(points[2])).abs();
            let told = turning.last_leg(way, units(ahead), stand, &lengths);
            assert!(told == drawn && told > 0.0 && told < units(ahead));
            kani::cover!(ahead < 8, "a line too short for a whole turn");
            kani::cover!((near == Some(ZlegEnd::Begin)) & (told > 0.1875), "a turn near the begin");
        }
    };
}

the_last_leg_is_as_long_as_told!(the_last_leg_upward_by_place_is_as_long_as_told, Dir::Up, RouteStyle::RightAngle);
the_last_leg_is_as_long_as_told!(the_last_leg_to_the_left_on_a_flowchart_is_as_long_as_told, Dir::Left, RouteStyle::Flowchart(Flow::RightToLeft));
the_last_leg_is_as_long_as_told!(the_last_leg_downward_on_a_level_flowchart_is_as_long_as_told, Dir::Down, RouteStyle::Flowchart(Flow::LeftToRight));

/// The points as they are.
#[expect(dead_code, reason = "the stand-in for `tidy`: only `kani::stub` names it")]
fn as_they_are(points: Vec<P>) -> Vec<P> {
    points
}

fn any_near() -> Option<ZlegEnd> {
    match kani::any::<u8>() % 3 {
        0 => None,
        1 => Some(ZlegEnd::Begin),
        _ => Some(ZlegEnd::End),
    }
}

/// Where the two shapes stand, in sixteenths, for a line that may keep its turn, or nothing.
fn any_stand() -> Option<Stand> {
    let (room, side): (i8, u8) = (kani::any(), kani::any());
    if kani::any() { Some(Stand { room: f64::from(room) / 16.0, side: f64::from(side) / 16.0 }) } else { None }
}

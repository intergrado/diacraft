//! Kani proofs of the slide of a leg that turns late, for **every** pair of boxes, span and far end within the limit of a coordinate, twice over:
//! - the far end [`places`] gives enters no box that the leg did not enter where it stood, neither with the leg nor with the two beside it, and lies in the room it was given;
//! - the write of a slide ([`put`], with the places [`Frame`] works out) moves the two points of the leg along the legs beside it, and leaves every other point of the route, both ends
//!   among them, where it was.
//!
//! **Not proved here:** a route past more than two boxes. Each box bounds the far end by itself ([`slide_bounds`]), so two carry the law.

use super::{EPS, Frame, Point, Rect, Span, Zone, places, put, slide_is_clear};
use crate::geom::MAX_COORD;

/// The write of a slide for legs beside it that run by `$way`.
macro_rules! written_beside_legs_that_run {
    ($way:expr, $name:ident) => {
        #[kani::proof]
        #[kani::unwind(7)]
        fn $name() {
            a_slide_moves_the_two_points_of_its_leg_alone($way);
        }
    };
}

written_beside_legs_that_run!((1.0, 0.0), a_slide_leaves_both_ends_where_they_were_beside_legs_that_run_right);
written_beside_legs_that_run!((0.0, 1.0), a_slide_leaves_both_ends_where_they_were_beside_legs_that_run_up);
written_beside_legs_that_run!((-1.0, 0.0), a_slide_leaves_both_ends_where_they_were_beside_legs_that_run_left);
written_beside_legs_that_run!((0.0, -1.0), a_slide_leaves_both_ends_where_they_were_beside_legs_that_run_down);

/// A place on a page or in the growth round it.
fn any_place() -> f64 {
    let v: f64 = kani::any();
    kani::assume((v >= -2.0 * MAX_COORD) & (v <= 2.0 * MAX_COORD));
    v
}

fn any_point() -> Point {
    Point::new(any_place(), any_place())
}

/// A grown box: of some width and height, as every obstacle is.
fn any_zone() -> Zone {
    let r = Rect { x0: any_place(), y0: any_place(), x1: any_place(), y1: any_place() };
    kani::assume((r.x0 < r.x1) & (r.y0 < r.y1));
    Zone { r, pass_nb: kani::any(), pass_mid: kani::any() }
}

/// The leg at `c0` between two legs that run on from `from` and up to `to`.
fn any_span() -> Span {
    let (c0, v1, v3, from, to) = (any_place(), any_place(), any_place(), any_place(), any_place());
    kani::assume((from <= c0) & (c0 <= to) & (v1 != v3));
    Span { c0, v1, v3, vlo: v1.min(v3), vhi: v1.max(v3), from, to }
}

/// Where the legs entered neither box, they enter neither with the leg at the far end; and the far end is past where the slide begins and no farther than it may go.
#[kani::proof]
#[kani::unwind(3)]
fn a_slide_to_the_far_end_enters_no_box() {
    let zones = [any_zone(), any_zone()];
    let span = any_span();
    let late = any_place();
    kani::assume(slide_is_clear(&zones, span, span.c0));
    let [far, _] = places(&zones, span, Some(late));
    if let Some(far) = far {
        assert!(slide_is_clear(&zones, span, far));
        // `places` lets the room begin past `late` by as much as `EPS`, and works that out with one rounding: less than a second `EPS`.
        assert!((far >= span.from) & (far <= late + 2.0 * EPS));
        kani::cover!(far > span.c0, "a slide on, the way the route runs");
        kani::cover!(far < span.c0, "a slide back");
    }
    kani::cover!(far.is_none(), "no far end");
}

/// A route of six points: the leg from any inner point to the next, put at any place across the way `(dx, dy)` of the legs beside it.
fn a_slide_moves_the_two_points_of_its_leg_alone((dx, dy): (f64, f64)) {
    let before = [any_point(), any_point(), any_point(), any_point(), any_point(), any_point()];
    let j: usize = kani::any();
    kani::assume((j >= 1) & (j <= 3));
    let f = Frame { dx, dy };
    let (a, d, u) = (before[j - 1], before[j + 2], any_place());
    let (b, c) = (f.back(u, f.to(a).1), f.back(u, f.to(d).1));
    let mut after = before;
    put(&mut after, j, b, c);
    for i in 0..6 {
        let want = if i == j {
            b
        } else if i == j + 1 {
            c
        } else {
            before[i]
        };
        assert!((after[i].x == want.x) & (after[i].y == want.y));
    }
    // The legs beside it keep their lines.
    if dy == 0.0 {
        assert!((b.y == a.y) & (c.y == d.y));
    } else {
        assert!((b.x == a.x) & (c.x == d.x));
    }
}

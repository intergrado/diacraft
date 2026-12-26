//! Kani proof of what a click inside a shape of one dimension meets (`is_body`): only a path that the page fills and that comes back to where it began.

use kurbo::Point;

use super::{Fill, P, is_body};

/// How far apart two ends may be on one axis and still meet: `diacraft_geom::rules::CLOSED_TOLERANCE`, 1e-5 in, and two millionths of it for the rounding of a distance.
const MEETS: f64 = 1.000_002e-5;

/// In place of `Point::distance`, two squares and a root: **any** number that a distance may be, from the longer of the two ways along the axes, less a millionth of it, to twice that way. The code's
/// own rounds by less than a trillionth. Where a square is under or past the numbers there are, it may also be 0 or the infinity.
fn any_distance(from: Point, to: Point) -> f64 {
    let most = (from.x - to.x).abs().max((from.y - to.y).abs());
    let least = if most < 1.0e-100 { 0.0 } else { most * 0.999_999 };
    let top = if most > 1.0e100 { f64::INFINITY } else { 2.0 * most };
    let length: f64 = kani::any();
    kani::assume(length >= least && length <= top);
    length
}

/// A place on a page: a number each way. (A place that is none is on no path that a scene reads; `is_closed` says of it that it does not close, which a unit test of the geometry holds.)
fn any_place() -> P {
    let place: P = (kani::any(), kani::any());
    kani::assume(place.0.is_finite() && place.1.is_finite());
    place
}

/// What the page's fill may make of a path.
fn any_fill() -> Fill {
    match kani::any::<u8>() {
        0 => Fill::Open,
        1 => Fill::Inside,
        2 => Fill::Joined(kani::any()),
        _ => Fill::Passed,
    }
}

/// `is_body` for **every** fill and every path of up to three places: a body is filled itself, not open, passed over or one run of several, and its ends meet; and a filled path that ends exactly
/// where it began is one. Only the first and the last place count, so three places stand for any number of them.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(Point::distance, any_distance)]
fn only_a_filled_path_whose_ends_meet_is_a_body() {
    let places = [any_place(), any_place(), any_place()];
    let count: usize = kani::any();
    kani::assume(count <= places.len());
    let (path, fill) = (&places[..count], any_fill());
    let body = is_body(path, fill);
    let filled = fill == Fill::Inside;
    match (path.first(), path.last()) {
        (Some(a), Some(b)) => {
            if body {
                assert!(filled);
                assert!((a.0 - b.0).abs() <= MEETS && (a.1 - b.1).abs() <= MEETS);
            }
            if filled && a.0 == b.0 && a.1 == b.1 {
                assert!(body);
            }
        }
        _ => {
            assert!(!body);
        }
    }
    kani::cover!(body & (count == 3), "a body");
    kani::cover!(!body & filled & (count == 3), "a filled path that stays open");
    kani::cover!(
        !body & !filled & (count == 3) & (places[0].0 == places[2].0) & (places[0].1 == places[2].1),
        "a closed path that the page does not fill"
    );
}

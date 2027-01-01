//! Where the button of an action tag stands by its point (`seat`).
use super::*;

/// `seat` for a point on a grid of eighths of a point as far as 65,536 points, and **any** two bytes: a square of 20 points that the point lies on the edge of, or in the middle of for 1:
/// left of the point and above it, but for 2 right of it and below it.
#[kani::proof]
fn a_button_stands_by_its_point_on_the_side_its_cells_name() {
    let eighths = || f32::from(kani::any::<i16>()) * 2.0 + f32::from(kani::any::<u8>() & 15) / 8.0;
    let point = pos2(eighths(), eighths());
    let (x, y): (u8, u8) = (kani::any(), kani::any());
    let found = seat(point, x, y);
    let side = |justify: u8, from: f32, to: f32, at: f32| match justify {
        1 => at - from == to - at,
        2 => from == at,
        _ => to == at,
    };
    assert!((found.width() == SIDE) & (found.height() == SIDE));
    assert!(side(x, found.left(), found.right(), point.x) & side(y, found.top(), found.bottom(), point.y));
    kani::cover!((x == 1) & (y == 2), "below the point, across its middle");
    kani::cover!(x == 200, "a number that is none of the three");
}

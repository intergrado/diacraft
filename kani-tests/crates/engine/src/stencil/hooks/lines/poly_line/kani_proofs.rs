//! Kani harnesses of the point that Add Point puts into the last stretch of a poly-line ([`middle_of_the_last`]). `f64::hypot` is a function of the C library, which Kani does not model:
//! [`any_length_of`] stands in, with any length within bounds that every C library keeps. How near a curve's point is to the middle is held by a unit test over every small line.

use super::*;

/// `f64::hypot`: exact where one coordinate is 0, else any number from the larger coordinate to one and a half times it (the length of a vector is at most √2 times that).
fn any_length_of(x: f64, y: f64) -> f64 {
    let (x, y) = (x.abs(), y.abs());
    if x == 0.0 {
        return y;
    }
    if y == 0.0 {
        return x;
    }
    let most = x.max(y);
    let length: f64 = kani::any();
    kani::assume((length >= most) & (length <= 1.5 * most));
    length
}

/// Any place within 10^150 inches of 0.
fn any_place() -> (f64, f64) {
    let (x, y): (f64, f64) = (kani::any(), kani::any());
    kani::assume((x.abs() <= 1.0e150) & (y.abs() <= 1.0e150));
    (x, y)
}

/// A place on a grid of sixteenths of an inch.
fn any_place_on_the_grid() -> (f64, f64) {
    let (x, y): (i16, i16) = (kani::any(), kani::any());
    (f64::from(x) / 16.0, f64::from(y) / 16.0)
}

/// A straight stretch between **any** two finite places: a finite point, and one that lies between the two ends.
#[kani::proof]
fn a_point_of_a_straight_stretch_lies_between_its_ends_for_any_places() {
    let (last, end): (f64, f64) = (kani::any(), kani::any());
    kani::assume(last.is_finite() & end.is_finite());
    let (x, y) = middle_of_the_last((0.0, 0.0), (last, 1.0), (end, 1.0), false);
    assert!((x >= last.min(end)) & (x <= last.max(end)) & (y == 1.0));
    kani::cover!((last > 1.0e308) & (end > 1.0e308), "two places whose sum is no number");
    kani::cover!((last < 0.0) & (end > 0.0), "one on either side");
}

/// A straight stretch on the grid: its middle to the last bit, whatever the point before it.
#[kani::proof]
fn a_point_of_a_straight_stretch_is_its_middle() {
    let (before, last, end) = (any_place(), any_place_on_the_grid(), any_place_on_the_grid());
    let (x, y) = middle_of_the_last(before, last, end, false);
    assert!((x - last.0 == end.0 - x) & (y - last.1 == end.1 - y));
    kani::cover!(last.0 == end.0, "an upright stretch");
}

/// A curve through **any** three places within 10^150 inches, some or all of them on one another: a finite point.
#[kani::proof]
#[kani::stub(f64::hypot, any_length_of)]
fn a_point_of_a_curve_is_finite_for_any_places() {
    let (x, y) = middle_of_the_last(any_place(), any_place(), any_place(), true);
    assert!(x.is_finite() & y.is_finite());
    kani::cover!(x > 1.0, "a place");
}

/// A curve whose last stretch has no length, on the grid and with any point of the grid before it: the point is where the two ends are.
#[kani::proof]
#[kani::stub(f64::hypot, any_length_of)]
fn a_point_of_a_curve_that_ends_where_it_is_stays_there() {
    let (before, last) = (any_place_on_the_grid(), any_place_on_the_grid());
    let got = middle_of_the_last(before, last, last, true);
    assert!((got.0 == last.0) & (got.1 == last.1));
    kani::cover!((before.0 == last.0) & (before.1 == last.1), "three points on one another");
    kani::cover!(before.0 > last.0, "a point beside");
}

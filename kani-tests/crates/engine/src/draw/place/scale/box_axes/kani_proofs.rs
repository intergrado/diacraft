//! Kani harnesses of the axes of a turned box. Kani takes any numbers from -1 to 1 for a sine and a cosine, so the axes are made of those of three turns, which are exact; a unit
//! test goes over every hundredth of a radian.

use super::*;

/// The axes whose sine and cosine are these.
fn axes(sin: f64, cos: f64) -> BoxAxes {
    BoxAxes { angle: 0.0, sin, cos }
}

fn any_finite_point() -> P {
    let p: P = (kani::any(), kani::any());
    kani::assume(p.0.is_finite() && p.1.is_finite());
    p
}

/// Whether two numbers are the same to the last bit, or both 0: a -0 comes out as 0.
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a == 0.0 && b == 0.0)
}

/// The axes of a box that is not turned, for **every** finite point: both ways leave it as it is, to the last bit but for the sign of a 0.
#[kani::proof]
fn a_box_that_is_not_turned_leaves_every_point_as_it_is() {
    let p = any_finite_point();
    let axes = axes(0.0, 1.0);
    let (there, back) = (axes.to_box(p), axes.to_page(p));
    assert!(same(there.0, p.0) && same(there.1, p.1));
    assert!(same(back.0, p.0) && same(back.1, p.1));
    kani::cover!(there.0.to_bits() != p.0.to_bits(), "a 0 that loses its sign");
}

/// The axes of a box turned a quarter, for **every** finite point: the page's up is the box's right, and there and back gives the point.
#[kani::proof]
fn a_box_turned_a_quarter_swaps_the_axes_and_back_gives_the_point() {
    let p = any_finite_point();
    let axes = axes(1.0, 0.0);
    let there = axes.to_box(p);
    assert!(there == (p.1, -p.0));
    assert!(axes.to_page(there) == p);
}

/// The axes of a box turned by the angle of a triangle of sides 3, 4 and 5, for any point on a grid of quarters within 4 of 0: there and back gives the point to a billionth.
#[kani::proof]
fn there_and_back_through_a_turned_box_gives_the_point() {
    let quarters = || f64::from(kani::any::<i8>() >> 3) * 0.25;
    let p = (quarters(), quarters());
    let axes = axes(0.6, 0.8);
    let back = axes.to_page(axes.to_box(p));
    assert!((back.0 - p.0).abs() <= 1.0e-9 && (back.1 - p.1).abs() <= 1.0e-9);
    kani::cover!((p.0 < 0.0) & (p.1 > 3.0), "a point far up on the left");
}

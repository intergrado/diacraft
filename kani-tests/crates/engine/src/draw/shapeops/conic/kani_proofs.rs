//! Kani harness of which ellipse Trim keeps an arc of ([`Conic::new`]). It is the only place that the ratio of [`axes`] goes to: a flat ellipse gives `axes` a ratio that is infinite or no number.

use super::*;

/// `f64::hypot` as the box round an ellipse takes it: any length.
fn any_length(_x: f64, _y: f64) -> f64 {
    let length: f64 = kani::any();
    kani::assume(length >= 0.0 && length <= 1.0e6);
    length
}

fn any_vector() -> Vec2 {
    let (x, y): (i8, i8) = (kani::any(), kani::any());
    Vec2::new(f64::from(x) * 0.125, f64::from(y) * 0.125)
}

/// [`Conic::new`], for any two half-diameters on a grid of eighths and **every** ratio, an infinite one and none at all too: an ellipse is kept exactly when the two are not on one line and the
/// ratio is above 0 and at most the 1,000 that a row holds, and it keeps the ratio as it is.
#[kani::proof]
#[kani::stub(f64::hypot, any_length)]
fn an_ellipse_is_kept_only_with_an_area_and_a_ratio_that_a_row_holds() {
    let (u, v) = (any_vector(), any_vector());
    let ratio: f64 = kani::any();
    let got = Conic::new(Point::new(1.0, 2.0), (u, v), (0.0, TAU), (0.0, ratio));
    let on_one_line = u.x * v.y == u.y * v.x;
    assert!(got.is_some() == (!on_one_line && ratio > 0.0 && ratio <= 1_000.0));
    assert!(got.is_none_or(|conic| conic.ratio == ratio));
    kani::cover!(got.is_some(), "an ellipse");
    kani::cover!(on_one_line & (ratio == 2.0) & (u.x != 0.0), "a flat one");
    kani::cover!(ratio.is_nan(), "a ratio that is no number");
}

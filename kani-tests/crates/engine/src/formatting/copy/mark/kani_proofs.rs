//! Kani harness of the size of a bullet as a copy writes it, for DiaCraft's own mark of the list.

use super::*;

/// [`Mark::own_size`], for **every** share and size, one that is no number too: a whole number from 0 to 7,200 with its own kind; none only for a share within half a percent of 100.
#[kani::proof]
fn the_own_size_of_a_bullet_is_a_whole_number_inside_the_limits() {
    let amount: f64 = kani::any();
    let is_points: bool = kani::any();
    let row_size = if is_points { BulletSize::Points(amount) } else { BulletSize::Percent(amount) };
    let mark = Mark { number: 1, own: String::new(), font: String::new(), size: 12.0, color: Rgb(0, 0, 0), row_size };
    let got = mark.own_size();
    if let Some((whole, points)) = got {
        assert!(points == is_points && whole >= 0 && whole <= 7_200);
        assert!(amount != 150.0 || whole == 150);
    } else {
        assert!(!is_points && amount > 99.0 && amount < 101.0);
    }
    assert!(is_points || amount != 100.0 || got.is_none());
    kani::cover!((got == Some((7_200, true))) & (amount > 1.0e300), "a size far past the most");
    kani::cover!(amount.is_nan() & got.is_some(), "no number");
}

//! Kani harnesses of the bow of an arc that the Pencil draws ([`bow_of`]). `f64::hypot` is a function of the C library, which Kani does not model: [`length_of`] stands in,
//! exact along an axis and else any length within bounds every C library keeps.

use super::*;

/// [`bow_of`] of a chord that is `$is_level` or upright, between any two places of the grid, for any centre of it and any radius in quarters: none for a chord of no length, and else the middle
/// of the arc is the radius from the centre, on the side the stroke went.
macro_rules! the_middle_is_the_radius_from_the_centre {
    ($harness:ident, $is_level:expr) => {
        #[kani::proof]
        #[kani::stub(f64::hypot, length_of)]
        fn $harness() {
            let (a, along, c) = (any_place(), any_place(), any_place());
            let b = if $is_level { (along.0, a.1) } else { (a.0, along.1) };
            let radius = f64::from(kani::any::<u8>()) * 0.25;
            let to_the_right: bool = kani::any();
            let got = bow_of(a, b, c, radius, if to_the_right { 1.0 } else { -1.0 });
            let way = if $is_level { b.0 - a.0 } else { b.1 - a.1 };
            assert!(got.is_none() == (way == 0.0));
            if let Some(bow) = got {
                // To the right of the way: down from a chord that goes right, right from one that goes up.
                let centre = if $is_level { a.1 - c.1 } else { c.0 - a.0 };
                let centre = if way > 0.0 { centre } else { -centre };
                assert!(bow - centre == if to_the_right { radius } else { -radius });
            }
            kani::cover!((way < 0.0) & got.is_some(), "a chord that goes left or down");
        }
    };
}

/// `f64::hypot`: exact where one coordinate is 0, else any number from the larger coordinate to one and a half times it (the length of a vector is at most √2 times that).
fn length_of(x: f64, y: f64) -> f64 {
    if x == 0.0 {
        return y.abs();
    }
    if y == 0.0 {
        return x.abs();
    }
    let most = x.abs().max(y.abs());
    let length: f64 = kani::any();
    kani::assume(length >= most && length <= 1.5 * most);
    length
}

/// A place on a grid of quarters of an inch, within 32 inches of 0.
fn any_place() -> P {
    let (x, y): (i8, i8) = (kani::any(), kani::any());
    (f64::from(x) * 0.25, f64::from(y) * 0.25)
}

the_middle_is_the_radius_from_the_centre!(the_middle_of_an_arc_over_a_level_chord_is_the_radius_from_the_centre, true);
the_middle_is_the_radius_from_the_centre!(the_middle_of_an_arc_over_an_upright_chord_is_the_radius_from_the_centre, false);

/// [`bow_of`], for any two places of the grid, **every** centre within 10^150 inches and every radius and side, no number too: a finite bow or none.
#[kani::proof]
#[kani::stub(f64::hypot, length_of)]
fn a_bow_is_finite_or_none() {
    let c: P = (kani::any(), kani::any());
    kani::assume(c.0.abs() <= 1.0e150 && c.1.abs() <= 1.0e150);
    let radius: f64 = kani::any();
    let got = bow_of(any_place(), any_place(), c, radius, kani::any());
    assert!(got.is_none_or(f64::is_finite));
    assert!(radius.is_finite() || got.is_none());
    kani::cover!(got.is_some(), "a bow");
}

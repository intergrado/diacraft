//! The tests of the lengths.

use super::*;

#[test]
fn a_length_is_written_with_the_sides_it_counts_in() {
    assert_eq!(Len::px(60.0).text(), "0.6");
    assert_eq!(Len::ZERO.text(), "0");
    assert_eq!(Len::WIDTH.text(), "Width");
    assert_eq!(Len::WIDTH.times(0.25).text(), "Width*0.25");
    assert_eq!(Len::HEIGHT.minus(&Len::px(20.0)).text(), "Height-0.2");
    assert_eq!(Len::px(20.0).minus(&Len::HEIGHT).text(), "-Height+0.2");
    assert_eq!(Len::WIDTH.times(0.5).minus(&Len::HEIGHT.times(0.1)).text(), "Width*0.5-Height*0.1");
    assert_eq!(Len::px(0.1 + 0.2).plus(&Len::px(30.0)).text(), "0.303", "nine places");
}

#[test]
fn a_length_taken_from_a_side_is_mirrored_and_comes_back() {
    let tab = Len::px(20.0).min(&Len::HEIGHT);
    assert_eq!(tab.text(), "MIN(0.2,Height)");
    let up = Len::HEIGHT.minus(&tab);
    assert_eq!(up.text(), "MAX(Height-0.2,0)");
    assert_eq!(Len::HEIGHT.minus(&up), tab);
    for h in [0.0, 0.1, 0.2, 5.0] {
        assert!((tab.value(1.0, h) + up.value(1.0, h) - h).abs() < 1e-12, "{h}");
    }
}

#[test]
fn a_bound_drops_the_terms_that_never_count() {
    let (a, b) = (Len::WIDTH.times(0.1), Len::WIDTH.times(0.5));
    assert_eq!(a.min(&b), a);
    assert_eq!(b.min(&a), a, "in either order");
    assert_eq!(a.max(&b), b);
    assert_eq!(a.min(&a), a);
    // Neither is always the lesser: both stay, and a bound of a bound is one list.
    let both = a.min(&Len::px(5.0)).min(&Len::HEIGHT);
    assert_eq!(both.text(), "MIN(Width*0.1,0.05,Height)");
    assert_eq!(both.min(&Len::HEIGHT.times(0.5)).text(), "MIN(Width*0.1,0.05,Height*0.5)");
}

#[test]
fn a_sum_of_two_bounds_is_written_and_worked_out_as_their_sum() {
    let (a, b) = (Len::px(20.0).min(&Len::HEIGHT), Len::WIDTH.times(0.1).min(&Len::HEIGHT.times(0.1)));
    let sum = a.plus(&b);
    assert_eq!(sum.text(), "MIN(0.2,Height)+MIN(Width*0.1,Height*0.1)");
    assert_eq!(Len::HEIGHT.minus(&sum).text(), "MAX(Height-0.2,0)+MAX(-Width*0.1,-Height*0.1)");
    for (w, h) in [(1.0, 0.5), (0.2, 0.1), (3.0, 9.0)] {
        assert!((sum.value(w, h) - a.value(w, h) - b.value(w, h)).abs() < 1e-12);
        assert!((Len::HEIGHT.minus(&sum).value(w, h) - (h - sum.value(w, h))).abs() < 1e-12);
    }
}

//! Kani harnesses of the numbers by which a page's spacing cells follow its drawing scale ([`scale_factor`], [`scaled_value`]). The drawing scales of the lists and every value in sixteenths of
//! an inch are held by a unit test.

use super::*;

/// A space of `$n` sixteenths of an inch keeps its length when the page goes from `$old` to `$new` drawing units to a paper inch and back, to a part in a million, and is `$new / $old` times as
/// long between.
macro_rules! a_space_comes_back {
    ($harness:ident, $old:expr, $new:expr) => {
        #[kani::proof]
        fn $harness() {
            let sixteenths: u16 = kani::any();
            kani::assume(sixteenths > 0);
            let space = f64::from(sixteenths) / 16.0;
            let there = scaled_value(space, scale_factor($old, $new));
            let back = there.and_then(|there| scaled_value(there, scale_factor($new, $old)));
            let Some((there, back)) = there.zip(back) else { panic!("a space was refused") };
            assert!((there > space) == ($new > $old));
            assert!((back - space).abs() <= space * 1.0e-6);
            kani::cover!(space > 4_000.0, "a long space");
            kani::cover!(space < 0.1, "a short one");
        }
    };
}

/// Whether `k` can be a number of drawing units to a paper inch.
fn is_usable(k: f64) -> bool {
    k.is_finite() & (k > 0.0)
}

/// [`scale_factor`] of **any** two numbers, no number and the infinite ones too: finite and above 0, and 1 where either cannot be a scale.
#[kani::proof]
fn a_factor_is_finite_and_above_nothing_for_any_two_numbers() {
    let (old_k, new_k): (f64, f64) = (kani::any(), kani::any());
    let factor = scale_factor(old_k, new_k);
    assert!(factor.is_finite() & (factor > 0.0));
    assert!((is_usable(old_k) & is_usable(new_k)) | (factor == 1.0));
    kani::cover!(factor > 1.0, "a scale that stands for more");
    kani::cover!(factor < 1.0, "a scale that stands for less");
    kani::cover!(old_k.is_nan() & is_usable(new_k), "no number");
}

/// [`scale_factor`] from any power of two of drawing units to a paper inch, 2^-9 to 2^19, to any number of sixteenths: the ratio of the two, to the last bit, and 1 for the same scale.
#[kani::proof]
fn a_factor_is_the_ratio_of_the_two_scales() {
    let (power, sixteenths): (i8, u16) = (kani::any(), kani::any());
    kani::assume((-9..=19).contains(&power) & (sixteenths > 0));
    let old_k = f64::from_bits(((1023 + i64::from(power)) as u64) << 52);
    let new_k = f64::from(sixteenths) / 16.0;
    let factor = scale_factor(old_k, new_k);
    assert!(factor * old_k == new_k);
    kani::cover!(factor == 1.0, "the same scale");
    kani::cover!(factor > 100.0, "a much smaller drawing");
}

/// [`scaled_value`] of **any** two numbers: none, or finite, above 0 and no more than [`MAX_COORD`], and none for a value that is no length.
#[kani::proof]
fn a_scaled_value_is_one_that_a_cell_takes_for_any_two_numbers() {
    let (base, factor): (f64, f64) = (kani::any(), kani::any());
    let got = scaled_value(base, factor);
    assert!(got.is_none_or(|value| value.is_finite() & (value > 0.0) & (value <= MAX_COORD)));
    assert!(got.is_none() | is_usable(base));
    kani::cover!(got.is_some(), "a value");
    kani::cover!(got.is_none() & is_usable(base) & is_usable(factor), "a value past what a cell takes");
}

a_space_comes_back!(a_space_comes_back_from_a_quarter_inch_to_the_foot, 1.0, 48.0);
a_space_comes_back!(a_space_comes_back_from_one_to_a_hundred, 1.0, 100.0);
a_space_comes_back!(a_space_comes_back_from_one_to_fifty_by_way_of_three_to_one, 50.0, 1.0 / 3.0);

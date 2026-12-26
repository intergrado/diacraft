//! A number of a file is written as a whole count of thousandths.

use super::{MOST, thousandths};

/// Any number: the count is the nearest to it and exact, and there is none only for what is no number and for one past 10^12.
#[kani::proof]
fn a_number_is_the_nearest_whole_count_of_thousandths_or_none() {
    let value: f64 = kani::any();
    let got = thousandths(value);
    if let Some(count) = got {
        let back = count as f64;
        assert!(back.abs() <= MOST && back as i64 == count);
        assert!((back - value * 1000.0).abs() <= 0.5);
    } else {
        assert!(value.is_nan() || value.abs() > 0.999e12);
    }
    kani::cover!(got == Some(-1), "a thousandth below 0");
    kani::cover!(got == Some(0) && value != 0.0, "a number too small to say");
    kani::cover!(got.is_none() && value.is_finite(), "a number too large to say");
}

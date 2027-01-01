//! What the settings give back of the docks: a place, a size and a share are numbers from 0 to [`MOST`] (`bound`). What the docks do with a share rests on it (`shares`).
use super::*;

/// `bound` for **any** number a settings file holds, NaN and both infinities included: one from 0 to 20,000 stays as it is, and any other is 0 and is said to be none.
#[kani::proof]
fn a_number_of_the_settings_is_from_nothing_to_the_most() {
    let read: f64 = kani::any();
    let mut number = read;
    let holds = bound(&mut number);
    assert!((0.0 <= number) & (number <= 20_000.0));
    assert!(holds == ((0.0 <= read) & (read <= 20_000.0)));
    assert!(if holds { number.to_bits() == read.to_bits() } else { number == 0.0 });
    kani::cover!(read.is_nan(), "no number");
    kani::cover!(holds & (number > 0.0) & (number < 1.0e-300), "the smallest shares");
    kani::cover!(!holds & (read < 0.0), "a size under nothing");
}

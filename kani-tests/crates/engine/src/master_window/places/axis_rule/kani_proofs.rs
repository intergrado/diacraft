//! Kani harnesses of the factor of a length.

use super::*;

/// Any length within 10^100 that is not below 0, a length of 0 too.
fn any_length() -> f64 {
    let length: f64 = kani::any();
    kani::assume((length >= 0.0) & (length <= 1.0e100));
    length
}

/// [`scale_of`] for **every** two lengths: a finite number that is not below 0, and 1 where the drop has no length, or one of no more than a thousandth of an inch, whatever the instance has there.
#[kani::proof]
fn a_length_is_a_finite_number_of_times_the_drops_and_once_where_that_has_none() {
    let (now, old) = (any_length(), any_length());
    let times = scale_of(now, old);
    assert!(times.is_finite() && times >= 0.0);
    assert!(old > NEAR || times == 1.0);
    kani::cover!((old == 0.0) & (now > 1.0), "a drop with no length");
    kani::cover!((old > 0.0) & (old < NEAR) & (now == 0.0), "two level lines a hair apart, and none in the instance");
    kani::cover!((now == 0.0) & (times == 0.0), "a group with no length");
}

/// A place of the master in an instance, for **every** length of the drop and every place in quarters of an inch, and an instance 0 to 8 times its drop: the place times that factor, exactly. Where the
/// drop had no length that way, the place is the master's own.
#[kani::proof]
fn a_place_in_an_instance_is_the_masters_times_the_factor_of_the_instance() {
    let quarters = |count: i32| f64::from(count) * 0.25;
    let (length, place, times) = (i32::from(kani::any::<u8>()), i32::from(kani::any::<i8>()), i32::from(kani::any::<u8>()));
    kani::assume(times <= 8);
    let taken = scale_of(quarters(times * length), quarters(length)) * quarters(place);
    let factor = if length == 0 { 1 } else { times };
    assert!(taken.is_finite() && taken == quarters(factor * place));
    kani::cover!((length == 0) & (place > 0), "a drop with no length that way");
    kani::cover!((times == 3) & (length > 4) & (place < 0), "a place left of the corner in an instance three times as wide");
}

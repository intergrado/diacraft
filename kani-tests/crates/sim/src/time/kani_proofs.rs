//! The clock of a run: every value gives a time that the clock has, and a sum of times is exact up to the longest and never wraps.
//!
//! **Not proved here:** that of two numbers of one unit the larger is no earlier time. Two products of a float ran past 600 seconds in every unit, and the property test of `time` holds it.

use super::{Ticks, TimeUnit};

/// A harness for each unit, because a product with a number that is one of six costs the solver far more than one with a number that is known.
macro_rules! values_in {
    ($($name:ident: $unit:expr;)*) => {$(
        /// Any number of this unit, one that is no number among them, is a time that the clock has: none at all up to 0, and the longest from 100 years on.
        #[kani::proof]
        fn $name() {
            let value: f64 = kani::any();
            let time = Ticks::of(value, $unit);
            assert!(time <= Ticks::MOST);
            assert!(!(value.is_nan() || value <= 0.0) || time == Ticks::ZERO);
            // From two ticks on a value has a time, for the rounding is half a tick at the most.
            assert!(!(value >= 0.002) || time > Ticks::ZERO);
            assert!(!(value >= 3_153_600_000_000.0) || time == Ticks::MOST);
            kani::cover!((time > Ticks::ZERO) & (time < Ticks::MOST), "a time inside the clock");
            kani::cover!(value.is_nan(), "no number");
            kani::cover!((value > 0.0) & (time == Ticks::ZERO), "less than half a tick");
        }
    )*};
}

values_in! {
    milliseconds_are_times_of_the_clock: TimeUnit::Millisecond;
    seconds_are_times_of_the_clock: TimeUnit::Second;
    minutes_are_times_of_the_clock: TimeUnit::Minute;
    hours_are_times_of_the_clock: TimeUnit::Hour;
    days_are_times_of_the_clock: TimeUnit::Day;
    years_are_times_of_the_clock: TimeUnit::Year;
}

/// The sum of any two times is their sum, or the longest time when that is past it: never earlier than either, whatever the two hold.
#[kani::proof]
fn a_later_time_is_the_sum_or_the_longest_and_never_wraps() {
    let (time, by) = (Ticks(kani::any()), Ticks(kani::any()));
    let after = time.later(by);
    let sum = u128::from(time.0) + u128::from(by.0);
    assert!(u128::from(after.0) == sum.min(u128::from(Ticks::MOST.0)));
    // A time that the clock has is never followed by an earlier one.
    assert!(time > Ticks::MOST || after >= time);
    assert!(by > Ticks::MOST || after >= by);
    kani::cover!(after.0 == time.0, "nothing is added, or the clock stands at its end");
    kani::cover!((sum > u128::from(u64::MAX)) & (after == Ticks::MOST), "a sum that a number of 64 bits does not hold");
    kani::cover!((sum < u128::from(Ticks::MOST.0)) & (after > time), "a later time");
}

/// Any three times come to the same in any order.
#[kani::proof]
fn a_sum_of_times_does_not_depend_on_their_order() {
    let (one, two, three) = (Ticks(kani::any()), Ticks(kani::any()), Ticks(kani::any()));
    let sum = one.later(two).later(three);
    assert!(sum == one.later(three).later(two));
    assert!(sum == three.later(one).later(two));
    kani::cover!(sum < Ticks::MOST, "inside the clock");
    kani::cover!(sum == Ticks::MOST, "at its end");
}

//! Kani harnesses of the numbers that an instance takes from the drop of a changed master.
//!
//! A member's place and size are `factor * number`, one product of two numbers that these proofs show to be finite. The cells of a whole member, and that `PinX` and `PinY` of the group are the same to
//! the bit before and after an Update, are held by tests: a loop over eight cells, some of them with a formula in a box of its own, is out of reach here.

use super::*;

/// A length in quarters of an inch.
fn quarters(count: i32) -> f64 {
    f64::from(count) * 0.25
}

/// [`factor`] of an instance with two members, for **every** length of each in quarters of an inch and each 0 to 8 times its drop: that of the longer one (of the second for two alike), and `otherwise`
/// where neither has a length.
#[kani::proof]
#[kani::unwind(4)]
fn the_factor_is_that_of_the_longest_member() {
    let byte = || i32::from(kani::any::<u8>());
    let ((one, by_one), (other, by_other)) = ((byte(), byte()), (byte(), byte()));
    kani::assume((by_one <= 8) & (by_other <= 8));
    let otherwise: f64 = kani::any();
    let members = [(quarters(one), quarters(by_one * one)), (quarters(other), quarters(by_other * other))];
    let got = factor(members.into_iter(), otherwise);
    if (one == 0) & (other == 0) {
        assert!(got.to_bits() == otherwise.to_bits());
    } else if one > other {
        assert!(got == f64::from(by_one));
    } else {
        assert!(got == f64::from(by_other));
    }
    kani::cover!((one > other) & (other > 0) & (by_one != by_other), "a longer member of another factor");
}

/// [`factor`] for **every** two lengths of the drop within 10^100 and every length in the instance, one that is no number or past them all too: finite and never below 0.
#[kani::proof]
#[kani::unwind(4)]
fn the_factor_is_a_number_whatever_the_members_hold() {
    let member = || {
        let (dropped, now): (f64, f64) = (kani::any(), kani::any());
        kani::assume((dropped >= 0.0) & (dropped <= 1.0e100));
        kani::assume((now >= 0.0) & (now <= 1.0e100) | !now.is_finite());
        (dropped, now)
    };
    let got = factor([member(), member()].into_iter(), 1.0);
    assert!(got.is_finite() && got >= 0.0);
}

/// [`local_pin`] for **every** three numbers within 10^100: half of the new size for one in the middle, nothing for one at the corner of a group with a size, and never no number.
#[kani::proof]
fn a_local_pin_in_the_middle_stays_there_and_any_other_is_left() {
    let (was, size, new_size): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume((was.abs() <= 1.0e100) & (size.abs() <= 1.0e100) & (new_size.abs() <= 1.0e100));
    let got = local_pin(was, size, new_size);
    assert!(got.is_none_or(f64::is_finite));
    assert!(was != 0.0 || size != 0.0 || got == Some(new_size / 2.0));
    assert!(was != 0.0 || !(size > 1.0) || got.is_none());
    kani::cover!((got == Some(1.5)) & (was == 1.0), "the middle");
}

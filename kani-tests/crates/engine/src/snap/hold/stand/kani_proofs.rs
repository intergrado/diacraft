//! Kani harnesses of how a shape that a guide holds stands: where the parts of its box are, and where they are once it is carried ([`Stand`]).

use super::*;

/// [`Stand::part`] along `$axis`, for **every** box of finite numbers: the middle lies between the low and the high side, and a connection point is no part of the box.
macro_rules! the_middle_lies_between {
    ($harness:ident, $axis:expr) => {
        #[kani::proof]
        fn $harness() {
            let stand = any_stand();
            let part = |anchor| stand.part($axis, anchor);
            let (Some(low), Some(middle), Some(high)) = (part(Anchor::Low), part(Anchor::Middle), part(Anchor::High)) else {
                panic!("a box has three parts");
            };
            assert!(low <= middle && middle <= high);
            assert!(part(Anchor::Point).is_none());
            kani::cover!(low < middle, "a box with a size");
        }
    };
}

fn any_place() -> P {
    let place: P = (kani::any(), kani::any());
    kani::assume(place.0.abs() <= 1.0e300 && place.1.abs() <= 1.0e300);
    place
}

/// A shape whose box has its low corner no higher than its high one.
fn any_stand() -> Stand {
    let (low, high) = (any_place(), any_place());
    kani::assume(low.0 <= high.0 && low.1 <= high.1);
    Stand { low, high, pin: any_place(), is_turned: kani::any(), flips: (kani::any(), kani::any()) }
}

the_middle_lies_between!(the_middle_of_a_held_box_lies_between_its_left_and_right, Axis::X);
the_middle_lies_between!(the_middle_of_a_held_box_lies_between_its_bottom_and_top, Axis::Y);

/// [`Stand::carried`] of any box and carry on a grid of quarters: each corner and the pin go by the carry along its own axis, and the turn and the flips stay. (Any number for the coordinates took
/// over 200 seconds: the sums of the law are then worked out beside those of the function.)
#[kani::proof]
fn a_carried_box_goes_by_the_carry_along_each_axis() {
    let at = |quarters: (i16, i16)| (f64::from(quarters.0) * 0.25, f64::from(quarters.1) * 0.25);
    let any = || (i16::from(kani::any::<i8>()), i16::from(kani::any::<i8>()));
    let (low, high, pin, by) = (any(), any(), any(), any());
    let stand = Stand { low: at(low), high: at(high), pin: at(pin), is_turned: kani::any(), flips: (kani::any(), kani::any()) };
    let carried = stand.carried(at(by));
    let gone = |from: (i16, i16)| at((from.0 + by.0, from.1 + by.1));
    assert!(carried == Stand { low: gone(low), high: gone(high), pin: gone(pin), ..stand });
    kani::cover!((by.0 < 0) & (by.1 > 0), "a carry to the left and up");
}

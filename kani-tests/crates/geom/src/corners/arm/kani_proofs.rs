//! Kani proof harnesses for a side that is walked away from a corner: a place always stands on it.
use super::*;

/// A length: from the shortest that a segment has to more than any page holds.
fn any_length() -> f64 {
    let length: f64 = kani::any();
    kani::assume((super::super::NO_LENGTH..=1.0e9).contains(&length));
    length
}

/// A side of two pieces of any length that a corner may take all of.
fn any_side() -> Arm {
    let cubic = CubicBez::new(Point::ZERO, Point::ZERO, Point::ZERO, Point::ZERO);
    let end: f64 = kani::any();
    kani::assume((0.0..=2.0).contains(&end));
    Arm { pieces: vec![(cubic, any_length()), (cubic, any_length())], hand: 1.0, end }
}

/// [`Arm::place`] for any number at all, NaN and the infinities among them: the place is on one of the side's pieces, from 0 to 1 along it.
#[kani::proof]
#[kani::unwind(4)]
fn a_place_is_on_its_side_for_any_number() {
    let arm = any_side();
    let Place { piece, along } = arm.place(kani::any());
    assert!(piece < 2);
    assert!((0.0..=1.0).contains(&along));
    kani::cover!((piece == 1) & (along > 0.0));
}

/// [`Arm::near_length`] for pieces of any lengths and any length along them: a number that stands for a place, from 0 to the number of the pieces.
#[kani::proof]
#[kani::unwind(4)]
fn a_length_along_a_side_is_near_a_place_on_it() {
    let arm = any_side();
    let place = arm.near_length(any_length());
    assert!((0.0..=2.0).contains(&place));
    kani::cover!(place > 1.0);
}

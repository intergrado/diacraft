//! How far a drag of a slanted guide takes what is held to it (`across`).
use super::*;

/// `across` for **any** finite angle and a drag of up to a million inches each way: two numbers, neither over twice as many inches. Kani knows of a sine and a cosine only that they lie from
/// -1 to 1, so this holds for every pair of such numbers. That the way is square to the guide is held by `a_shape_held_while_the_guide_was_level_goes_along_with_a_drag_of_the_turned_guide`
/// of the window's tests.
#[kani::proof]
fn what_is_held_to_a_slanted_guide_goes_no_farther_than_twice_the_drag() {
    let angle: f64 = kani::any();
    let by: P = (kani::any(), kani::any());
    kani::assume(angle.is_finite() & (by.0.abs() <= 1.0e6) & (by.1.abs() <= 1.0e6));
    let found = across(angle, by);
    assert!((found.0.abs() <= 2.0e6) & (found.1.abs() <= 2.0e6));
    kani::cover!(found.0 > 1.0, "a drag that takes it along");
}

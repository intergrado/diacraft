//! Kani proofs of the box of one line ([`LineBox::by_size`], [`LineBox::by_font`]). A product of two symbolic floats is out of the solver's reach, so the box by the font is proved on a grid
//! whose sums and products are exact, and `unit-tests/crates/text/src/line_box/tests.rs` holds the same laws for lengths of any size with a property test.

use super::*;
use crate::limits::MAX_LENGTH;

/// The step of the grid, in inches: a power of two, so that the grid's numbers, their sums and their products are exact.
const STEP: f64 = 1.0 / 64.0;

/// A font that reaches `ascent` steps over the baseline and `descent` under it.
fn font(ascent: u8, descent: u8) -> FaceExtent {
    FaceExtent { ascent: f64::from(ascent) * STEP, descent: f64::from(descent) * STEP }
}

/// By the size: the baseline of **every** box is three quarters down it. (Under the smallest length named here a quarter is no exact number.)
#[kani::proof]
fn a_box_by_the_size_has_its_baseline_three_quarters_down() {
    let height: f64 = kani::any();
    kani::assume((height == 0.0) | ((height >= 1e-300) & (height <= MAX_LENGTH)));
    let line = LineBox::by_size(height);
    assert!(line.height == height);
    assert!(line.below * 4.0 == height);
    assert!(line.above + line.below == height);
    kani::cover!(height == 0.0, "a line with no height");
    kani::cover!(height > 1.0, "a tall line");
}

/// By the font, `SpLine` 0: the box is the font, and one over 0 is the height of the box, whose room goes over the letters or is taken there.
#[kani::proof]
fn a_box_by_a_distance_has_the_descent_under_the_baseline() {
    let (ascent, descent, distance): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let line = LineBox::by_font(f64::from(distance) * STEP, font(ascent, descent));
    let own = f64::from(u16::from(ascent) + u16::from(descent)) * STEP;
    let height = if distance == 0 { own } else { f64::from(distance) * STEP };
    assert!(line.height == height);
    assert!(line.below == f64::from(descent) * STEP);
    assert!(line.above + line.below == height);
    kani::cover!((distance == 0) & (ascent > 0) & (line.above == f64::from(ascent) * STEP), "the height of the font");
    kani::cover!((distance > 0) & (line.above > f64::from(ascent) * STEP), "room over the letters");
    kani::cover!((distance > 0) & (line.above < f64::from(ascent) * STEP), "a distance shorter than the font");
}

/// By the font, once its height or more: the box is that many heights, and all the room is over the letters.
#[kani::proof]
fn a_box_of_one_height_or_more_has_its_room_over_the_letters() {
    let (ascent, descent, times): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    // Sixteenths of the height of the font, from one height to sixteen.
    kani::assume(times >= 16);
    let line = LineBox::by_font(-f64::from(times) / 16.0, font(ascent, descent));
    let own = u32::from(ascent) + u32::from(descent);
    assert!(line.height == f64::from(own * u32::from(times)) * STEP / 16.0);
    assert!(line.below == f64::from(descent) * STEP);
    assert!(line.above >= f64::from(ascent) * STEP);
    kani::cover!((times == 16) & (ascent > 0) & (descent == 0), "one height of a font with no descent");
    kani::cover!((times > 16) & (line.above > f64::from(ascent) * STEP), "room over the letters");
}

/// By the font, under one height: four fifths of the box stand over the baseline, or the ascent where that is less.
#[kani::proof]
fn a_box_under_one_height_has_four_fifths_over_the_baseline_and_never_more_than_the_ascent() {
    let (ascent, descent, times): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    kani::assume((times >= 1) & (times <= 15));
    let line = LineBox::by_font(-f64::from(times) / 16.0, font(ascent, descent));
    let own = u32::from(ascent) + u32::from(descent);
    assert!(line.height == f64::from(own * u32::from(times)) * STEP / 16.0);
    let (ascent, fifths) = (f64::from(ascent) * STEP, line.above * 5.0 - line.height * 4.0);
    assert!(line.above <= ascent);
    // Four fifths is no exact number: a billionth of an inch is far over what it rounds by.
    assert!(fifths <= 1e-9);
    assert!((line.above == ascent) | (fifths >= -1e-9));
    assert!(line.above + line.below == line.height);
    kani::cover!((line.above == ascent) & (fifths < -1e-3), "the ascent is less");
    kani::cover!(line.above < ascent, "four fifths of the box");
}

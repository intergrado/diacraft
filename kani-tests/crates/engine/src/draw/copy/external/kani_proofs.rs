//! Kani harnesses of the size of the text box that pasted text goes into: the width of the longest line, the letters that a line of that width takes, and the height of the lines.
//! [`f64::clamp`] ends the program where its most is no number: `read_setup`, which gives the page's size, refuses a page whose size is none, and [`growth`] gives a scale from 1 to 8.

use super::*;

/// The most a length of text is that a paste brings.
const MOST_CHARS: u32 = crate::draw::MAX_TEXT_CHARS as u32;

fn any_scale() -> f64 {
    let scale: f64 = kani::any();
    kani::assume(scale >= 1.0 && scale <= MOST_LETTER_GROWTH);
    scale
}

/// [`width_of`] and [`letters_across`], for **every** page but one that is no number wide, every length of a line and every scale: the box is 1 to 8 inches wide, and four fifths of the page at
/// most where that is over an inch; a line takes from 1 letter to 87.
#[kani::proof]
fn a_box_for_pasted_text_is_1_to_8_inches_wide_and_takes_a_letter_at_least() {
    let page_width: f64 = kani::any();
    kani::assume(!page_width.is_nan());
    let longest: u32 = kani::any();
    kani::assume(longest <= MOST_CHARS);
    let scale = any_scale();
    let width = width_of(longest as usize, page_width, scale);
    assert!(width >= 1.0 && width <= 8.0);
    assert!(width == 1.0 || page_width >= 1.25);
    let letters = letters_across(width, scale);
    assert!(letters >= 1 && letters <= 87);
    kani::cover!((width == 8.0) & (letters == 87), "a long line on a wide page");
    kani::cover!((page_width < 0.0) & (width == 1.0), "a page of no width");
}

/// [`height_of`], for **every** page, every number of lines and every scale: a finite height, at least that of an empty text box, and that at most on a page too low for it.
#[kani::proof]
fn a_box_for_pasted_text_is_at_least_as_high_as_an_empty_one() {
    let page_height: f64 = kani::any();
    let lines: u32 = kani::any();
    kani::assume(lines <= MOST_CHARS + 1);
    let height = height_of(lines as usize, page_height, any_scale());
    assert!(height.is_finite() && height >= crate::stencil::TEXT_BOX_HEIGHT);
    assert!(page_height > 0.0 || height == crate::stencil::TEXT_BOX_HEIGHT);
    kani::cover!(page_height.is_nan(), "a page that is no number high");
    kani::cover!(height > 100.0, "many lines on a high page");
}

//! Kani harness of the lengths and the line spacing of a paragraph as a copy reads them from the cells of a file.

use super::*;

/// [`length`] and [`line_spacing`], for **every** value of a cell: a length is the value where the Text dialog takes it, and 0 where not; a line spacing is above 0 and at most 1,000 percent or
/// 7,200 points, and 120 percent for a value that is no finite number.
#[kani::proof]
fn a_length_and_a_line_spacing_of_any_cell_are_inside_what_the_dialog_takes() {
    let value: f64 = kani::any();
    let (indent, room) = (length(value, -MAX_TEXT_INCHES), length(value, 0.0));
    assert!(indent == if value.abs() <= MAX_TEXT_INCHES { value } else { 0.0 });
    assert!(room == if value >= 0.0 && value <= MAX_TEXT_INCHES { value } else { 0.0 });
    let line = line_spacing(value);
    match line {
        LineSpacing::Percent(percent) => {
            assert!(percent > 0.0 && percent <= MAX_SHARE_PERCENT && !(value > 0.0 && value.is_finite()));
        }
        LineSpacing::Points(points) => {
            assert!(points > 0.0 && points <= MAX_TEXT_INCHES * 72.0 && value > 0.0);
        }
    }
    assert!(value != 0.0 || line == LineSpacing::Percent(100.0));
    assert!(value.is_finite() || line == LineSpacing::Percent(120.0));
    kani::cover!(value.is_nan(), "no number");
    kani::cover!((value < -1.0e300) & (line == LineSpacing::Percent(MAX_SHARE_PERCENT)), "a share far past the most");
}

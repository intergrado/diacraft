//! Kani harness of the lengths of pasted HTML: whatever number a style has, an indent and a space are inside what the Text dialog takes, or there are none.

use super::*;

/// [`inches`] and [`space`], for **every** number of px: an indent is at most 100 inches on the number's own side of 0, a space above 0 and at most 7,200 points, and there is none for 0, for an
/// infinite number and for none at all, and no space below 0.
#[kani::proof]
fn a_length_of_any_px_is_inside_what_the_dialog_takes_or_none() {
    let px: f64 = kani::any();
    let (indent, room) = (inches(px), space(px));
    assert!(indent.is_some() == (px.is_finite() && px != 0.0));
    assert!(room.is_some() == (px.is_finite() && px > 0.0));
    if let Some(inches) = indent {
        assert!(inches.abs() <= MAX_INCHES && (inches == 0.0 || (inches > 0.0) == (px > 0.0)));
    }
    if let Some(points) = room {
        assert!(points > 0.0 && points <= MAX_SPACE_POINTS);
    }
    assert!(px != 96.0 || (indent == Some(1.0) && room == Some(72.0)));
    kani::cover!((indent == Some(-MAX_INCHES)) & (px < -1.0e300), "a number far below 0");
    kani::cover!(px.is_nan(), "no number");
}

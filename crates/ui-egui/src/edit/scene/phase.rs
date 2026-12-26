//! The line that marks where a phase begins takes no pointer: it lies across the lanes, and a click on it goes to the lane behind.

use diacraft_engine::doc::SheetRef;

use super::lanes::has_category;
use super::{Fill, Reading};
use crate::edit::geom::{P, distance};

/// How near a corner of the box an end of a separator lies, in inches.
const AT_A_CORNER: f64 = 1.0e-6;

/// Marks the separator of a phase in `filled` as passed over: a line of two points from one corner of the box (`corners`) to another, of a shape that says it is a `Phase`.
pub(super) fn pass_separator(reading: &Reading<'_>, sheet: &SheetRef, corners: &[P; 4], outline: &[Vec<P>], filled: &mut [Fill]) {
    let at_a_corner = |p: &P| corners.iter().any(|corner| distance(*corner, *p) < AT_A_CORNER);
    let across = |path: &[P]| matches!(path, [from, to] if at_a_corner(from) && at_a_corner(to));
    if !outline.iter().any(|path| across(path)) || !has_category(reading, sheet, "Phase") {
        return;
    }
    for (fill, _) in filled.iter_mut().zip(outline).filter(|(_, path)| across(path)) {
        *fill = Fill::Passed;
    }
}

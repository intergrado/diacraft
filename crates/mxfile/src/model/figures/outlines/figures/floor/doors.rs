//! The doors of a floor plan: a thin bar along the top, and the quarter circles the leaves swing through, whose radius goes by the width alone.

use std::f64::consts::FRAC_1_SQRT_2;

use super::super::super::{Path, Seg, Spot};
use super::{boxed, stroke};
use crate::model::figures::lengths::Len;

/// How high the bar of a door is, in px.
const BAR: f64 = 5.0;

/// A `doorLeft`: the leaf hinged at the left end of the bar.
pub(super) fn left((w, _): &(Len, Len)) -> Vec<Path> {
    vec![bar(w), swing(&Len::ZERO, w, w, 1.0)]
}

/// A `doorRight`: its mirror.
pub(super) fn right((w, _): &(Len, Len)) -> Vec<Path> {
    vec![bar(w), swing(w, &Len::ZERO, w, -1.0)]
}

/// A `doorDouble`: the bar with a short line at its middle, and a leaf to each side, each half the width.
pub(super) fn double((w, _): &(Len, Len)) -> Vec<Path> {
    let (middle, leaf) = (w.times(0.5), w.times(0.5));
    let split = stroke(&[(&middle, &Len::ZERO), (&middle, &Len::px(BAR))]);
    vec![bar(w), split, swing(&Len::ZERO, &middle, &leaf, 1.0), swing(w, &middle, &leaf, -1.0)]
}

/// The filled bar along the top, `w` wide.
fn bar(w: &Len) -> Path {
    boxed((&Len::ZERO, &Len::ZERO), (w, &Len::px(BAR)))
}

/// A leaf: from `from` on the bar's lower edge a quarter of a circle of `radius` about the hinge to the point `radius` below the hinge, and the line back up to the hinge. `toward` is 1
/// for a hinge left of `from` and -1 for one right of it. No fill.
fn swing(hinge: &Len, from: &Len, radius: &Len, toward: f64) -> Path {
    let low = Len::px(BAR);
    let (along, down) = (radius.times(FRAC_1_SQRT_2 * toward), radius.times(FRAC_1_SQRT_2));
    let via = Spot::new(&hinge.plus(&along), &low.plus(&down));
    let to = Spot::new(hinge, &low.plus(radius));
    let segs = vec![Seg::MoveAt(Spot::new(from, &low)), Seg::CornerAt { via, to }, Seg::LineAt(Spot::new(hinge, &low))];
    Path::new(false, true, segs)
}

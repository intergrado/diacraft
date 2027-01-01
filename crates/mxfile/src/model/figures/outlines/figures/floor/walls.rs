//! The walls of a floor plan: bars and boxes whose walls are `wallThickness` thick.

use super::super::super::Path;
use super::{boxed, closed, stroke};
use crate::model::figures::lengths::Len;

/// The bar of a `wall`: `t` thick in the middle of the height, standing out on both sides when `t` is more than the height.
pub(super) fn wall(t: &Len, (w, h): &(Len, Len)) -> Path {
    let (middle, half) = (h.times(0.5), t.times(0.5));
    boxed((&Len::ZERO, &middle.minus(&half)), (w, &middle.plus(&half)))
}

/// A `window`: the bar of a wall and a line along its middle.
pub(super) fn window(t: &Len, sides: &(Len, Len)) -> Vec<Path> {
    let (w, h) = sides;
    let middle = h.times(0.5);
    vec![wall(t, sides), stroke(&[(&Len::ZERO, &middle), (w, &middle)])]
}

/// A `room`: the box with a hole `t` inside each side, both filled, so that the second is a hole. `t` is held to half of each side.
pub(super) fn room(t: &Len, (w, h): &(Len, Len)) -> Vec<Path> {
    let (across, down) = (t.min(&w.times(0.5)), t.min(&h.times(0.5)));
    let outer = boxed((&Len::ZERO, &Len::ZERO), (w, h));
    let hole = boxed((&across, &down), (&w.minus(&across), &h.minus(&down)));
    vec![outer, hole]
}

/// A `wallCorner`: a bar along the top and one along the left, `t` held to the box.
pub(super) fn corner(t: &Len, (w, h): &(Len, Len)) -> Path {
    let (across, down) = (&t.min(w), &t.min(h));
    let zero = &Len::ZERO;
    closed(&[(zero, zero), (w, zero), (w, down), (across, down), (across, h), (zero, h)])
}

/// A `wallU`: bars along the left, the top and the right, `t` held to half the width and the height.
pub(super) fn u_shape(t: &Len, (w, h): &(Len, Len)) -> Path {
    let (across, down) = (&t.min(&w.times(0.5)), &t.min(h));
    let (zero, inner) = (&Len::ZERO, &w.minus(across));
    closed(&[(zero, zero), (w, zero), (w, h), (inner, h), (inner, down), (across, down), (across, h), (zero, h)])
}

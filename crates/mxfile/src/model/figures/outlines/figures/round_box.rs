//! The corners that are rows of an outline: arcs of a circle, and a box whose four corners are such arcs.

use super::super::{Seg, Spot};
use super::line_to;
use crate::model::figures::lengths::Len;

/// An arc of a circle from the pen to `to` through `via`.
pub(super) fn arc_to(via: (&Len, &Len), to: (&Len, &Len)) -> Seg {
    Seg::CornerAt { via: Spot::new(via.0, via.1), to: Spot::new(to.0, to.1) }
}

/// How far in from each side the middle of a corner's arc of the radius `r` is.
pub(super) fn arc_middle(r: &Len) -> Len {
    r.times(1.0 - std::f64::consts::FRAC_1_SQRT_2)
}

/// A box as wide as the frame, from `top` down to `bottom`, whose corners are arcs of the radius `r`.
pub(super) fn round_box(w: &Len, (top, bottom): (&Len, &Len), r: &Len) -> Vec<Seg> {
    round_rect((&Len::ZERO, w), (top, bottom), r)
}

/// A box from `left` to `right` and from `top` down to `bottom`, whose corners are arcs of the radius `r`.
pub(super) fn round_rect((left, right): (&Len, &Len), (top, bottom): (&Len, &Len), r: &Len) -> Vec<Seg> {
    let off = &arc_middle(r);
    let (west, east, high, low) = (&left.plus(r), &right.minus(r), &top.plus(r), &bottom.minus(r));
    let (lean, far, near, deep) = (&left.plus(off), &right.minus(off), &top.plus(off), &bottom.minus(off));
    vec![
        Seg::MoveAt(Spot::new(left, high)),
        arc_to((lean, near), (west, top)),
        line_to(east, top),
        arc_to((far, near), (right, high)),
        line_to(right, low),
        arc_to((far, deep), (east, bottom)),
        line_to(west, bottom),
        arc_to((lean, deep), (left, low)),
        line_to(left, high),
    ]
}

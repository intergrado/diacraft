//! The pieces an outline of lengths is drawn with, each place a pair of lengths from the frame's top left corner, y down.

use super::super::{Path, Seg, Spot};
use crate::model::figures::lengths::Len;

/// A place: its distance from the left and from the top.
pub(super) type At<'a> = (&'a Len, &'a Len);

pub(super) fn spot((x, y): At<'_>) -> Spot {
    Spot::new(x, y)
}

/// The start of a new figure.
pub(super) fn move_to(at: At<'_>) -> Seg {
    Seg::MoveAt(spot(at))
}

pub(super) fn line(at: At<'_>) -> Seg {
    Seg::LineAt(spot(at))
}

/// A quadratic curve from the pen to `to`, pulled by `c`.
pub(super) fn quad(c: At<'_>, to: At<'_>) -> Seg {
    Seg::QuadAt { c: spot(c), to: spot(to) }
}

/// A cubic curve from the pen to `to`, pulled by `c1` and `c2`.
pub(super) fn cubic(c1: At<'_>, c2: At<'_>, to: At<'_>) -> Seg {
    Seg::CubicAt { c1: spot(c1), c2: spot(c2), to: spot(to) }
}

/// The ellipse in the box from the place `(x, y)` that is `w` by `h`.
pub(super) fn ellipse((x, y): At<'_>, (w, h): At<'_>) -> Seg {
    let (rx, ry) = (w * 0.5, h * 0.5);
    let (cx, cy) = (x + &rx, y + &ry);
    Seg::EllipseAt { centre: Spot::new(&cx, &cy), a: Spot::new(&(&cx + &rx), &cy), b: Spot::new(&cx, &(&cy - &ry)) }
}

/// The box from the place `(x, y)` that is `w` by `h`.
pub(super) fn rect((x, y): At<'_>, (w, h): At<'_>) -> Vec<Seg> {
    let (right, low) = (&(x + w), &(y + h));
    vec![move_to((x, y)), line((right, y)), line((right, low)), line((x, low)), line((x, y))]
}

/// A section that takes the fill and the line.
pub(super) fn filled(segs: Vec<Seg>) -> Path {
    Path::new(true, true, segs)
}

/// A section that takes the line alone.
pub(super) fn stroked(segs: Vec<Seg>) -> Path {
    Path::new(false, true, segs)
}

/// The box of the frame, taken as a whole.
pub(super) fn whole_box() -> Path {
    Path::polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
}

//! Where the two ends of a right-angle connector go when both are glued to the whole of two boxes on a slant or side by side;
//! the callers are in `glue.rs`. The rules are in `docs/commands/connectors.md`, "On a slant or side by side", and they fit the
//! readings of the reference application.
//!
//! On a slant, the begin leaves by the top or the bottom side that faces the other box where the boxes are apart up and down by more than [`SIDE_GAP`], else by the left or the
//! right side, and the end is at the middle of the side of its box that meets the begin's leg in one bend. Side by side, [`share_sides`] picks the two sides and the line
//! between them, `share.rs` puts the ends there, onto the drawn outlines (`on_outline.rs`) or at the facing connection points (`facing.rs`). Both
//! rules hold only between two boxes square to the page with an area: boxes that overlap or touch at a corner keep the nearest places, and a connector of an `.odg`
//! drawing keeps the places LibreOffice gives.

mod facing;
mod on_outline;
mod share;

pub(crate) use on_outline::Outlines;
pub(crate) use share::{Whole, share_place};

use crate::draw::glue::AT_POINT;
use crate::draw::read::ConnectionPoint;
use crate::draw::route::{Dir, P};

/// Lengths closer than this are equal, as in `glue.rs`.
const NEAR: f64 = 1.0e-9;

/// Boxes apart up and down by this or less (drawing inches) are left by the side, as boxes that touch: boxes 0.375 in apart are left by the side
/// and half an inch apart by the bottom, so the edge is a fit within [0.375, 0.5); 0.375 in is the page's default `AvenueSize`.
const SIDE_GAP: f64 = 0.375;

/// A gap this near [`SIDE_GAP`] is on it: a pin and a width read from cells do not subtract to it exactly.
const SIDE_GAP_TOLERANCE: f64 = 1.0e-6;

/// Two middles this near each other line up, and a middle this near a side of the other box is on it: a millionth of a drawing unit, for a pin and a width read from cells do not
/// add up to a side exactly.
const LINED_UP: f64 = 1.0e-6;

/// The line draws between two boxes that share a stretch of one axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Joint {
    /// One straight leg through the middle of the shared stretch.
    Stretch,
    /// One straight leg between the middles of the two sides, which line up.
    InLine,
    /// One bend between the middles of the two sides.
    Bend,
    /// Three legs between the middles of the two sides, the middle one near the begin.
    Z,
}

/// The side of its box each end of a connector is on, told by the way out of it, and the line between the two ([`share_sides`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sides {
    pub(crate) begin: Dir,
    pub(crate) end: Dir,
    pub(crate) joint: Joint,
}

/// A box on the page: its lower left and its upper right corner.
pub(crate) type Box2 = (P, P);

/// The place `at` on a shape whose connection points are `points`: `at` itself for a shape that has none (an end glued to the whole of it is on its box), the point that stands
/// there (within [`AT_POINT`] on each axis) for a shape that has one, and `None` for a shape whose points all stand elsewhere.
pub(crate) fn on_point(points: &[ConnectionPoint], at: P) -> Option<P> {
    if points.is_empty() {
        return Some(at);
    }
    points.iter().find(|p| (p.x - at.0).abs() < AT_POINT && (p.y - at.1).abs() < AT_POINT).map(|p| (p.x, p.y))
}

/// The box on the page of a shape whose four corners (in order round it) are `corners`, when it stands square to the page and has an area: each corner on a corner of the box of
/// the four. `None` for a box turned by other than a quarter turn, a line or a point, and corners that are not numbers.
pub(crate) fn square_box(corners: [P; 4]) -> Option<Box2> {
    if !corners.iter().all(|c| c.0.is_finite() && c.1.is_finite()) {
        return None;
    }
    let lo = corners.iter().fold((f64::INFINITY, f64::INFINITY), |m, c| (m.0.min(c.0), m.1.min(c.1)));
    let hi = corners.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |m, c| (m.0.max(c.0), m.1.max(c.1)));
    let (w, h) = (hi.0 - lo.0, hi.1 - lo.1);
    if !(w.is_finite() && h.is_finite() && w > NEAR && h > NEAR) {
        return None;
    }
    // A corner within a millionth of the box's size of a corner of the box: a quarter turn's sine and cosine are not exact in floating point.
    let tolerance = w.max(h) * 1.0e-6;
    let on = |v: f64, a: f64, b: f64| (v - a).abs() <= tolerance || (v - b).abs() <= tolerance;
    corners.iter().all(|c| on(c.0, lo.0, hi.0) && on(c.1, lo.1, hi.1)).then_some((lo, hi))
}

/// The gap between the stretches `a0`..`a1` and `b0`..`b1` of one axis: more than [`NEAR`] where they are apart, within it of 0 where they touch, and less where they share a
/// stretch.
fn gap(a: (f64, f64), b: (f64, f64)) -> f64 {
    (b.0 - a.1).max(a.0 - b.1)
}

/// Whether the stretches `a0`..`a1` and `b0`..`b1` of one axis are apart: a gap between them, not a shared stretch or a touch.
fn apart(a: (f64, f64), b: (f64, f64)) -> bool {
    gap(a, b) > NEAR
}

/// The places of the begin, on box `a`, and of the end, on box `b`, of a right-angle connector glued to the whole of both, when the boxes are apart on both
/// axes, or apart on one and touching on the other (see the module's words); `None` when they share a stretch of either axis or touch on both, or a number is not one.
pub(crate) fn slant_pair(a: Box2, b: Box2) -> Option<(P, P)> {
    let ((alo, ahi), (blo, bhi)) = (a, b);
    let (across, up) = (gap((alo.0, ahi.0), (blo.0, bhi.0)), gap((alo.1, ahi.1), (blo.1, bhi.1)));
    // Boxes that share a stretch of an axis, or touch at a corner, and numbers that are not ones: not this rule's.
    if !(across >= -NEAR && up >= -NEAR) || (across <= NEAR && up <= NEAR) {
        return None;
    }
    // Up or down where the boxes are apart up and down by more than three eighths of an inch; across where they are apart up and down by that or less, or touch.
    let upright = up > SIDE_GAP + SIDE_GAP_TOLERANCE;
    let ma = ((alo.0 + ahi.0) / 2.0, (alo.1 + ahi.1) / 2.0);
    let mb = ((blo.0 + bhi.0) / 2.0, (blo.1 + bhi.1) / 2.0);
    // The boxes apart or touching on each axis, and each with an area, make dx and dy no 0.
    let (dx, dy) = (mb.0 - ma.0, mb.1 - ma.1);
    let (begin, end) = if upright {
        ((ma.0, if dy > 0.0 { ahi.1 } else { alo.1 }), (if dx > 0.0 { blo.0 } else { bhi.0 }, mb.1))
    } else {
        ((if dx > 0.0 { ahi.0 } else { alo.0 }, ma.1), (mb.0, if dy > 0.0 { blo.1 } else { bhi.1 }))
    };
    [begin, end].iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some((begin, end))
}

/// The sides that a right-angle connector glued to the whole of boxes `a` (its begin) and `b` (its end) is on, and the line between them, when the boxes share a
/// stretch of one axis and are apart on the other. `points` says of each whether its shape has a connection point. `None` for other boxes, and for numbers that are not ones.
///
/// Two shapes with no point are joined by one straight leg through the shared stretch. Where either has one, the ends are at the middles of sides. Of two boxes one above the other,
/// R is the one whose middle lies farther right and L the other: where R's middle is not over L, one bend goes out of L's right side into the side of R that faces L; else, where
/// L's middle is not over R, one goes out of R's left side into the side of L that faces R; else the line joins the two facing sides, straight where the middles line up and by a Z
/// where they do not. Side by side, the same holds with up for right.
pub(crate) fn share_sides(a: Box2, b: Box2, points: [bool; 2]) -> Option<Sides> {
    let ((alo, ahi), (blo, bhi)) = (a, b);
    if ![alo, ahi, blo, bhi].iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
        return None;
    }
    let (level, tall) = (((alo.0, ahi.0), (blo.0, bhi.0)), ((alo.1, ahi.1), (blo.1, bhi.1)));
    // The stretches of the two on the axis they share, the way from `a` to `b` on the other, and the way toward greater numbers on the shared one.
    let (across, toward_b, greater) = match (shared(level.0, level.1), shared(tall.0, tall.1)) {
        (Some(_), None) if apart(tall.0, tall.1) => (level, if blo.1 > ahi.1 { Dir::Up } else { Dir::Down }, Dir::Right),
        (None, Some(_)) if apart(level.0, level.1) => (tall, if blo.0 > ahi.0 { Dir::Right } else { Dir::Left }, Dir::Up),
        _ => return None,
    };
    let facing = |joint| Some(Sides { begin: toward_b, end: toward_b.opposite(), joint });
    if points == [false, false] {
        return facing(Joint::Stretch);
    }
    let middle = |of: (f64, f64)| (of.0 + of.1) / 2.0;
    let (of_a, of_b) = (middle(across.0), middle(across.1));
    if !(of_a.is_finite() && of_b.is_finite()) {
        return None;
    }
    if (of_a - of_b).abs() <= LINED_UP {
        return facing(Joint::InLine);
    }
    let over = |at: f64, of: (f64, f64)| at >= of.0 - LINED_UP && at <= of.1 + LINED_UP;
    // The middle and the stretch of R, then of L, and whether R is `a`.
    let a_is_right = of_a > of_b;
    let (right, left) = if a_is_right { ((of_a, across.0), (of_b, across.1)) } else { ((of_b, across.1), (of_a, across.0)) };
    // Whether `a` is the box left by a side across the shared axis, and that side: L's right side, or R's left one.
    let (from_a, side) = if !over(right.0, left.1) {
        (!a_is_right, greater)
    } else if !over(left.0, right.1) {
        (a_is_right, greater.opposite())
    } else {
        return facing(Joint::Z);
    };
    let (begin, end) = if from_a { (side, toward_b.opposite()) } else { (toward_b, side) };
    Some(Sides { begin, end, joint: Joint::Bend })
}

/// The middle of side `side` of the box from `lo` to `hi`.
pub(crate) fn side_middle((lo, hi): Box2, side: Dir) -> P {
    let middle = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
    match side {
        Dir::Right => (hi.0, middle.1),
        Dir::Up => (middle.0, hi.1),
        Dir::Left => (lo.0, middle.1),
        Dir::Down => (middle.0, lo.1),
    }
}

/// The stretch that `a0`..`a1` and `b0`..`b1` of one axis share, when it is longer than [`NEAR`].
fn shared(a: (f64, f64), b: (f64, f64)) -> Option<(f64, f64)> {
    let (lo, hi) = (a.0.max(b.0), a.1.min(b.1));
    (hi - lo > NEAR).then_some((lo, hi))
}

/// The straight leg ([`Joint::Stretch`]): the places of the begin, on box `a`, and of the end, on box `b`, when the boxes share a stretch of one axis and are
/// apart on the other: each on the side of its box that faces the other, at the middle of the shared stretch. `None` for boxes apart on both axes, boxes that
/// overlap or touch, and numbers that are not ones.
pub(crate) fn shared_pair(a: Box2, b: Box2) -> Option<(P, P)> {
    let ((alo, ahi), (blo, bhi)) = (a, b);
    let (across, upright) = (((alo.0, ahi.0), (blo.0, bhi.0)), ((alo.1, ahi.1), (blo.1, bhi.1)));
    let (begin, end) = match (shared(across.0, across.1), shared(upright.0, upright.1)) {
        // Sharing x, apart on y: from the top or the bottom of `a` to the facing side of `b`, upright.
        (Some((lo, hi)), None) if apart(upright.0, upright.1) => {
            let x = (lo + hi) / 2.0;
            if blo.1 > ahi.1 { ((x, ahi.1), (x, blo.1)) } else { ((x, alo.1), (x, bhi.1)) }
        }
        // Sharing y, apart on x: from the left or the right of `a`, level.
        (None, Some((lo, hi))) if apart(across.0, across.1) => {
            let y = (lo + hi) / 2.0;
            if blo.0 > ahi.0 { ((ahi.0, y), (blo.0, y)) } else { ((alo.0, y), (bhi.0, y)) }
        }
        _ => return None,
    };
    [begin, end].iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some((begin, end))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/connect/slant_glue/kani_proofs.rs"]
mod kani_proofs;

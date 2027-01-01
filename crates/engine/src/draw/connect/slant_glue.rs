//! Where the two ends of a right-angle connector go when both are glued to the whole of two boxes on a slant or side by side;
//! the callers are in `glue.rs`. The rules are in `docs/commands/connectors.md`, "On a slant or side by side", and they fit the
//! readings of the reference application.
//!
//! On a slant, the begin leaves by the left or the right side that faces the other box where the boxes are far enough apart across the page and not up and down ([`PageLengths::is_across_first`]), else
//! by the top or the bottom, and the end is at the middle of the side of its box that meets the begin's leg in one bend. Side by side, [`share_sides`] names the two sides that
//! face each other and the line between them, and `side_by_side.rs` the sides of a line that turns once. `share.rs` puts the ends there, onto the drawn
//! outlines (`on_outline.rs`) or at the connection points (`side_points.rs`, `facing.rs`). Both
//! rules hold only between two boxes square to the page with an area: boxes that overlap or touch at a corner keep the nearest places, and a connector of an `.odg`
//! drawing keeps the places LibreOffice gives.
//!
//! They are the rules of a right angle and of a network. What a line of each routing style does is one table (`habit.rs`), and `by_style.rs` puts the ends of the other
//! styles on the two shapes.

mod by_style;
mod facing;
mod habit;
mod joint;
mod on_outline;
mod page_lengths;
mod pair;
mod share;
mod side_by_side;
mod side_points;

pub(crate) use by_style::{style_place, toward_place};
pub(crate) use habit::{Habit, Join, is_upright_first, join_by_style, legs_round};
pub(crate) use joint::into_the_joint;
pub(crate) use on_outline::Outlines;
pub(crate) use page_lengths::PageLengths;
pub(crate) use share::{Whole, share_place, slant_place};
pub(crate) use side_points::{offers_a_point, one_on_each_side, side_at};

use self::side_by_side::SideBySide;
use crate::draw::route::{Dir, P};

/// Lengths closer than this are equal, as in `glue.rs`.
const NEAR: f64 = 1.0e-9;

/// A gap this near the one it is compared with is on it: a pin and a width read from cells do not subtract to it exactly.
const GAP_TOLERANCE: f64 = 1.0e-6;

/// Two middles this near each other line up, and a middle this near a side of the other box is on it: a millionth of a drawing unit, for a pin and a width read from cells do not
/// add up to a side exactly.
const LINED_UP: f64 = 1.0e-6;

/// The line between the two sides an end is on each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Joint {
    /// One straight leg through the middle of the shared stretch.
    Stretch,
    /// One straight leg between the middles of the two sides, which line up.
    InLine,
    /// One bend between the middles of the two sides.
    Bend,
    /// Three legs between the middles of the two sides: where the middle one stands is the table's of `route/turn.rs`.
    Z,
    /// One leg between the middles of the two sides, on a slant.
    Slant,
    /// Five legs between the middles of the two sides, which face each other along the flow of a style, the middle leg between two boxes beside each other across it (`connectors/five_legs.rs`).
    FiveLegs,
    /// Three legs round the two boxes, out of the one and into the other by the same side (`connectors/one_side.rs`).
    Round,
}

/// The side of its box each end of a connector is on, told by the way out of it, and the line between the two ([`Habit::join`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sides {
    pub(crate) begin: Dir,
    pub(crate) end: Dir,
    pub(crate) joint: Joint,
}

/// A box on the page: its lower left and its upper right corner.
pub(crate) type Box2 = (P, P);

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

/// The sides that a right-angle connector glued to the whole of boxes `a` (its begin) and `b` (its end) is on, when the boxes are apart on both axes, or apart on one and
/// touching on the other (see the module's words), one bend between them; `None` when they share a stretch of either axis or touch on both, or a number is not one. `page` has the
/// lengths of the page.
pub(crate) fn slant_sides(a: Box2, b: Box2, page: &PageLengths) -> Option<Sides> {
    let ((alo, ahi), (blo, bhi)) = (a, b);
    let (across, up) = (gap((alo.0, ahi.0), (blo.0, bhi.0)), gap((alo.1, ahi.1), (blo.1, bhi.1)));
    // Boxes that share a stretch of an axis, or touch at a corner, and numbers that are not ones: not this rule's.
    if ![alo, ahi, blo, bhi].iter().all(|p| p.0.is_finite() && p.1.is_finite()) || !(across >= -NEAR && up >= -NEAR) || (across <= NEAR && up <= NEAR)
    {
        return None;
    }
    // The boxes apart or touching on each axis, and each with an area, make no middle level with the other.
    let level_way = if blo.0 + bhi.0 > alo.0 + ahi.0 { Dir::Right } else { Dir::Left };
    let upright_way = if blo.1 + bhi.1 > alo.1 + ahi.1 { Dir::Up } else { Dir::Down };
    let (begin, end) = if page.is_across_first(a, b) { (level_way, upright_way.opposite()) } else { (upright_way, level_way.opposite()) };
    Some(Sides { begin, end, joint: Joint::Bend })
}

/// The shorter one of the width and the height of a box.
fn shorter_side((lo, hi): Box2) -> f64 {
    (hi.0 - lo.0).min(hi.1 - lo.1)
}

/// The two sides that face each other of boxes `a` (its begin) and `b` (its end) of a right-angle connector, and the line between them, when the boxes share a stretch of one
/// axis and are apart on the other. `points` says of each whether its shape has a connection point: two shapes with none are joined by one straight leg through the shared stretch, and else the
/// line joins the middles of the sides, straight where they line up and by a Z where they do not. `None` for other boxes, and for numbers that are not ones.
///
/// Where the line turns once in place of this, [`SideBySide`] has the sides.
pub(crate) fn share_sides(a: Box2, b: Box2, points: [bool; 2]) -> Option<Sides> {
    let beside = SideBySide::of(a, b)?;
    let joint = match points {
        [false, false] => Joint::Stretch,
        _ if beside.is_in_line() => Joint::InLine,
        _ => Joint::Z,
    };
    Some(Sides { begin: beside.toward, end: beside.toward.opposite(), joint })
}

/// The sides of the two ways to join boxes `a` and `b` with one bend where they stand side by side ([`SideBySide::bends`]). `None` for other boxes.
pub(crate) fn bends_between(a: Box2, b: Box2, page: &PageLengths) -> Option<[Sides; 2]> {
    SideBySide::on_page(a, b, page).map(|beside| beside.bends(page))
}

/// Whether boxes `a` and `b` share a stretch of one axis and are apart on the other, or touch there and are joined by a line that goes round them.
pub(crate) fn are_side_by_side(a: Box2, b: Box2, page: &PageLengths) -> bool {
    SideBySide::on_page(a, b, page).is_some()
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

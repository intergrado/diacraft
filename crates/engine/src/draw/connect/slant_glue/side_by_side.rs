//! Two boxes that share a stretch of one axis and are apart or touch on the other: the sides that face each other, the two ways to join them with one bend, and how long a stretch keeps a line between them
//! from turning (`docs/commands/connectors.md`, "On a slant or side by side").

use super::{Box2, GAP_TOLERANCE, Joint, LINED_UP, NEAR, P, PageLengths, Sides, apart, gap, shared, shorter_side, side_middle};
use crate::draw::route::{Axis, Dir};

/// The least stretch that two boxes share for a line between them that does not turn, as a share of their two shorter sides added together (read on fourteen pairs of sizes, each to 0.005 in).
pub(super) const LEAST_STRETCH: f64 = 0.1;

/// Two boxes side by side or one over the other, the first of them the begin's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SideBySide {
    a: Box2,
    b: Box2,
    /// The stretches of the two on the axis they share.
    of_a: (f64, f64),
    of_b: (f64, f64),
    /// The way from the first to the second on the axis they are apart on.
    pub(super) toward: Dir,
    /// The way along the shared axis from the middle of the first to the middle of the second, up or to the right where they line up.
    pub(super) aslant: Dir,
}

impl SideBySide {
    /// Two boxes that are apart, or that touch where `page` has the lengths of a line that is routed: only such a line goes round the two. `None` for boxes that share no stretch or overlap.
    pub(super) fn on_page(a: Box2, b: Box2, page: &PageLengths) -> Option<SideBySide> {
        SideBySide::of(a, b).or_else(|| page.spacing.and_then(|_| SideBySide::touching(a, b)))
    }

    /// Two boxes that touch along a stretch of a side. `None` for any others.
    fn touching(a: Box2, b: Box2) -> Option<SideBySide> {
        let along = |axis: Axis| {
            let of = |(lo, hi): Box2| if axis == Axis::X { (lo.0, hi.0) } else { (lo.1, hi.1) };
            (of(a), of(b))
        };
        let is_after = |(of_a, of_b): ((f64, f64), (f64, f64))| of_b.0 + of_b.1 >= of_a.0 + of_a.1;
        let is_touch = |(of_a, of_b): ((f64, f64), (f64, f64))| gap(of_a, of_b).abs() <= GAP_TOLERANCE;
        let is_shared = |(of_a, of_b): ((f64, f64), (f64, f64))| gap(of_a, of_b) < -GAP_TOLERANCE;
        let (level, tall) = (along(Axis::X), along(Axis::Y));
        let ((of_a, of_b), toward, aslant) = if is_touch(tall) && is_shared(level) {
            (level, if is_after(tall) { Dir::Up } else { Dir::Down }, if is_after(level) { Dir::Right } else { Dir::Left })
        } else if is_touch(level) && is_shared(tall) {
            (tall, if is_after(level) { Dir::Right } else { Dir::Left }, if is_after(tall) { Dir::Up } else { Dir::Down })
        } else {
            return None;
        };
        Some(SideBySide { a, b, of_a, of_b, toward, aslant })
    }

    /// The room between the two boxes: nothing where they touch.
    pub(super) fn gap(&self) -> f64 {
        let along = |(lo, hi): Box2| if self.toward.horizontal() { (lo.0, hi.0) } else { (lo.1, hi.1) };
        gap(along(self.a), along(self.b))
    }

    /// Two boxes that are apart. `None` for boxes that share no stretch, touch or overlap, and for numbers that are not ones.
    pub(super) fn of(a: Box2, b: Box2) -> Option<SideBySide> {
        let ((alo, ahi), (blo, bhi)) = (a, b);
        if ![alo, ahi, blo, bhi].iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
            return None;
        }
        let (level, tall) = (((alo.0, ahi.0), (blo.0, bhi.0)), ((alo.1, ahi.1), (blo.1, bhi.1)));
        let ((of_a, of_b), toward, ways) = match (shared(level.0, level.1), shared(tall.0, tall.1)) {
            (Some(_), None) if apart(tall.0, tall.1) => (level, if blo.1 > ahi.1 { Dir::Up } else { Dir::Down }, (Dir::Right, Dir::Left)),
            (None, Some(_)) if apart(level.0, level.1) => (tall, if blo.0 > ahi.0 { Dir::Right } else { Dir::Left }, (Dir::Up, Dir::Down)),
            _ => return None,
        };
        let middle = |of: (f64, f64)| (of.0 + of.1) / 2.0;
        let aslant = if middle(of_b) >= middle(of_a) { ways.0 } else { ways.1 };
        Some(SideBySide { a, b, of_a, of_b, toward, aslant })
    }

    /// Whether the two middles line up on the shared axis.
    pub(super) fn is_in_line(&self) -> bool {
        ((self.of_a.0 + self.of_a.1) / 2.0 - (self.of_b.0 + self.of_b.1) / 2.0).abs() <= LINED_UP
    }

    /// Whether the boxes share so little that the line between them turns. A box that stands whole beside the other shares all it has, however small it is.
    pub(super) fn shares_too_little(&self) -> bool {
        self.is_short() && !self.is_whole()
    }

    /// Whether the stretch that the boxes share is less than a tenth of their two shorter sides together.
    fn is_short(&self) -> bool {
        let stretch = self.of_a.1.min(self.of_b.1) - self.of_a.0.max(self.of_b.0);
        stretch < LEAST_STRETCH * (shorter_side(self.a) + shorter_side(self.b)) - LINED_UP
    }

    /// Whether one of the two stands whole within the stretch of the other.
    pub(super) fn is_whole(&self) -> bool {
        let within = |one: (f64, f64), other: (f64, f64)| one.0 >= other.0 - NEAR && one.1 <= other.1 + NEAR;
        within(self.of_a, self.of_b) || within(self.of_b, self.of_a)
    }

    /// The two ways to join the boxes with one bend: out of the side that faces the second box, into the side of that one which faces back along the shared axis; and out of the side toward the
    /// second box along the shared axis, into the side of that one which faces the first. The one to take where both will do comes first. `page` has the lengths of the page.
    pub(super) fn bends(&self, page: &PageLengths) -> [Sides; 2] {
        let one = Sides { begin: self.toward, end: self.aslant.opposite(), joint: Joint::Bend };
        let other = Sides { begin: self.aslant, end: self.toward.opposite(), joint: Joint::Bend };
        if one.begin.horizontal() == self.goes_across_first(page) { [one, other] } else { [other, one] }
    }

    /// Whether the bend goes across the page first, out of the left or the right side of the first box. Between boxes that share a long enough stretch it does, but to a box that lies to the left
    /// and above. Between others the page says ([`PageLengths::is_across_first`]).
    fn goes_across_first(&self, page: &PageLengths) -> bool {
        let ways = [self.toward, self.aslant];
        if self.shares_too_little() { page.is_across_first(self.a, self.b) } else { !(ways.contains(&Dir::Left) && ways.contains(&Dir::Up)) }
    }

    /// The middles of the two `sides`.
    pub(super) fn middles(&self, sides: Sides) -> (P, P) {
        (side_middle(self.a, sides.begin), side_middle(self.b, sides.end))
    }

    /// How far a line from `begin` to `end` goes along the shared axis toward the second box, less than nothing where it comes back.
    pub(super) fn along(&self, (begin, end): (P, P)) -> f64 {
        match self.aslant {
            Dir::Right => end.0 - begin.0,
            Dir::Left => begin.0 - end.0,
            Dir::Up => end.1 - begin.1,
            Dir::Down => begin.1 - end.1,
        }
    }

    /// The middle of the part that the second box does not cover of the side of the first box which faces it. `None` where one of the two lies whole within the stretch of the other.
    pub(super) fn uncovered(&self) -> Option<P> {
        let free = if self.of_b.0 > self.of_a.0 + NEAR && self.of_b.1 > self.of_a.1 + NEAR {
            (self.of_a.0, self.of_b.0)
        } else if self.of_b.0 < self.of_a.0 - NEAR && self.of_b.1 < self.of_a.1 - NEAR {
            (self.of_b.1, self.of_a.1)
        } else {
            return None;
        };
        let (side, across) = (side_middle(self.a, self.toward), (free.0 + free.1) / 2.0);
        Some(if self.toward.horizontal() { (side.0, across) } else { (across, side.1) })
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/side_by_side/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/connect/slant_glue/side_by_side/kani_proofs.rs"]
mod kani_proofs;

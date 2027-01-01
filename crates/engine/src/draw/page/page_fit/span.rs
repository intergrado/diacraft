//! The box round what stands on a page, as Auto Size measures it: in drawing units, level and upright, or nothing.

use crate::draw::route::P;

use super::EDGE;

/// The lowest and the highest corner of a box, or nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::draw) struct Span(Option<(P, P)>);

impl Span {
    /// The box round `points`; nothing for none, and for points of which one is no number.
    pub(super) fn round(points: &[P]) -> Span {
        if points.iter().any(|(x, y)| !(x.is_finite() && y.is_finite())) {
            return Span::default();
        }
        points.iter().fold(Span::default(), |span, point| span.joined(Span(Some((*point, *point)))))
    }

    /// The box round this one and `other`.
    pub(super) fn joined(self, other: Span) -> Span {
        Span(match (self.0, other.0) {
            (Some((a, b)), Some((c, d))) => Some(((a.0.min(c.0), a.1.min(c.1)), (b.0.max(d.0), b.1.max(d.1)))),
            (one, None) | (None, one) => one,
        })
    }

    /// This box, carried by `by`.
    pub(super) fn carried(self, (dx, dy): P) -> Span {
        Span(self.0.map(|(low, high)| ((low.0 + dx, low.1 + dy), (high.0 + dx, high.1 + dy))))
    }

    /// The part of this box that is on a page of the size `size`: nothing for a box that is off it, or only touches its edge from outside.
    pub(super) fn on_page(self, size: P) -> Span {
        Span(self.0.and_then(|(low, high)| {
            let (across, up) = (part(low.0, high.0, size.0)?, part(low.1, high.1, size.1)?);
            Some(((across.0, up.0), (across.1, up.1)))
        }))
    }

    /// Whether all of this box is on a page of the size `size`, as nothing is.
    pub(super) fn is_within(self, size: P) -> bool {
        self.0.is_none_or(|(low, high)| low.0 >= -EDGE && low.1 >= -EDGE && high.0 <= size.0 + EDGE && high.1 <= size.1 + EDGE)
    }

    /// Whether the two boxes are one, to the rounding of an edge.
    pub(super) fn is_near(self, other: Span) -> bool {
        let near = |a: P, b: P| (a.0 - b.0).abs() <= EDGE && (a.1 - b.1).abs() <= EDGE;
        match (self.0, other.0) {
            (Some((a, b)), Some((c, d))) => near(a, c) && near(b, d),
            (one, two) => one.is_none() && two.is_none(),
        }
    }

    /// How far the box reaches across, from its low end to its high end; `None` for nothing.
    pub(super) fn across(self) -> Option<P> {
        self.0.map(|(low, high)| (low.0, high.0))
    }

    /// How far the box reaches up, from its low end to its high end; `None` for nothing.
    pub(super) fn up(self) -> Option<P> {
        self.0.map(|(low, high)| (low.1, high.1))
    }
}

/// The part from `low` to `high` that is between 0 and `length`. A box of no thickness that lies along the edge is on the page; one that reaches the edge from outside is not.
fn part(low: f64, high: f64, length: f64) -> Option<P> {
    let off = if high - low <= EDGE { high < -EDGE || low > length + EDGE } else { high <= EDGE || low >= length - EDGE };
    (!off).then(|| (low.max(0.0).min(length), high.max(0.0).min(length)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/page_fit/span/tests.rs"]
mod tests;

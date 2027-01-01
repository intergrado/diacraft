//! What the members of a group take up, in the frame their cells are in (the group's own).

use diacraft_doc::Shape;

use crate::read::Affine;
use crate::write::elements::groups::{Box4, extent};
use crate::write::elements::own;

/// What the members of a group take up, in the frame their cells are in (the group's own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Span {
    /// No member yet.
    Empty,
    /// The smallest upright box that holds every member.
    Box(Box4),
    /// A member whose frame is not numbers.
    Unreadable,
}

impl Span {
    /// What `shape`, which holds no shapes, takes up in its parent's frame. A group with nothing in it takes up nothing: no element says where it is.
    pub(crate) fn of_leaf(shape: &Shape) -> Span {
        if own::is_empty_group(shape) { Span::Empty } else { extent(shape).map_or(Span::Unreadable, Span::Box) }
    }

    /// The span of both.
    pub(crate) fn join(self, other: Span) -> Span {
        match (self, other) {
            (Span::Unreadable, _) | (_, Span::Unreadable) => Span::Unreadable,
            (Span::Empty, s) | (s, Span::Empty) => s,
            (Span::Box((a, b, c, d)), Span::Box((e, f, g, h))) => Span::Box((a.min(e), b.min(f), c.max(g), d.max(h))),
        }
    }

    /// The span in the parent's frame, by the map `map` of the group's own frame to it: the box of the corners of the box carried over (a group's place in the group round
    /// it is those four points). `Unreadable` when the map is not numbers.
    pub(crate) fn carried(self, map: Option<Affine>) -> Span {
        match (self, map) {
            (Span::Empty, _) => Span::Empty,
            (Span::Unreadable, _) | (Span::Box(_), None) => Span::Unreadable,
            (Span::Box((x0, y0, x1, y1)), Some(m)) => [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                .iter()
                .map(|&(x, y)| {
                    let p = m.apply(x, y);
                    Span::Box((p.0, p.1, p.0, p.1))
                })
                .fold(Span::Empty, Span::join),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/groups/span/tests.rs"]
mod tests;

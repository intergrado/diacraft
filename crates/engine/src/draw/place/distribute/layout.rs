//! Where a distribution puts the shapes: in order along the axis, with the line of each (see [`Span::key`]).

use super::{Span, Way};
use crate::draw::arrange::SAME_PLACE;

/// Where a distribution puts the shapes: in order along the axis, with the line of each (see [`Span::key`]).
#[derive(Clone, Debug, PartialEq)]
pub(in crate::draw) struct Layout {
    pub(in crate::draw) order: Vec<Span>,
    /// The line of each shape of `order` once placed, in drawing units.
    pub(in crate::draw) keys: Vec<f64>,
}

impl Layout {
    /// The distance each shape that is not in place moves, along the axis, in the order of the shapes: the first and the last never do.
    pub(super) fn shifts(&self, way: Way) -> Vec<(u32, f64)> {
        self.order
            .iter()
            .zip(&self.keys)
            .filter_map(|(s, key)| {
                let by = key - s.key(way);
                (by.abs() > SAME_PLACE).then_some((s.id, by))
            })
            .collect()
    }
}

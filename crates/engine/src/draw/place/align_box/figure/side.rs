//! The side of the box that a cell of a shape is told along.

use crate::draw::shapeops::Frame;

/// The side of the box that a cell is told along.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Width,
    Height,
}

impl Side {
    pub(super) fn cell(self) -> &'static str {
        match self {
            Side::Width => "Width",
            Side::Height => "Height",
        }
    }

    pub(super) fn of(self, frame: &Frame) -> f64 {
        match self {
            Side::Width => frame.width,
            Side::Height => frame.height,
        }
    }
}

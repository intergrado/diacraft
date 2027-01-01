//! The axis of the page that a dimension measures along.

/// The axis of the page that a dimension measures along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil::families::tables::family_drawing_aids) enum Axis {
    /// Its end passes the begin to the left, and its lines stand above.
    X,
    /// Its end passes the begin downward, and its lines stand on the left.
    Y,
}

impl Axis {
    /// The letter of the axis, and that of the one across it.
    pub(super) fn letters(self) -> [&'static str; 2] {
        if self == Axis::X { ["X", "Y"] } else { ["Y", "X"] }
    }

    /// How far the end is from the begin across the axis, more than 0 on the side of the lines: above, or on the left, where X is less.
    pub(super) fn across_from_the_begin(self) -> &'static str {
        if self == Axis::X { "EndY-BeginY" } else { "BeginX-EndX" }
    }
}

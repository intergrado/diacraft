//! The two axes a cell of a member follows its group along.

/// Which cell of the group a tied cell follows: `Width` for the cells along x, `Height` for those along y.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Axis {
    X,
    Y,
}

impl Axis {
    /// The group's cell a cell along this axis is tied to.
    pub(super) fn cell(self) -> &'static str {
        match self {
            Axis::X => "Width",
            Axis::Y => "Height",
        }
    }
}

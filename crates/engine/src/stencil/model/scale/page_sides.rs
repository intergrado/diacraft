//! Which sides of a master are lengths on paper.

/// Which of a master's `Width` and `Height` are lengths on paper, held as a formula over the page's scale so that the shape is as large on paper on every page. A side that is none
/// is a size in drawing units, as for every master.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PageSides {
    Neither,
    Both,
    /// The height alone: the width stays in the drawing.
    Height,
}

impl PageSides {
    /// Whether the cell `name` (`Width` or `Height`) is a length on paper.
    pub(crate) fn holds(self, name: &str) -> bool {
        match self {
            PageSides::Neither => false,
            PageSides::Both => true,
            PageSides::Height => name == "Height",
        }
    }
}

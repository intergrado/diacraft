//! The edge of a list that a scroll strip is at.

/// Which edge of a list a strip is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge {
    Top,
    Bottom,
}

impl Edge {
    /// The name the window records a strip of this edge under.
    pub(crate) fn element(self) -> &'static str {
        match self {
            Edge::Top => "menuStrip.up",
            Edge::Bottom => "menuStrip.down",
        }
    }
}

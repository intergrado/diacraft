//! A space of a dock: one pane, or several that share it with tabs along the bottom.

use super::Side;
use crate::panes::Pane;

/// A space of a dock: one pane, or several that share it with tabs along the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Space {
    pub panes: Vec<Pane>,
    /// The tab on top.
    pub active: usize,
    /// Its share of the dock's length, an ordinary space's being 1.0 (`dock.rs`).
    pub share: f32,
    /// The side of the drawing its dock stands at.
    pub side: Side,
    /// Whether it hides by itself: folded to its title until the pointer rests there.
    pub hides: bool,
}

impl Space {
    /// A space of its own at `side` for `pane`, with an ordinary share of the dock.
    pub(in crate::panes) fn of(pane: Pane, side: Side) -> Space {
        Space { panes: vec![pane], active: 0, share: 1.0, side, hides: false }
    }

    pub(in crate::panes) fn on_top(&self) -> Option<Pane> {
        self.panes.get(self.active).copied()
    }
}

//! The boxes of a cell: where its children are measured from, and the other box of a folded container.

use super::{Cell, Role};
use crate::read::geom::{Pt, Rect};

impl Cell {
    /// Where the origin of this cell's children lies on the page: its own top-left corner when it has a box, else the origin its own geometry is measured from.
    pub fn origin(&self) -> Pt {
        self.rect.map_or(self.frame, |r| r.origin())
    }

    /// The box in its other state of a folded container that opens unfolded: `alternateBounds` of a shape with `collapsed="1"`. Its size is the one the
    /// container has unfolded; its corner is not where the container is.
    pub(crate) fn unfolded(&self) -> Option<Rect> {
        self.geometry.as_deref().and_then(|g| g.alternate_bounds).filter(|_| self.collapsed && self.role == Role::Shape)
    }
}

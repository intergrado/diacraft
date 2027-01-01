//! The connector whose ends are placed.

use super::Which;
use crate::model::connectors::route::ends_in_line;
use crate::read::cells::{Cell, Link};
use crate::read::geom::{Pt, clamp_px};
use crate::style::{Key, Style};

/// The connector whose ends are placed.
pub(in crate::model) struct Conn<'a> {
    pub(in crate::model) cell: &'a Cell,
    /// Its style, resolved as a connector's.
    pub(in crate::model) style: &'a Style,
    /// Where the origin of its geometry is on the page.
    pub(in crate::model) frame: Pt,
    /// Its waypoints, on the page.
    pub(in crate::model) mids: &'a [Pt],
    /// Its route is a loop.
    pub(in crate::model) looped: bool,
    /// The page's `gridSize`, in px, which a loop is measured by.
    pub(in crate::model) grid: f64,
}

impl Conn<'_> {
    /// Both its ends name one cell.
    pub(super) fn same_shape(&self) -> bool {
        matches!((self.cell.source, self.cell.target), (Link::Cell(a), Link::Cell(b)) if a == b)
    }

    /// What the connector's own spacings add to the box at the end `w` (S-R63 point 4), in px: each within the bounds of the pixels.
    pub(super) fn spacing(&self, w: Which) -> f64 {
        let own = match w {
            Which::Source => Key::SourcePerimeterSpacing,
            Which::Target => Key::TargetPerimeterSpacing,
        };
        clamp_px(self.style.num(Key::PerimeterSpacing).unwrap_or(0.0)) + clamp_px(self.style.num(own).unwrap_or(0.0))
    }

    /// Whether its floating ends lie on the level or upright line from the bend next to them.
    pub(super) fn in_line(&self) -> bool {
        ends_in_line(self.style)
    }

    /// The next point of the route for the end `w`: the first waypoint for the source and the last for the target.
    pub(super) fn way_ref(&self, w: Which) -> Option<Pt> {
        match w {
            Which::Source => self.mids.first().copied(),
            Which::Target => self.mids.last().copied(),
        }
    }
}

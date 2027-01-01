//! The frame a connector's cells are measured in: its group's, or the page's.

use crate::model::drawing::groups::{self, Frame};
use crate::model::drawing::pages::Layout;
use crate::model::passes::walk::{Place, Walk};
use crate::read::geom::Pt;

/// The frame a connector's cells are measured in: its group's, or the page's.
#[derive(Clone, Copy)]
pub(in crate::model) struct Space {
    pub(super) group: Option<Frame>,
    origin: Pt,
    height: f64,
}

impl Space {
    /// The frame of a connector that is at `place`, on a page laid out as `layout`.
    pub(in crate::model) fn of(walk: &Walk, place: &Place, layout: &Layout) -> Space {
        let group = place.group.checked_sub(1).and_then(|g| walk.places.get(g as usize)).map(|g| Frame { rect: g.rect, rotation: g.rotation });
        Space { group, origin: layout.origin, height: layout.height }
    }

    /// A place of the page (px) in the frame, in inches.
    pub(in crate::model) fn map(&self, p: Pt) -> (f64, f64) {
        match &self.group {
            Some(g) => groups::frame_point(g, p),
            None => groups::page_point(self.origin, self.height, p),
        }
    }
}

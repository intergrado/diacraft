//! The ends as they are placed, one step at a time: the end itself, and the place the other end aims at (a floating end's is its shape's centre until it has been placed).

use super::{Conn, End, Given, Tgt, Which};
use crate::read::geom::Pt;

/// The ends as they are placed, one step at a time: the end itself, and the place the other end aims at (a floating end's is its shape's centre until it has been placed).
#[derive(Default)]
pub(super) struct Placing {
    pub(super) ends: [Option<End>; 2],
    anchors: [Option<Pt>; 2],
    given: [Option<Given>; 2],
    /// The place of each fixed end itself, which the row it is glued to can stand a little off; a route is worked out from it.
    aims: [Option<Pt>; 2],
}

impl Placing {
    pub(super) fn set(&mut self, w: Which, end: Option<End>, anchor: Option<Pt>) {
        if let Some(slot) = self.ends.get_mut(w.index()) {
            *slot = end;
        }
        if let Some(slot) = self.anchors.get_mut(w.index()) {
            *slot = anchor;
        }
    }

    pub(super) fn set_aim(&mut self, w: Which, at: Pt) {
        if let Some(slot) = self.aims.get_mut(w.index()) {
            *slot = Some(at);
        }
    }

    /// The place of the fixed end `w` itself.
    pub(super) fn aim(&self, w: Which) -> Option<Pt> {
        self.aims.get(w.index()).copied().flatten()
    }

    /// The end `w`, placed on another connector: the other end aims at the middle of that connector's box.
    pub(super) fn set_given(&mut self, w: Which, given: Given) {
        if let Some(slot) = self.given.get_mut(w.index()) {
            *slot = Some(given);
        }
        self.set(w, Some(given.end), Some(given.around.centre()));
    }

    /// What the end `w` was placed against, when that is another connector.
    pub(super) fn given(&self, w: Which) -> Option<Given> {
        self.given.get(w.index()).copied().flatten()
    }

    pub(super) fn end(&self, w: Which) -> Option<End> {
        self.ends.get(w.index()).copied().flatten()
    }

    pub(super) fn anchor(&self, w: Which) -> Option<Pt> {
        self.anchors.get(w.index()).copied().flatten()
    }

    /// Where the end `w` aims: the next point of the route, else where the other end is (or its shape's centre), else a point to the east of its own shape.
    pub(super) fn toward(&self, conn: &Conn<'_>, w: Which, tgt: &Tgt<'_>) -> Pt {
        conn.way_ref(w).or(self.anchor(w.other())).unwrap_or(Pt { x: tgt.xf.centre.x + 1.0, y: tgt.xf.centre.y })
    }
}

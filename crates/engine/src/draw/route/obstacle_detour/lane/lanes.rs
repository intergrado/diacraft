//! The lanes of a layout, by the `ID` of the connector.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_layout::Lane;

/// The lanes of a layout, by the `ID` of the connector.
#[derive(Clone, Debug, Default)]
pub(in crate::draw) struct Lanes {
    /// The lane of each connector, on the page.
    pub(in crate::draw) lanes: HashMap<u32, Lane>,
    /// Whether a straight connector bends at its lane where one straight line would meet a shape: beside the shape on each side, and straight between. It is then set to reroute as
    /// needed, so that it keeps the bends when a shape moves (`relayout::Request::straight_bends`).
    pub(in crate::draw) bend_straight: bool,
    /// The connectors that join two shapes which another connector joins too: each takes its lane even where its own path is clear, since the paths of
    /// them all are the same.
    pub(in crate::draw) shared: HashSet<u32>,
    /// Those of them whose routes went along their lanes: whoever set the lanes up reads it once the routes are made.
    pub(in crate::draw) taken: Rc<RefCell<HashSet<u32>>>,
}

impl Lanes {
    /// The lane of connector `id`.
    pub(in crate::draw::route::obstacle_detour) fn of(&self, id: u32) -> Option<&Lane> {
        self.lanes.get(&id).filter(|lane| lane.corners.len() >= 2)
    }

    /// Whether connector `id` may bend though it is straight.
    pub(in crate::draw::route::obstacle_detour) fn bends(&self, id: u32) -> bool {
        self.bend_straight && self.of(id).is_some()
    }

    /// The lane of connector `id`, and whether it takes it even where its own path is clear.
    pub(in crate::draw::route::obstacle_detour) fn kept_for(&self, id: u32) -> Option<(&Lane, bool)> {
        self.of(id).map(|lane| (lane, self.shared.contains(&id)))
    }

    /// Notes that the route of connector `id` went along its lane.
    pub(in crate::draw::route::obstacle_detour) fn took(&self, id: u32) {
        if self.shared.contains(&id) {
            self.taken.borrow_mut().insert(id);
        }
    }
}

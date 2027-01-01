//! The container a shape being placed would join, and the room whose lines the dynamic grid draws inside it.
//!
//! A page's containers are read once for a page read ([`PageRooms`], kept on the [`super::SnapPage`]) and asked for each move: the innermost container whose box holds the middle of what
//! is placed, never one that is itself moving or that a moving container holds. A container that is moving joins another only when its whole box is inside (as a drop or a move
//! decides membership, `draw::container`). The work of a question is bounded by [`crate::draw::container::MAX_ROOMS`] boxes and by [`MAX_UP`] steps up the containers of a moving container.

use std::collections::{HashMap, HashSet};

use super::{P, Rect, Subject};
use crate::draw::container::{Rooms, read_rooms};

/// How far up the containers of a container a question looks to find that a moving container holds one.
const MAX_UP: usize = 64;

/// How near, in paper inches, a box must come to being inside another to be held by it: the arithmetic of a recalculation.
const WITHIN: f64 = 1.0e-6;

/// The container a placed shape would join, and the room it leaves for members.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Chosen {
    pub id: u32,
    pub inner: Rect,
}

/// What a question found: the container, if any gives lines, and how many container boxes it looked at.
pub(super) struct Choice {
    pub room: Option<Chosen>,
    pub looked: usize,
}

/// The containers of one page, as a snap reads them.
#[derive(Debug)]
pub(crate) struct PageRooms {
    rooms: Rooms,
    at: HashMap<u32, usize>,
    /// Whether the read gave up (the container budget was spent): the page's containers are not all known.
    pub(super) failed: bool,
}

impl PageRooms {
    /// No container: what a snap inside a group reads, where no container of the page holds what is placed.
    pub(super) fn none() -> PageRooms {
        PageRooms { rooms: Rooms::default(), at: HashMap::new(), failed: false }
    }

    pub(super) fn read(doc: &diacraft_doc::Document, page: u32) -> PageRooms {
        match read_rooms(doc, page) {
            Ok(rooms) => {
                let at = rooms.list.iter().enumerate().map(|(i, r)| (r.id, i)).collect();
                PageRooms { rooms, at, failed: false }
            }
            Err(_) => PageRooms { rooms: Rooms::default(), at: HashMap::new(), failed: true },
        }
    }

    /// Whether the read left out containers: past [`crate::draw::container::MAX_ROOMS`], or a budget that was spent.
    pub(super) fn left_out(&self) -> bool {
        self.failed || self.rooms.left_out > 0
    }

    /// What the read holds in memory, in bytes, estimated: each container's boxes and ties, and the index of their `ID`s.
    pub(super) fn held_bytes(&self) -> usize {
        let per = std::mem::size_of::<crate::draw::container::Room>() + 4 * std::mem::size_of::<u32>() + 48;
        self.rooms.list.len().saturating_mul(per)
    }

    /// Whether a container of the page is one of `ids`.
    fn any_container(&self, ids: &HashSet<u32>) -> bool {
        ids.iter().any(|id| self.at.contains_key(id))
    }

    /// Whether the container at `from` is held, through the containers it is in, by one of `moving`: a walk up its ties of at most [`MAX_UP`] steps. A walk that meets
    /// the limit says yes, which leaves the container out: a chain that long is no layout.
    fn held_by(&self, from: usize, moving: &HashSet<u32>) -> bool {
        let mut stack: Vec<u32> = self.rooms.list.get(from).map(|r| r.parents.clone()).unwrap_or_default();
        let mut seen: HashSet<u32> = HashSet::new();
        let mut steps = 0usize;
        while let Some(id) = stack.pop() {
            if moving.contains(&id) {
                return true;
            }
            steps += 1;
            if steps > MAX_UP {
                return true;
            }
            if !seen.insert(id) {
                continue;
            }
            if let Some(room) = self.at.get(&id).and_then(|i| self.rooms.list.get(*i)) {
                stack.extend(room.parents.iter().copied());
            }
        }
        false
    }

    /// The innermost container `subject` would join, or is in, at that place: the smallest box among those that hold its middle, the one drawn later at
    /// a tie. `moving` are the shapes that move with it. The room is `None` for a container that leaves none.
    pub(super) fn choose(&self, subject: &Subject, moving: &[u32]) -> Choice {
        let (middle, whole) = match *subject {
            Subject::Point(p) => (p, None),
            Subject::Box(r) | Subject::Edges(r, _) => ((r.x0.midpoint(r.x1), r.y0.midpoint(r.y1)), Some(r)),
        };
        let moving: HashSet<u32> = moving.iter().copied().collect();
        // A container that moves joins another only when its whole box is inside; nothing else that moves can hold a container.
        let carries = self.any_container(&moving);
        let strict = carries.then_some(whole).flatten();
        let mut best: Option<(f64, usize)> = None;
        let mut looked = 0usize;
        for (i, room) in self.rooms.list.iter().enumerate() {
            looked += 1;
            if moving.contains(&room.id) || !holds(&room.outer, middle, strict) || (carries && self.held_by(i, &moving)) {
                continue;
            }
            let area = (room.outer.x1 - room.outer.x0) * (room.outer.y1 - room.outer.y0);
            if best.is_none_or(|(a, _)| area <= a) {
                best = Some((area, i));
            }
        }
        let room = best.and_then(|(_, i)| self.rooms.list.get(i)).and_then(|r| r.inner.map(|inner| Chosen { id: r.id, inner }));
        Choice { room, looked }
    }
}

/// Whether `outer` has `middle` in it, edges included; with `whole` also every side of that box (a tolerance of a millionth).
fn holds(outer: &Rect, middle: P, whole: Option<Rect>) -> bool {
    let inside = middle.0 >= outer.x0 && middle.0 <= outer.x1 && middle.1 >= outer.y0 && middle.1 <= outer.y1;
    inside && whole.is_none_or(|w| w.x0 >= outer.x0 - WITHIN && w.y0 >= outer.y0 - WITHIN && w.x1 <= outer.x1 + WITHIN && w.y1 <= outer.y1 + WITHIN)
}

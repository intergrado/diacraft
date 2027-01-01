//! Where a drag puts each shape it moves: the rule of [`hold_named`](crate::draw::protect::move_lock::hold_named), read once for a drag and then asked at each distance of the pointer, so that the window's ghost is where the release puts the shape.

use crate::draw::route::P;
use crate::snap::Axis;
use crate::snap::SnapMark;
use diacraft_sort::SharedSort as _;
use std::collections::HashMap;

/// The most shapes [`DragHolds::locked`] lists.
pub const MAX_LISTED: usize = 512;

/// Where a drag puts each shape it moves: the rule of `hold_named`, read once for a drag and then asked at each distance of the pointer, so
/// that the window's ghost is where the release puts the shape. A shape with no lock goes where the pointer does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragHolds {
    /// For each shape a lock holds: where a distance of one along x, and of one along y, on the page takes it (the rule is linear).
    pub(super) held: HashMap<u32, [P; 2]>,
    /// For each shape a `GUARD` keeps a part of the move of: the same, the locks' hold with the guards'. No lock is told for it.
    pub(super) kept: HashMap<u32, [P; 2]>,
    /// The lines named whose ends a guard lets go different ways: the same for each end.
    pub(super) ends: HashMap<u32, [[P; 2]; 2]>,
    /// Whether every shape the drag moves is held all along x (and y): no ghost moves on that axis.
    pub(super) all: (bool, bool),
    /// The shapes that go along with the ones the drag moves and are not among them ([`DragHolds::along`]).
    pub(super) along: Vec<u32>,
}

impl DragHolds {
    /// How far the shape `id` goes when the pointer has gone `delta` (on the page).
    pub fn gone(&self, id: u32, delta: P) -> P {
        self.kept.get(&id).or_else(|| self.held.get(&id)).map_or(delta, |way| went(*way, delta))
    }

    /// Where a unit along x and one along y take each end of the line `id` (begin, end), when a guard lets them go different ways; `None` for a shape that goes as one.
    pub fn line_ends(&self, id: u32) -> Option<[[P; 2]; 2]> {
        self.ends.get(&id).copied()
    }

    /// The shapes that go along with those the drag moves and that it does not name: all that the release moves besides them, or copies, such as the members of a container, the items of a list, a
    /// callout and what stands on a timeline. A connector with both ends glued is not among them.
    /// Each goes where [`DragHolds::gone`] says.
    pub fn along(&self) -> &[u32] {
        &self.along
    }

    /// The shapes a lock holds in a drag that has gone `delta` (on the page), each with how far it goes, in the order of their `ID`s, at most [`MAX_LISTED`]: the shapes whose
    /// ghost is not where the pointer is. A shape with a lock on an axis the drag does not go along is not held by it, and is not listed.
    pub fn locked(&self, delta: P) -> Vec<(u32, P)> {
        let by_lock = self.held.iter().filter(|(_, way)| went(**way, delta) != delta);
        let mut out: Vec<(u32, P)> = by_lock.map(|(id, _)| (*id, self.gone(*id, delta))).collect();
        out.shared_sort_by_key(|(id, _)| *id);
        out.truncate(MAX_LISTED);
        out
    }

    /// The marks of a snap that the ghosts of the drag still bear out: not a line or a gap of an axis that no ghost moves on, and no mark at all when none moves.
    pub fn marks(&self, mut marks: Vec<SnapMark>) -> Vec<SnapMark> {
        let (x, y) = self.all;
        if x || y {
            marks.retain(|mark| match mark {
                SnapMark::Line { axis, normal: None, .. } | SnapMark::Gap { axis, normal: None, .. } => !if *axis == Axis::X { x } else { y },
                _ => !(x && y),
            });
        }
        marks
    }
}

/// The distance `delta` carried along the way `way`: where a unit along x and one along y lead.
fn went([x, y]: [P; 2], delta: P) -> P {
    (x.0 * delta.0 + y.0 * delta.1, x.1 * delta.0 + y.1 * delta.1)
}

//! What the shapes read for the frame round a selection come to (`many.rs`).

use diacraft_engine::draw::left_alone;

use super::SetFrame;
use crate::edit::geom::P;
use crate::edit::overlay::select_look::joint_points;
use crate::edit::scene::{Item, Kind};

/// What the shapes taken so far come to.
#[derive(Default)]
pub(super) struct Gathering {
    joint: Option<(P, P)>,
    handled: bool,
    rotates: bool,
    unlocked: bool,
    stretches: bool,
    in_turned_group: bool,
    /// Whether a shape has a box that is not made of numbers: there is then no frame.
    broken: bool,
}

impl Gathering {
    pub(super) fn take(&mut self, item: Option<&Item>) {
        let Some(item) = item else { return };
        crate::work::count(|w| w.frame_takes += 1);
        for (x, y) in joint_points(item) {
            if !(x.is_finite() && y.is_finite()) {
                self.broken = true;
                return;
            }
            let (lo, hi) = self.joint.unwrap_or(((x, y), (x, y)));
            self.joint = Some(((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y))));
        }
        self.handled |= !item.no_obj_handles;
        self.rotates |= !item.rotate_locked && !item.no_obj_handles;
        self.unlocked |= !item.rotate_locked;
        self.stretches |= !left_alone(item.kind == Kind::Connector, item.size_locks);
        self.in_turned_group |= item.in_turned_group;
    }

    /// Whether a box `outer` reaches farther on side `side` (0 left, 1 bottom, 2 right, 3 top) than what was taken.
    pub(super) fn may_widen(&self, side: usize, outer: (P, P)) -> bool {
        self.joint.is_none_or(|joint| reach(side, outer) > reach(side, joint))
    }

    /// Whether the handles already have every answer: a shape with handles that turns, one unlocked, and one that a stretch resizes.
    pub(super) fn complete(&self) -> bool {
        self.handled && self.rotates && self.unlocked && self.stretches
    }

    pub(super) fn done(self) -> Option<SetFrame> {
        let joint = self.joint.filter(|_| !self.broken)?;
        let Gathering { handled, rotates, unlocked, stretches, in_turned_group, .. } = self;
        Some(SetFrame { joint, handled, rotates, unlocked, stretches, in_turned_group })
    }
}

/// How far the box `(lo, hi)` goes on side `side`: the larger, the farther out.
pub(super) fn reach(side: usize, (lo, hi): (P, P)) -> f64 {
    match side {
        0 => -lo.0,
        1 => -lo.1,
        2 => hi.0,
        _ => hi.1,
    }
}

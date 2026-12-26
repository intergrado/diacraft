//! The ends of the one line selected as they are now: as the drawing holds them, or where a drag of one of them puts it.

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Mode, Target, Which};
use crate::edit::geom::P;

impl DiacraftApp {
    /// The ends of the one selected shape when it is one-dimensional, **as they are now**: while an end of it is dragged, the end that stays and the place the drag puts the
    /// other, as the preview draws it.
    pub(crate) fn live_ends(&self) -> Option<(P, P)> {
        let item = self.single()?;
        let (begin, end) = item.ends?;
        Some(match self.reshaping(item.id) {
            Some((Which::Begin, to)) => (to, end),
            Some((Which::End, to)) => (begin, to),
            None => (begin, end),
        })
    }

    /// The angle the status bar says of the selected shape `id` while no rotation handle is dragged: the direction from end to end while an end of it is dragged, else
    /// the shape's `own`.
    pub(in crate::edit) fn live_degrees(&self, id: u32, own: f64) -> f64 {
        match self.live_ends().filter(|_| self.reshaping(id).is_some()) {
            Some((begin, end)) => (end.1 - begin.1).atan2(end.0 - begin.0).to_degrees(),
            None => own,
        }
    }

    /// The end of line `id` that a drag moves, and where it puts it.
    fn reshaping(&self, id: u32) -> Option<(Which, P)> {
        let gesture = self.ui.edit.gesture.as_ref().filter(|g| g.active)?;
        match gesture.mode {
            Mode::Reshape { id: dragged, end } if dragged == id => Some((end, end_of(gesture).1)),
            _ => None,
        }
    }
}

/// What the end that `gesture` drags would be joined to, and where it goes: the place the snap puts it (a free place, a connection point, a place along a line), the pointer's
/// own for a target that is a whole shape.
pub(in crate::edit) fn end_of(gesture: &Gesture) -> (Target, P) {
    let target = gesture.landing.end.filter(|_| gesture.landing.worked_out()).unwrap_or(gesture.target);
    let at = match target {
        Target::Point { at, .. } | Target::Free(at) | Target::Along { at, .. } => at,
        Target::Shape(_) => gesture.now,
    };
    (target, at)
}

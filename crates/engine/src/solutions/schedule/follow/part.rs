//! Where a part of a Gantt chart stands once the chart's frame has moved.

use super::stand::{Goal, Stand, apart};
use crate::draw::route::P;

/// The place of a part whose frame went by `by` on the page: as far from where it stood. A part that the edit moved itself stays where the edit put it, unless the page `grew`, which carries every part.
pub(super) fn goal((stood, stands): (&Stand, &Stand), by: P, grew: bool, near: f64) -> Option<Goal> {
    let is_put = !grew && apart(stood.pin, stands.pin, near);
    (!is_put).then_some(Goal { pin: (stood.pin.0 + by.0, stood.pin.1 + by.1), way: stands.way, width: None })
}

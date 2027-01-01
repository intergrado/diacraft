//! The rotation handle of the one shape selected, and the angle a drag of it gives. A member of a group lies on the page at the angle its groups give it
//! ([`GroupsTurn`](crate::edit::scene::GroupsTurn)): the handle stands beyond its upper side as it is seen, and the number the drag makes is its own `Angle`.

use diacraft_engine::snap::rotation_step;

use super::{Gesture, Mode};
use crate::edit::Cx;
use crate::edit::geom::{self, P};
use crate::edit::scene::Item;

impl Gesture {
    /// For a turn: the angle the pointer gives, in degrees: the angle the shape had when the drag began, plus how far the pointer has gone round the pin from where it was
    /// grabbed, the other way round in a group that mirrors (the angle is the shape's own). The shape comes to this angle's step (`Gesture::turn_to`) or to another shape's
    /// angle (`snap_turn`).
    pub(crate) fn turn_raw(&self, pin: P, grab: P, start: f64) -> f64 {
        let (before, now) = ((grab.1 - pin.1).atan2(grab.0 - pin.0), (self.now.1 - pin.1).atan2(self.now.0 - pin.0));
        let swept = (now - before).to_degrees();
        start
            + match &self.mode {
                Mode::Rotate { groups, .. } => groups.own_turn(swept),
                _ => swept,
            }
    }

    /// For a turn: the angle the shape is turned to, in degrees kept from just over -180 up to 180. The angle the engine's `snap_turn` gave, when the drag's landing has one;
    /// else the angle the pointer gives, snapped to the step its distance from the pin allows, which is where a drag goes under Alt and for the text block.
    pub(crate) fn turn_to(&self, cx: &Cx, pin: P, grab: P, start: f64) -> f64 {
        if let Some(turning) = self.landing.turn.filter(|_| self.landing.worked_out()) {
            return turning.to;
        }
        stepped(self.turn_raw(pin, grab, start), geom::distance(self.now, pin) * cx.view.scale())
    }
}

/// The angle `raw` degrees brought to the step of the rotation handle `points_from_pin` screen points from the pin, in degrees kept from just over -180 up to 180.
pub(super) fn stepped(raw: f64, points_from_pin: f64) -> f64 {
    let step = rotation_step(points_from_pin);
    geom::normal_degrees(((raw / step).round() * step * 1.0e6).round() / 1.0e6)
}

/// Where the rotation handle of a shape is on the page, and where its stem leaves the shape: above the middle of the upper side as the shape
/// stands when it is turned and not flipped (the way its own angle and its groups' turn face, so the handle does not jump to the bottom when the shape or a group is
/// flipped). `None` for a shape that has no rotation handle.
pub(in crate::edit) fn rotation_handle(item: &Item, cx: &Cx) -> Option<(P, P)> {
    if !item.rotatable() {
        return None;
    }
    let basis = item.basis()?;
    let radians = item.groups_turn.page(item.degrees).to_radians();
    let up = (-radians.sin(), radians.cos());
    let middle = basis.to_page((basis.w / 2.0, basis.h / 2.0));
    let top = (middle.0 + up.0 * basis.h / 2.0, middle.1 + up.1 * basis.h / 2.0);
    let arm = cx.reach(crate::window::theme::select::ROTATE_CENTRE);
    Some((top, (top.0 + up.0 * arm, top.1 + up.1 * arm)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drags/gesture/turning/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/edit/drags/gesture/turning/kani_proofs.rs"]
mod kani_proofs;

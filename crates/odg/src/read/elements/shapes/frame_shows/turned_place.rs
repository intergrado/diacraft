//! The place that a member of a group takes up when DiaCraft's data, and not its markup, says its turn or its flips.

use super::markup_places::flips_ride_in_data;
use super::number_of;
use super::shape_state::ShapeRead;
use crate::ext::tier3::map_of;
use crate::read::elements::shapes::data_pose::turn_rides_in_data;
use crate::read::elements::shapes::{Bounds, turned};
use crate::read::values::cells;
use crate::write::elements::groups::tolerance;
use crate::write::elements::own::NO_TURN;

/// **A callout or a 3-D scene in a group takes up the place of its turned frame** (the bullet on objects written again, items 5, 6 and 8): its element stands upright about the
/// middle of that frame, so the box and the corners by which the group round it is measured are made with the turn DiaCraft's data says. **The pin** of such a member, and of any other whose flips are
/// DiaCraft's data (the bullet on flips, item 6), is where its place in the frame puts it for that turn and those flips: the markup says the middle alone.
pub(super) fn take_turned_place(state: &mut ShapeRead<'_, '_, '_, '_>) {
    if state.sc.depth == 0 || !flips_ride_in_data(state.kind, state.shows) {
        return;
    }
    let number = |name: &str| number_of(&state.sheet, name);
    let angle = number("Angle").unwrap_or(0.0);
    let (Some(w), Some(h)) = (number("Width"), number("Height")) else { return };
    if !angle.is_finite() {
        return;
    }
    let bounds = state.work.bounds;
    let middle = (bounds.x0 * 0.5 + bounds.x1 * 0.5, bounds.y0 * 0.5 + bounds.y1 * 0.5);
    let flips = (number("FlipX") == Some(1.0), number("FlipY") == Some(1.0));
    let off = (w * 0.5 - number("LocPinX").unwrap_or(0.0), h * 0.5 - number("LocPinY").unwrap_or(0.0));
    if angle.abs() > NO_TURN && turn_rides_in_data(state.kind, state.work.transform.as_ref()) {
        state.work.bounds = Bounds::of_frame(middle, w, h, angle);
        state.work.corners = turned::turned_corners(middle, (w, h), angle);
    }
    // A pin at the middle is where the markup put it.
    if off.0.abs().max(off.1.abs()) <= tolerance(w.abs().max(h.abs())) {
        return;
    }
    let (x, y) = map_of(angle, flips)(off.0, off.1);
    for (name, value) in [("PinX", middle.0 - x), ("PinY", middle.1 - y)] {
        if let Some(cell) = state.sheet.cells.get_mut(name) {
            cell.value = Some(cells::number(value));
        }
    }
}

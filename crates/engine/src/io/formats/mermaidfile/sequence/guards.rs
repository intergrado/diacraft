//! Where the guard of a frame stands across, so that no lifeline runs through it.

use super::plan::{Column, Guard, TOLERANCE};

/// The master of a frame with no parts has its guard this far right of the left edge, beside the tag. An operand's guard is at the left edge itself.
const BESIDE_TAG: f64 = 21.0 / 25.4;
/// A lifeline keeps this far from a guard, and a guard this far from the right edge of its frame.
pub(super) const GUARD_ROOM: f64 = 0.1;

/// One for each part of the frame that begins at `left`, whose guards are `widths` wide, 0 for a part with none: the block of a guard that a lifeline would cross at its place and that fits
/// right of it, `None` for one that stands at its place of the master.
pub(super) fn moved(left: f64, is_list: bool, widths: &[f64], columns: &[Column]) -> Vec<Option<Guard>> {
    let place = if is_list { left } else { left + BESIDE_TAG };
    widths.iter().map(|&width| beside_lifeline(place, width, columns).map(|at| Guard { at, width })).collect()
}

/// Where a guard `width` wide goes from `place`: just right of the first lifeline that is less than [`GUARD_ROOM`] from it there, when the next one leaves it that much too. `None` where it is
/// clear at its place, and where it does not fit and stays.
fn beside_lifeline(place: f64, width: f64, columns: &[Column]) -> Option<f64> {
    if width <= 0.0 {
        return None;
    }
    let is_near = |column: &Column| column.x > place - GUARD_ROOM + TOLERANCE && column.x < place + width + GUARD_ROOM - TOLERANCE;
    let first = columns.iter().position(is_near)?;
    let from = columns.get(first)?.x;
    let fits = columns.get(first.saturating_add(1)).is_none_or(|next| next.x - from >= width + 2.0 * GUARD_ROOM - TOLERANCE);
    fits.then_some(from + GUARD_ROOM)
}

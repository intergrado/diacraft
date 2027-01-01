//! Where the guard of a frame stands across, so that no lifeline runs through it.

use super::plan::{BAR_WIDTH, Bar, Column, Guard, TOLERANCE};

/// The master of a frame with no parts has its guard this far right of the left edge, beside the tag. An operand's guard is at the left edge itself.
const BESIDE_TAG: f64 = 21.0 / 25.4;
/// A lifeline keeps this far from a guard, and a guard this far from the right edge of its frame.
pub(super) const GUARD_ROOM: f64 = 0.1;

/// One for each part of the frame that begins at `left`, whose guards are `widths` wide, 0 for a part with none: the block of a guard that a lifeline would cross at its place and that fits
/// right of it, `None` for one that stands at its place of the master.
pub(super) fn moved(left: f64, is_list: bool, widths: &[f64], columns: &[Column], bars: &[Bar]) -> Vec<Option<Guard>> {
    let place = if is_list { left } else { left + BESIDE_TAG };
    let spans = lifelines(columns, bars);
    widths.iter().map(|&width| beside_lifeline(place, width, &spans).map(|at| Guard { at, width })).collect()
}

/// The extent of each lifeline with its activation bars, from left to right.
fn lifelines(columns: &[Column], bars: &[Bar]) -> Vec<(f64, f64)> {
    let mut spans: Vec<(f64, f64)> = columns.iter().map(|column| (column.x, column.x)).collect();
    for bar in bars {
        let (Some(column), Some(span)) = (columns.get(bar.participant), spans.get_mut(bar.participant)) else { continue };
        let half = BAR_WIDTH / 2.0;
        let at = column.x + bar.middle;
        span.0 = span.0.min(at - half);
        span.1 = span.1.max(at + half);
    }
    spans
}

/// Where a guard `width` wide goes from `place`: just right of the first lifeline or bar that is less than [`GUARD_ROOM`] from it there, when the next one leaves it that much too. `None`
/// where it is clear at its place, and where it does not fit and stays.
fn beside_lifeline(place: f64, width: f64, columns: &[(f64, f64)]) -> Option<f64> {
    if width <= 0.0 {
        return None;
    }
    let is_near = |span: &(f64, f64)| span.1 > place - GUARD_ROOM + TOLERANCE && span.0 < place + width + GUARD_ROOM - TOLERANCE;
    let first = columns.iter().position(is_near)?;
    let from = columns.get(first)?.1;
    let fits = columns.get(first.saturating_add(1)).is_none_or(|next| next.0 - from >= width + 2.0 * GUARD_ROOM - TOLERANCE);
    fits.then_some(from + GUARD_ROOM)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/sequence/guards/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/engine/src/io/formats/mermaidfile/sequence/guards/kani_proofs.rs"]
mod kani_proofs;

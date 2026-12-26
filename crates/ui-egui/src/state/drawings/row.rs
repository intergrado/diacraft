//! Where the tabs sit in their row: how wide they are, when the row scrolls and where a dragged drawing lands.

/// The narrowest a tab gets, in points.
const NARROWEST: f32 = 96.0;

/// The widest a tab gets, in points.
const WIDEST: f32 = 180.0;

/// The room the All tabs button takes at the end of a row that scrolls, in points.
pub(crate) const ALL_TABS: f32 = 28.0;

/// The widths of the tabs of a row, from the left.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowFit {
    pub(crate) widths: Vec<f32>,
    /// Whether the tabs do not fit the row even at their narrowest, so that the row scrolls.
    pub(crate) scrolls: bool,
}

/// Fits tabs whose names want `natural` points into a row of `room` points. Each is as wide as its name, from [`NARROWEST`] to
/// [`WIDEST`]; a full row cuts the widest first, never under the narrowest, and then scrolls. A width or a room that is not finite
/// counts as the narrowest.
pub(crate) fn fit_row(natural: &[f32], room: f32) -> RowFit {
    let room = f64::from(finite(room));
    let mut widths: Vec<f32> = natural.iter().map(|width| finite(*width).clamp(NARROWEST, WIDEST)).collect();
    if widths.is_empty() || total(&widths) <= room {
        return RowFit { widths, scrolls: false };
    }
    let scrolls = f64::from(NARROWEST) * widths.len() as f64 > room;
    let most = if scrolls { NARROWEST } else { widest_that_fits(&widths, room) };
    for width in &mut widths {
        *width = width.min(most);
    }
    RowFit { widths, scrolls }
}

/// The points the tabs are shown in: the row's, less the All tabs button when the row scrolls. Never under 0.
pub(crate) fn tabs_room(room: f32, scrolls: bool) -> f32 {
    let room = finite(room).max(0.0);
    if scrolls { (room - ALL_TABS).max(0.0) } else { room }
}

/// The place a drawing dragged from the place `dragged` takes if let go with the pointer at `pointer_x`: the number of the other
/// drawings whose middle is left of the pointer. `middles` holds one middle for each drawing, so that a drawing with several windows is
/// one place, and the answer is the place [`super::order::Order::move_to`] takes.
pub(crate) fn drop_place(middles: &[f32], dragged: usize, pointer_x: f32) -> usize {
    middles.iter().enumerate().filter(|(at, middle)| *at != dragged && **middle < pointer_x).count()
}

/// A width or a room as given, or the narrowest tab when it is not a finite number.
fn finite(points: f32) -> f32 {
    if points.is_finite() { points } else { NARROWEST }
}

/// What the widths take together.
fn total(widths: &[f32]) -> f64 {
    widths.iter().map(|width| f64::from(*width)).sum()
}

/// The most a tab may be wide so that the row fits, when it can: every tab wider than this is cut to it. Whole points, so that
/// rounding never overfills the row.
fn widest_that_fits(widths: &[f32], room: f64) -> f32 {
    let mut widest_first = widths.to_vec();
    widest_first.sort_by(|a, b| b.total_cmp(a));
    let mut rest = total(&widest_first);
    let mut most = f64::from(NARROWEST);
    for (at, width) in widest_first.iter().enumerate() {
        rest -= f64::from(*width);
        most = (room - rest) / (at + 1) as f64;
        if widest_first.get(at + 1).is_none_or(|next| most >= f64::from(*next)) {
            break;
        }
    }
    (most.floor() as f32).max(NARROWEST)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/row/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/state/drawings/row/kani_proofs.rs"]
mod kani_proofs;

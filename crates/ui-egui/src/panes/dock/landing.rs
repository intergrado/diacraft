//! Where a pane docks whose title is held: just inside an edge of the drawing area.

use egui::{Pos2, Rect};

use super::Side;

/// How far inside the edge the pointer has to be, and how far it may be, in points.
const NEAR: f32 = 2.0;
const FAR: f32 = 24.0;

/// The side at which a pane docks whose title is held at `at`, in the drawing area `area`: the nearest edge that the pointer is just inside of. `None` where the pane floats: beyond the
/// edge, on it, or farther in.
pub(super) fn side_at(area: Rect, at: Pos2) -> Option<Side> {
    if !area.is_finite() || !area.contains(at) {
        return None;
    }
    let depths =
        [(Side::Left, at.x - area.left()), (Side::Right, area.right() - at.x), (Side::Top, at.y - area.top()), (Side::Bottom, area.bottom() - at.y)];
    // In a small drawing the four strips leave the middle free.
    let far = |side: Side| FAR.min(if side.is_upright() { area.width() } else { area.height() } / 4.0);
    let docking = depths.into_iter().filter(|(side, depth)| *depth >= NEAR && *depth <= far(*side));
    docking.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(side, _)| side)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/landing/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/dock/landing/kani_proofs.rs"]
mod kani_proofs;

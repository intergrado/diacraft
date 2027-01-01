//! How much of the window the docks take: the least and the most of each, and which fold because the drawing would have no room between them.

use super::STRIP;
use crate::panes::external_data::dock::below_sizes;

/// The narrowest and the default widest a dock beside the drawing is, in points.
pub(in crate::panes) const MIN_W: f32 = 200.0;
const MAX_W: f32 = 460.0;
/// How wide a dock beside the drawing is the first time it opens, kept as the person leaves it (a width that followed the window's width at the first frame would be
/// that of the small window the app starts in).
pub(super) const DEFAULT_W: f32 = 280.0;

/// The least that docks which face each other leave between them, in points: the drawing with its rulers, its scroll bar and its page tabs.
pub(super) const LEAST_WIDTH: f32 = 150.0;
pub(super) const LEAST_HEIGHT: f32 = 130.0;

/// The widths of a dock beside the drawing in a window `screen` points wide: the one it opens at, the least and the most. `free` is what is left for the dock and the drawing while a
/// dock faces it, and `None` for one that stands alone.
pub(super) fn widths(screen: f32, free: Option<f32>) -> (f32, f32, f32) {
    let screen = if screen.is_finite() { screen } else { 0.0 };
    let most = (screen * 0.45).clamp(MIN_W, MAX_W);
    let most = match free.filter(|free| free.is_finite()) {
        Some(free) => (free - LEAST_WIDTH).clamp(MIN_W, most),
        None => most,
    };
    (DEFAULT_W.min(most), MIN_W, most)
}

/// The heights of a dock above or below the drawing in a middle band `band` points tall: the one it opens at, the least and the most, half the band. `free` is what is left for the dock and
/// the drawing while a dock faces it, and `None` for one that stands alone.
pub(super) fn heights(band: f32, free: Option<f32>) -> (f32, f32, f32) {
    let (first, least, most) = below_sizes(band);
    let most = match free.filter(|free| free.is_finite()) {
        Some(free) => (free - LEAST_HEIGHT).clamp(least, most),
        None => most,
    };
    (first.min(most), least, most)
}

/// Which of the docks along one axis of the window fold to their strips because `room` points do not hold them at their `least` with `kept` points for the drawing. `least` is 0 for a dock
/// that is not there. The first folds first, and no more fold than have to.
pub(super) fn folds(room: f32, kept: f32, least: [f32; 3]) -> [bool; 3] {
    let mut folded = [false; 3];
    for at in 0..folded.len() {
        let taken: f32 = least.iter().zip(&folded).map(|(least, folded)| if *folded { STRIP } else { *least }).sum();
        if taken + kept <= room {
            break;
        }
        if let (Some(fold), Some(least)) = (folded.get_mut(at), least.get(at)) {
            *fold = *least > STRIP;
        }
    }
    folded
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/room/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/dock/room/kani_proofs.rs"]
mod kani_proofs;

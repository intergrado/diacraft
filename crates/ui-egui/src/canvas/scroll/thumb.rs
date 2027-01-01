//! The thumb of a scroll bar on its track.

use super::axis::Axis;

/// The least length of a thumb, in points, so that a finger and a mouse find it at any zoom.
const LEAST_THUMB: f32 = 20.0;

/// Where the thumb of a bar is, in points from the start of its track, and how long it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Thumb {
    pub(crate) at: f32,
    pub(crate) length: f32,
    /// How far the thumb can go: the track without it.
    pub(crate) free: f32,
}

impl Thumb {
    /// The thumb of `axis` on a track `track` points long: as long as the share of the range that the view shows, and no shorter than [`LEAST_THUMB`].
    pub(crate) fn of(axis: &Axis, track: f32) -> Thumb {
        let track = if track.is_finite() { track.max(0.0) } else { 0.0 };
        let span = axis.high - axis.low;
        let share = if span > 0.0 { (axis.view_length / span).clamp(0.0, 1.0) } else { 1.0 };
        let length = (share as f32 * track).max(LEAST_THUMB).min(track);
        let free = track - length;
        let at = axis.fraction() as f32 * free;
        Thumb { at, length, free }
    }

    /// The fraction of the travel that a thumb at `at` points stands for.
    pub(crate) fn fraction_at(&self, at: f32) -> f64 {
        if self.free > 0.0 { f64::from((at / self.free).clamp(0.0, 1.0)) } else { 0.0 }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/scroll/thumb/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/canvas/scroll/thumb/kani_proofs.rs"]
mod kani_proofs;

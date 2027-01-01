//! The ten stops of the zoom slider of Pan & Zoom: position 0 at the top, position 9, the whole page, at the bottom.
//!
//! The bottom is the zoom that shows the whole page. Above it stand the nine next larger steps of one list: 10, 25, 50, 75, 100, 150, 200 and 400 percent,
//! and from there on every 200 percent without an end. A step counts as larger when it is more than one part in a hundred above the whole page. The window
//! shows its highest zoom for a step above that (`View::top`). A zoom that is none of the stops stands at the nearest one, by ratio, the whole page winning a tie.

use egui::{Key, Rect};

use crate::canvas::view::{MAX_TOP, MIN_ZOOM};

/// The last position, at which the whole page stands: the nine next larger steps of the list stand above it.
pub(super) const BOTTOM: usize = 9;

/// The first steps of the list, as fractions. From [`EVEN_FROM`] on the list goes in even steps.
const FIRST_STEPS: [f64; 7] = [0.10, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0];

/// The step from which the list goes on by [`EVEN_STEP`] each time, without an end.
const EVEN_FROM: f64 = 4.0;
const EVEN_STEP: f64 = 2.0;

/// How near two ratios are to one another: the whole page wins a tie, as a stop nearer the top did before.
const SAME_RATIO: f64 = 1.0e-12;

/// The least a step counts as larger than, for a page whose whole is `whole`: one part in a hundred above it.
fn cutoff(whole: f64) -> f64 {
    whole * 1.01
}

/// The step of the list at the place `at`, counted from the smallest.
fn step(at: usize) -> f64 {
    FIRST_STEPS.get(at).copied().unwrap_or_else(|| EVEN_FROM + EVEN_STEP * at.saturating_sub(FIRST_STEPS.len()) as f64)
}

/// The place in the list of the smallest step above `cutoff`, which is held to twice the largest zoom there is.
fn first_above(cutoff: f64) -> usize {
    let even = || {
        let passed = ((cutoff.min(2.0 * MAX_TOP) - EVEN_FROM) / EVEN_STEP).floor();
        FIRST_STEPS.len() + if passed >= 0.0 { passed as usize + 1 } else { 0 }
    };
    FIRST_STEPS.iter().position(|step| *step > cutoff).unwrap_or_else(even)
}

/// The stops of `whole`, from the top to the whole page at the bottom.
fn stops(whole: f64) -> [f64; BOTTOM + 1] {
    let first = first_above(cutoff(whole));
    std::array::from_fn(|at| if at < BOTTOM { step(first + (BOTTOM - 1 - at)) } else { whole })
}

/// The zoom of position `to`, `whole` being the zoom that shows the whole page.
pub(super) fn zoom_at(to: usize, whole: f64) -> f64 {
    stops(whole).get(to).copied().unwrap_or(whole).clamp(MIN_ZOOM, MAX_TOP)
}

/// Where the thumb stands for the zoom `zoom`: the position `set` that the slider moved to, while the zoom is still the one it left, else the nearest stop.
pub(super) fn position(zoom: f64, whole: f64, set: Option<(usize, f64)>) -> usize {
    match set {
        Some((at, left)) if (left - zoom).abs() < 1e-9 => at.min(BOTTOM),
        _ => nearest(zoom, whole),
    }
}

/// The position a key moves the slider to from `from`: Up and Right toward the top, Down and Left toward the whole page, Home and End to the ends.
pub(super) fn moved(from: usize, key: Key) -> usize {
    let from = from.min(BOTTOM);
    match key {
        Key::ArrowUp | Key::ArrowRight => from.saturating_sub(1),
        Key::ArrowDown | Key::ArrowLeft => from.saturating_add(1).min(BOTTOM),
        Key::Home => 0,
        Key::End => BOTTOM,
        _ => from,
    }
}

/// The position nearest to the height `y` on the slider's track.
pub(super) fn pressed(y: f32, track: Rect) -> usize {
    let along = ((y - track.top()) / track.height().max(1.0)).clamp(0.0, 1.0);
    (along * BOTTOM as f32).round() as usize
}

/// The height on the track at which the thumb of position `at` stands.
pub(super) fn height_of(at: usize, track: Rect) -> f32 {
    track.top() + track.height() * at.min(BOTTOM) as f32 / BOTTOM as f32
}

/// The stop nearest to `zoom` by ratio, the whole page's among them. The whole page wins a tie.
fn nearest(zoom: f64, whole: f64) -> usize {
    let away = |stop: f64| (zoom / stop).ln().abs();
    let mut best = (BOTTOM, away(whole));
    for (at, stop) in stops(whole).into_iter().take(BOTTOM).enumerate() {
        let off = away(stop.clamp(MIN_ZOOM, MAX_TOP));
        if off + SAME_RATIO < best.1 {
            best = (at, off);
        }
    }
    best.0
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/stops/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/pan_zoom/stops/kani_proofs.rs"]
mod kani_proofs;

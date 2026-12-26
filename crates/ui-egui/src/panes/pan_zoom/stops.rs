//! The ten stops of the zoom slider of Pan & Zoom: position 0 at the top, position 9, the whole page, at the bottom.
//!
//! Positions 1 to 8 are fixed zooms. The top shows 400% when the slider goes there in one move from the whole page, and 1173% from any other
//! position. A page whose whole is over 73% keeps the positions as they are. A zoom that is none of the stops stands at the nearest one, by ratio.

use egui::{Key, Rect};

use crate::canvas::view::{MAX_TOP, MIN_ZOOM};

/// The bottom position: the zoom that shows the whole page.
pub(super) const WHOLE: usize = 9;

/// The zooms of positions 1 to 8, as fractions.
const BETWEEN: [f64; 8] = [10.13, 8.0, 5.87, 4.0, 2.0, 1.47, 1.0, 0.73];
/// The zoom of the top, from any position but the whole page.
const TOP: f64 = 11.73;
/// The zoom of the top when the slider goes there in one move from the whole page.
const TOP_FROM_WHOLE: f64 = 4.0;

/// The zoom a move from position `from` to position `to` gives, `whole` being the zoom that shows the whole page.
pub(super) fn zoom_at(to: usize, from: usize, whole: f64) -> f64 {
    let zoom = match to {
        0 if from == WHOLE => TOP_FROM_WHOLE,
        0 => TOP,
        n => n.checked_sub(1).and_then(|i| BETWEEN.get(i)).copied().unwrap_or(whole),
    };
    zoom.clamp(MIN_ZOOM, MAX_TOP)
}

/// Where the thumb stands for the zoom `zoom`: the position `set` that the slider moved to, while the zoom is still the one it left, else the nearest stop.
pub(super) fn position(zoom: f64, whole: f64, set: Option<(usize, f64)>) -> usize {
    match set {
        Some((at, left)) if (left - zoom).abs() < 1e-9 => at.min(WHOLE),
        _ => nearest(zoom, whole),
    }
}

/// The position a key moves the slider to from `from`: Up and Right toward the top, Down and Left toward the whole page, Home and End to the ends.
pub(super) fn moved(from: usize, key: Key) -> usize {
    match key {
        Key::ArrowUp | Key::ArrowRight => from.saturating_sub(1),
        Key::ArrowDown | Key::ArrowLeft => from.saturating_add(1).min(WHOLE),
        Key::Home => 0,
        Key::End => WHOLE,
        _ => from,
    }
}

/// The position nearest to the height `y` on the slider's track.
pub(super) fn pressed(y: f32, track: Rect) -> usize {
    let along = ((y - track.top()) / track.height().max(1.0)).clamp(0.0, 1.0);
    (along * WHOLE as f32).round() as usize
}

/// The height on the track at which the thumb of position `at` stands.
pub(super) fn height_of(at: usize, track: Rect) -> f32 {
    track.top() + track.height() * at.min(WHOLE) as f32 / WHOLE as f32
}

/// The stop nearest to `zoom` by ratio, the whole page's among them. The whole page wins a tie.
fn nearest(zoom: f64, whole: f64) -> usize {
    let away = |stop: f64| (zoom / stop).ln().abs();
    let between = BETWEEN.iter().enumerate().map(|(i, stop)| (i + 1, *stop));
    let others = std::iter::once((0, TOP)).chain(between);
    let best = others.fold((WHOLE, away(whole)), |best, (at, stop)| if away(stop) < best.1 { (at, away(stop)) } else { best });
    best.0
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/stops/tests.rs"]
mod tests;

//! How long a glide lasts, how it goes, and what is too much for one: every number of the glides stands here.

use std::time::Duration;

/// How long shapes, or the view, are on their way.
pub(crate) const LASTS: Duration = Duration::from_millis(200);

/// The least time between two frames of a glide: at most 60 pictures a second.
pub(super) const FRAME: Duration = Duration::from_nanos(16_666_667);

/// How long after the command the pictures of a glide may come. Until then the page shows what it showed before the command; past it the shapes jump.
pub(crate) const PATIENCE: Duration = Duration::from_millis(50);

/// How long the pictures may take where the window's own thread draws them (the web), which stands still meanwhile.
pub(crate) const PATIENCE_INLINE: Duration = Duration::from_millis(30);

/// How long after its end a glide stays on the screen for the page's own picture, which shows the same: past it the page is shown as it is.
pub(super) const WAITS_FOR_THE_PAGE: Duration = Duration::from_secs(2);

/// The most shapes in view that move or change their look, and the most shapes of a page: past either the shapes jump. The pictures of more would not come within [`PATIENCE`]
/// (`pieces_bench` of the renderer has the times).
pub(crate) const MAX_ON_THEIR_WAY: usize = 100;
pub(crate) const MAX_ON_THE_PAGE: usize = 2_000;

/// How far a glide is along the way after the share `time` of its time, both from 0 to 1: quick at first and slow at the end.
pub(super) fn along(time: f64) -> f64 {
    let left = 1.0 - time.clamp(0.0, 1.0);
    1.0 - left * left * left
}

/// The share of a glide's time that is over `passed` after its start, at most 1.
pub(super) fn share(passed: Duration) -> f64 {
    (passed.as_secs_f64() / LASTS.as_secs_f64()).min(1.0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/glide/pace/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/canvas/glide/pace/kani_proofs.rs"]
mod kani_proofs;

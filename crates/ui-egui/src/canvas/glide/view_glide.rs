//! A view on its way from one place and zoom to another.

use std::time::Duration;

use super::pace::{LASTS, along, share};
use crate::canvas::view::View;

/// A view on its way from one place and zoom to another. The page's view is the new one from the start: this is what the page is painted by meanwhile.
pub(super) struct ViewGlide {
    pub(super) page: u32,
    pub(super) from: View,
    /// Where it goes, as the first frame of it found the page's view.
    pub(super) to: Option<View>,
    pub(super) began: Duration,
}

impl ViewGlide {
    /// The view at `now` on the way to `to`; `None` once it is there, and where the page's view has gone somewhere else meanwhile.
    pub(super) fn at(&mut self, to: &View, now: Duration) -> Option<View> {
        let goal = *self.to.get_or_insert(*to);
        let passed = now.saturating_sub(self.began);
        if goal != *to || passed >= LASTS {
            return None;
        }
        Some(between(&self.from, to, along(share(passed))))
    }
}

/// The view at the share `along` of the way from `from` to `to`. The zoom goes by its factor, so that it grows evenly to the eye, and the middle goes so that every point of the page
/// moves straight across the screen.
fn between(from: &View, to: &View, along: f64) -> View {
    let zoom = from.zoom * (to.zoom / from.zoom).powf(along);
    let (start, end) = (1.0 / from.zoom, 1.0 / to.zoom);
    let middle = if (end - start).abs() > 1.0e-9 * start.abs() { (1.0 / zoom - start) / (end - start) } else { along };
    if !(zoom.is_finite() && zoom > 0.0 && middle.is_finite()) {
        return *to;
    }
    let step = |from: f64, to: f64| from + (to - from) * middle;
    View { zoom, center: (step(from.center.0, to.center.0), step(from.center.1, to.center.1)), ..*to }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/glide/view_glide/tests.rs"]
mod tests;

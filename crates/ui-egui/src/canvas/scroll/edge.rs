//! A drag held near an edge of the drawing area: from when it scrolls, and how far in a frame.

use std::time::Duration;

use egui::{Pos2, Rect, Vec2, vec2};

use crate::canvas::view::View;

/// How far inside an edge the pointer scrolls, in points; how long it rests there first; and how fast the view then goes, in points a second.
const ZONE: f32 = 16.0;
const DELAY: Duration = Duration::from_millis(300);
const SPEED: f32 = 160.0;
/// The longest a frame counts for: a clock that jumps moves the view no farther than this.
const LONGEST_FRAME: Duration = Duration::from_millis(500);

/// What the edges of the drawing area have to do with the drag under way.
#[derive(Debug, Default)]
pub(crate) struct EdgeScroll {
    /// Whether the pointer has been clear of the zone during this drag: `None` before the first frame of one. A drag that begins in the zone scrolls nothing before it has left it.
    armed: Option<bool>,
    /// Since when the pointer rests in the zone.
    since: Option<Duration>,
    /// When the view last moved in this rest.
    moved: Option<Duration>,
    /// The page and the view as they were before the drag first moved the view: Escape puts them back.
    before: Option<(u32, View)>,
}

/// What a frame of a drag does at the edges.
#[derive(Debug, PartialEq)]
pub(crate) enum Edge {
    /// Nothing.
    Clear,
    /// The pointer rests in the zone: the view moves after this much longer.
    Wait(Duration),
    /// The view is to move by this much, in points, to the right and downwards.
    Scroll(Vec2),
}

impl EdgeScroll {
    /// One frame of a drag that began with a press at `began`, with the pointer at `at` in the drawing `area`, at the time `now`.
    pub(crate) fn follow(&mut self, area: Rect, began: Pos2, at: Pos2, now: Duration) -> Edge {
        let toward = toward(area, at);
        let armed = *self.armed.get_or_insert_with(|| toward_is_clear(area, began));
        if !armed && toward == Vec2::ZERO {
            self.armed = Some(true);
        }
        if toward == Vec2::ZERO || self.armed != Some(true) {
            (self.since, self.moved) = (None, None);
            return Edge::Clear;
        }
        let since = *self.since.get_or_insert(now);
        let due = since.saturating_add(DELAY);
        if now < due {
            return Edge::Wait(due.saturating_sub(now));
        }
        let last = self.moved.unwrap_or(due);
        self.moved = Some(now);
        let passed = now.saturating_sub(last).min(LONGEST_FRAME);
        Edge::Scroll(toward * (SPEED * passed.as_secs_f32()))
    }

    /// Keeps the view of page `page` as it was before the drag first moves it.
    pub(crate) fn keep(&mut self, page: u32, view: View) {
        self.before.get_or_insert((page, view));
    }

    /// Whether the drag has moved the view, and from which page and view.
    pub(crate) fn before(&mut self) -> Option<(u32, View)> {
        self.before.take()
    }
}

/// Which way the pointer at `at` pushes the view: a step of one to the left or right and up or down (both at a corner), none outside the zone or outside the area.
fn toward(area: Rect, at: Pos2) -> Vec2 {
    if !area.contains(at) {
        return Vec2::ZERO;
    }
    let way = |from_low: f32, from_high: f32| match (from_low <= ZONE, from_high <= ZONE) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    vec2(way(at.x - area.left(), area.right() - at.x), way(at.y - area.top(), area.bottom() - at.y))
}

/// Whether a drag that began at `at` is clear of the zone there: a press outside the area is, a press in the zone is not.
fn toward_is_clear(area: Rect, at: Pos2) -> bool {
    toward(area, at) == Vec2::ZERO
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/scroll/edge/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/canvas/scroll/edge/kani_proofs.rs"]
mod kani_proofs;

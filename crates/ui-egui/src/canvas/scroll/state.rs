//! What the window remembers of scrolling: whether a finger has touched it, the press held on a bar, what the edges of the drawing area are doing with a drag, and Scroll Lock.

use std::time::Duration;

use super::axis::Axis;
use super::bar::{Dir, Part};
use super::edge::EdgeScroll;
use crate::host::scroll_lock::LockKey;
use crate::state::drawings::DrawingId;
use crate::window::drawing_views::ViewId;

/// How thick a bar is, in points, and how thick the lower one is once a finger has touched the window. The right bar keeps its thickness, so that no drawing area changes under a finger.
const THICK: f32 = 16.0;
const LOWER_FOR_A_FINGER: f32 = 24.0;
/// The room between a thumb and each side of its bar, in points, and the same once a finger has touched the window.
const THUMB_INSET: f32 = 4.0;
const THUMB_INSET_FOR_A_FINGER: f32 = 1.0;

/// What the window remembers of scrolling.
#[derive(Default)]
pub(crate) struct ScrollState {
    /// Whether a finger has touched the window: the thumbs are wider from then on.
    touched: bool,
    /// The press held on a part of a bar, if any.
    pub(super) press: Option<Press>,
    /// What the edges of the drawing area do with the drag under way.
    pub(super) edge: EdgeScroll,
    /// Scroll Lock, with which the arrows, Page Up and Page Down scroll also with something selected (`keys.rs`).
    pub(crate) lock: LockKey,
}

/// A press held on a part of a bar.
#[derive(Clone, Copy, Debug)]
pub(super) struct Press {
    /// The window and the bar it is on.
    pub(super) window: (Option<DrawingId>, ViewId, Dir),
    pub(super) part: Part,
    /// When the press began, and when it last moved the view.
    pub(super) since: Duration,
    pub(super) last: Duration,
    /// Where the pointer took hold of the thumb, in points from the start of the thumb; `None` for a press that did not take it.
    pub(super) grab: Option<f32>,
    /// The range as it was when the thumb was taken: it does not change while the thumb is held.
    pub(super) axis: Axis,
}

impl ScrollState {
    /// How thick the right bar is: the width of its column beside the drawing area.
    pub(crate) fn thickness(&self) -> f32 {
        THICK
    }

    /// How high the lower bar is in its row of page tabs.
    pub(super) fn lower_thickness(&self) -> f32 {
        if self.touched { LOWER_FOR_A_FINGER } else { THICK }
    }

    /// The room between a thumb and each side of its bar.
    pub(super) fn thumb_inset(&self) -> f32 {
        if self.touched { THUMB_INSET_FOR_A_FINGER } else { THUMB_INSET }
    }

    /// Takes note of a finger on the window. It stays noted, so that nothing changes when the mouse is taken up again.
    pub(crate) fn note_touch(&mut self, touched: bool) {
        self.touched |= touched;
    }
}

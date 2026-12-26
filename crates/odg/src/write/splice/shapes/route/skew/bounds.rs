//! A box square to the page, y down.

use super::Place;

/// A box, in hundredths of a millimetre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bounds {
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) right: f64,
    pub(super) bottom: f64,
}

impl Bounds {
    /// The box with these two corners, whichever they are.
    pub(super) fn round(a: Place, b: Place) -> Bounds {
        Bounds { left: a.0.min(b.0), top: a.1.min(b.1), right: a.0.max(b.0), bottom: a.1.max(b.1) }
    }

    /// The box with each side moved out by `by`.
    pub(super) fn grown(self, by: f64) -> Bounds {
        self.with_room((by, by))
    }

    /// The box with its left and right sides moved out by `across`, and its top and bottom by `down`.
    pub(super) fn with_room(self, (across, down): (f64, f64)) -> Bounds {
        Bounds { left: self.left - across, top: self.top - down, right: self.right + across, bottom: self.bottom + down }
    }

    /// Whether `at` is inside, at none of the sides.
    pub(super) fn holds(self, at: Place) -> bool {
        self.left < at.0 && at.0 < self.right && self.spans(at.1)
    }

    /// Whether the height `y` is between the top and the bottom, at neither.
    pub(super) fn spans(self, y: f64) -> bool {
        self.top < y && y < self.bottom
    }

    /// Whether the heights from `a` to `b` overlap the box, more than at an edge.
    pub(super) fn meets(self, a: f64, b: f64) -> bool {
        a.min(b) < self.bottom && a.max(b) > self.top
    }

    pub(super) fn height(self) -> f64 {
        self.bottom - self.top
    }

    /// The height of the middle.
    pub(super) fn middle(self) -> f64 {
        f64::midpoint(self.top, self.bottom)
    }
}

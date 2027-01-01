//! A part of a page, in inches from its lower left corner, y up.

use egui::{Rect, pos2};

/// A part of a page, in inches from its lower left corner, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coverage {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Coverage {
    /// Whether `other` lies inside this, to within `tolerance` inches.
    pub fn holds(&self, other: &Coverage, tolerance: f64) -> bool {
        self.x0 <= other.x0 + tolerance && self.y0 <= other.y0 + tolerance && self.x1 >= other.x1 - tolerance && self.y1 >= other.y1 - tolerance
    }

    /// It, `by` inches farther to the right and up.
    pub(crate) fn shifted(&self, by: (f64, f64)) -> Coverage {
        Coverage { x0: self.x0 + by.0, y0: self.y0 + by.1, x1: self.x1 + by.0, y1: self.y1 + by.1 }
    }

    /// It, with `x` inches more to the left and right, and `y` inches more below and above.
    pub(crate) fn widened(&self, x: f64, y: f64) -> Coverage {
        Coverage { x0: self.x0 - x, y0: self.y0 - y, x1: self.x1 + x, y1: self.y1 + y }
    }

    /// Where it lies on the screen when the page is at `page_rect` and `scale` points make an inch.
    pub fn screen_rect(&self, page_rect: Rect, scale: f64) -> Rect {
        let at = |x: f64, y: f64| pos2((f64::from(page_rect.min.x) + x * scale) as f32, (f64::from(page_rect.max.y) - y * scale) as f32);
        Rect::from_min_max(at(self.x0, self.y1), at(self.x1, self.y0))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/picture/coverage/tests.rs"]
mod tests;

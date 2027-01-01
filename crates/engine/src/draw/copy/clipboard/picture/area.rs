//! A part of the paper a picture covers: whole pixels at 96 to the inch for shapes, the page for a page.

use diacraft_render::export::PageLayout;
use kurbo::{Affine, Rect};

/// A part of the paper a picture covers: whole pixels at 96 to the inch for shapes, the page for a page.
#[derive(Clone, Copy, Debug)]
pub(super) struct Area {
    pub(super) left: f64,
    pub(super) bottom: f64,
    pub(super) right: f64,
    pub(super) top: f64,
}

impl Area {
    /// The layout of the area at `units` to the inch.
    pub(super) fn layout(&self, units: f64) -> PageLayout {
        let to_px = Affine::new([units, 0.0, 0.0, -units, -self.left * units, self.top * units]);
        PageLayout { to_px, width: (self.right - self.left) * units, height: (self.top - self.bottom) * units }
    }

    /// The size in whole pixels of a bitmap of the area at `units` to the inch.
    pub(super) fn pixels(&self, units: f64) -> (f64, f64) {
        (((self.right - self.left) * units - 1.0e-6).ceil().max(1.0), ((self.top - self.bottom) * units - 1.0e-6).ceil().max(1.0))
    }

    /// The area in paper inches.
    pub(super) fn rect(&self) -> Rect {
        Rect::new(self.left, self.bottom, self.right, self.top)
    }

    /// What a bitmap of `width` by `height` pixels at `units` to the inch covers, in paper inches: its top-left corner is the area's, and its last
    /// column and row may reach past it.
    pub(super) fn pixel_rect(&self, width: f64, height: f64, units: f64) -> Rect {
        Rect::new(self.left, self.top - height / units, self.left + width / units, self.top)
    }
}

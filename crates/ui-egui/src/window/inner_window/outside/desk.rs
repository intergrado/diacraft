//! Where a window of the program lies on the desktop, which turns a point of the window into a place on the desktop and back.

use egui::os::OperatingSystem;
use egui::{Context, Pos2, Rect, Vec2};

/// Where a window lies on the desktop: its corner in the desktop's unit, and how many of those units a point of the window is.
///
/// The unit is the one in which the system gives the places of all its screens: a pixel, and on a Mac a point, because the pixels of two screens of a Mac differ in size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Desk {
    pub corner: Pos2,
    pub unit: f32,
}

impl Desk {
    /// The window that is drawn now, or `None` where the system does not say where a window is (Wayland).
    pub fn of(ctx: &Context) -> Option<Desk> {
        let unit = Desk::unit_of(ctx);
        let inner = ctx.input(|i| i.viewport().inner_rect)?;
        (inner.is_finite() && unit.is_finite() && unit > 0.0).then(|| Desk { corner: (inner.min.to_vec2() * unit).to_pos2(), unit })
    }

    /// How many units of the desktop a point of the window that is drawn now is.
    pub fn unit_of(ctx: &Context) -> f32 {
        if ctx.os() == OperatingSystem::Mac { ctx.zoom_factor() } else { ctx.pixels_per_point() }
    }

    /// The place on the desktop of the point `at` of the window.
    pub fn to_desk(self, at: Pos2) -> Pos2 {
        self.corner + at.to_vec2() * self.unit
    }

    /// The point of the window at the place `at` on the desktop, which may lie beyond the window's edges.
    pub fn to_window(self, at: Pos2) -> Pos2 {
        ((at - self.corner) / self.unit).to_pos2()
    }

    /// The rectangle on the desktop of a window `size` points large.
    pub fn rect(self, size: Vec2) -> Rect {
        Rect::from_min_size(self.corner, size * self.unit)
    }
}

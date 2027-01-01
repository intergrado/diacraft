//! What the drawing area needs a picture of.

use egui::Rect;

use super::Coverage;

/// The longest side of an image, in pixels, whatever the graphics back end takes: the image is also held to the back end's own limit
/// ([`Want::max_side`]), which a WebGL context or an old adapter can set far below this.
pub const MAX_SIDE_PX: f32 = 8192.0;

/// What the drawing area needs a picture of.
#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub page: u32,
    /// Where the page is on the screen, in points, and how many points make an inch.
    pub page_rect: Rect,
    pub scale: f64,
    /// The drawing area, in points.
    pub area: Rect,
    /// Device pixels to a point.
    pub ppp: f32,
    /// The longest side of a texture the graphics back end takes, in pixels (`egui`'s `max_texture_side`): **a texture past it makes egui panic, and
    /// on the web nothing catches that**, so no image is planned with a side over it. It is held to [`MAX_SIDE_PX`] as well.
    pub max_side: f32,
}

impl Want {
    /// What of the page the drawing area shows.
    pub(crate) fn seen(&self) -> Coverage {
        let (left, bottom) = (f64::from(self.page_rect.min.x), f64::from(self.page_rect.max.y));
        let across = |x: f32| (f64::from(x) - left) / self.scale;
        let up = |y: f32| (bottom - f64::from(y)) / self.scale;
        Coverage { x0: across(self.area.min.x), y0: up(self.area.max.y), x1: across(self.area.max.x), y1: up(self.area.min.y) }
    }

    /// The longest side an image may have, in pixels: the back end's limit, and never more than [`MAX_SIDE_PX`]. A limit that is not a number
    /// above 2 plans no image at all.
    pub(crate) fn side_limit(&self) -> f32 {
        if self.max_side.is_finite() { self.max_side.min(MAX_SIDE_PX) } else { MAX_SIDE_PX }
    }

    /// Whether `other` looks at the same page from the same place, through the same area of the same screen.
    pub(crate) fn is_the_view_of(&self, other: &Want) -> bool {
        let same_scale = (self.scale - other.scale).abs() <= 1.0e-6 * other.scale.abs();
        let same_place = self.page_rect.min.distance(other.page_rect.min) < 0.01;
        self.page == other.page && same_scale && same_place && self.area == other.area && self.ppp == other.ppp
    }
}

//! A figure where it stands on the page.

use kurbo::{Affine, Point, Rect};

use super::{Figure, Seen};

/// A figure where it stands on the page.
pub(crate) struct Painted {
    figure: Figure,
    to_shape: Affine,
    /// The box round it, on the page.
    bounds: Rect,
}

impl Painted {
    pub(super) fn new(figure: Figure, to_page: Affine) -> Painted {
        Painted { bounds: to_page.transform_rect_bbox(figure.bounds()), to_shape: to_page.inverse(), figure }
    }

    /// Whether some of it may lie in `area` of the page.
    pub(crate) fn is_near(&self, area: Rect) -> bool {
        self.bounds.x0 <= area.x1 && area.x0 <= self.bounds.x1 && self.bounds.y0 <= area.y1 && area.y0 <= self.bounds.y1
    }

    /// What is seen of it at `place` of the page.
    pub(crate) fn at(&self, place: Point) -> Seen {
        self.figure.at(self.to_shape * place)
    }
}

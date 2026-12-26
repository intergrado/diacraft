//! How a page carries the places of a diagram: its extent, and the units in an inch.

use super::Extent;
use crate::model::{Frame, Point};
use crate::raw::Bounds;

/// The space round the drawing on the page, in inches.
pub(crate) const MARGIN: f64 = 0.5;

/// How a page carries the places of a diagram: its extent, the units in an inch, and the space round the extent on the page, in inches.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scale {
    least: Point,
    most: Point,
    units: f64,
    margin: f64,
}

impl Scale {
    pub(crate) fn new(extent: &Extent, units: f64) -> Scale {
        let (least, most) = extent.held.unwrap_or_default();
        Scale { least, most, units, margin: MARGIN }
    }

    /// The scale of a page that is `page` of the diagram, which leaves no more space round it.
    pub(crate) fn of_page(page: &Bounds, units: f64) -> Scale {
        Scale { least: (page.x, page.y), most: (page.x + page.width, page.y + page.height), units, margin: 0.0 }
    }

    /// The point of the page for a point of the diagram.
    pub(crate) fn point(&self, (x, y): Point) -> Point {
        // The y of a page goes up: the lowest point of the diagram is the one a margin above its foot.
        (across(x, self.least.0, self.units, self.margin), across(self.most.1, y, self.units, self.margin))
    }

    pub(crate) fn length(&self, units: f64) -> f64 {
        units / self.units
    }

    /// The size of a text of `units`, in inches. `None` for none.
    pub(crate) fn text_size(&self, units: Option<f64>) -> Option<f64> {
        units.map(|units| self.length(units))
    }

    pub(crate) fn frame(&self, bounds: &Bounds) -> Frame {
        let centre = self.point((bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0));
        Frame { centre, size: (self.length(bounds.width), self.length(bounds.height)) }
    }

    /// The upper left corner of the drawing on the page.
    pub(crate) fn corner(&self) -> Point {
        self.point((self.least.0, self.least.1))
    }

    /// The size of the page.
    pub(crate) fn page(&self) -> (f64, f64) {
        (self.length(self.most.0 - self.least.0) + 2.0 * self.margin, self.length(self.most.1 - self.least.1) + 2.0 * self.margin)
    }

    /// The place in the diagram of the page's upper left corner.
    pub(crate) fn origin(&self) -> Point {
        (self.least.0 - self.margin * self.units, self.least.1 - self.margin * self.units)
    }
}

/// A place along x on the page, for the place `x` of a diagram whose least is `least` and stands `margin` inches from the page's edge.
pub(crate) fn across(x: f64, least: f64, units: f64, margin: f64) -> f64 {
    (x - least) / units + margin
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/bpmn/src/geometry/scale/kani_proofs.rs"]
mod kani_proofs;

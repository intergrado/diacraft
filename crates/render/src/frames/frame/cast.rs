//! One piece of what a shape's shadow is cast by, on paper, where the shadow lies.

use kurbo::{BezPath, Rect, Stroke};

use crate::painting::effects::Silhouette;

/// One piece of what a shape's shadow is cast by, on paper, where the shadow lies.
pub(super) enum Cast {
    /// A path to fill, by the odd-crossings rule when the flag is set.
    Fill(BezPath, bool),
    /// A path to stroke, and how many dashes the pen lays on it: 0 for a solid one.
    Stroke { path: BezPath, pen: Stroke, dashes: u64 },
}

impl Cast {
    /// The path, and how far past it the ink of its pen may reach at most, in paper inches.
    pub(super) fn reach(&self) -> (&BezPath, f64) {
        match self {
            Cast::Fill(path, _) => (path, 0.0),
            Cast::Stroke { path, pen, .. } => (path, pen.width),
        }
    }

    /// The box of what is painted, in paper inches, for the cost of a blurred layer.
    pub(super) fn bounds(&self) -> Rect {
        let (path, reach) = self.reach();
        path.control_box().inflate(reach, reach)
    }

    /// The pieces of path the outline of what is painted is made from, a dash one of them.
    pub(super) fn pieces(&self) -> u64 {
        let (path, _) = self.reach();
        let dashes = if let Cast::Stroke { dashes, .. } = self { *dashes } else { 0 };
        u64::try_from(path.elements().len()).unwrap_or(u64::MAX).saturating_add(dashes)
    }

    /// Adds what is painted to `all`, to within `tolerance`.
    pub(super) fn add_to(&self, all: &mut Silhouette, tolerance: f64) {
        match self {
            Cast::Fill(path, even_odd) => all.add_fill(path.clone(), *even_odd),
            Cast::Stroke { path, pen, .. } => all.add_stroke(path, pen, tolerance),
        }
    }
}

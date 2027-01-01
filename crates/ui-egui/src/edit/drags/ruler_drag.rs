//! What is being dragged out of the rulers.

use diacraft_engine::snap::Axis;

use crate::edit::geom::P;

/// A guide being dragged out of a ruler, a guide point out of the corner where the rulers meet, or the rulers' zero being moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RulerDrag {
    /// A line guide: `Y` (a horizontal guide) from the top ruler, `X` (a vertical one) from the left ruler. `at` is where it would go, in paper inches
    /// along `axis`, while the pointer is over the drawing area; `None` over the ruler or elsewhere.
    Line { axis: Axis, at: Option<f64> },
    /// A guide point: where it would go, in paper inches, while the pointer is over the drawing area.
    Point { at: Option<P> },
    /// The zero moved (`ruler_zero.rs`): the zeros the drag moves (`x` of the top ruler, `y` of the left one, both from the corner), the page it
    /// began on, and where they would go, in paper inches, while the pointer is over the drawing area.
    Zero { x: bool, y: bool, page: u32, at: Option<P> },
}

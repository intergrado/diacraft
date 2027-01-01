//! **The bounds of a name that cannot be meant**. Some programs write them as counted from the figure's own corner instead of from the diagram's. Bounds are left unfollowed where they
//! come near their figure read that way: then they are no part of the page's extent either, and the name stands where its shape has it.

use crate::model::Kind;
use crate::raw::Bounds;

/// How far, in units of the diagram, the bounds of a name are from their figure at most to be meant where they stand, unless the figure is an activity and they do not touch it.
const FAR: f64 = 100.0;

/// Whether the name of a node of the kind `kind`, in the box `figure`, is not put at the bounds `label`: those of an event, a gateway or a data object that lie more than [`FAR`] from it and come within
/// [`FAR`] of it read from its corner, and those of an activity that do not touch its box and either touch it read from its corner or lie more than [`FAR`] from it.
pub(super) fn is_left(kind: &Kind, figure: &Bounds, label: &Bounds) -> bool {
    // The same box, its `x` and `y` counted from the figure's corner.
    let read = Bounds { x: figure.x + label.x, y: figure.y + label.y, ..*label };
    match kind {
        Kind::Activity { .. } => !touches(figure, label) && (touches(figure, &read) || gap(figure, label) > FAR),
        Kind::Event { .. } | Kind::Gateway(_) | Kind::Data { .. } | Kind::Store => gap(figure, label) > FAR && gap(figure, &read) <= FAR,
        Kind::Message | Kind::Annotation | Kind::Group => false,
    }
}

/// Whether the two boxes share a point, of their borders too.
fn touches(a: &Bounds, b: &Bounds) -> bool {
    gap(a, b) <= 0.0
}

/// How far the two boxes are apart: nothing where they share a point.
fn gap(a: &Bounds, b: &Bounds) -> f64 {
    let across = (b.x - (a.x + a.width)).max(a.x - (b.x + b.width)).max(0.0);
    let down = (b.y - (a.y + a.height)).max(a.y - (b.y + b.height)).max(0.0);
    across.hypot(down)
}

//! One side of an outline.

use kurbo::Point;

/// One side of an outline, from the point before it: straight, or the arc of the circle that passes through `through` on the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineEndSide {
    /// A straight side to `to`.
    Line { to: Point },
    /// The arc to `to` that passes through `through`.
    Arc { through: Point, to: Point },
}

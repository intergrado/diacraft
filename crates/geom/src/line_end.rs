//! The outlines of the line ends that have arcs of circles: 5, 6, 7, 8, 17, 18 and 19. The page draws
//! them and the `.odg` markers are made of them, so that both have the one outline.
//!
//! An outline is in the mark's own frame: x runs back along the line from the tip, y across it, both in the unit `S` of the mark.

mod curve;
mod outline;
mod side;

pub use curve::LineEndCurve;
pub use outline::LineEndOutline;
pub use side::LineEndSide;

use kurbo::Point;

/// The outline of line end `number`: `None` for a number whose outline has no arcs.
pub fn line_end_outline(number: i64) -> Option<LineEndOutline> {
    let p = Point::new;
    let (tip, up, down) = (p(0.0, 0.0), p(2.0, 1.0), p(2.0, -1.0));
    let arc = |through: Point, to: Point| LineEndSide::Arc { through, to };
    let closed = |start, sides| LineEndOutline { start, sides, closed: true };
    // A head with straight sides from the tip and, behind, the arc through `apex` on the axis.
    let head = |apex| closed(tip, vec![LineEndSide::Line { to: up }, arc(p(apex, 0.0), down), LineEndSide::Line { to: tip }]);
    // The head whose sides are arcs as well, each through the point `middle` off the axis, with the hollowed back of 5.
    let bowed = |middle: Point| closed(tip, vec![arc(middle, up), arc(p(1.764, 0.0), down), arc(p(middle.x, -middle.y), tip)]);
    Some(match number {
        5 | 17 => head(1.764),
        6 | 18 => head(2.236),
        7 => LineEndOutline { start: up, sides: vec![arc(p(1.118, 0.264), tip), arc(p(1.118, -0.264), down)], closed: false },
        8 => bowed(p(1.103, 0.294)),
        19 => bowed(p(1.118, 0.264)),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/geom/src/line_end/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/geom/src/line_end/kani_proofs.rs"]
mod kani_proofs;

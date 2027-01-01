//! The route of a right-angle connector between two free places (`docs/commands/connectors.md`, "Where a line turns").
//!
//! A long line whose places are level steps down and comes back, and one whose places stand over each other steps to the right. Any other has one bend, and which leg comes first goes by how long
//! the two are.
//!
//! Known, and not drawn: on a page that has a color scheme the VSDX application steps out of a level line of 0.19 to 0.21 in too, and not out of one of 0.25 in.

use super::free_end::WithOther;
use super::lengths::{LEAST_LEG, LEAST_STEP};
use super::turn::ON_EDGE;
use super::{Dir, P, dot, sub};

/// How the line between two free places runs on a page, told in the frame its route is made in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw) struct FreeLine {
    /// The ways of the page to the right and down.
    right: Dir,
    down: Dir,
    /// The longest line that goes straight on, along the page's x and along its y.
    longest: P,
    /// How far an upright line steps to the right, and a level one down.
    step: P,
    /// The least distance off one line that a line does not take for level or upright: 0 on a page where only an exact one is.
    nearly: f64,
}

impl FreeLine {
    /// The lines of a page of `per_inch` drawing units to an inch on paper whose average shape size is `size` and whose space between shapes is `between`, in a frame in which `right` and `down`
    /// are the page's ways. A level line goes by the cells of x and an upright one by those of y, which no reading tells apart. Where the page `has_scheme`, a color scheme, a step has a least
    /// length and a line may be nearly level or upright.
    pub(super) fn new(per_inch: f64, (size, between): (P, P), has_scheme: bool, [right, down]: [Dir; 2]) -> FreeLine {
        let (least, nearly) = if has_scheme { (LEAST_STEP * per_inch, LEAST_LEG * per_inch) } else { (0.0, 0.0) };
        let step = |between: f64| (between / 2.0).max(least);
        FreeLine { right, down, longest: (size.0 + between.0, size.1 + between.1), step: (step(between.0), step(between.1)), nearly }
    }

    /// The route from `b` to `e`, and what is tried in its place where a shape stands in the way: the bend the other way round, and the step up or to the left.
    pub(in crate::draw) fn route(&self, b: P, e: P) -> WithOther {
        let off = sub(e, b);
        // How long the line is across the page, and up and down.
        let (level, upright) = (dot(off, self.right.vector()).abs(), dot(off, self.down.vector()).abs());
        let (is_wide, is_tall) = (level > self.longest.0 + ON_EDGE, upright > self.longest.1 + ON_EDGE);
        if upright < ON_EDGE || level < ON_EDGE {
            let (is_long, way, by) = if upright < ON_EDGE { (is_wide, self.down, self.step.1) } else { (is_tall, self.right, self.step.0) };
            return if is_long { (stepped(b, e, way, by), Some(stepped(b, e, way.opposite(), by))) } else { (vec![b, e], None) };
        }
        // Nearly level or upright, the short leg comes first, and else the one across the page where it alone is long.
        let is_near = |off: f64| off < self.nearly - ON_EDGE;
        let is_level_first = if (is_near(level) && is_tall) || (is_near(upright) && is_wide) { level <= upright } else { is_wide && !is_tall };
        let bend = |is_level_first: bool| {
            let is_along_x = is_level_first == self.right.horizontal();
            vec![b, if is_along_x { (e.0, b.1) } else { (b.0, e.1) }, e]
        };
        (bend(is_level_first), Some(bend(!is_level_first)))
    }
}

/// The ways of a page to the right and down in a frame, into which `right` and `down` carry the page's own. The way down is the nearest of the frame's four, as the axis that stands upright on the page
/// is, and the way to the right is square to it: in a group turned by an eighth both are as near to the one axis of its frame.
pub(super) fn ways(right: P, down: P) -> [Dir; 2] {
    let down = Dir::from_vector(down.0, down.1).unwrap_or(Dir::Down);
    let right =
        if down.horizontal() { Dir::from_vector(0.0, right.1).unwrap_or(Dir::Up) } else { Dir::from_vector(right.0, 0.0).unwrap_or(Dir::Right) };
    [right, down]
}

/// The step out of the line from `b` to `e`, which runs across `way`: `by` along `way`, beside the line, and back in to `e`.
fn stepped(b: P, e: P, way: Dir, by: f64) -> Vec<P> {
    let out = onward(b, way, by);
    let back = if way.horizontal() { (out.0, e.1) } else { (e.0, out.1) };
    vec![b, out, back, e]
}

/// The place `length` from `from` along `way`.
fn onward(from: P, way: Dir, length: f64) -> P {
    let (x, y) = way.vector();
    (from.0 + x * length, from.1 + y * length)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/free_line/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/free_line/kani_proofs.rs"]
mod kani_proofs;

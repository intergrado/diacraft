//! Where the two shapes of a line stand, seen across the way it runs.

use super::ON_EDGE;
use crate::draw::route::{Axis, P};
use crate::draw::route_clear::{Quad, extent};

/// Where the two shapes of a line stand, seen across the way it runs. An end on no shape stands as a box of no size at its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw) struct Stand {
    /// The free room between the two boxes: 0 where they touch, and below 0 where they share a stretch.
    pub(in crate::draw) room: f64,
    /// The shortest side that either box has: that of the one box where the other end is on none.
    pub(in crate::draw) side: f64,
}

impl Stand {
    /// Where the boxes `begin` and `end` stand, seen across a line along `run`.
    pub(in crate::draw) fn of(begin: &Quad, end: &Quad, run: Axis) -> Stand {
        let boxes = [extent(begin), extent(end)];
        let [a, b] = boxes.map(|(left, bottom, right, top)| if run == Axis::X { (bottom, top) } else { (left, right) });
        let sides = boxes.iter().flat_map(|(left, bottom, right, top)| [right - left, top - bottom]);
        let side = sides.filter(|side| *side > ON_EDGE).fold(f64::INFINITY, f64::min);
        Stand { room: (b.0 - a.1).max(a.0 - b.1), side: if side.is_finite() { side } else { 0.0 } }
    }

    /// [`Stand::of`] for two boxes that stand square to the page, each told by its lower left and its upper right corner.
    pub(in crate::draw) fn between([begin, end]: [(P, P); 2], run: Axis) -> Stand {
        let quad = |(lo, hi): (P, P)| [lo, (hi.0, lo.1), hi, (lo.0, hi.1)];
        Stand::of(&quad(begin), &quad(end), run)
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/route/turn/stand/kani_proofs.rs"]
mod kani_proofs;

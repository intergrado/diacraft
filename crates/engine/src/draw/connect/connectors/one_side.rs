//! The line that goes round two boxes, out of the one and into the other by the same side (`docs/commands/connectors.md`, "Shapes very near each other").

use crate::draw::route::{Dir, P, tidy};
use crate::draw::route_clear::{Quad, extent};

/// The line from `begin` to `end` that leaves the box `from` by `way`, runs along the side at `out` from it, and comes back into the other box.
pub(super) fn one_side([begin, end]: [P; 2], way: Dir, from: &Quad, out: f64) -> Vec<P> {
    let (left, bottom, right, top) = extent(from);
    let far = match way {
        Dir::Right => right + out,
        Dir::Left => left - out,
        Dir::Up => top + out,
        Dir::Down => bottom - out,
    };
    let put = |p: P| if way.horizontal() { (far, p.1) } else { (p.0, far) };
    tidy(vec![begin, put(begin), put(end), end])
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/connectors/one_side/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/connect/connectors/one_side/kani_proofs.rs"]
mod kani_proofs;

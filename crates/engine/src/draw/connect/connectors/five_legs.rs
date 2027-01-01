//! The line of five legs between two boxes that stand beside each other across the flow of its style (`docs/commands/connectors.md`, "The sides by routing style").

use crate::draw::route::{Dir, Lengths, P, tidy};
use crate::draw::route_clear::{Quad, extent};

/// The line from `begin` to `end` that leaves the box `from` by `way` and enters the box `to` the same way: out, across into the room between the two boxes, back along both of them, across again, and
/// in. The leg between the boxes stands half the space between shapes off the box of the begin, and with `is_half_way` in the middle of the room. `None` for boxes with no room between them, and for
/// numbers that are not ones.
pub(super) fn five_legs([begin, end]: [P; 2], way: Dir, [from, to]: [&Quad; 2], is_half_way: bool, lengths: &Lengths) -> Option<Vec<P>> {
    // The line is worked out for a flow along x; one along y is the same with the two changed over.
    let lies = way.horizontal();
    let turned = |p: P| if lies { p } else { (p.1, p.0) };
    let [first, second] = [from, to].map(|quad| {
        let (left, bottom, right, top) = extent(quad);
        if lies { (bottom, top) } else { (left, right) }
    });
    let is_beyond = second.0 + second.1 > first.0 + first.1;
    let (edge, room) = if is_beyond { (first.1, second.0 - first.1) } else { (first.0, first.0 - second.1) };
    if !(room > 0.0 && room.is_finite()) {
        return None;
    }
    let aside = if lies { Dir::Up } else { Dir::Right };
    let share = if is_half_way { 1.0 } else { lengths.share_between(aside, room) };
    let off = if is_half_way { room / 2.0 } else { lengths.standoff(aside) * share };
    let across = if is_beyond { edge + off } else { edge - off };
    let out = lengths.standoff(way) * share * if matches!(way, Dir::Right | Dir::Up) { 1.0 } else { -1.0 };
    let (b, e) = (turned(begin), turned(end));
    let (after, before) = (b.0 + out, e.0 - out);
    Some(tidy([b, (after, b.1), (after, across), (before, across), (before, e.1), e].map(turned).to_vec()))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/connectors/five_legs/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/connect/connectors/five_legs/kani_proofs.rs"]
mod kani_proofs;

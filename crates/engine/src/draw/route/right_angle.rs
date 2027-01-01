//! The first path of a right-angle line that is glued to no point of a line, from its two ends alone (`docs/commands/connectors.md`, "Where a line turns").

use super::facing::{On, facing};
use super::free_end::{Held, WithOther, between_free, from_held};
use super::turn::{ON_EDGE, Turning, beside};
use super::{Lengths, P, near};
use crate::draw::connectors::EndFacts;
use crate::draw::route_clear::{by_halves, extent, route_clear};

/// The path from `b` to `e`, whose ends are `ends`, and what is tried in its place where a shape stands in the way. `is_on_sides` for two whole shapes on the sides that the routing style
/// takes. An end that has no way out is a free end: one on nothing, and one on a point well inside its shape.
pub(in crate::draw) fn right_angle([b, e]: [P; 2], ends: [&EndFacts; 2], is_on_sides: bool, turning: &Turning, lengths: &Lengths) -> WithOther {
    let [from, to] = ends;
    let quads = ends.map(|end| end.quad.as_ref());
    let plain = || (route_clear(b, from.dir, e, to.dir, quads, None, lengths), None);
    if near(b, e) || ![b.0, b.1, e.0, e.1].iter().all(|v| v.is_finite()) {
        return plain();
    }
    match (held(from, b), held(to, e)) {
        (Some(first), Some(last)) => match quads {
            [Some(begin), Some(end)] if first.way == last.way.opposite() => {
                let on = match (from.whole, to.whole) {
                    (false, false) => On::Points,
                    _ if is_on_sides => On::Sides,
                    _ => On::Mixed,
                };
                (facing(b, first.way, e, [begin, end], on, turning, lengths), None)
            }
            // The styles place the ends of a line between the wholes of two shapes, and one from a shape to itself goes round one box.
            [Some(begin), Some(end)] if !(from.whole && to.whole) && begin != end => {
                let (ways, boxes) = ([first.way, last.way], [begin, end]);
                (beside(by_halves([b, e], ways, boxes, lengths), ways, boxes, turning, lengths), None)
            }
            _ => plain(),
        },
        (Some(first), None) => {
            let first = Held { is_to_centre: is_centre_of(from, to, e), ..first };
            from_held(&first, e, false, turning, lengths).unwrap_or_else(plain)
        }
        (None, Some(last)) => {
            let last = Held { is_to_centre: is_centre_of(to, from, b), ..last };
            from_held(&last, b, true, turning, lengths).unwrap_or_else(plain)
        }
        (None, None) => between_free(b, e, turning, lengths),
    }
}

/// The end `end` at `at`, if it has a way out.
fn held(end: &EndFacts, at: P) -> Option<Held<'_>> {
    Some(Held { at, way: end.dir?, quad: end.quad.as_ref(), is_whole: end.whole, is_to_centre: false })
}

/// Whether the end `other`, at `at`, is glued to the centre of the shape that the end `held` is on.
fn is_centre_of(held: &EndFacts, other: &EndFacts, at: P) -> bool {
    other.quad.as_ref().is_some_and(|quad| {
        let (left, bottom, right, top) = extent(quad);
        let is_middle = |v: f64, low: f64, high: f64| (v - (low + high) / 2.0).abs() < ON_EDGE;
        held.quad.as_ref() == Some(quad) && is_middle(at.0, left, right) && is_middle(at.1, bottom, top)
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/right_angle/tests.rs"]
mod tests;

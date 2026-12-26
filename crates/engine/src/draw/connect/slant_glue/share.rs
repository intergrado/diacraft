//! The places of the two ends of a right-angle connector glued to the whole of two shapes whose boxes share a stretch of one axis (`docs/commands/connectors.md`,
//! "On a slant or side by side").
//!
//! [`share_sides`] picks the sides and the line. Two shapes with no connection point are joined by the straight leg through the shared stretch, on the outlines they draw.
//! Else each end is at the middle of its side: on the connection point that stands there, or, on a shape with no point, on the outline it draws there. A shape
//! with no point whose outline is elsewhere (a triangle's box has nothing at the middles of its sides) keeps the straight leg. A shape with points but none at that middle leaves
//! both ends to the points on the sides that face each other, as an outline that the straight leg does not meet does.

use diacraft_doc::ShapeRef;

use super::facing::facing_pair;
use super::on_outline::{Edge, Work, on_outlines};
use super::{Box2, Joint, Outlines, P, Sides, share_sides, side_middle};
use crate::draw::glue::{AT_POINT, MAX_SPOTS};
use crate::draw::read::{ConnectionPoint, GluedPoints, Reader};
use crate::draw::route::Dir;

/// A shape one end is glued to the whole of: its number on the page, where it is, and its box.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Whole<'a> {
    pub(crate) id: u32,
    pub(crate) at: &'a ShapeRef,
    pub(crate) in_box: Box2,
}

/// What stands at the middle of the side an end is to be on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    /// The place itself: a connection point, or the outline of a shape with none.
    At(P),
    /// No connection point, on a shape that has some.
    NoPoint,
    /// Nothing drawn, on a shape with no connection point.
    NotDrawn,
}

/// The places of the ends glued to the whole of `ends`, the begin's shape and the end's, whose boxes share a stretch of one axis (see the module's words). The points come from `cache`
/// and the outlines from `outlines`, each read once for the call. `None` for other boxes, and where no place is found: the ends then take, as those of a connector
/// DiaCraft does not route (`routed`) do where would say.
pub(crate) fn share_place(
    reader: &Reader<'_>,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    ends: [Whole<'_>; 2],
    routed: bool,
) -> Option<(P, P)> {
    for end in &ends {
        cache.of(reader, end.id, end.at);
        outlines.read(reader, end.id, end.at);
    }
    let points = ends.map(|end| cache.held(end.id));
    let edges = ends.map(|end| outlines.edge(end.id));
    let [a, b] = ends.map(|end| end.in_box);
    let sides = share_sides(a, b, points.map(|of| !of.is_empty()))?;
    let asked = [(a, sides.begin, points[0], edges[0]), (b, sides.end, points[1], edges[1])];
    let spots = asked.map(|(of, side, points, edge)| spot(of, side, points, edge));
    let placed = match (sides.joint, spots) {
        (Joint::Stretch, _) => on_outlines(a, b, edges, &mut Work::default()),
        (_, [Spot::At(begin), Spot::At(end)]) => Some(lined_up(&sides, begin, end)),
        (_, [Spot::NoPoint, _] | [_, Spot::NoPoint]) => None,
        _ => on_outlines(a, b, edges, &mut Work::default()),
    };
    // No line of the stretch meets both outlines near their sides, or a shape has no point where its end is to be: a connector DiaCraft routes goes to the nearest connection points
    // on the sides that face each other, not to the four first rows would take for standard points; a file's connector takes.
    placed.or_else(|| {
        let places = points.map(|of| of.iter().take(MAX_SPOTS).map(|p| (p.x, p.y)).collect::<Vec<P>>());
        routed.then(|| facing_pair(a, b, [&places[0], &places[1]])).flatten()
    })
}

/// What stands at the middle of side `side` of box `of`, whose shape has the connection points `points` and draws the outline `edge`.
fn spot(of: Box2, side: Dir, points: &[ConnectionPoint], edge: Edge<'_>) -> Spot {
    let at = side_middle(of, side);
    let here = |p: P| (p.0 - at.0).abs() < AT_POINT && (p.1 - at.1).abs() < AT_POINT;
    if !points.is_empty() {
        return points.iter().map(|p| (p.x, p.y)).find(|p| here(*p)).map_or(Spot::NoPoint, Spot::At);
    }
    match edge {
        Edge::Box => Spot::At(at),
        Edge::Paths(_) if edge.nearest(at).is_some_and(here) => Spot::At(at),
        Edge::Paths(_) => Spot::NotDrawn,
    }
}

/// The two ends as they are, or, on sides whose middles line up, on one line between them: a connection point may stand a little off its side's middle.
fn lined_up(sides: &Sides, begin: P, end: P) -> (P, P) {
    if sides.joint != Joint::InLine {
        return (begin, end);
    }
    if sides.begin.horizontal() {
        let level = (begin.1 + end.1) / 2.0;
        ((begin.0, level), (end.0, level))
    } else {
        let upright = (begin.0 + end.0) / 2.0;
        ((upright, begin.1), (upright, end.1))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/share/tests.rs"]
mod tests;

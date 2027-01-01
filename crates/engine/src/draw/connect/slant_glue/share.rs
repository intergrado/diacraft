//! The places of the two ends of a right-angle connector glued to the whole of two shapes whose boxes share a stretch of one axis (`docs/commands/connectors.md`,
//! "On a slant or side by side").
//!
//! A line that turns once, and one between a shape with connection points and one with none, is `pair.rs`'s. Else [`join_by_style`] names the sides: those that face each other, or, for shapes too near
//! each other for a line between them, the ones of a line round both. Two shapes with no
//! connection point are joined by the straight leg through the shared stretch, on the outlines they draw. Else each end is on a connection point of its side, the pair of the
//! two shapes with the shortest way between them (`side_points.rs`), or, on a shape with no point, at the middle of the side, on the outline it draws there. A shape with no
//! point whose outline is elsewhere (a triangle's box has nothing at the middles of its sides) keeps the straight leg. A shape with points but none on that side leaves both ends to the points
//! on the sides that face each other, as an outline that the straight leg does not meet does. A point well inside its shape that faces no way is no place for an end: a
//! shape with no other has none.

use diacraft_doc::ShapeRef;

use super::by_style::on_sides;
use super::facing::facing_pair;
use super::on_outline::{Edge, Work, on_outlines};
use super::pair::Pair;
use super::side_by_side::SideBySide;
use super::side_points::{offers_a_point, on_side_of, shortest_pair};
use super::{Box2, Join, Joint, Outlines, P, PageLengths, Sides, join_by_style, side_middle};
use crate::draw::glue::{AT_POINT, MAX_SPOTS};
use crate::draw::read::{ConnectionPoint, GluedPoints, Reader};
use crate::draw::route::Dir;
use crate::draw::style::RouteStyle;

/// A shape one end is glued to the whole of: its number on the page, where it is, and its box.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Whole<'a> {
    pub(crate) id: u32,
    pub(crate) at: &'a ShapeRef,
    pub(crate) in_box: Box2,
}

/// What the side that an end is to be on has for it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Spot {
    /// The places themselves: the connection points of the side, in the order of their rows, or the outline of a shape with none at the middle of the side.
    At(Vec<P>),
    /// No connection point, on a shape that has some.
    NoPoint,
    /// Nothing drawn, on a shape with no connection point.
    NotDrawn,
}

/// The places of the ends glued to the whole of `ends`, the begin's shape and the end's, whose boxes stand side by side (see the module's words), of a line routed by `style`. The points come from
/// `cache` and the outlines from `outlines`, each read once for the call. `page` has the lengths of the page. `None` for other boxes, and where no place is found: the ends then take, as those of a connector DiaCraft does not route (`routed`) do where would say.
pub(crate) fn share_place(
    reader: &Reader<'_>,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    ends: [Whole<'_>; 2],
    (style, page, routed): (RouteStyle, PageLengths, bool),
) -> Option<(P, P)> {
    for end in &ends {
        cache.of(reader, end.id, end.at);
        outlines.read(reader, end.id, end.at);
    }
    let points = ends.map(|end| cache.held_for_whole(end.id));
    let edges = ends.map(|end| outlines.edge(end.id));
    let [a, b] = ends.map(|end| end.in_box);
    let offers = [0, 1].map(|end| offers_a_point(&reader.corners(ends[end].at), points[end]));
    let beside = SideBySide::on_page(a, b, &page)?;
    let pair = Pair { reader, ends, points, edges, offers, beside, page };
    if let Some(placed) = pair.places() {
        return Some(placed);
    }
    let Join::Sides(sides) = join_by_style(style, a, b, offers, &page)? else { return None };
    let ways = [sides.begin, sides.end];
    let spots = [0, 1].map(|end| spot(reader, &ends[end], ways[end], points[end], edges[end]));
    if matches!(sides.joint, Joint::Bend | Joint::Round) {
        return on_sides([a, b], &sides, spots, points, edges, routed);
    }
    let middles = [side_middle(a, ways[0]), side_middle(b, ways[1])];
    let placed = match (sides.joint, spots) {
        (Joint::Stretch, _) => on_outlines(a, b, edges, &mut Work::default()),
        (_, [Spot::At(begins), Spot::At(ends)]) => shortest_pair([&begins, &ends], middles).map(|(begin, end)| lined_up(&sides, begin, end)),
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

/// The places of the ends glued to the whole of `ends`, whose boxes stand on a slant, on `sides`: each on a connection point of its side, the pair with the shortest way
/// between them, or, on a shape with no point, at the middle of the side of its box. `None` for a shape that has points but none on its side.
pub(crate) fn slant_place(reader: &Reader<'_>, cache: &mut GluedPoints, ends: [Whole<'_>; 2], sides: &Sides) -> Option<(P, P)> {
    let ways = [sides.begin, sides.end];
    let mut places: [Vec<P>; 2] = Default::default();
    for ((whole, side), places) in ends.iter().zip(ways).zip(&mut places) {
        let points = cache.for_whole(reader, whole.id, whole.at);
        *places = match spot(reader, whole, side, points, Edge::Box) {
            Spot::At(at) => at,
            Spot::NoPoint | Spot::NotDrawn => return None,
        };
    }
    shortest_pair([&places[0], &places[1]], [side_middle(ends[0].in_box, ways[0]), side_middle(ends[1].in_box, ways[1])])
}

/// What side `side` of the shape `whole`, which has the connection points `points` and draws the outline `edge`, has for an end.
pub(super) fn spot(reader: &Reader<'_>, whole: &Whole<'_>, side: Dir, points: &[ConnectionPoint], edge: Edge<'_>) -> Spot {
    if offers_a_point(&reader.corners(whole.at), points) {
        let places = on_side_of(reader, whole, first_of(points), side);
        return if places.is_empty() { Spot::NoPoint } else { Spot::At(places) };
    }
    drawn_at_the_middle(whole.in_box, side, edge)
}

/// The first of `points` that an end looks at.
pub(super) fn first_of(points: &[ConnectionPoint]) -> &[ConnectionPoint] {
    points.get(..MAX_SPOTS).unwrap_or(points)
}

/// The middle of side `side` of box `of`, if the outline `edge` of its shape is there.
fn drawn_at_the_middle(of: Box2, side: Dir, edge: Edge<'_>) -> Spot {
    let at = side_middle(of, side);
    let here = |p: P| (p.0 - at.0).abs() < AT_POINT && (p.1 - at.1).abs() < AT_POINT;
    match edge {
        Edge::Box => Spot::At(vec![at]),
        Edge::Paths(_) if edge.nearest(at).is_some_and(here) => Spot::At(vec![at]),
        Edge::Paths(_) => Spot::NotDrawn,
    }
}

/// The two ends as they are, or, on sides whose middles line up, on one line between them: a connection point may stand a little off its side's middle.
pub(super) fn lined_up(sides: &Sides, begin: P, end: P) -> (P, P) {
    let off = if sides.begin.horizontal() { begin.1 - end.1 } else { begin.0 - end.0 };
    if sides.joint != Joint::InLine || off.abs() > 2.0 * AT_POINT {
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

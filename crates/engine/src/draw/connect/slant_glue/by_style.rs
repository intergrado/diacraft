//! The places of the two ends of a line glued to the whole of two shapes on the sides its routing style takes (`docs/commands/connectors.md`, "The sides by routing
//! style"), for the styles that do not go by where the two boxes stand: `habit.rs` names the sides, this file puts the ends on the shapes.
//!
//! An end on a side is on a connection point of it, the pair of the two shapes with the shortest way between them, or, on a shape with no point, on the outline it draws,
//! reached along the line from the middle of the box to the middle of the side; so are an end on a corner and one on the line between the two middles. A shape that has points but none on
//! that side offers those that are not on the side facing away.

use super::facing::{facing_pair, on_side};
use super::on_outline::{self, Edge, Work, on_outlines};
use super::pair::Pair;
use super::share::{Spot, lined_up, spot};
use super::side_by_side::SideBySide;
use super::side_points::{offers_a_point, shortest_pair};
use super::{Box2, Habit, Join, Joint, Outlines, P, PageLengths, Sides, Whole, join_by_style, side_middle};
use crate::draw::glue::MAX_SPOTS;
use crate::draw::read::{ConnectionPoint, GluedPoints, Reader};
use crate::draw::style::RouteStyle;

/// The places of the ends glued to the whole of `ends`, the begin's shape and the end's, of a line routed by `style` on a page with the lengths `page`. The points come from `cache`
/// and the outlines from `outlines`, each read once for the call. `None` for boxes that overlap or touch at a corner, and where no place is found: the ends then take, as
/// those of a connector DiaCraft does not route (`routed`) do where a side has no point at its middle.
pub(crate) fn style_place(
    reader: &Reader<'_>,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    ends: [Whole<'_>; 2],
    (style, page): (RouteStyle, PageLengths),
    routed: bool,
) -> Option<(P, P)> {
    for end in &ends {
        cache.of(reader, end.id, end.at);
        outlines.read(reader, end.id, end.at);
    }
    let points = ends.map(|end| cache.held_for_whole(end.id));
    let edges = ends.map(|end| outlines.edge(end.id));
    let boxes @ [a, b] = ends.map(|end| end.in_box);
    let (from, to) = (middle(a), middle(b));
    let offers = [0, 1].map(|end| offers_a_point(&reader.corners(ends[end].at), points[end]));
    let slides = SideBySide::of(a, b).filter(|beside| Habit::of(style).slides_to_a_point(beside.toward.axis()));
    if let Some(placed) = slides.and_then(|beside| Pair { reader, ends, points, edges, offers, beside, page }.to_the_point()) {
        return Some(placed);
    }
    match join_by_style(style, a, b, offers, &page)? {
        Join::Centres => Some((exit(edges[0], a, to)?, exit(edges[1], b, from)?)),
        Join::Corners => Some((exit(edges[0], a, corner(a, to))?, exit(edges[1], b, corner(b, from))?)),
        Join::Sides(sides) if sides.joint == Joint::Stretch => {
            on_outlines(a, b, edges, &mut Work::default()).or_else(|| routed.then(|| facing_pair(a, b, [&[], &[]])).flatten())
        }
        Join::Sides(sides) => {
            let ways = [sides.begin, sides.end];
            let spots = [0, 1].map(|end| spot(reader, &ends[end], ways[end], points[end], edges[end]));
            on_sides(boxes, &sides, spots, points, edges, routed)
        }
    }
}

/// The place of an end glued to the whole of `whole` where the other end is free at `place`, on the side that `habit` takes ([`Habit::toward`]; `is_begin` says which end it is) on a page of
/// `per_inch` drawing units to an inch on paper: on the point of the side that the line is shortest from, or, on a shape with none, at the middle of the side. `None` where no place is found:
/// the end then takes.
pub(crate) fn toward_place(
    reader: &Reader<'_>,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    whole: Whole<'_>,
    place: P,
    (habit, is_begin, per_inch): (Habit, bool, f64),
    routed: bool,
) -> Option<P> {
    let side = habit.toward(whole.in_box, place, is_begin, per_inch)?;
    cache.of(reader, whole.id, whole.at);
    outlines.read(reader, whole.id, whole.at);
    let (points, edge) = (cache.held_for_whole(whole.id), outlines.edge(whole.id));
    let middle = side_middle(whole.in_box, side);
    let nearest = |places: &[P]| shortest_pair([places, &[place]], [middle, place]).map(|(at, _)| at);
    match spot(reader, &whole, side, points, edge) {
        Spot::At(places) => nearest(&places),
        Spot::NotDrawn => exit(edge, whole.in_box, middle),
        Spot::NoPoint if routed => {
            let places: Vec<P> = points.iter().take(MAX_SPOTS).map(|p| (p.x, p.y)).collect();
            nearest(&on_side(whole.in_box, side, &places))
        }
        Spot::NoPoint => None,
    }
}

/// The places of the ends on `sides` of `boxes`, which have `spots` for them, whose shapes have the connection points `points` and draw the outlines `edges` (see the module's words).
pub(super) fn on_sides(
    boxes: [Box2; 2],
    sides: &Sides,
    spots: [Spot; 2],
    points: [&[ConnectionPoint]; 2],
    edges: [Edge<'_>; 2],
    routed: bool,
) -> Option<(P, P)> {
    let ways = [sides.begin, sides.end];
    let middles = [side_middle(boxes[0], ways[0]), side_middle(boxes[1], ways[1])];
    let mut at = 0..2;
    let [begins, ends] = spots.map(|spot| {
        let end = at.next().unwrap_or(1);
        match spot {
            Spot::At(places) => places,
            Spot::NotDrawn => exit(edges[end], boxes[end], middles[end]).into_iter().collect(),
            Spot::NoPoint if routed => {
                let places: Vec<P> = points[end].iter().take(MAX_SPOTS).map(|p| (p.x, p.y)).collect();
                on_side(boxes[end], ways[end], &places)
            }
            Spot::NoPoint => Vec::new(),
        }
    });
    shortest_pair([&begins, &ends], middles).map(|(begin, end)| lined_up(sides, begin, end))
}

/// Where the line from the middle of box `of` to `toward` leaves the outline `edge` of its shape.
fn exit(edge: Edge<'_>, of: Box2, toward: P) -> Option<P> {
    on_outline::exit(edge, of, (middle(of), toward))
}

/// The middle of a box.
pub(super) fn middle((lo, hi): Box2) -> P {
    ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0)
}

/// The corner of box `of` that lies toward `other`, the middle of a box apart from it on both axes.
fn corner(of: Box2, other: P) -> P {
    let ((lo, hi), at) = (of, middle(of));
    (if other.0 > at.0 { hi.0 } else { lo.0 }, if other.1 > at.1 { hi.1 } else { lo.1 })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/by_style/tests.rs"]
mod tests;

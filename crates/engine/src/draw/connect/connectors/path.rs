//! The path of a connector on the page: the first one, from its two ends, and the way past the other shapes where that one meets a shape.

use diacraft_doc::ShapeRef;

use super::z_turn::z_turn;
use crate::draw::inner_point;
use crate::draw::line_route::line_route;
use crate::draw::obstacle_detour::{Asked, ObstacleRouting, Second, Way};
use crate::draw::read::Reader;
use crate::draw::reroute::EndIndex;
use crate::draw::route::{Dir, P};
use crate::draw::route_clear::route_clear;
use crate::draw::scan::Located;
use crate::draw::style::PathStyle;

/// The corners of connector `id`, at `at`, drawn by `style` and leaning by `lean`, whose ends are at `begin` and `end` (in the frame of its parent), the way past other shapes when it takes one, and whether
/// the search for that way was given up. A right-angle route, and the polygon a curve is drawn through, leave each end the way its point faces and go round the shapes the ends are
/// glued to (rule 7); a Z between two points that face no way turns near one of them; a straight one is the two ends joined.
///
/// An end glued to a point of a connector or a line comes in by the side of it that gives the shorter path ([`line_route`]).
///
/// An end at a point that stands inside its shape's box ([`inner_point`]) is routed from the side it leaves by, and the point is put in front of the path.
pub(super) fn path(
    reader: &Reader<'_>,
    page: u32,
    (id, at, style, lean): (u32, &ShapeRef, PathStyle, Option<Dir>),
    ends: [P; 2],
    (index, located): (&mut EndIndex, &Located),
    detours: Option<&mut ObstacleRouting<'_>>,
) -> (Vec<P>, Option<Way>, bool) {
    let [begin, end] = ends;
    if matches!((style, &detours), (PathStyle::CentreToCentre, _) | (PathStyle::Straight, None)) {
        return (vec![begin, end], None, false);
    }
    let (mut from, mut to) = index.end_facts(reader, located, at, id, begin, end);
    let sides = if style == PathStyle::Straight { [None, None] } else { [from.side, to.side] };
    let first = if style == PathStyle::Straight {
        vec![begin, end]
    } else {
        let [from_side, to_side] = [sides[0].unwrap_or(begin), sides[1].unwrap_or(end)];
        if let Some((points, ways)) = line_route([from_side, to_side], [&from, &to], &index.lengths) {
            // An end that is on no line keeps the way it has: a free one may leave by any way past the other shapes.
            for (end, way) in [&mut from, &mut to].into_iter().zip(ways).filter(|(end, _)| end.line.is_some()) {
                end.dir = way;
            }
            points
        } else {
            let turn = z_turn(reader, page, (at, style), [(begin, &from), (end, &to)]);
            route_clear(from_side, from.dir, to_side, to.dir, [&from, &to].map(|f| f.quad.as_ref()), turn, &index.lengths)
        }
    };
    let asked = Asked { id, style, lean, path: &first, ends: [&from, &to], glued: index.targets(id), at };
    let (mut points, mut way, given_up) = match detours.map(|detours| detours.try_route(reader, page, &asked)) {
        Some(Second::Past(way)) => (way.corners.clone(), Some(way), false),
        // Out of work and refused give the first try, and are said.
        Some(Second::GivenUp(_)) => (first, None, true),
        _ => (first, None, false),
    };
    inner_point::joined(&mut points, ends, sides);
    if let Some(control) = way.as_mut().and_then(|way| way.control.as_mut()) {
        inner_point::joined(control, ends, sides);
    }
    (points, way, given_up)
}

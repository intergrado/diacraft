//! The path of a connector on the page: the first one, from its two ends, and the way past the other shapes where that one meets a shape.

use diacraft_doc::{ShapeRef, SheetRef};

use super::EndFacts;
use super::whole_line::whole_line;
use crate::draw::inner_point;
use crate::draw::line_route::line_route;
use crate::draw::obstacle_detour::{Asked, ObstacleRouting, Second, Way};
use crate::draw::read::Reader;
use crate::draw::reroute::EndIndex;
use crate::draw::route::right_angle::right_angle;
use crate::draw::route::{Dir, P};
use crate::draw::route_clear::route_clear;
use crate::draw::scan::Located;
use crate::draw::slant_glue::Joint;
use crate::draw::style::{PathStyle, RouteStyle, route_style};

/// The corners of connector `id`, at `at`, drawn by `style` and leaning by `lean`, whose ends are at `begin` and `end` (in the frame of its parent), the way past other shapes when it takes one, and whether
/// the search for that way was given up. A right-angle route, and the polygon a curve is drawn through, leave each end the way its point faces and go round the shapes the ends are
/// glued to (rule 7), and turn near one of the ends ([`right_angle`]); a line of an `.odg` drawing turns half way between them. A straight one is the two ends joined.
///
/// Between the wholes of two shapes the routing style names the ways out and the line ([`whole_line`]): a tree's is one leg on a slant, which a shape in its way turns into
/// a route of right angles. So is a tree's with one end on a shape or its ends on points ([`is_leg_of_a_tree`]).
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
    let route = route_style(reader, page, &SheetRef::Shape(at.clone()));
    let line = if style == PathStyle::Straight { None } else { whole_line(reader, &index.page_lengths, (at, route), [(begin, &from), (end, &to)]) };
    if let Some([out_of_begin, out_of_end]) = line.map(|line| line.ways) {
        (from.dir, to.dir) = (Some(out_of_begin), Some(out_of_end));
    }
    let joint = line.map(|line| line.joint);
    let is_free = |end: &EndFacts| end.dir.is_none() && end.quad.is_none() && end.line.is_none();
    let turning = index.spacing.turning(reader, at, style, route);
    let is_slanted = joint == Some(Joint::Slant) || (turning.is_some() && is_leg_of_a_tree(route, index.targets(id)));
    let (first, other) = if style == PathStyle::Straight || (style == PathStyle::RightAngle && is_slanted) {
        (vec![begin, end], None)
    } else {
        let lengths = index.spacing.lengths(turning.as_ref());
        let [from_side, to_side] = [sides[0].unwrap_or(begin), sides[1].unwrap_or(end)];
        if let Some((points, ways)) = line_route([from_side, to_side], [&from, &to], turning.as_ref(), &lengths) {
            // An end that is on no line keeps the way it has: a free one may leave by any way past the other shapes.
            for (end, way) in [&mut from, &mut to].into_iter().zip(ways).filter(|(end, _)| end.line.is_some()) {
                end.dir = way;
            }
            (points, None)
        } else if let Some(points) = line.and_then(|line| line.corners([begin, end], [&from, &to].map(|end| end.quad.as_ref()), &lengths)) {
            (points, None)
        } else if let Some(line) = index.spacing.free_line(reader, at, route).filter(|_| turning.is_some() && is_free(&from) && is_free(&to)) {
            line.route(from_side, to_side)
        } else if let Some(turning) = &turning {
            right_angle([from_side, to_side], [&from, &to], joint == Some(Joint::Z), turning, &lengths)
        } else {
            (route_clear(from_side, from.dir, to_side, to.dir, [&from, &to].map(|f| f.quad.as_ref()), None, &lengths), None)
        }
    };
    // Past a shape the line between two free places comes into its end level.
    if turning.is_some() && is_free(&from) && is_free(&to) {
        to.dir = Dir::from_vector(begin.0 - end.0, 0.0);
    }
    let asked = Asked { id, style, lean, path: &first, other: other.as_deref(), ends: [&from, &to], glued: index.targets(id), at };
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

/// Whether a right-angle connector routed by `route`, whose ends are glued to `glued`, is one straight leg from end to end: a tree's is, on points and on whole shapes. One between two
/// free places and one from a shape to itself have corners.
fn is_leg_of_a_tree(route: RouteStyle, glued: [Option<u32>; 2]) -> bool {
    matches!(route, RouteStyle::Tree(_)) && glued[0] != glued[1]
}

//! Where the middle leg of a Z crosses, in place of half way between the two ends (`docs/commands/connectors.md`, "Where a Z turns").

use diacraft_doc::ShapeRef;

use super::EndFacts;
use crate::draw::glue::{AT_POINT, from_odg};
use crate::draw::read::Reader;
use crate::draw::route::{Axis, P, Turn, ZlegEnd, zleg_end};
use crate::draw::slant_glue::{Joint, share_sides, side_middle, square_box};
use crate::draw::style::PathStyle;

/// Where the middle leg of a Z of connector `at`, drawn by `style`, on page `page` crosses, whose begin and end are `ends`, each its place and what the route knows of it: half the
/// page's space between shapes out of one end, along y for a level leg and along x for an upright one. Between two points that face no way and stand on their boxes [`zleg_end`]
/// picks the end from the two boxes. Between the wholes of two shapes that joins by a Z it is the begin, for the connectors that rule is for: right-angle ones, and
/// none of an `.odg` drawing. `None` keeps the middle (`crate::draw::route::route` also keeps it where the ends are too near for the turn, and gives a turn to no other shape of
/// route).
pub(super) fn z_turn(reader: &Reader<'_>, page: u32, (at, style): (&ShapeRef, PathStyle), ends: [(P, &EndFacts); 2]) -> Option<Turn> {
    let [(_, from), (_, to)] = ends;
    let (way, begin_box, end_box) = (from.dir?, from.quad.as_ref()?, to.quad.as_ref()?);
    let near = if from.outline_point && to.outline_point {
        zleg_end(begin_box, end_box, if way.horizontal() { Axis::Y } else { Axis::X })
    } else if style == PathStyle::RightAngle && shares_by_z(ends) && !from_odg(reader, at) {
        ZlegEnd::Begin
    } else {
        return None;
    };
    let (avenue_x, avenue_y) = crate::draw::routing::avenue_for_routes(reader, page);
    let avenue = if way.horizontal() { avenue_x } else { avenue_y };
    Some(Turn { distance: avenue / 2.0, near })
}

/// Whether both ends are glued to the whole of shapes that joins by a Z ([`share_sides`]) and stand where it puts them, at the middles of the two sides: ends that
/// another rule placed (a shape with no point there) turn half way.
fn shares_by_z(ends: [(P, &EndFacts); 2]) -> bool {
    let [(begin, from), (end, to)] = ends;
    let square = |facts: &EndFacts| facts.quad.filter(|_| facts.whole).and_then(square_box);
    let (Some(a), Some(b)) = (square(from), square(to)) else { return false };
    let stands = |at: P, side: P| (at.0 - side.0).abs() < AT_POINT && (at.1 - side.1).abs() < AT_POINT;
    share_sides(a, b, [from.has_points, to.has_points])
        .is_some_and(|sides| sides.joint == Joint::Z && stands(begin, side_middle(a, sides.begin)) && stands(end, side_middle(b, sides.end)))
}

//! The ends of a connector glued twice to one shape, at least once to the whole of it. The place nearest the other end is the other end's own, where the connector would
//! have no length, so each end takes a side of the shape's box and the connector goes round the corner between them.

use std::collections::BTreeMap;

use super::{AT_POINT, P, Unplaced, WHOLE_SHAPE, distance_squared, nearest_spot};
use crate::draw::connectors::{TO_PART_BASE, Which};
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::scan::Located;
use crate::draw::slant_glue::Outlines;

/// Where the ends `ends` of a connector go that is glued by `glue` to one shape at both ends: an end glued to the whole of the shape to the place nearest the middle of a side, the first
/// of right, top, left and bottom for the begin and of top, right, bottom and left for the end that the other end is not at. `None` for any other connector, and for a shape with one place.
pub(super) fn places(
    reader: &Reader<'_>,
    paths: &Located,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    ends: &[Unplaced],
    glue: Option<&BTreeMap<u8, (u32, u32)>>,
) -> Option<Vec<(Which, P)>> {
    let glue = glue?;
    let (&(target, begin), &(other, end)) = (glue.get(&0)?, glue.get(&1)?);
    if target != other || (begin != WHOLE_SHAPE && end != WHOLE_SHAPE) {
        return None;
    }
    let shape = paths.get(&target)?;
    cache.of(reader, target, shape);
    let (points, of_whole) = (cache.held(target), cache.held_for_whole(target));
    // In the order of the shape's own frame.
    let [low_left, low_right, high_right, high_left] = reader.corners(shape);
    let mut side = |a: P, b: P| nearest_spot(reader, outlines, shape, of_whole, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
    let (right, top) = (side(low_right, high_right), side(high_right, high_left));
    let (left, bottom) = (side(high_left, low_left), side(low_left, low_right));
    let held = |part: u32| points.iter().find(|point| Some(point.index) == part.checked_sub(TO_PART_BASE)).map(|point| (point.x, point.y));
    let free = |sides: [Option<P>; 4], taken: Option<P>| {
        sides.into_iter().flatten().find(|spot| taken.is_none_or(|taken| distance_squared(*spot, taken) > AT_POINT * AT_POINT))
    };
    let begin_at = if begin == WHOLE_SHAPE { free([right, top, left, bottom], held(end)) } else { held(begin) }?;
    let end_at = if end == WHOLE_SHAPE { free([top, right, bottom, left], Some(begin_at)) } else { held(end) }?;
    Some(ends.iter().map(|end| (end.which, if end.which == Which::Begin { begin_at } else { end_at })).collect())
}

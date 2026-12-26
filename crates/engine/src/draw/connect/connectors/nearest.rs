//! The connection points two shapes have nearest each other: what DiaCraft names for a connector it makes itself.
//!
//! An end that a person or a program leaves without a point is glued to the whole of its shape (`docs/commands/connectors.md`). An org
//! chart's lines, a topic's line and the lines of a template's picture stand at points all the same, and they name them: [`facing_ends`] and
//! [`facing_end`] say which. An org chart's layout, which glues its connectors again ([`super::reglue_all`]), picks among the same points.

use std::collections::HashSet;

use diacraft_doc::{Document, SheetRef};

use super::{Anchor, End, EndGlue, TO_PART_BASE, Which, point_anchors, shape_anchors};
use crate::draw::read::Reader;
use crate::draw::route::{P, distance_squared};
use crate::draw::{Problem, require_shape};

/// The nearest pair, one from each list: the first of equals. Two ends on one shape do not take the same point while there is a choice.
pub(super) fn nearest_pair(a: &[Anchor], b: &[Anchor]) -> Option<(Anchor, Anchor)> {
    let mut best: Option<(f64, Anchor, Anchor)> = None;
    for pa in a {
        for pb in b {
            if pa.glue.is_some() && pa.glue == pb.glue && (a.len() > 1 || b.len() > 1) {
                continue;
            }
            let d = distance_squared(pa.at, pb.at);
            if best.is_none_or(|(least, _, _)| d < least) {
                best = Some((d, *pa, *pb));
            }
        }
    }
    best.map(|(_, x, y)| (x, y))
}

/// The point an end takes for `chosen`, the nearest: a point another connector holds is given up for the free point of `among` on the same side of the shape (the same way out) that is
/// nearest `toward`, when there is one. Two connectors between the same shapes then leave by different points, side by side, and do not run on top of each other. With none free on
/// that side the nearest stays, shared.
pub(super) fn spread(chosen: Anchor, among: &[Anchor], toward: P) -> Anchor {
    if !chosen.taken {
        return chosen;
    }
    let Some(side) = chosen.side else { return chosen };
    let mut best: Option<(f64, Anchor)> = None;
    for a in among.iter().filter(|a| !a.taken && a.side == Some(side)) {
        let d = distance_squared(a.at, toward);
        if best.is_none_or(|(least, _)| d < least) {
            best = Some((d, *a));
        }
    }
    best.map_or(chosen, |(_, a)| a)
}

/// The connection points of shape `id` that a connector other than `except` is glued to.
fn taken_points(doc: &Document, page: u32, id: u32, except: Option<u32>) -> HashSet<u32> {
    let Some(p) = doc.page(page) else { return HashSet::new() };
    p.connects.iter().filter(|c| c.to_sheet == id && Some(c.from_sheet) != except).filter_map(|c| c.to_part?.checked_sub(TO_PART_BASE)).collect()
}

/// The connection points of shape `id`, each marked when a connector other than `except` holds it. A shape that has none is one place, facing `other`.
fn places(reader: &Reader<'_>, page: u32, id: u32, other: &End, except: Option<u32>) -> Result<Vec<Anchor>, Problem> {
    let at = reader.find(page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
    let mut points = point_anchors(reader, (id, &at), &reader.connection_points(&at));
    if points.is_empty() {
        return shape_anchors(reader, page, (id, &at), None, other, except);
    }
    let taken = taken_points(reader.doc(), page, id, except);
    for point in &mut points {
        point.taken = matches!(point.glue, Some(EndGlue::Point { index, .. }) if taken.contains(&index));
    }
    Ok(points)
}

/// The end at `anchor` of shape `id`: its connection point by number, or none named where the shape has none.
fn named(id: u32, anchor: &Anchor) -> End {
    let point = match anchor.glue {
        Some(EndGlue::Point { index, .. }) if anchor.new_row.is_none() => Some(index),
        _ => None,
    };
    End::Shape { id, point }
}

/// The begin and the end of a connector from shape `from` to shape `to` of `page`, each naming the connection point of the pair with the least distance between them, one point of each
/// shape. A point another connector holds is given up for a free one on the same side. A shape with no connection point names none.
pub fn facing_ends(doc: &Document, page: u32, from: u32, to: u32) -> Result<(End, End), Problem> {
    let reader = Reader::new(doc);
    let whole = |id: u32| End::Shape { id, point: None };
    let (a, b) = (places(&reader, page, from, &whole(to), None)?, places(&reader, page, to, &whole(from), None)?);
    let (begin, end) = nearest_pair(&a, &b).ok_or_else(|| Problem::failed("no pair of connection points to join"))?;
    let begin = spread(begin, &a, end.at);
    let end = spread(end, &b, begin.at);
    Ok((named(from, &begin), named(to, &end)))
}

/// The end `which` of connector `connector` at shape `to` of `page`: the connection point nearest the connector's other end, as [`facing_ends`] names one.
pub fn facing_end(doc: &Document, page: u32, connector: u32, which: Which, to: u32) -> Result<End, Problem> {
    let sheet = SheetRef::Shape(require_shape(doc, page, connector)?);
    let reader = Reader::new(doc);
    let (x, y) = match which {
        Which::Begin => ("EndX", "EndY"),
        Which::End => ("BeginX", "BeginY"),
    };
    let other = (reader.number(&sheet, x), reader.number(&sheet, y));
    let among = places(&reader, page, to, &End::Point { x: other.0, y: other.1 }, Some(connector))?;
    let near = [Anchor { glue: None, at: other, side: None, taken: false, new_row: None }];
    let (nearest, _) = nearest_pair(&among, &near).ok_or_else(|| Problem::failed("no connection point to glue to"))?;
    Ok(named(to, &spread(nearest, &among, other)))
}

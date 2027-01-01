//! An end let go at a place of a shape that may have no connection point there: on the path of a connector or a line, and on the edge of any other shape.
//! The point is found, or added with the end.

mod end_boxes;
mod let_go;
mod new_row;

pub use end_boxes::EndBoxes;
pub use let_go::LetGo;
pub(super) use new_row::NewRow;

use diacraft_doc::{Document, ShapeRef};
pub(crate) use end_boxes::connector_end;

use super::{Anchor, End, EndGlue};
use crate::draw::conn_points::edge_place::EdgePlace;
use crate::draw::conn_points::numbers::close_up;
use crate::draw::conn_refs::ScanWork;
use crate::draw::connector_glue::{SAME_POINT, point_at, spot, takes_places};
use crate::draw::read::Reader;
use crate::draw::route::{P, distance};
use crate::draw::{Problem, one_point, require_shape, units_per_inch};

/// The one anchor of a place on shape `shape.0`, at `shape.1`, nearest `toward`: the connection point it has there, or the row to be added for it. A connector or a line has the place on
/// its path ([`spot`]), and with nothing to face the middle of it; any other shape has it on its edge ([`EdgePlace`]). The middle handle of a side of the box is a place too, where neither
/// passes there.
pub(super) fn anchors(
    reader: &Reader<'_>,
    page: u32,
    (id, at): (u32, &ShapeRef),
    toward: Option<P>,
    except: Option<u32>,
) -> Result<Vec<Anchor>, Problem> {
    let on_box = |place: EdgePlace| (place.at, place.point, NewRow::OnBox);
    let (place, index, row) = match toward.filter(|_| !takes_places(reader, at)) {
        Some(toward) => on_box(EdgePlace::on(reader, page, id, at, toward)?),
        None => {
            let spot = spot(reader, page, id, at, toward, except)?;
            let handle = toward.and_then(|toward| EdgePlace::side_middle(reader, page, at, toward));
            let off_path = handle.filter(|handle| distance(handle.at, spot.at) > SAME_POINT * reader.units_per_inch(page));
            off_path.map_or((spot.at, spot.index, NewRow::OnPath(spot.local)), on_box)
        }
    };
    // The index of a row that is not there yet is made when it is added ([`with_row`]).
    let glue = Some(EndGlue::Point { shape: id, index: index.unwrap_or(u32::MAX) });
    Ok(vec![Anchor { glue, at: place, side: None, taken: false, new_row: index.is_none().then_some(row) }])
}

/// The anchor with its row added, when it is for a place that had none ([`Anchor::new_row`]): the row is appended to the shape's own `Connection` section (or a point within a millionth
/// of an inch is taken) and the glue names it.
pub(super) fn with_row(doc: &mut Document, page: u32, anchor: Anchor) -> Result<Anchor, Problem> {
    let (Some(row), Some(EndGlue::Point { shape, .. })) = (anchor.new_row, anchor.glue) else { return Ok(anchor) };
    let index = match row {
        NewRow::OnPath(local) => point_at(doc, page, shape, anchor.at, local)?,
        NewRow::OnBox => {
            let at = require_shape(doc, page, shape)?;
            let made = EdgePlace::on(&Reader::new(doc), page, shape, &at, anchor.at)?.made();
            made.come(doc, page, shape, anchor.at)?
        }
    };
    Ok(Anchor { glue: Some(EndGlue::Point { shape, index }), new_row: None, ..anchor })
}

/// Both anchors of a new connector with their rows added ([`with_row`]). The points of a shape of an earlier drawing that have a gap are numbered again before a row
/// comes to it, and an anchor that names a point of that shape takes the point's new number.
pub(super) fn with_rows(doc: &mut Document, page: u32, mut begin: Anchor, mut end: Anchor) -> Result<(Anchor, Anchor), Problem> {
    let coming = [begin, end].map(|anchor| match (anchor.new_row, anchor.glue) {
        (Some(_), Some(EndGlue::Point { shape, .. })) => Some(shape),
        _ => None,
    });
    for shape in coming.into_iter().flatten() {
        let at = require_shape(doc, page, shape)?;
        let Some(numbering) = close_up(doc, page, &at, &mut ScanWork::new())? else { continue };
        for anchor in [&mut begin, &mut end] {
            if let Some(EndGlue::Point { shape: to, index }) = &mut anchor.glue
                && *to == shape
            {
                *index = numbering.number(*index).unwrap_or(*index);
            }
        }
    }
    Ok((with_row(doc, page, begin)?, with_row(doc, page, end)?))
}

/// Refuses, in words, a new connector whose two ends came to one connection point, when `from` or `to` named a place and not the point.
pub(super) fn apart(from: &End, to: &End, begin: &Anchor, end: &Anchor) -> Result<(), Problem> {
    let by_place = [from, to].iter().any(|end| matches!(end, End::Along { .. }));
    match (named(begin), named(end)) {
        (Some(begin), Some(end)) if by_place => one_point::new_connector(&begin, &end),
        _ => Ok(()),
    }
}

/// The connection point `anchor` is glued to, as an end names it: `None` for an end glued to none.
pub(super) fn named(anchor: &Anchor) -> Option<End> {
    match anchor.glue {
        Some(EndGlue::Point { shape, index }) => Some(End::Shape { id: shape, point: Some(index) }),
        _ => None,
    }
}

/// The vertex of the path of shape `shape` of `page` nearest `toward` and within `reach` of it, in paper inches: what a window looks for near the end of a line.
pub fn vertex_near(doc: &Document, page: u32, shape: u32, toward: P, reach: f64) -> Option<P> {
    let (k, reader) = (units_per_inch(doc, page), Reader::new(doc));
    let vertex = EdgePlace::vertex(&reader, shape, &reader.find(page, shape)?, (toward.0 * k, toward.1 * k), reach * k).ok().flatten()?;
    Some((vertex.0 / k, vertex.1 / k))
}

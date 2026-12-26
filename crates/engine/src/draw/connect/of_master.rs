//! The ends of a connector that a drop made (**Connector tool uses the selected master**): each goes where `connector.add` puts it, and is asked
//! and glued as a `connector.reconnect` of it is.

use diacraft_doc::Document;

use super::connectors::{connector_info, reconnect_connector};
use super::one_point;
use crate::draw::{ConnectorInfo, End, Problem, Which, shape_corners};
use crate::solutions::process::flow_gate;
use crate::stencil::hooks::pipe_glued;

/// The place on the page, in drawing units, halfway between the two ends: where the connector is dropped before its ends are put.
pub(crate) fn halfway(doc: &Document, page: u32, from: &End, to: &End) -> (f64, f64) {
    let [(x, y), (to_x, to_y)] = [from, to].map(|end| place_of(doc, page, end));
    ((x + to_x) / 2.0, (y + to_y) / 2.0)
}

/// Where `end` is: the place it is let go, or the middle of the shape it names (0, 0 for a shape that is not there, which the glue then refuses).
fn place_of(doc: &Document, page: u32, end: &End) -> (f64, f64) {
    match *end {
        End::Point { x, y } | End::Along { x, y, .. } => (x, y),
        End::Shape { id, .. } => shape_corners(doc, page, id).map_or((0.0, 0.0), |corners| {
            let (x, y) = corners.iter().fold((0.0, 0.0), |sum, corner| (sum.0 + corner.0, sum.1 + corner.1));
            (x / 4.0, y / 4.0)
        }),
    }
}

/// The shape `end` is glued to; `None` for a place on the paper.
fn glued_shape(end: &End) -> Option<u32> {
    match *end {
        End::Shape { id, .. } | End::Along { id, .. } => Some(id),
        End::Point { .. } => None,
    }
}

/// Puts the two ends of the connector `id` of page `page` at `from` and `to`. `check` is whether a flow that BPMN forbids is refused. → what the connector is glued to, and what is to be
/// noted.
pub(crate) fn join_ends(doc: &mut Document, page: u32, id: u32, from: &End, to: &End, check: bool) -> Result<(ConnectorInfo, Vec<String>), Problem> {
    let mut notes = Vec::new();
    for (which, target) in [(Which::Begin, from), (Which::End, to)] {
        one_point::moved_end(doc, page, id, which, target)?;
        notes.extend(flow_gate::moved_end(doc, page, id, which, glued_shape(target), check)?);
        reconnect_connector(doc, page, id, which, target)?;
        notes.extend(pipe_glued(doc, page, id, which)?);
    }
    Ok((connector_info(doc, page, id), notes))
}

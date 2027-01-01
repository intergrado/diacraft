//! The own points of the flows of a page, half way along each, and the ends of other connectors that are glued to them.
//!
//! On a page that DiaCraft lays out the glue is made once the flows have their routes (`arrange`).
//!
//! The master of a flow has the point in the middle of the line between the flow's ends, which is off a path with corners. So a flow that something stands on holds it on its path by a
//! formula: whatever way the flow is routed, the point is on it, and what is glued to the point goes with it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::model::{End, Page, Point};
use diacraft_doc::{CellAddr, Connect, Shape};

use super::links::{Ends, half, places};
use crate::draw::flow_point::{OWN_POINT, cells_on_path, own_cell};
use crate::draw::{EndGlue, Which};
use crate::graphpage::cells::put;
use crate::graphpage::parted::parted;
use crate::graphpage::path::Frame;

/// The own point of a flow: the `ID` of the connector, and where the point is on the page before the flow is routed.
#[derive(Clone, Copy, Debug)]
pub(super) struct FlowPoint {
    pub(super) flow: u32,
    pub(super) at: Point,
}

/// The own points of the flows of `page` that something is glued to, by the place of the flow in the page's list. `ids` are the `ID`s that the connectors get.
pub(super) fn find(page: &Page, ends: &Ends<'_>, ids: &[u32]) -> HashMap<usize, FlowPoint> {
    let flow_of = |end: End| if let End::Flow(flow) = end { Some(flow) } else { None };
    let ends_on = page.links.iter().flat_map(|link| [link.from, link.to]).filter_map(flow_of);
    let with_envelopes = page.links.iter().enumerate().filter(|(_, link)| link.envelope.is_some()).map(|(flow, _)| flow);
    // Many may stand on one flow, whose path is followed once.
    let stood_on: HashSet<usize> = ends_on.chain(with_envelopes).collect();
    let point = |flow: usize| {
        let (link, id) = page.links.get(flow).zip(ids.get(flow))?;
        let path = parted(&link.path);
        let (from, to) = places(link, &path, [link.from, link.to].map(|end| ends.shape(end).map(|(_, frame)| frame)));
        let at = if path.is_empty() { half(&[from, to]) } else { half(&path) };
        Some((flow, FlowPoint { flow: *id, at: at? }))
    };
    stood_on.into_iter().filter_map(point).collect()
}

/// Holds the own point of the flow `shape`, which runs from `from` to `to`, half way along its path, where `at` is on the page now. A line may come to it from any side, as to a point that a
/// person adds on a connector.
pub(super) fn hold(shape: &mut Shape, (from, to): (Point, Point), at: Point) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (addr, cell) in cells_on_path(Frame::between(from, to).local(at)) {
        // A sheet made for this file takes the row, which its master has.
        let _ = sheet.set_cell(&addr, cell);
    }
}

/// The cells that say where the own point of a flow is.
pub(super) fn cells() -> [CellAddr; 2] {
    ["X", "Y"].map(own_cell)
}

/// Glues the end `end` of the connector `shape` to the own point of the flow `point`. → the `Connect` row of the end.
pub(super) fn on_flow(shape: &mut Shape, end: Which, point: &FlowPoint) -> Connect {
    let (cells, row) = EndGlue::Point { shape: point.flow, index: OWN_POINT }.on_end(shape.id, end, point.at);
    let sheet = Arc::make_mut(&mut shape.sheet);
    cells.into_iter().for_each(|(name, cell)| put(sheet, name, cell));
    row
}

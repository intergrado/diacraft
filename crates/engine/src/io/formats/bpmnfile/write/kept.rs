//! The ids that the drawing keeps from an opened file, each with what has it. Which of two that are alike stays, and which of them can stand in a file at all, is for
//! [`diacraft_bpmn::write::Ids`], which has them in the order of [`diacraft_bpmn::write::first_holder`].

use diacraft_bpmn::write::model::{Key, Text};
use diacraft_doc::SheetRef;

use super::page_read::PageRead;
use super::shape_words::ShapeWords;
use crate::bpmnfile::user_rows;
use crate::draw::Reader;

/// The row of an element, a pool, a lane or a flow that keeps its id.
const ID: &str = "BpmnId";

/// Every id kept by the drawing, by the pages `reads` and by their elements, pools, lanes and flows, in no order.
pub(super) fn ids<'p, 'd: 'p>(reader: &Reader<'d>, reads: impl Iterator<Item = &'p PageRead<'d>>) -> Vec<(Key, Text)> {
    let mut kept = Vec::new();
    let mut keep = |key: Key, id: Option<String>| kept.extend(id.map(|id| (key, Text::from(id))));
    keep(Key::Definitions, user_rows::definitions_id(reader));
    for read in reads {
        let page = read.on.id;
        let sheet = SheetRef::Page(page);
        keep(Key::Collaboration(page), user_rows::collaboration_id(reader, &sheet));
        keep(Key::Diagram(page), user_rows::diagram_id(reader, &sheet));
        keep(Key::PageProcess(page), user_rows::process_id(reader, &sheet));

        let graph = &read.graph;
        for pool in &graph.pools {
            let id = read.at(pool.shape).and_then(|at| user_rows::process_id(reader, &SheetRef::Shape(at.clone())));
            keep(Key::PoolProcess { page, shape: pool.shape }, id);
        }
        let elements = graph.elements.iter().map(|element| element.shape);
        let holders = graph.pools.iter().map(|pool| pool.shape).chain(graph.lanes.iter().map(|lane| lane.shape));
        for shape in elements.chain(holders).chain(graph.flows.iter().map(|flow| flow.shape)) {
            let id = read.at(shape).map(|at| ShapeWords::new(reader, at).row(ID)).filter(|id| !id.is_empty());
            keep(Key::Shape { page, shape }, id);
        }
    }
    kept
}

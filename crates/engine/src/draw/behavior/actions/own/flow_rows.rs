//! The menu rows that a BPMN flow has whatever drew it. A connector that the Connector tool or AutoConnect drew as a flow has no master to declare a
//! row, and one of a file may have another program's master: both have the rows that the Sequence Flow declares.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{RowBehaviour, declaration};
use crate::draw::Reader;
use crate::solutions::process::graph::is_flow;
use crate::stencil::find_master;

/// The master whose rows a flow has.
const SEQUENCE_FLOW: &str = "bpmn.sequence-flow";

/// The rows of the shape at `at`: none for a shape that is no connector, and for one that says no kind of flow.
pub(super) fn rows_of(doc: &Document, at: &ShapeRef) -> Vec<RowBehaviour> {
    let reader = Reader::new(doc);
    if !reader.is_one_d(&SheetRef::Shape(at.clone())) || !is_flow(&reader, at) {
        return Vec::new();
    }
    find_master(SEQUENCE_FLOW).map_or_else(Vec::new, |spec| declaration(spec).0)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/behavior/actions/own/flow_rows/tests.rs"]
mod tests;

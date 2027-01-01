//! **The words of a routed master**: a block as large as they are. A label of a routed connector has the lines that a person typed, and no word is cut, on a line of any length.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, Value};

use crate::stencil::{MasterSpec, put};

/// The least width of the block in letter sizes: what the empty block of the signal and pipe lines reads, and of the other routed masters.
const LINE_LETTERS: u8 = 8;
const LETTERS: u8 = 5;

/// The stencils whose routed lines have the wider empty block.
const WIDE: [&str; 2] = ["pe-instruments.", "pe-pipelines."];

/// The masters whose words stood at a fixed length under the begin, which is the middle of the route only where the master is dropped: they stand at the middle of the connector.
const FIXED_PLACES: [&str; 3] = ["drill-down.pivot-connector", "tqm.dynamic-connector", "work-flow-diagram.dynamic-connector"];

/// Gives the master of a routed connector the one text block. → whether it did: a figure along a line that nobody routes, and a connector that a route does not lay, keep the block they have.
pub(in crate::stencil) fn apply(spec: &MasterSpec, shape: &mut Shape) -> bool {
    if !spec.is_connector() || spec.is_fixed_1d() || is_straight(shape) {
        return false;
    }
    let letters = if WIDE.iter().any(|stencil| spec.id.starts_with(stencil)) { LINE_LETTERS } else { LETTERS };
    let width = format!("MAX(TEXTWIDTH(TheText),{letters}*Char.Size)");
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    let mut write = |name: &str, formula: &str| put(cells, name, Cell::with_formula(formula, None).with_unit("IN"));
    write("TxtWidth", &width);
    write("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)");
    write("TxtLocPinX", "TxtWidth*0.5");
    // No master holds its words at the top or the bottom of its block, so they stand about its middle.
    write("TxtLocPinY", "TxtHeight*0.5");
    if FIXED_PLACES.contains(&spec.id) {
        write("TxtPinX", "Width*0.5");
        write("TxtPinY", "Height*0.5");
    }
    true
}

/// Whether the master says that no route is laid over its connector (`ShapeRouteStyle` 16).
fn is_straight(shape: &Shape) -> bool {
    shape.sheet.cell("ShapeRouteStyle").and_then(|cell| cell.value.as_ref().and_then(Value::number)) == Some(16.0)
}

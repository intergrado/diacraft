//! The text handle of the three events (M8): the yellow handle at which the name of an event hangs. A drag of it moves the name, and an event of a file may be glued
//! to an activity by it. The top of the name stays on the lower edge of the figure while the handle stands free: the block turns about the place of the handle, a little under its top.

use std::sync::Arc;

use diacraft_doc::handle_glue::HANDLE_CELL;
use diacraft_doc::{Cell, CellAddr, Shape};

use super::{annotation, fixed_code, name_block, name_inside, name_level};
use crate::draw::attached::handle;
use crate::stencil::build::{put_cell, put_shape_cell};
use crate::stencil::number_text;

/// The masters that have the handle.
const EVENTS: [&str; 3] = ["bpmn.start-event", "bpmn.intermediate-event", "bpmn.end-event"];

/// The place of the name among the members.
const LABEL: usize = 5;

/// Writes what the tables have no words for on a master of the stencil: the text handle of an event, and the figure of the Text Annotation.
pub(in crate::stencil) fn finish(id: &str, shape: &mut Shape) {
    annotation::finish(id, shape);
    name_block::finish(id, shape);
    name_inside::finish(id, shape);
    name_level::finish(id, shape);
    fixed_code::finish(id, shape);
    if EVENTS.contains(&id) {
        for (name, cell) in handle::cells() {
            put_shape_cell(shape, &handle::addr(name), cell);
        }
        name_at_handle(shape);
    }
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

/// Hangs the text block of the figure, and that of the member that holds the name, at the handle. The block turns about the point of it that the handle stands at, so that its top is on the
/// lower edge of the figure while the handle stands free ([`handle::AT`] is below it), and moves with the handle. A move of the block with the Text Block tool writes through to the handle
/// (`SETATREF`), so that the two never part.
fn name_at_handle(shape: &mut Shape) {
    let below = number_text(handle::AT.1);
    let cells = |sheet: &str| {
        [
            ("TxtPinX", formula(&format!("SETATREF({sheet}{HANDLE_CELL})"))),
            ("TxtPinY", formula(&format!("SETATREF({sheet}{HANDLE_CELL}.Y)"))),
            ("TxtLocPinY", formula(&format!("TxtHeight+Height*{below}"))),
        ]
    };
    for (name, cell) in cells("") {
        put_shape_cell(shape, &CellAddr::direct(name), cell);
    }
    let Some(label) = shape.children.get_mut(LABEL) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(label).sheet);
    for (name, cell) in cells("Sheet.5!") {
        put_cell(sheet, &CellAddr::direct(name), cell);
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/bpmn/text_handle/tests.rs"]
mod tests;

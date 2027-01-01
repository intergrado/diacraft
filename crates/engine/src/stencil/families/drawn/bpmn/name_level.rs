//! **The words of a task, an event, a sub-process, a data object, a data store, a message and a group stay level on the page** when the shape is turned (M6
//!): the block turns back by the shape's angle. A flipped shape turns it the other way. A gateway's words and a text annotation's turn with it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape};

use crate::stencil::build::{put_cell, put_shape_cell};

/// The masters whose words stay level.
const LEVEL: [&str; 11] = [
    "bpmn.task",
    "bpmn.sub-process",
    "bpmn.call-activity",
    "bpmn.start-event",
    "bpmn.intermediate-event",
    "bpmn.end-event",
    "bpmn.data-object",
    "bpmn.expanded-sub-process",
    "bpmn.data-store",
    "bpmn.message",
    "bpmn.group",
];

/// The cell of the angle of a block that keeps the words level, on a shape that reads the group's cells with the prefix `of`.
fn level(of: &str) -> Cell {
    Cell::with_formula(&format!("IF(BITXOR({of}FlipX,{of}FlipY),{of}Angle,-{of}Angle)"), None).with_unit("DEG")
}

/// Keeps level the words of the master `id`: on the shape and, for a group, on the member that holds them.
pub(super) fn finish(id: &str, shape: &mut Shape) {
    if !LEVEL.contains(&id) {
        return;
    }
    let angle = CellAddr::direct("TxtAngle");
    put_shape_cell(shape, &angle, level(""));
    // A master of one shape has no member.
    let Some(label) = shape.children.len().checked_sub(1).and_then(|last| shape.children.get_mut(last)) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(label).sheet);
    put_cell(sheet, &angle, level("Sheet.5!"));
}

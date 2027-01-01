//! **The name of an activity stands in the block of the group** (M6 and M6): the member that holds it has the group's place and size (its frame is the
//! whole figure) and the group's four margins, so that words typed on the shape stand where the group's block is.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape};

use crate::stencil::build::put_cell;

/// The masters whose name stands inside the figure.
const ACTIVITIES: [&str; 3] = ["bpmn.task", "bpmn.sub-process", "bpmn.call-activity"];

const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// Gives the member that holds the name of the master `id` the margins of the group.
pub(super) fn finish(id: &str, shape: &mut Shape) {
    if !ACTIVITIES.contains(&id) {
        return;
    }
    let margins: Vec<(&str, Cell)> = MARGINS.into_iter().filter_map(|name| Some((name, shape.sheet.cell(name)?.clone()))).collect();
    let Some(label) = shape.children.len().checked_sub(1).and_then(|last| shape.children.get_mut(last)) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(label).sheet);
    for (name, cell) in margins {
        put_cell(sheet, &CellAddr::direct(name), cell);
    }
}

//! **The activities ignore the connection points when a flow is routed** (`ShapeFixedCode` 32): the group's own cell, beside any other flag
//! of the cell.

use diacraft_doc::{CellAddr, Shape, Value};

use crate::stencil::build::put_shape_cell;
use crate::stencil::plain;

/// The masters that have it.
const ACTIVITIES: [&str; 4] = ["bpmn.task", "bpmn.sub-process", "bpmn.call-activity", "bpmn.expanded-sub-process"];

/// The flag of `ShapeFixedCode` that says to ignore the connection points.
const IGNORE_POINTS: f64 = 32.0;

/// Gives the master `id` the flag.
pub(super) fn finish(id: &str, shape: &mut Shape) {
    if !ACTIVITIES.contains(&id) {
        return;
    }
    let held = shape.sheet.cell("ShapeFixedCode").and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or(0.0);
    // The flags are bits, and the one of the flag is set where it is not.
    let has_it = (held / IGNORE_POINTS).floor() % 2.0 >= 1.0;
    put_shape_cell(shape, &CellAddr::direct("ShapeFixedCode"), plain(if has_it { held } else { held + IGNORE_POINTS }));
}

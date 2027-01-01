//! What a `THEMEVAL` call reads in the root style where the theme part has nothing to give: with no theme selected, and for the cells no theme part answers.

use diacraft_doc::{CellAddr, SheetRef};

use crate::eval::Evaluator;
use crate::eval::values::value::{CellError, Value};
use crate::theme::names::{mapped_root_cell, other_host_cell};

/// A property that is no colour of the table: the root style's cell that the name maps to (`ConnectorWeight` is `LineWeight`,
/// `ConnectorBeginSize` is `BeginArrowSize`, `ShadowXOffset` is `ShapeShdwOffsetX`, `LatinFont` is the `Font` of the first `Character` row, `AsianFont` its
/// `AsianFont`, `FillStop2Position` the `GradientStopPosition` of the second `FillGradient` row). A name the table lacks is `#VALUE!`, and the
/// cell that is not in the root is the cell's own default.
pub(crate) fn named(ev: &mut Evaluator<'_, '_>, name: &str) -> Value {
    let Some(addr) = mapped_root_cell(name) else { return Value::Error(CellError::Value) };
    ev.read_cell(&SheetRef::Style(0), &addr).view.clone()
}

/// A call that names no property, in a cell of the table that no theme part answers (`AsianFont`, `ComplexScriptFont`, `UseGroupGradient`): the root's cell of
/// the same name, in the first `Character` row for a row cell. A root that holds none gives no value, `#N/A`.
pub(crate) fn other_host(ev: &mut Evaluator<'_, '_>, addr: &CellAddr) -> Value {
    let root = ev.read_cell(&SheetRef::Style(0), &other_host_cell(addr));
    if root.found { root.view.clone() } else { Value::Error(CellError::Na) }
}

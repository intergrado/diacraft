//! What makes an alternative fragment a list that DiaCraft lays out.

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use crate::stencil::build::put_shape_cell as put;
use crate::stencil::family_general::figure::mm;

/// The height of an alternative fragment's header, in millimetres of the master's paper: what its height on drop, 56.21 mm, leaves over its two 25 mm operands (M5; M4 reads 0.244 in).
const ALTERNATIVE_HEADER_MM: f64 = 6.21;

/// What an alternative fragment holds to be a list DiaCraft lays out: `User.HdrHgt`, the header its operands stand under, and the tip of its Resize list handle (M8).
pub(super) fn finish(shape: &mut Shape) {
    let header = Cell::with_formula(&mm(ALTERNATIVE_HEADER_MM), None).with_unit("MM");
    put(shape, &CellAddr::in_row("User", None, RowKey::name("HdrHgt"), "Value"), header);
    let tip = Cell::constant(Value::from_text("Resize list")).with_unit("STR");
    put(shape, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Prompt"), tip);
}

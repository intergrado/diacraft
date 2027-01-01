//! The text handle of an event, `Controls.Row_1`, as the masters of the BPMN stencil have it (M8): the yellow handle at which the name of the event hangs.

use diacraft_doc::handle_glue::{HANDLE_CELL, HANDLE_ROW};
use diacraft_doc::{Cell, CellAddr, Counted, RowKey, Value};

use crate::stencil::{number_text, plain};

/// Where the handle of an event stands that is attached to nothing, as shares of the size.
pub(crate) const AT: (f64, f64) = (0.5, -0.302);

/// The tip of the handle, and how it follows a size change.
const TIP: &str = "Reposition Text";
const X_BEHAVIOUR: f64 = 2.0;
const Y_BEHAVIOUR: f64 = 7.0;

/// The address of a cell of the handle.
pub(crate) fn addr(cell: &str) -> CellAddr {
    CellAddr::in_row("Control", None, RowKey::name(HANDLE_ROW), cell)
}

/// The cells of the handle of an event that is attached to nothing. Its anchor is the handle itself.
pub(crate) fn cells() -> [(&'static str, Cell); 8] {
    [
        ("X", standing("Width", AT.0)),
        ("Y", standing("Height", AT.1)),
        ("XDyn", formula(HANDLE_CELL)),
        ("YDyn", formula(&format!("{HANDLE_CELL}.Y"))),
        ("XCon", plain(X_BEHAVIOUR)),
        ("YCon", plain(Y_BEHAVIOUR)),
        ("CanGlue", plain(1.0).with_unit("BOOL")),
        ("Prompt", Cell::constant(Value::from_text(TIP)).with_unit("STR")),
    ]
}

/// Gives the handle of the event whose own sheet is `sheet` the place it has while the event is attached to nothing: the one its master gives it, or the same place in cells of its own where no
/// master `inherits` it one (an event of a file whose master has no such handle).
pub(super) fn free(sheet: &mut Counted<'_>, inherits: bool) {
    for (name, cell) in cells().into_iter().take(2) {
        sheet.remove_cell(&addr(name));
        if !inherits {
            // A sheet that is as large as one may be keeps no handle of its own.
            let _full = sheet.set_cell(&addr(name), cell);
        }
    }
}

fn standing(size: &str, share: f64) -> Cell {
    formula(&format!("{size}*{}", number_text(share)))
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

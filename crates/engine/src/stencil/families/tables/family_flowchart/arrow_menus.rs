//! **The poly-lines of Arrow Shapes**: Multi-Line, Multi-Arrow and 2D Multi-Line are one shape in three forms, which `User.DrawType`
//! names: 1 a thin line, 2 a band and 3 a filled arrow, straight while `User.SegmentType` is 1 and a smooth curve while it is 2. The rows of the menu set those cells and the number of points; the
//! figure (`outlines.rs`), the handles that are seen and the rows that are shown follow from them by formulas.

mod outlines;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape};

use crate::stencil::MasterSpec;
use crate::stencil::build::put_cell;

/// The masters that this module finishes.
const MASTERS: [&str; 3] = ["arrows.multi-line", "arrows.multi-arrow", "arrows.multi-line-2d"];

/// Whether a drop of `spec` is filled: the two that drop as broad figures.
pub(in crate::stencil) fn drops_filled(spec: &MasterSpec) -> bool {
    matches!(spec.id, "arrows.multi-arrow" | "arrows.multi-line-2d")
}

/// Writes the handle codes, the rows that are shown, the figure and the cells it reads on the master `spec`, if it is a poly-line.
pub(super) fn finish(spec: &MasterSpec, shape: &mut Shape) {
    if !MASTERS.contains(&spec.id) {
        return;
    }
    handles(shape);
    menu(shape);
    outlines::put_on(shape);
}

fn set(shape: &mut Shape, section: &str, row: &str, cell: &str, value: Cell) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put_cell(sheet, &CellAddr::in_row(section, None, RowKey::name(row), cell), value);
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

fn truth(text: &str) -> Cell {
    formula(text).with_unit("BOOL")
}

/// Which handles are seen (their `XCon`, 5 and up is hidden): those of the middle points in use, the two of the thickness on a broad figure and that of the head on the filled arrow.
fn handles(shape: &mut Shape) {
    for n in 1..=8 {
        set(shape, "Control", &format!("Row_{n}"), "XCon", formula(&format!("IF(User.VertexCount-2>={n},0,5)")));
    }
    for n in [9, 10] {
        set(shape, "Control", &format!("Row_{n}"), "XCon", formula("IF(OR(User.DrawType=2,User.DrawType=3),0,5)"));
    }
    set(shape, "Control", "Row_11", "XCon", formula("IF(User.DrawType=3,0,5)"));
}

/// The rows of the menu (M11): a row that would change nothing is not shown, so Change to Straight stands where Change to Curve was and of the three forms the one the shape has is left out.
/// Add Point is greyed at ten points and Remove Point at two.
fn menu(shape: &mut Shape) {
    let hidden = [
        ("Row_3", "User.SegmentType<>2"),
        ("Row_4", "User.SegmentType=2"),
        ("Row_5", "AND(User.DrawType<>2,User.DrawType<>3)"),
        ("Row_6", "User.DrawType=2"),
        ("Row_7", "User.DrawType=3"),
    ];
    for (row, when) in hidden {
        set(shape, "Actions", row, "Invisible", truth(when));
    }
    set(shape, "Actions", "Row_1", "Disabled", truth("User.VertexCount>=10"));
    set(shape, "Actions", "Row_2", "Disabled", truth("User.VertexCount<=2"));
    // With the thin line, Change to 1D Line is left out and Change to 2D Line begins the group.
    set(shape, "Actions", "Row_6", "BeginGroup", truth("AND(User.DrawType<>2,User.DrawType<>3)"));
}

/// A `User` row `name` that holds `cell`.
fn user(shape: &mut Shape, name: &str, cell: Cell) {
    set(shape, "User", name, "Value", cell);
}

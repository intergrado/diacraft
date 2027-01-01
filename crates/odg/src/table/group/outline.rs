//! The `Geometry` section of a member: points as shares of its box.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};

/// A section of the points `points`, each a move or a line to a point given as shares of the member's `Width` and `Height`. A section that is not filled says so by `NoFill`.
pub(super) fn outline(points: impl IntoIterator<Item = (bool, f64, f64)>, filled: bool) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    if !filled {
        section.cells.insert(CellName::new("NoFill"), Cell::constant(Value::number9(1.0)));
    }
    for (n, (moves, x, y)) in points.into_iter().enumerate() {
        let mut row = Row { ix: u32::try_from(n.saturating_add(1)).ok(), ..Row::default() };
        row.row_type = Some(Arc::from(if moves { "RelMoveTo" } else { "RelLineTo" }));
        row.cells.insert(CellName::new("X"), Cell::constant(Value::number9(x)));
        row.cells.insert(CellName::new("Y"), Cell::constant(Value::number9(y)));
        section.rows.push(Arc::new(row));
    }
    section
}

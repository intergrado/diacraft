//! The four connection points the reader gives every shape: the middles of its sides, in the order of DiaCraft's basic shapes.

use diacraft_doc::Sheet;

use crate::ext::connects::glue_way::{Pair, STANDARD, face_as_read, face_as_read_in};
use crate::write::elements::drawn_frame::is_backward;

/// Whether the sheet's `Connection` rows are DiaCraft's four side middles, whichever way they face: connectors name them by the numbers of the four.
/// A shape with a side below 0 has none: its sides are the other way round from the frame its element has.
pub(in crate::write::elements::shapes) fn standard_connection(sheet: &Sheet) -> bool {
    !is_backward(sheet) && sheet.sections.iter().find(|s| s.name.as_str() == "Connection").is_some_and(|section| standard_rows(&section.rows))
}

/// Whether the sheet's `Connection` rows are the four side middles **as the reader makes them** for a shape of its size, so that they come back as they are. The four of a drawing of DiaCraft 0.3.0 and
/// before face out of the shape, and ride in DiaCraft's data.
pub(in crate::write::elements::shapes) fn standard_comes_back(sheet: &Sheet) -> bool {
    standard_connection(sheet) && face_as_read(sheet)
}

/// The same of a line written as the outline it draws, whose box on the page has the size `size`: a read finds a shape with that box, whose four points face into it.
pub(in crate::write::elements::shapes) fn standard_comes_back_in(sheet: &Sheet, size: Pair) -> bool {
    standard_connection(sheet) && face_as_read_in(sheet, size)
}

/// Whether `rows` are DiaCraft's four side middles, in order, facing into the shape or out of it.
pub(in crate::write::elements::shapes) fn standard_rows(rows: &[std::sync::Arc<diacraft_doc::Row>]) -> bool {
    if rows.len() != 4 {
        return false;
    }
    let share = |row: &diacraft_doc::Row, cell: &str, axis: &str| -> Option<f64> {
        let c = row.cells.get(cell)?;
        match c.formula.text() {
            None => c.value.as_ref()?.number().filter(|n| *n == 0.0).map(|_| 0.0),
            Some(f) if f == axis => Some(1.0),
            Some(f) => f.strip_prefix(axis)?.strip_prefix('*')?.parse::<f64>().ok(),
        }
    };
    // The reader's rows hold the directions into the shape and `Type` 0 as well, and nothing else: rows that hold other
    // cells, or other directions, are not what the reader rebuilds. A row that says none of the three is the shares alone (the engine's new shapes):
    // the reader gives it the standard ones, which is what the model's silence means.
    let constant = |row: &diacraft_doc::Row, cell: &str, want: f64| {
        row.cells.get(cell).is_some_and(|c| {
            matches!(c.formula, diacraft_doc::FormulaSlot::Absent)
                && c.extra.is_none()
                && c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(want)
        })
    };
    rows.iter().zip(STANDARD).all(|(row, ((x, y), (dx, dy)))| {
        let faces = |sign: f64| {
            (!row.cells.contains_key("DirX") || constant(row, "DirX", sign * dx))
                && (!row.cells.contains_key("DirY") || constant(row, "DirY", sign * dy))
        };
        share(row, "X", "Width") == Some(x)
            && share(row, "Y", "Height") == Some(y)
            && (faces(1.0) || faces(-1.0))
            && (!row.cells.contains_key("Type") || constant(row, "Type", 0.0))
            && row.cells.keys().all(|name| matches!(name.as_str(), "X" | "Y" | "DirX" | "DirY" | "Type"))
    })
}

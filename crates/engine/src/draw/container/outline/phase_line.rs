//! The line of a phase that an older version drew: dashed, at the edge where the phase begins. Its outline is made again with a solid line at the far edge.

use diacraft_doc::{Cell, CellAddr, Counted, Sheet, Value};

use crate::draw::Problem;

/// How near a coordinate of a phase's line is to 0, or two are to one another, in drawing units.
const NEAR: f64 = 1.0e-9;

/// The dashed line pattern, which the look that older versions gave a phase held.
const DASHED: f64 = 2.0;

/// Whether the sheet's line lies at the edge where its phase begins: its first section of two points, the line, runs down the left side (both ends at `X` 0) or along the top (both at `Y`
/// `Height`, above 0).
pub(in super::super) fn draws_old_line(sheet: &Sheet) -> bool {
    let Some(line) = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.rows.len() == 2) else { return false };
    let at = |row: usize, cell: &str| line.rows.get(row).and_then(|r| r.cells.get(cell)).and_then(|c| c.value.as_ref()).and_then(Value::number);
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (at(0, "X"), at(1, "X"), at(0, "Y"), at(1, "Y")) else { return false };
    (x0.abs() <= NEAR && x1.abs() <= NEAR) || (y0 > NEAR && (y1 - y0).abs() <= NEAR)
}

/// Makes the line of a phase solid where its outline is the older one with the dashed line, before the outline is made again. A line a person has drawn otherwise stays.
pub(super) fn mend_dashed_line(counted: &mut Counted<'_>) -> Result<(), Problem> {
    let dashed = counted.sheet.cell("LinePattern").and_then(|c| c.value.as_ref()).and_then(Value::number).is_some_and(|n| (n - DASHED).abs() < 0.5);
    if dashed && draws_old_line(counted.sheet) {
        let value = Value::from_number(1.0).unwrap_or_else(|| Value::from_text("1"));
        counted.set_cell(&CellAddr::direct("LinePattern"), Cell::constant(value)).map_err(|e| Problem::failed(e.to_string()))?;
    }
    Ok(())
}

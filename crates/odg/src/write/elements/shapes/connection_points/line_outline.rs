//! Whether the outline of a two-ended shape is the plain line between its ends, which a `draw:line` says.

use std::sync::Arc;

use diacraft_doc::{FormulaSlot, Row, Section, Sheet, Value};

/// Whether the `Geometry` of a line is what the reader gives a `draw:line`: one section with a move to the origin and a line along the frame.
pub(in crate::write::elements::shapes) fn is_line_outline(sheet: &Sheet) -> bool {
    line_section(sheet).is_some_and(|section| section.cells.is_empty())
}

/// Whether the `Geometry` of a line is the plain line between its ends: the one the reader gives a `draw:line` ([`is_line_outline`]), with nothing said of its fill or with `NoFill` 1. **A straight line has nothing to
/// fill**, and a VSDX file says so of each one, since another program draws the arrowheads only then: the cell makes no figure of the line. The reader's own section for a connector with no path has the cell as well.
pub(in crate::write::elements::shapes) fn is_plain_line(sheet: &Sheet) -> bool {
    line_section(sheet).is_some_and(|section| {
        section.cells.iter().all(|(name, cell)| name.as_str() == "NoFill" && cell.value.as_ref().and_then(Value::number) == Some(1.0))
    })
}

/// The one `Geometry` section of the sheet, when its rows are a move to the origin and a line along the frame. What it says beside them is the caller's to look at.
fn line_section(sheet: &Sheet) -> Option<&Arc<Section>> {
    let mut sections = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let section = sections.next().filter(|section| section.ix == Some(0) && section.rows.len() == 2)?;
    if sections.next().is_some() {
        return None;
    }
    let number = |row: &Row, cell: &str| {
        row.cells.get(cell).and_then(|c| match c.formula {
            FormulaSlot::Absent => c.value.as_ref()?.number(),
            _ => None,
        })
    };
    let (a, b) = (section.rows.first()?, section.rows.get(1)?);
    let along = b.cells.get("X").and_then(|c| c.formula.text()) == Some("Width*1");
    let is_line = a.row_type.as_deref() == Some("MoveTo")
        && b.row_type.as_deref() == Some("LineTo")
        && number(a, "X") == Some(0.0)
        && number(a, "Y") == Some(0.0)
        && along
        && number(b, "Y") == Some(0.0)
        && a.cells.len() == 2
        && b.cells.len() == 2;
    is_line.then_some(section)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connection_points/line_outline/tests.rs"]
mod tests;

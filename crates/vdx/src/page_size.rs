//! The sides a page's sheet leaves out. A page with no width or height cannot be drawn out or saved in another
//! format, so the side of a new drawing's page stands in, as large as the sheet's scale makes it.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Sheet, Value};
use diacraft_sheetxml::Cx;

use crate::error::Error;
use crate::reader::Reader;

/// The two sides of a page, as its sheet names them.
const SIDES: [&str; 2] = ["PageWidth", "PageHeight"];

impl Reader<'_> {
    /// Gives `sheet`, a page's, each side it holds no value and no formula of its own for: the side of `blank`, the sheet of a new drawing's page,
    /// as a length of this drawing. A side that is written is kept as it is, and nothing is counted.
    pub(crate) fn fill_sides(&mut self, sheet: &mut Sheet, blank: &Sheet) -> Result<(), Error> {
        let scale = |name: &str| sheet.cell(name).and_then(number);
        let (drawing, page) = (scale("DrawingScale"), scale("PageScale"));
        for name in SIDES {
            if sheet.cell(name).is_some_and(is_written) {
                continue;
            }
            let Some(side) = blank.cell(name) else { continue };
            let Some(length) = number(side).and_then(|length| Value::from_number(scaled(length, drawing, page))) else { continue };
            // An element with no value is a cell all the same, and a second cell of its name is not taken.
            sheet.remove_cell(&CellAddr::direct(name));
            let written = [("V", length.text()), ("U", side.unit.as_deref().unwrap_or("IN"))];
            self.sheets.put_cell_attrs(&mut Cx::new(&mut self.quiet, ""), &mut sheet.cells, name, &written)?;
        }
        Ok(())
    }
}

/// `side`, a length on paper, as the length of a drawing that shows `drawing` units on `page` units of paper. A scale that is no finite number
/// above 0 counts as 1, and `side` stands where the length would be no finite number above 0.
pub(crate) fn scaled(side: f64, drawing: Option<f64>, page: Option<f64>) -> f64 {
    let usable = |scale: Option<f64>| scale.filter(|scale| scale.is_finite() && *scale > 0.0).unwrap_or(1.0);
    let length = side * (usable(drawing) / usable(page));
    if length.is_finite() && length > 0.0 { length } else { side }
}

/// The number a cell's value is, if it is one.
fn number(cell: &Cell) -> Option<f64> {
    cell.value.as_ref().and_then(Value::number)
}

/// Whether a cell says its side, by a value or by a formula of its own.
pub(crate) fn is_written(cell: &Cell) -> bool {
    cell.value.is_some() || matches!(cell.formula, FormulaSlot::Local(_))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/page_size/tests.rs"]
mod tests;

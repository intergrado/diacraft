//! A cell of a shape that holds neither a value nor a formula (`<Cell N="PinX"/>`), as the copy an `.odg` save writes holds it.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Shape, Sheet, SheetRef, Value};

use super::text_of_styles::takes_the_themes;
use super::{ARROW_CELLS, Flattener, Work, is_resolved};

/// What each cell of the look counts for when a shape has none, where that is not 0: the numbers the renderer draws by.
const COUNTS_FOR: [(&str, &str); 6] = [
    ("BeginArrowSize", "2"),
    ("EndArrowSize", "2"),
    ("FillForegnd", "#ffffff"),
    ("LineColor", "#000000"),
    ("LineWeight", "0.01"),
    ("VerticalAlign", "1"),
];

impl Flattener<'_, '_, '_> {
    /// **A cell that holds neither a value nor a formula hides what the shape would have without it**: the search for a formula ends at it (step 1), so the shape is drawn by
    /// the number that a cell of no shape counts for, and not by its master's. A copy that lacks the cell would take the master's again: the shape would lie in the master's place, or turn as it
    /// does. The copy holds that number as a constant, for each cell the copy says by what it resolves to ([`is_resolved`]) and holds none of yet; any other cell is carried as the shape holds it.
    /// A cell that hides nothing is left out. An end of a shape that is not 1-D and has no outline is left out as well: it draws nothing.
    pub(super) fn empty_cells(&self, shape: &Shape, at: &SheetRef, one_d: bool, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        let outlined = one_d || sheet.sections.iter().any(|section| section.name.as_str() == "Geometry");
        for (name, cell) in shape.sheet.cells.iter() {
            work.tick(1)?;
            let n = name.as_str();
            let holds = cell.value.is_some() || matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit);
            let undrawn = !outlined && ARROW_CELLS.iter().any(|(arrow, size)| n == *arrow || n == *size);
            if holds || undrawn || !is_resolved(n, &shape.sheet.cells, one_d) || sheet.cells.contains_key(name) {
                continue;
            }
            let hidden = self.look.res.resolve_inherited(at, &CellAddr::direct(n));
            if hidden.is_some_and(|under| under.value.cell.is_some() || under.formula.cell.is_some()) {
                let counts_for = COUNTS_FOR.iter().find(|(of, _)| *of == n).map_or("0", |(_, value)| value);
                sheet.set_cell(&CellAddr::direct(n), Cell::constant(Value::from_text(counts_for))).map_err(|why| why.to_string())?;
            }
        }
        Ok(())
    }
}

/// Whether a cell holds no value of its own: the word for the theme's value, or a cell emptied in the ShapeSheet.
pub(in super::super) fn holds_no_value(cell: &Cell) -> bool {
    takes_the_themes(cell) || (cell.value.is_none() && cell.error.is_none() && matches!(cell.formula, FormulaSlot::Inherit | FormulaSlot::NoFormula))
}

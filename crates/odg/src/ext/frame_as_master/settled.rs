//! The end of the cells that a shape's item gave it.

use diacraft_doc::{FormulaSlot, Sheet};

use super::FrameCell;
use crate::ext::payload::Tier2;

/// Ends the cells of the frame that the item of a shape gave its data `t`, before they are put over `sheet`, what the reader made of the markup with the units that the data says. A cell of a length has
/// the unit that the sheet has for it, and one with a formula inherits it. So does the place of the pin that the markup's reader works out by the master's own formula, while the shape stands for a
/// shape of a master.
pub(crate) fn settle(t: &mut Tier2, sheet: &mut Sheet) {
    let linked = t.master.is_some() || t.master_shape.is_some();
    for cell in FrameCell::ALL.into_iter().filter(|cell| t.of_frame.holds(*cell)) {
        let made = sheet.cells.get_mut(cell.name());
        match (t.cells.get_mut(cell.name()), made) {
            (Some(held), made) => {
                if let Some(made) = made.filter(|_| !cell.is_a_turn()) {
                    held.unit.clone_from(&made.unit);
                }
                if matches!(held.formula, FormulaSlot::Local(_)) {
                    held.formula = FormulaSlot::Inherit;
                }
            }
            (None, Some(made)) if linked && cell.side().is_some() && matches!(made.formula, FormulaSlot::Local(_)) => {
                made.formula = FormulaSlot::Inherit;
            }
            (None, _) => {}
        }
    }
}

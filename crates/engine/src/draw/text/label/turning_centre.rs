//! The turning centre of a connector's label, which a route puts at the middle of its text block.

use diacraft_doc::{CellAddr, CellEdit, Sheet, SheetRef, Value};

use super::{SAME, hang, held_formula};
use crate::draw::read::Reader;
use crate::draw::text_block::block_number;
use crate::stencil::number_text;

/// The cells that put the turning centre of the label of `at`, whose own sheet is `sheet`, at the middle of its block, so that its pin is where the text is centred, and up the block of a
/// label at the top or the bottom at that edge ([`hang`]).
pub(super) fn edits(reader: &Reader<'_>, sheet: &Sheet, at: &SheetRef) -> Vec<(CellAddr, CellEdit)> {
    let sides = [("TxtLocPinX", "TxtWidth"), ("TxtLocPinY", "TxtHeight")];
    let placed = sides.into_iter().filter(|(name, _)| *name != "TxtLocPinX" || !stands_beside_the_middle(sheet));
    placed.filter_map(|(name, size)| Some((CellAddr::direct(name), centre_edit(reader, at, name, size)?))).collect()
}

/// What puts the turning centre `name` of the label of `sheet` where it belongs along the side `size` of its block: `None` where it is there already, as it is when no sheet holds the cell, whose
/// printed formula is the half of the side. Beside a side that is no plain number it is a formula and not the number of now: such a side goes with the words, which change with no new route.
fn centre_edit(reader: &Reader<'_>, sheet: &SheetRef, name: &str, size: &str) -> Option<CellEdit> {
    let (share, formula) = if size == "TxtHeight" { hang::centre(reader, sheet) } else { (0.5, "TxtWidth*0.5") };
    let wanted = block_number(reader, sheet, size) * share;
    if !wanted.is_finite() || (block_number(reader, sheet, name) - wanted).abs() <= SAME {
        return None;
    }
    let number = Value::from_text(&number_text(wanted));
    let addr = CellAddr::direct(size);
    if reader.is_set(sheet, &addr) && held_formula(reader, sheet, &addr).is_none() {
        return Some(CellEdit::Value(number));
    }
    Some(CellEdit::Formula { formula: diacraft_formula::parse(formula).into(), value: Some(number) })
}

/// Whether the words of a connector stand at the left or at the right of the box round its path, by the formula of its `TxtLocPinX`: the formula follows the ends, and a route
/// leaves it.
fn stands_beside_the_middle(sheet: &Sheet) -> bool {
    let formula = sheet.cell("TxtLocPinX").and_then(|cell| cell.formula.text());
    formula.is_some_and(|text| text == "ABS(EndX-BeginX)*0.5" || text == "TxtWidth-ABS(EndX-BeginX)*0.5")
}

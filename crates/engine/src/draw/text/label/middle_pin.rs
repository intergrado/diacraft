//! The pin of a connector's label that stands at the middle of the connector's frame: it holds the formulas it was created with, so that a line that is straight again after a bend holds
//! what it held before.

use diacraft_doc::{CellAddr, CellEdit, FormulaSlot, Sheet, Value};

use super::{PINS, SAME};
use crate::draw::route::{P, distance};
use crate::stencil::number_text;

/// The formulas for the cells of the pin in `sheet` that hold a number, where the label of the line along `points` goes to `place`, in a frame `height` high that is as wide as its ends are
/// apart: none for a place that is not the middle of that frame.
pub(super) fn edits(sheet: &Sheet, points: &[P], height: f64, place: P) -> Vec<(CellAddr, CellEdit)> {
    let [first, .., last] = points else { return Vec::new() };
    let middle = (distance(*first, *last) / 2.0, height / 2.0);
    if !((place.0 - middle.0).abs() <= SAME && (place.1 - middle.1).abs() <= SAME) {
        return Vec::new();
    }
    let holds_a_number = |name: &str| sheet.cell(name).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Absent));
    let written = PINS.into_iter().zip([place.0, place.1]).filter(|((name, _), _)| holds_a_number(name));
    written
        .map(|((name, creation), value)| {
            let edit = CellEdit::Formula { formula: diacraft_formula::parse(creation).into(), value: Some(Value::from_text(&number_text(value))) };
            (CellAddr::direct(name), edit)
        })
        .collect()
}

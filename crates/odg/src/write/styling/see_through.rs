//! The one see-through of the stops of a gradient, which a save says as `draw:opacity`: a program that reads the markup draws it, and
//! DiaCraft reads the stops back from it.

use diacraft_doc::{SectionKey, Sheet, Value};

use super::shown_looks::ShownGradient;
use super::stylemap::{CellVal, Val, complement_percent};

/// Whether two shares are one share, as a percentage of nine places says it.
pub(crate) fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The transparency that every stop of a gradient has: of the gradient the shape shows (`shown`, where the writer was given it), else of the rows of its own. `None`
/// where the stops differ, and where there is none.
pub(crate) fn of(sheet: &Sheet, shown: Option<&ShownGradient>) -> Option<f64> {
    match shown {
        Some(gradient) => gradient.see_through,
        None => of_rows(sheet),
    }
}

/// [`of`] for the rows of the shape's own `FillGradient`: a row with no `GradientStopColorTrans` lets nothing through.
fn of_rows(sheet: &Sheet) -> Option<f64> {
    let section = sheet.section(&SectionKey::new("FillGradient", None)).filter(|section| !section.del)?;
    let mut all = None;
    for row in section.rows.iter().filter(|row| !row.del) {
        let share = match row.cells.get("GradientStopColorTrans") {
            Some(cell) => cell.value.as_ref().and_then(Value::number)?,
            None => 0.0,
        };
        if all.is_some_and(|all| !same(all, share)) {
            return None;
        }
        all = Some(share);
    }
    all.filter(|share| (0.0..=1.0).contains(share))
}

/// A share of transparency as the value of the cell that holds it.
pub(crate) fn cell_value(share: f64) -> CellVal {
    CellVal { text: share.to_string(), number: Some(share), unit: None, automatic: false }
}

/// What `draw:opacity` says for a share of transparency, `None` for a share that is no number from 0 to 1.
pub(crate) fn opacity(share: f64) -> Option<Val> {
    complement_percent(&cell_value(share)).ok().map(Val::Text)
}

/// The share of transparency that a value of `draw:opacity` says.
pub(crate) fn share_of(said: &Val) -> Option<f64> {
    let Val::Text(text) = said else { return None };
    text.strip_suffix('%')?.parse::<f64>().ok().map(|percent| 1.0 - percent / 100.0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/see_through/tests.rs"]
mod tests;

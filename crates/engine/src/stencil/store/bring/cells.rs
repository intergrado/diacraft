use diacraft_doc::{Cell, FormulaSlot};

/// A colour cell's whole number above 23 when it holds only that: no formula, no theme.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the value is a whole number from 24 to under 1e9 before the cast")]
pub(super) fn plain_index(cell: &Cell) -> Option<u32> {
    if !matches!(cell.formula, FormulaSlot::Absent) {
        return None;
    }
    let n = cell.value.as_ref()?.number()?;
    (n.is_finite() && n.fract() == 0.0 && (24.0..1.0e9).contains(&n)).then_some(n as u32)
}

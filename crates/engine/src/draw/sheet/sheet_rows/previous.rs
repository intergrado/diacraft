//! What the row before a new one hands to it: its `X` and `Y`.

use diacraft_doc::{Cell, CellAddr, CellName, Resolver, RowKey, RowShape, SectionKey, SheetRef, is_relative};

/// The row of the effective rows that stands before the place a new row `n` takes, in a numbered section.
pub(super) fn row_before(effective: &[RowShape], n: u32) -> Option<&RowShape> {
    effective.iter().rev().find(|r| matches!(r.key, RowKey::Ix(ix) if ix < n))
}

/// The `X` and `Y` of the row before the new one, as values with their units, when both rows are lengths or both are shares of the size (the same unit).
pub(super) fn previous_xy(
    res: &Resolver<'_>,
    sheet: &SheetRef,
    key: &SectionKey,
    before: Option<&RowShape>,
    row_type: &str,
) -> (Option<Cell>, Option<Cell>) {
    let Some(before) = before else { return (None, None) };
    if is_relative(row_type) != before.row_type.as_deref().is_some_and(is_relative) {
        return (None, None);
    }
    let value_of = |name: &str| {
        let addr = CellAddr { section: Some(key.clone()), row: Some(before.key.clone()), cell: CellName::new(name) };
        let found = res.resolve(sheet, &addr)?;
        let held = found.value.cell?;
        Some(Cell { value: held.value.clone(), unit: held.unit.clone(), ..Cell::default() })
    };
    (value_of("X"), value_of("Y"))
}

//! **A handle of a path that stretches**. The `.odg` reader writes such a handle's place as a value of the box of the path,
//! `Width*k/User.ODFViewWidth` and `Height*(1-k/User.ODFViewHeight)`, and the modifier that the handle drives reads that value back. A drag writes the same form, so that
//! a resize keeps the modifier.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Resolver, RowKey, SheetRef};

use super::digits;
use crate::draw::read::Reader;

/// The formula that puts the handle of the cell `addr` at `now` on an axis of `size`, when its formula is the one of a path that stretches; `None` for any other.
pub(super) fn stretched_formula(doc: &Document, sheet: &SheetRef, addr: &CellAddr, size_cell: &str, size: f64, now: f64) -> Option<String> {
    let (row, head, close) = match size_cell {
        "Width" => ("ODFViewWidth", "Width*", ""),
        "Height" => ("ODFViewHeight", "Height*(1-", ")"),
        _ => return None,
    };
    let tail = format!("/User.{row}{close}");
    let resolver = Resolver::new(doc);
    let cell = resolver.resolve(sheet, addr)?.formula.cell?;
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    if !(formula.source.starts_with(head) && formula.source.ends_with(&tail)) {
        return None;
    }
    let far = Reader::new(doc).addr_number(sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"));
    let share = now / size;
    let value = if close.is_empty() { share * far } else { (1.0 - share) * far };
    if !value.is_finite() {
        return None;
    }
    let written = if value < 0.0 { format!("({})", digits(value)) } else { digits(value) };
    Some(format!("{head}{written}{tail}"))
}

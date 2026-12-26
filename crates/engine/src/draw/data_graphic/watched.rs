//! The cells whose change a data graphic is told of: Shape Data, the rows that work out what its items compare, and what the colour rows of a file of the reference read. Those rows call
//! THEME with a colour, which the calculation cannot work out, so an item on the shape's Width is coloured again only where the change of the Width is seen.

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator};
use diacraft_doc::{CellAddr, Document, FormulaSlot, Row, RowKey, SectionKey, Shape, SheetRef};
use diacraft_formula::{CellRef, Expr};

use super::VALUE_ROW;
use super::colour::FILL_ROW;

/// The steps of the evaluator that locating what one shape's rows read may take.
const LOCATE_STEPS: u64 = 100_000;

/// Whether a write of the cell at `addr` of `sheet` can change what a data graphic shows with no formula of DiaCraft's to follow it: a cell of Shape Data, or one that saved colour rows read.
pub(super) fn is_watched(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> bool {
    is_in(addr, "Property") || is_read(doc, sheet, addr)
}

/// Whether the shape of `sheet` may have another colour once its cell at `addr` has changed: a watched cell, or a row that works out the value of an item.
pub(super) fn colours(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> bool {
    (is_in(addr, "User") && matches!(&addr.row, Some(RowKey::Name(name)) if name.starts_with(VALUE_ROW))) || is_watched(doc, sheet, addr)
}

fn is_in(addr: &CellAddr, section: &str) -> bool {
    addr.section.as_ref().is_some_and(|s| s.name.as_str() == section)
}

/// Whether the shape holds the colour rows of the reference, whose formulas call THEME with a colour, so that they are drawn by their saved values.
pub(super) fn holds_saved_rows(shape: &Shape) -> bool {
    let row = shape.sheet.section(&SectionKey::new("User", None)).and_then(|section| section.row(&RowKey::name(FILL_ROW)));
    row.and_then(|row| row.cells.get("Value")).is_some_and(|cell| match &cell.formula {
        FormulaSlot::Local(f) => f.source.to_ascii_uppercase().contains("THEME("),
        _ => false,
    })
}

/// Whether the saved colour rows of the shape of `sheet`, or a row that works out the value they compare, read its cell at `addr`. `false` for a shape with none of the reference's rows.
fn is_read(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let SheetRef::Shape(at) = sheet else { return false };
    let Some(shape) = doc.shape(at).filter(|shape| holds_saved_rows(shape)) else { return false };
    let Some(section) = shape.sheet.section(&SectionKey::new("User", None)) else { return false };
    let compared = |row: &Row| !row.del && row.name.as_deref().is_some_and(|name| name == FILL_ROW || name.starts_with(VALUE_ROW));
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::with_steps(LOCATE_STEPS));
    let mut locator = Locator::new(doc, &mut ctx);
    section.rows.iter().filter(|row| compared(row)).any(|row| {
        let Some(FormulaSlot::Local(formula)) = row.cells.get("Value").map(|cell| &cell.formula) else { return false };
        let Ok(expr) = &formula.ast else { return false };
        references(expr).into_iter().any(|r| locator.locate(sheet, r).is_some_and(|(on, cell)| on == *sheet && cell == *addr))
    })
}

/// The references to cells of a formula. The walk keeps its own stack, so a tree of any depth is read.
fn references(expr: &Expr) -> Vec<&CellRef> {
    let mut found = Vec::new();
    let mut stack = vec![expr];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => found.push(&**r),
            Expr::Call(call) => stack.extend(call.args.iter().flatten()),
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => stack.extend([&**a, &**b]),
            _ => {}
        }
    }
    found
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/watched/tests.rs"]
mod tests;

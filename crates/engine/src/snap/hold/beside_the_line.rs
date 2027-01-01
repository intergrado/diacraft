//! A shape that a file holds to a guide beside its line, by a connection point say, when the page is carried.
//!
//! Its glued cell is the guide's call less a length, which no hold of ours writes, so the cell stays as the file has it and goes where the guide goes. The place along the guide is two numbers
//! in the call of the other axis, which the guide does not carry.

use diacraft_doc::{Cell, CellAddr, CellEdit, FormulaSlot, SheetRef, Value};
use diacraft_formula::Expr;

use super::super::Axis;
use super::{axis_of, to_one};
use crate::draw::Reader;
use crate::stencil::number_text;

/// The write that carries by `by` the place along `guide` of a shape held to it, an upright or a level one, by the cell `glued`: the middle cell of the other axis, whose value goes along. `place`
/// is the middle of the shape's box after the carry. `None` for a carry that goes across the guide alone, and for a cell that is no call of the hold alone.
pub(super) fn carried_cell(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    glued: &str,
    guide: u32,
    place: (f64, f64),
    by: (f64, f64),
) -> Option<(SheetRef, CellAddr, CellEdit)> {
    let level = axis_of(glued)? == Axis::Y;
    let (name, function, along) = if level { ("AlignCenter", "INTERSECTX", by.0) } else { ("AlignMiddle", "INTERSECTY", by.1) };
    let addr = CellAddr::direct(name);
    let cell = reader.resolver().resolve(sheet, &addr)?.formula.cell?;
    let alone = matches!(&cell.formula, FormulaSlot::Local(f) if matches!(&f.ast, Ok(Expr::Call(call)) if call.is(function)));
    if along == 0.0 || !alone {
        return None;
    }
    let to = reader.number(sheet, name) + along;
    let place = if level { (to, place.1) } else { (place.0, to) };
    let moved = Cell::with_formula(&to_one(function, guide, place), Some(Value::from_text(&number_text(to))));
    Some((sheet.clone(), addr, CellEdit::Cell(moved)))
}

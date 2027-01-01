//! A shape that follows a guide by its alignment cells with no `Connect` row, when the page is carried: one that was turned after it was held, and a file's.
//!
//! The guide is carried and takes the glued cell along. The fixed place in the cells is two numbers, which nothing carries but this.

use std::collections::HashMap;

use diacraft_doc::{Cell, CellAddr, CellEdit, FormulaSlot, Shape, ShapeRef, SheetRef, Value};
use diacraft_formula::{Call, Expr, Number, UnaryOp};
use diacraft_units::Unit;

use super::super::Axis;
use super::{axis_of, guide_cells};
use crate::draw::{Reader, sheet_refs};
use crate::stencil::number_text;

/// How many arguments a call that holds a shape to one guide has, and where the fixed place stands among them: after the guide's `PinX`, `PinY` and `Angle`.
const ARGS: usize = 6;
const PLACE: [usize; 2] = [3, 4];

/// The writes that carry by `by`, in drawing units, the fixed place in the guide cells of `shape`, which is at `sheet`: in each that is one call of guides of the page alone. A cell of another
/// form, a crossing's or a guide point's among them, has no such place and is not written.
pub(super) fn carried_cells(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    shape: &Shape,
    guides: &HashMap<u32, ShapeRef>,
    by: (f64, f64),
) -> Vec<(SheetRef, CellAddr, CellEdit)> {
    let carried = |name: &'static str| {
        let FormulaSlot::Local(formula) = &shape.sheet.cell(name)?.formula else { return None };
        let Ok(Expr::Call(call)) = &formula.ast else { return None };
        if !sheet_refs(&formula.source).iter().all(|(_, _, id)| guides.contains_key(id)) {
            return None;
        }
        let moved = Expr::Call(Box::new(moved(call, by)?)).to_string();
        let value = reader.number(sheet, name) + if axis_of(name)? == Axis::X { by.0 } else { by.1 };
        let cell = Cell::with_formula(&moved, Some(Value::from_text(&number_text(value))));
        Some((sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell)))
    };
    guide_cells(shape).into_iter().filter_map(carried).collect()
}

/// The call with its fixed place carried by `by`. `None` for a call with none.
fn moved(call: &Call, by: (f64, f64)) -> Option<Call> {
    if !(call.is("INTERSECTX") || call.is("INTERSECTY")) || call.args.len() != ARGS {
        return None;
    }
    let mut moved = call.clone();
    for (place, by) in PLACE.into_iter().zip([by.0, by.1]) {
        let slot = moved.args.get_mut(place)?;
        let to = drawing_length(slot.as_ref()?)? + by;
        *slot = Some(diacraft_formula::parse(&format!("{} DL", number_text(to))).ast.ok()?);
    }
    Some(moved)
}

/// The number of drawing units that `expr` is, when it is one written so or with no unit.
fn drawing_length(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Number(Number::Measured { value, unit: Unit::DrawingDefault | Unit::Unitless, power: None }) => Some(*value),
        Expr::Unary(UnaryOp::Minus, length) => drawing_length(length).map(|length| -length),
        _ => None,
    }
}

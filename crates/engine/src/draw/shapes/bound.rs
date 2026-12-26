//! A resize of a shape that does not take the size asked for: one that keeps a size, and one whose height is a `BOUND` with a least that its words give (a
//! BPMN note).

use diacraft_doc::{CellAddr, Document, FormulaSlot, SheetRef};
use diacraft_formula::Expr;

use super::{evaluate_number, proportional_corner};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;

/// How near two heights are for a resize to leave the height alone, in drawing units.
const SAME: f64 = 1.0e-9;

/// Whether a resize that asks for the height a shape has leaves the cell alone: a `BOUND` would take the height the words make for the one a person gave, and keep it when they need less.
pub(super) fn stays(reader: &Reader<'_>, sheet: &SheetRef, was: f64, asked: f64) -> bool {
    (was - asked).abs() <= SAME
        && reader.resolver().resolve(sheet, &CellAddr::direct("Height")).and_then(|found| found.formula.cell).is_some_and(|cell| {
            matches!(&cell.formula, FormulaSlot::Local(formula)
                if matches!(&formula.ast, Ok(Expr::Call(call)) if call.qualifiers.is_empty() && call.is("BOUND")))
        })
}

/// Where the corner at (0, 0) of the box goes when the height made is more than the height asked for: the edge that the person did not pull stays. `corner` is the corner asked for and `asked`
/// the size, `pose` and `was` are the shape's before the resize.
pub(super) fn corner(doc: &Document, sheet: &SheetRef, pose: &Pose, was: (f64, f64), corner: P, asked: (f64, f64)) -> P {
    match evaluate_number(doc, sheet, "Height") {
        Some(made) if made - asked.1 > SAME => proportional_corner(pose, pose.loc, was, corner, asked, (asked.0, made)),
        _ => corner,
    }
}

/// The pin a resize puts a shape at when it keeps a size: the pin the box asks for, held where it is along each axis of the shape's own frame that is kept. A shape whose height is its text's keeps
/// the pin it has on that axis (its top edge if the pin is there, its middle if it is in the middle), and the text that wraps differently in a new width moves nothing of it.
pub(super) fn held_pin(pose: &Pose, want: P, (width, height): (bool, bool)) -> P {
    let (dx, dy) = pose.down_vector((want.0 - pose.pin.0, want.1 - pose.pin.1));
    let (dx, dy) = (if width { 0.0 } else { dx }, if height { 0.0 } else { dy });
    let (ux, uy) = pose.up_vector((dx, dy));
    (pose.pin.0 + ux, pose.pin.1 + uy)
}

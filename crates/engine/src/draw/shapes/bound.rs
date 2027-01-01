//! A resize of a shape that does not take the size asked for: one that keeps a size, and one whose height is a `BOUND` with a least that its words give (a
//! BPMN note).

use diacraft_doc::{CellAddr, Document, FormulaSlot, ShapeRef, SheetRef};
use diacraft_formula::Expr;

use super::evaluate_number;
use super::resize::proportional_corner;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;

/// How near two lengths of a resize are for one, in paper inches: a window sends each number rounded to a millionth.
const ROUNDED: f64 = 1.0e-6;

/// [`ROUNDED`] in the drawing units of page `page`.
pub(in crate::draw) fn near(reader: &Reader<'_>, page: u32) -> f64 {
    ROUNDED * reader.units_per_inch(page)
}

/// Whether a resize that asks for the height a shape has leaves the cell alone: a `BOUND` would take the height the words make for the one a person gave, and keep it when they need less. The
/// cell is not written, and the box still goes where the resize puts it: only a lock holds a shape along an axis. `asked` is the height the locks leave: one that `LockAspect` changes is written.
pub(super) fn stays(reader: &Reader<'_>, sheet: &SheetRef, page: u32, was: f64, asked: f64) -> bool {
    (was - asked).abs() <= near(reader, page)
        && reader.resolver().resolve(sheet, &CellAddr::direct("Height")).and_then(|found| found.formula.cell).is_some_and(|cell| {
            matches!(&cell.formula, FormulaSlot::Local(formula)
                if matches!(&formula.ast, Ok(Expr::Call(call)) if call.qualifiers.is_empty() && call.is("BOUND")))
        })
}

/// Where the corner at (0, 0) of the box goes when the height made is more than the height asked for: the edge that the person did not pull stays. `corner` is the corner asked for and `asked`
/// the size, `pose` and `was` are the shape's before the resize.
pub(super) fn corner(doc: &Document, sheet: &SheetRef, page: u32, pose: &Pose, was: (f64, f64), corner: P, asked: (f64, f64)) -> P {
    let near = near(&Reader::new(doc), page);
    match evaluate_number(doc, sheet, "Height") {
        Some(made) if made - asked.1 > near => {
            proportional_corner(pose, pose.loc, was, on_the_old_edge(pose, was.1, corner, asked.1, near), asked, (asked.0, made))
        }
        _ => corner,
    }
}

/// The height the shape at `at` has after its writes, which the members of a group are stretched to: a `BOUND` that was not written, or that its words hold up, is what it works out to at the
/// new width, and `asked` where the cell holds no number.
pub(super) fn made(doc: &Document, at: &ShapeRef, asked: f64) -> f64 {
    evaluate_number(doc, &SheetRef::Shape(at.clone()), "Height").unwrap_or(asked)
}

/// `corner` moved along the shape's own `y` so that an edge of the old box that the numbers asked for keep is kept exactly: the lower edge asked on the old lower edge, or the upper one on
/// the old upper edge.
fn on_the_old_edge(pose: &Pose, was: f64, corner: P, height: f64, near: f64) -> P {
    let low = pose.down_vector((corner.0 - pose.pin.0, corner.1 - pose.pin.1)).1 + pose.loc.1;
    match [0.0, was - height].into_iter().find(|keeps| (low - keeps).abs() <= near) {
        Some(keeps) => {
            let (ux, uy) = pose.up_vector((0.0, keeps - low));
            (corner.0 + ux, corner.1 + uy)
        }
        None => corner,
    }
}

/// The pin a resize puts a shape at when it keeps a size: the pin the box asks for, held where it is along each axis of the shape's own frame that is kept. A shape whose height is its text's keeps
/// the pin it has on that axis (its top edge if the pin is there, its middle if it is in the middle), and the text that wraps differently in a new width moves nothing of it.
pub(in crate::draw) fn held_pin(pose: &Pose, want: P, (width, height): (bool, bool)) -> P {
    let (dx, dy) = pose.down_vector((want.0 - pose.pin.0, want.1 - pose.pin.1));
    let (dx, dy) = (if width { 0.0 } else { dx }, if height { 0.0 } else { dy });
    let (ux, uy) = pose.up_vector((dx, dy));
    (pose.pin.0 + ux, pose.pin.1 + uy)
}

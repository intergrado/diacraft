//! The `GUARD` holds: where a change of a shape's place, size or turn that a person or a program asks for meets a cell that a `GUARD`
//! protects (`docs/commands/shapes.md` "The cells a GUARD holds").
//!
//! **A guard holds its own cell and nothing else**: the rest of the act happens, the window says nothing, and a command's answer names
//! the cells kept ([`Guarded`]). A cell is kept when the formula it holds, its own or its master's, is `GUARD(...)`; a write that a
//! `SETATREF` passes on is judged at the cell it reaches. A move holds a kept cell as a move lock holds an axis ([`KeptMove`]).
//!
//! What writes with no person asking for that cell (a layout, glue, a theme, a schedule) does not come here: a guard refuses it as before.

mod frame_guards;
mod guarded;
mod kept_move;

pub use frame_guards::FrameGuards;
pub use guarded::Guarded;
pub(crate) use kept_move::{KeptMove, hold_moves};

use diacraft_calc::{SetatrefTarget, setatref_target};
use diacraft_doc::{Cell, CellAddr, Document, Resolver, SheetRef};

use crate::draw::arrange::{SAME_PLACE, Write};
use crate::draw::read::Reader;

/// Whether a `GUARD` keeps the cell `name` of the shape at `sheet` from the write of a drag or a command.
pub(crate) fn keeps(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    kept_by(reader.doc(), reader.resolver(), sheet, name)
}

/// [`keeps`], for one who holds the document and its resolver.
fn kept_by(doc: &Document, resolver: &Resolver<'_>, sheet: &SheetRef, name: &str) -> bool {
    let addr = CellAddr::direct(name);
    let Some(cell) = resolver.resolve(sheet, &addr).and_then(|found| found.formula.cell) else { return false };
    // Every shape of a move asks this, and a walk of `SETATREF` costs an evaluator: only a formula that is one is walked.
    if !passes_on(cell) {
        return cell.is_guarded();
    }
    match setatref_target(doc, sheet, &addr) {
        SetatrefTarget::Cell(sheet, addr) => resolver.resolve(&sheet, &addr).and_then(|found| found.formula.cell).is_some_and(Cell::is_guarded),
        SetatrefTarget::Not | SetatrefTarget::Nowhere => cell.is_guarded(),
    }
}

/// Whether the formula of `cell` is a `SETATREF`, which passes a written number on to another cell.
fn passes_on(cell: &Cell) -> bool {
    let head = cell.formula.text().and_then(|text| text.trim_start().get(..8));
    head.is_some_and(|head| head.eq_ignore_ascii_case("SETATREF"))
}

/// Takes out of `writes`, from the place `from` on, those to a cell a `GUARD` keeps, and remembers them under their shapes.
pub(crate) fn hold_writes(reader: &Reader<'_>, writes: &mut Vec<Write>, from: usize, guarded: &mut Guarded) {
    if from >= writes.len() {
        return;
    }
    let planned = writes.split_off(from);
    writes.extend(planned.into_iter().filter(|write| {
        let SheetRef::Shape(at) = &write.sheet else { return true };
        let Some(shape) = reader.doc().shape(at) else { return true };
        !guarded.keeps(reader, &write.sheet, shape.id, write.name)
    }));
}

/// Which sizes (width, height) a `GUARD` keeps from a resize or a size given to the shape `id` at `sheet`, from `old` to `asked`. With `LockAspect` (`aspect`) one kept size
/// holds the other too. A cell is noted only when the size asked differs from the one the shape has.
pub(crate) fn held_sizes(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    id: u32,
    (old, asked, aspect): ((f64, f64), (f64, f64), bool),
    guarded: &mut Guarded,
) -> (bool, bool) {
    let kept = (keeps(reader, sheet, "Width"), keeps(reader, sheet, "Height"));
    let both = aspect && (kept.0 || kept.1);
    let differs = ((asked.0 - old.0).abs() > SAME_PLACE, (asked.1 - old.1).abs() > SAME_PLACE);
    let noted = if both { (differs.0 || differs.1, differs.0 || differs.1) } else { differs };
    for (name, kept, noted) in [("Width", kept.0, noted.0), ("Height", kept.1, noted.1)] {
        if kept && noted {
            guarded.add(id, name);
        }
    }
    if both { (true, true) } else { kept }
}

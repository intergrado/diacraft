//! A copy of a part made without the part that holds it stays where it is and is free. A copy made with it names that part's copy, as every formula of a copy does.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, Lookup, Sheet, Value};

use super::parts::HELD;
use crate::draw::freeze_refs_of;
use crate::schedule::parts::user;

/// The sheet of a shape that is copied, from which the shapes that are keys of `copied` are copied too: that of a part whose holder is not among them holds the numbers of its place and
/// its turn, and says that no end holds it. Every other sheet is the same one.
pub(in crate::stencil::hooks) fn freed(sheet: &Arc<Sheet>, copied: &HashMap<u32, u32>) -> Arc<Sheet> {
    let addr = user("JoinEnd");
    let Lookup::Found(cell) = sheet.lookup(&addr) else { return Arc::clone(sheet) };
    if cell.value.as_ref().and_then(Value::number).is_none_or(|end| end == 0.0) {
        return Arc::clone(sheet);
    }
    let loose = freeze_refs_of(sheet, &HELD, |id| !copied.contains_key(&id));
    if Arc::ptr_eq(&loose, sheet) {
        return loose;
    }
    let mut next = (*loose).clone();
    // The cell is there, so the sheet has room for it.
    if next.set_cell(&addr, Cell::constant(Value::from_text("0"))).is_err() {
        return loose;
    }
    Arc::new(next)
}

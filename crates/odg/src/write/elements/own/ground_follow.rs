//! What a fill's ground is in the file after an edit of its style.

use diacraft_doc::{Cell, CellName, Sheet, Value};

use super::{Tier2Delta, carry};
use crate::write::styling;

/// **The ground's transparency follows the marks' only for a hatch** (one `draw:opacity` says the marks' share, and the reader gives the ground the same share where the fill is a hatch over its
/// ground). The ground is looked at where the edit writes the marks' share, makes the fill a hatch or changes its pattern. For a hatch a ground whose share is another is carried, and one the model has
/// none of is taken out in DiaCraft's data (a file's own hatch is read so, whatever this edit knows of the fill): a hatch set on a shape whose one opacity the file holds would read back with its
/// ground as clear as the marks. For any other fill the reader gives the ground nothing, so a ground the model has is carried whatever its share. (The random looks of `fx_native.rs` found a ground
/// left as the file said it.)
pub(super) fn follow(new: &Sheet, edit: &styling::stylemap::StyleEdit, delta: &mut Tier2Delta) {
    let share = |c: &Cell| c.value.as_ref().and_then(Value::number);
    let written = edit.changes.iter().find(|(c, _)| *c == "FillForegndTrans");
    let hatched = matches!(edit.fx, Some(styling::fx::Fill::Hatch(..)));
    if written.is_none() && !hatched && !edit.changes.iter().any(|(c, _)| *c == "FillPattern") {
        return;
    }
    // The marks' share the file holds after the save: the one the edit writes, or else the one it has, which the model's unchanged cell is.
    let marks = match written {
        Some((_, value)) => value.as_ref().and_then(|v| v.number),
        None => new.cells.get("FillForegndTrans").and_then(share),
    };
    let name = CellName::new("FillBkgndTrans");
    match new.cells.get("FillBkgndTrans") {
        Some(ground) if !hatched || marks.is_none() || share(ground).zip(marks).is_none_or(|(g, m)| (g - m).abs() > 1e-9) => {
            carry(delta, &name, Some(ground));
        }
        None if hatched || (written.is_some() && marks.is_some()) => carry(delta, &name, None),
        _ => {}
    }
}

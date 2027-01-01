//! The ties of a Planting Key's members: its members follow the group's box, and a key built again keeps them at its own size.

use diacraft_doc::{Cell, Document, ShapeRef};

use crate::draw::{Problem, require_shape, retie, ties_to};

/// Whether two place cells hold the same number or word, whatever formula the old one carries: a tie to the group counts as the number it holds.
pub(super) fn same_place(new: Option<&Cell>, old: Option<&Cell>) -> bool {
    let (Some(new), Some(old)) = (new, old) else { return new.is_none() && old.is_none() };
    match (new.value.as_ref(), old.value.as_ref()) {
        (Some(a), Some(b)) => match (a.number(), b.number()) {
            (Some(x), Some(y)) => (x - y).abs() <= 1e-6 * x.abs().max(1.0),
            _ => a.text().eq_ignore_ascii_case(b.text()),
        },
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// Writes the existing ties of the key's `count` members again for the group's new `extent`, keeping each member's number.
pub(super) fn retie_members(doc: &mut Document, page: u32, group_id: u32, count: usize, extent: (f64, f64)) -> Result<(), Problem> {
    let at = require_shape(doc, page, group_id)?;
    let members: Vec<ShapeRef> = (0_u32..).take(count).map(|place| at.child(place)).collect();
    let ties = ties_to(doc, group_id, &members);
    retie(doc, group_id, &ties, extent)?;
    Ok(())
}

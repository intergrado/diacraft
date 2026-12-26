//! What a shape's data says and the shape does not hold once it has the data: which of the outline, of the frame and of the cells are its master's or are gone, what the markup was when the data was
//! written, and where a member stood in its group.

use super::names;
use crate::ext::fingerprint::Key;
use crate::ext::member_positions;
use crate::ext::units::{Place, Units};

/// Whether the shape holds nothing of what the attribute `local` says once its data is on it.
pub(super) fn is_let_go(local: &str) -> bool {
    matches!(local, names::AS_MASTER | names::FRAME_AS_MASTER | names::GONE | member_positions::ATTR) || Key::parse(local).is_some()
}

/// The items of the tokens of `units` that leave nothing on the shape: each says that a cell of the shape's own has no unit. A token that names a unit gives the cell its text, and one that names a
/// row may give the shape a section of its own.
pub(super) fn tokens_let_go(units: &Units) -> usize {
    units.cells.iter().filter(|(place, unit)| unit.is_none() && matches!(place, Place::Cell(_))).count()
}

//! Letters of the automatic colour, `style:use-window-font-color`: a run whose `Color` is one ([`diacraft_doc::Cell::is_automatic_colour`]) writes nothing where nothing above it gives
//! a colour, and `true` where something does. The colour the letters are drawn in is never written for it.

use super::{Part, Props, row_parts, text};
use crate::read::values::names::Ns;
use crate::write::styling::stylemap::{CellVal, Op};

/// The name of the group of a run's colour (see [`super::owned`]).
pub(super) const ID: &str = "Color";

/// The attribute that says the colour is automatic.
pub(crate) const ATTRIBUTE: &str = "use-window-font-color";

/// The group of an automatic `Color`.
pub(super) fn part(v: &CellVal) -> Part {
    Part { id: ID, sig: row_parts::sig_of(v), ops: Vec::new(), faces: Vec::new() }
}

/// What says that a run's colour is automatic.
pub(super) fn said() -> Op {
    text(2, Ns::Style, ATTRIBUTE, "true")
}

/// Whether the letters of `props` are of the automatic colour.
pub(crate) fn is_automatic(props: &Props) -> bool {
    props.parts.iter().any(|part| part.id == ID && !part.ops.iter().any(|op| op.ns == Ns::Fo))
}

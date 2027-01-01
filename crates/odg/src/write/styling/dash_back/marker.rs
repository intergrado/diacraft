//! Whose marker a style names for an end of a line.

use crate::read::styling::props::own_marker;

/// The marker that a style names for an end of a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Marker {
    /// An empty name: the line has no end there.
    None,
    /// One of DiaCraft's own, which is named for its number and the weight of the line.
    Own,
    OfAnotherProgram,
}

impl Marker {
    /// The marker called `name`.
    pub(super) fn named(name: &str) -> Marker {
        match own_marker(name) {
            _ if name.is_empty() => Marker::None,
            Some(_) => Marker::Own,
            None => Marker::OfAnotherProgram,
        }
    }
}

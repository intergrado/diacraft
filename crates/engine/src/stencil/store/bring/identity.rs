//! Whether a master's ids say which master it is among the masters of its own document: `UniqueID` is "different on each master" and `BaseID` is kept by a copy, so each can be on more than one master of a hostile or a hand-copied file.

use diacraft_doc::Document;

use super::Identities;
use super::same_master::ids_of;

/// Whether a master's ids say which master it is among the masters of its own document: `UniqueID` is "different on each master" and
/// `BaseID` is kept by a copy, so each can be on more than one master of a hostile or a hand-copied file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub unique_is_unique: bool,
    pub base_is_unique: bool,
}

impl Identity {
    /// The identity of master `position` of `from`, counted in one pass over its masters. A caller that matches many masters of one document
    /// keeps the counts itself ([`Identities`]).
    pub fn within(from: &Document, position: usize) -> Identity {
        let counts = Identities::of(from.masters.iter().map(|master| &**master));
        let (unique, base) = from.masters.get(position).map_or((None, None), |master| ids_of(master));
        counts.identity(unique, base)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/identity/tests.rs"]
mod tests;

//! What tells a master of a drawing from the others, before and after a person changed it.

use diacraft_doc::Master;

use super::same_master::{guid_key, ids_of, name_of};
use crate::stencil::store::taken_names::is_copy_name;

/// What stays of a master of a drawing when a person changes it: its `ID` and its `BaseID`. Its `UniqueID` is another one then, and after a rename its name is too.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Lasting {
    id: u32,
    base: Option<String>,
}

impl Lasting {
    pub(crate) fn of(master: &Master) -> Lasting {
        Lasting { id: master.id, base: ids_of(master).1.map(guid_key) }
    }

    /// Whether `now`, a master of a drawing, is the master that `then` was there. The `ID` alone does not say so, for a master that comes in may get the one of a master that is gone. So where
    /// there is no `BaseID` the two have one name, which may have a number after it now, as that of a master put back has, or `now` is `then` renamed.
    pub(crate) fn is_still(now: &Master, then: &Master) -> bool {
        let held = Lasting::of(now);
        held == Lasting::of(then) && (held.base.is_some() || is_copy_name(name_of(now), name_of(then)) || holds_the_shapes_of(now, then))
    }

    /// Whether `now` is `then` with another name, of two masters with no `BaseID`: they have one `ID` and the same shapes.
    pub(crate) fn is_renamed(now: &Master, then: &Master) -> bool {
        let held = Lasting::of(now);
        held.base.is_none() && held == Lasting::of(then) && holds_the_shapes_of(now, then)
    }
}

/// Whether two masters have the same shapes and connections. Two that have no shape say nothing of each other.
fn holds_the_shapes_of(now: &Master, then: &Master) -> bool {
    !then.shapes.is_empty() && now.shapes == then.shapes && now.connects == then.connects
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/lasting/tests.rs"]
mod tests;

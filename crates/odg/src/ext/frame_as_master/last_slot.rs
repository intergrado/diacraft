//! What stands in the place of the formula of a cell that has it from the master, once every shape of the instance has been judged.

/// What stands in the place of the formula of a cell that has it from the master, once every shape of the instance has been judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LastSlot {
    /// The cell inherits, and the shape of the master has the formula.
    Inherited,
    /// The master's formula itself, by the names of the shapes of the page.
    Own,
    /// Nothing: the cell is its value alone.
    Number,
}

impl LastSlot {
    /// `linked`: the shape still stands for the shape of the master. `names_lost`: the formula names a shape of the master for which a shape stood that has lost its link. `copied`: the page may hold the
    /// formula, since it is short, asks no theme, and names no shape for which none stands.
    pub(crate) fn of(linked: bool, names_lost: bool, copied: bool) -> LastSlot {
        match (linked && !names_lost, copied) {
            (true, _) => LastSlot::Inherited,
            (false, true) => LastSlot::Own,
            (false, false) => LastSlot::Number,
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/ext/frame_as_master/last_slot/kani_proofs.rs"]
mod kani_proofs;

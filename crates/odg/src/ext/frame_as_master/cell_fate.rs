//! What a cell of a shape's frame is judged as, by what DiaCraft's data says of it.

/// What a cell of a shape's frame is judged as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellFate {
    /// The one that the data carries itself.
    Carried,
    /// The one that the markup gives.
    Markups,
    /// One that has its formula from the master, with the item's value.
    Masters,
    /// A number of the shape's own: the item's value.
    Number,
}

impl CellFate {
    /// `carried`: the data carries the cell itself. `named`: the item names it. `good`: the master in the file is the one that the item was written for. `placed`: the item's value says where the cell is
    /// better than the markup does, which is not so for no value and for a place of the pin in the middle.
    pub(crate) fn of(carried: bool, named: bool, good: bool, placed: bool) -> CellFate {
        match (carried, named, good, placed) {
            (true, _, _, _) => CellFate::Carried,
            (false, false, _, _) => CellFate::Markups,
            (false, true, true, _) => CellFate::Masters,
            (false, true, false, true) => CellFate::Number,
            (false, true, false, false) => CellFate::Markups,
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/ext/frame_as_master/cell_fate/kani_proofs.rs"]
mod kani_proofs;

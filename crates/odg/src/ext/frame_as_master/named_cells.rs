//! A set of the cells of a frame.

use super::FrameCell;

/// A set of the cells of a frame, one bit for each in the order of [`FrameCell::ALL`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NamedCells(u16);

impl NamedCells {
    /// The set with `cell` in it as well; `None` for a cell that does not come after all that are in it, in the order of [`FrameCell::ALL`].
    pub(crate) fn then(self, cell: FrameCell) -> Option<NamedCells> {
        if bit(cell) > self.0 { Some(NamedCells(self.0 | bit(cell))) } else { None }
    }

    pub(crate) fn holds(self, cell: FrameCell) -> bool {
        self.0 & bit(cell) != 0
    }

    /// Whether every cell of this set is in `other`.
    pub(crate) fn is_within(self, other: NamedCells) -> bool {
        self.0 & !other.0 == 0
    }
}

fn bit(cell: FrameCell) -> u16 {
    match cell {
        FrameCell::PinX => 1,
        FrameCell::PinY => 1 << 1,
        FrameCell::LocPinX => 1 << 2,
        FrameCell::LocPinY => 1 << 3,
        FrameCell::Width => 1 << 4,
        FrameCell::Height => 1 << 5,
        FrameCell::Angle => 1 << 6,
        FrameCell::FlipX => 1 << 7,
        FrameCell::FlipY => 1 << 8,
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/ext/frame_as_master/named_cells/kani_proofs.rs"]
mod kani_proofs;

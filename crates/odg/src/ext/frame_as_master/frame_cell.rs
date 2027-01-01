//! The cells that say the frame of a two-dimensional shape.

use diacraft_doc::{Cell, FormulaSlot};

/// A cell that says the frame of a two-dimensional shape: where it is, its size, and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameCell {
    PinX,
    PinY,
    LocPinX,
    LocPinY,
    Width,
    Height,
    Angle,
    FlipX,
    FlipY,
}

impl FrameCell {
    /// All of them, in the order that an item names them in.
    pub(crate) const ALL: [FrameCell; 9] = [
        FrameCell::PinX,
        FrameCell::PinY,
        FrameCell::LocPinX,
        FrameCell::LocPinY,
        FrameCell::Width,
        FrameCell::Height,
        FrameCell::Angle,
        FrameCell::FlipX,
        FrameCell::FlipY,
    ];

    /// The name of the cell.
    pub(crate) fn name(self) -> &'static str {
        match self {
            FrameCell::PinX => "PinX",
            FrameCell::PinY => "PinY",
            FrameCell::LocPinX => "LocPinX",
            FrameCell::LocPinY => "LocPinY",
            FrameCell::Width => "Width",
            FrameCell::Height => "Height",
            FrameCell::Angle => "Angle",
            FrameCell::FlipX => "FlipX",
            FrameCell::FlipY => "FlipY",
        }
    }

    /// The cell of this name, or `None` for a name that is none of a frame.
    pub(crate) fn of(name: &str) -> Option<FrameCell> {
        FrameCell::ALL.into_iter().find(|cell| cell.name() == name)
    }

    /// The side that the cell is a place along, when it says where the pin is in the shape's own frame.
    pub(crate) fn side(self) -> Option<FrameCell> {
        match self {
            FrameCell::LocPinX => Some(FrameCell::Width),
            FrameCell::LocPinY => Some(FrameCell::Height),
            _ => None,
        }
    }

    /// Whether it says how the shape is turned or flipped. The markup of a shape that stands upright gives no such cell, which is 0.
    pub(crate) fn is_a_turn(self) -> bool {
        matches!(self, FrameCell::Angle | FrameCell::FlipX | FrameCell::FlipY)
    }
}

/// Whether the cell of a master holds a formula that an instance has from it: one that is more than a number.
pub(crate) fn is_a_formula(cell: &Cell) -> bool {
    matches!(&cell.formula, FormulaSlot::Local(formula) if formula.source.trim().parse::<f64>().is_err())
}

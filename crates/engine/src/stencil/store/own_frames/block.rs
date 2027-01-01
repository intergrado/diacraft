//! The text block: its pin, its size and its angle; the local pin is its middle, unless it says another height.

use super::Point;

/// The text block: its pin, its size and its angle; the local pin is its middle, unless it says another height.
pub(super) struct Block {
    pub(super) pin: Point,
    pub(super) size: Point,
    pub(super) angle: Option<&'static str>,
    /// Whether the block has no margins; else it keeps the ones the family made.
    pub(super) bare: bool,
    /// How high in the block its pin is, where that is not the middle.
    pub(super) low: Option<String>,
}

impl Block {
    pub(super) fn new(pin: Point, size: Point) -> Block {
        Block { pin, size, angle: None, bare: false, low: None }
    }
}

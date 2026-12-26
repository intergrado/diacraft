//! The text block that a row of the table writes: where it is pinned, how wide and tall it is, and how it is turned.

/// A side of a block. None is as long as its words: a length the words set would not follow the drawing's scale, as every other length of a master does.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil::model) enum Side {
    /// This share of the shape's side.
    Share(f64),
    /// This share of the shape's other side: a block that stands upright.
    Across(f64),
    /// This many inches of paper.
    Inches(f64),
}

/// A block: the pin as shares of the shape's box, the sides, the local pin as shares of the block and the angle.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil::model) struct Block {
    pub pin: (f64, f64),
    pub width: Side,
    pub height: Side,
    pub local: (f64, f64),
    pub degrees: f64,
}

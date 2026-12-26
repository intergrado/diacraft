//! What a read of the file says of the words of one shape, for the save that compares the shape with it.

use super::WordBlock;

/// What the markup of a shape of the file says of its words, for the save that compares the shape with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MarkupWords {
    /// The block the markup gives the words.
    pub block: WordBlock,
    /// The shape has exactly one of the two mirrors in the markup.
    pub mirrored: bool,
    /// The shape's own style says whether the frame grows as high as its words (`draw:auto-grow-height`): a save that writes the words again adds nothing to it.
    pub says_height: bool,
    /// The shape was read without the cells of its markup, since DiaCraft's data on its style is of a build that did not know them.
    pub by_data_alone: bool,
}

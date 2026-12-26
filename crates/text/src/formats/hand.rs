//! How a run of a handwritten block is written, and at what size (`hand-drawn.md`).

/// 10 points, in paper inches: the smallest size that reads in the handwriting face.
const SMALLEST: f64 = 10.0 / 72.0;

/// How a run is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Hand {
    /// In its own faces: the block is not handwritten.
    #[default]
    Unused,
    /// In the handwriting face, and in its own faces where that one lacks a letter.
    Writes,
    /// In its own face, at its own size, though the block is handwritten: the face maps its characters as symbols, which would turn into letters.
    KeepsSigns,
}

impl Hand {
    /// The size, paper inches, that letters whose cell says `size` are laid out at: a small one counts as 10 points for a run written by hand, and 0
    /// stays 0.
    pub fn size(self, size: f64) -> f64 {
        if self == Hand::Writes && size > 0.0 && size < SMALLEST { SMALLEST } else { size }
    }
}

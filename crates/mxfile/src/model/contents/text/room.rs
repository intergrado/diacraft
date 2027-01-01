//! What a row of `Paragraph` holds: the alignment, the direction and the spaces, indents and line height of a paragraph.

use diacraft_doc::{Cell as ModelCell, round9};

use crate::PaperScale;
use crate::html::ParaSpace;

/// The cells of the five lengths, in the order of [`ParaKey::lengths`].
const LENGTHS: [&str; 5] = ["SpBefore", "SpAfter", "IndLeft", "IndRight", "IndFirst"];

/// What a row of `Paragraph` is keyed by, so that two paragraphs of one alignment and two directions, or two indents, are two rows. A length is in inches on paper, as bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ParaKey {
    align: u8,
    flags: u8,
    /// `SpBefore`, `SpAfter`, `IndLeft`, `IndRight` and `IndFirst`.
    lengths: [u64; 5],
    /// `SpLine`, when it is not the plain 1.2.
    line: Option<u64>,
}

impl ParaKey {
    /// The row the cell's style gives: no space and no indent.
    pub(super) fn of_style(align: u8, flags: u8) -> ParaKey {
        ParaKey { align, flags, lengths: [0; 5], line: None }
    }

    /// The row of a paragraph whose spaces and indents, in px, are `space`, on a page of the scale `paper`.
    pub(super) fn of(align: u8, flags: u8, space: &ParaSpace, paper: PaperScale) -> ParaKey {
        let bits = |px: f64| {
            let inches = round9(paper.inches(px));
            // No length is one key, however it was signed.
            if inches == 0.0 { 0 } else { inches.to_bits() }
        };
        let lengths = [space.before, space.after, space.left, space.right, space.first].map(bits);
        ParaKey { align, flags, lengths, line: space.line.map(f64::to_bits) }
    }

    /// The cells of the row: `HorzAlign`, `Flags` 1 for a right-to-left paragraph (a left-to-right one says nothing of the direction), and what is not the plain of the lengths and `SpLine`.
    pub(super) fn cells(&self) -> Vec<(&'static str, ModelCell)> {
        let mut cells: Vec<(&str, ModelCell)> = vec![("HorzAlign", ModelCell::number(f64::from(self.align)))];
        if self.flags != 0 {
            cells.push(("Flags", ModelCell::number(f64::from(self.flags))));
        }
        for (name, bits) in LENGTHS.into_iter().zip(self.lengths) {
            if bits != 0 {
                cells.push((name, ModelCell::inches(f64::from_bits(bits))));
            }
        }
        if let Some(line) = self.line {
            cells.push(("SpLine", ModelCell::number(f64::from_bits(line))));
        }
        cells
    }
}

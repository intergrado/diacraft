//! The neutral document: a title, the lines under it, and a bounded list of blocks.

use crate::block::{Block, Cost};
use crate::error::Error;
use crate::limits::{MAX_BLOCKS, MAX_CELLS, MAX_PICTURES, MAX_TEXT_BYTES};

/// A document of blocks, the input of every writer.
///
/// The blocks are private: [`Report::push`] counts them and refuses past a limit, so no writer needs an account of its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// The title of the document.
    pub title: String,
    /// A second line under the title; empty for none.
    pub subtitle: String,
    /// The language of the text, as a tag such as `en-US`.
    pub lang: Option<String>,
    /// The heading of the table of contents, in the caller's words.
    pub contents_title: String,
    /// Whether the document has no table of contents. Its headings keep their numbers.
    pub without_contents: bool,
    /// The lines under the title, each a name and its value, such as Author and Version.
    pub facts: Vec<(String, String)>,
    blocks: Vec<Block>,
    spent: Cost,
}

impl Report {
    /// Adds `block` at the end. A refused block leaves the report as it was.
    pub fn push(&mut self, mut block: Block) -> Result<(), Error> {
        if self.blocks.len() >= MAX_BLOCKS {
            return Err(Error::TooManyBlocks);
        }
        block.check()?;
        self.spent = add(self.spent, block.cost())?;
        block.fill();
        self.blocks.push(block);
        Ok(())
    }

    /// The blocks, in order.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }
}

/// What the blocks take with `more` added, refused past a limit.
fn add(spent: Cost, more: Cost) -> Result<Cost, Error> {
    let total = Cost {
        text: spent.text.saturating_add(more.text),
        cells: spent.cells.saturating_add(more.cells),
        pictures: spent.pictures.saturating_add(more.pictures),
    };
    if total.text > MAX_TEXT_BYTES {
        Err(Error::TooMuchText)
    } else if total.cells > MAX_CELLS {
        Err(Error::TooManyCells)
    } else if total.pictures > MAX_PICTURES {
        Err(Error::TooManyPictures)
    } else {
        Ok(total)
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/report/src/report/tests.rs"]
mod tests;

//! A text written in Markdown, read once into the blocks every output shows.
//!
//! The shared engine craft-markdown reads the text. This module prepares the text for it, holds back what an output must not show, and shows a text past a limit as it was
//! typed.

mod blocks;
mod levels;
mod limits;
mod lines;
mod numbers;
mod runs;

use crate::block::Block;
use crate::run::Run;
use crate::text_kind::TextKind;
use blocks::Blocks;

/// A text as the outputs show it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Documentation {
    /// The blocks, in order; none for a blank text.
    pub blocks: Vec<Block>,
    /// Whether the text is past a limit, and so shown as it was typed.
    pub plain: bool,
    /// The links whose address [`Link::address`](crate::Link::address) refuses. Their words stay, with no link.
    pub links_dropped: u32,
    /// The pictures. Each is shown as its alternative text.
    pub pictures: u32,
}

/// Reads `text` as Markdown.
///
/// A line end inside a paragraph stays a line break. A blank text gives no block. A text of more than 65,536 characters, 2,000 blocks, 32 levels of quotes and lists or 4,096 table
/// cells gives [`plain`] paragraphs, and so does one that would keep the reader busy without giving anything to show.
pub fn read(text: &str) -> Documentation {
    let text = lines::with_line_feeds(text);
    if text.trim().is_empty() {
        return Documentation::default();
    }
    if !limits::may_be_read(&text) {
        return plain(&text);
    }
    craft_flow::begin_import();
    let flow = craft_markdown::parse(&lines::marked(&text));
    let blocks = Blocks::of(&flow.blocks);
    // The reader says so when it left cells of a table out, for a table of too many columns too.
    if !blocks.are_within_limits() || craft_flow::Dropped::TableCells.reported() {
        return plain(&text);
    }
    let mut read = blocks.into_documentation();
    if craft_flow::Dropped::Link.reported() {
        // The reader keeps no address of more than 8 KiB, and says only that there was one.
        read.links_dropped = read.links_dropped.saturating_add(1);
    }
    read
}

/// `text` as it was typed, in paragraphs parted by its blank lines. Past the most blocks a text has, the last paragraph holds the rest.
pub fn plain(text: &str) -> Documentation {
    let text = lines::with_line_feeds(text);
    let mut blocks = Vec::new();
    let mut rest = if text.trim().is_empty() { "" } else { text.trim_matches('\n') };
    while blocks.len() + 1 < limits::MAX_BLOCKS
        && let Some((first, after)) = rest.split_once("\n\n")
    {
        blocks.push(typed(first));
        rest = after.trim_start_matches('\n');
    }
    if !rest.is_empty() {
        blocks.push(typed(rest));
    }
    Documentation { blocks, plain: true, ..Documentation::default() }
}

fn typed(text: &str) -> Block {
    Block::Text { kind: TextKind::Paragraph, runs: vec![Run::plain(text)] }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/report/src/markdown/tests.rs"]
mod tests;

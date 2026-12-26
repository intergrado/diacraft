//! The web page of a report, and a fragment of it for a table cell.

mod blocks;
mod escape;
mod inline;
mod lists;
mod options;
mod out;
mod page;
mod tables;

pub use escape::{CONTENT_POLICY, escape, lang_attr};
pub use options::Options;

use crate::block::Block;
use crate::error::Error;
use crate::report::Report;

/// What gives the writer the markup of a picture.
pub trait Pictures {
    /// The markup of the picture of `slot`: an inline `<svg>`, or an `<img>` with a `data:` address. It is trusted and written as it is. `room` is the most bytes that still fit.
    fn markup(&mut self, slot: u32, room: usize) -> Result<String, String>;
}

/// How a fragment writes a heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Headings {
    /// As a heading one level below its own, at most the sixth.
    Kept,
    /// As a bold paragraph, for a table cell.
    Bold,
}

/// The report as one web page, UTF-8 with no byte order mark. The page loads nothing and runs nothing.
pub fn write(report: &Report, pictures: &mut dyn Pictures, options: &Options<'_>) -> Result<Vec<u8>, Error> {
    page::write(report, pictures, options)
}

/// Appends `blocks` to `out` as a fragment, where a picture shows its alternative text. `cap` is the most bytes `out` may hold; past it the call fails and `out` stays as it was.
pub fn write_blocks(out: &mut String, blocks: &[Block], headings: Headings, cap: usize) -> Result<(), Error> {
    let start = out.len();
    let mut writer = blocks::Writer::new(out::Out::new(out, cap), headings, None, None);
    let written = blocks.iter().try_for_each(|block| writer.block(block, None)).and_then(|()| writer.end_lists());
    if written.is_err() {
        out.truncate(start);
    }
    written
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/report/src/html/tests.rs"]
mod tests;

//! The Unicode blocks: where each begins and ends, and its name.

mod table;

pub use table::BLOCKS;

/// A Unicode block: a run of code points and its name, which is Unicode's and is not translated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub first: u32,
    pub last: u32,
    pub name: &'static str,
}

/// The block that holds `c`, or `None` for a code point in no block.
pub fn block_of(c: impl Into<u32>) -> Option<&'static Block> {
    let code = c.into();
    let after = BLOCKS.partition_point(|block| block.first <= code);
    BLOCKS.get(after.checked_sub(1)?).filter(|block| code <= block.last)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/fonts/src/blocks/tests.rs"]
mod tests;

//! Reads the texts that `build.rs` deflates into the program: the stencil index and the tables of the stencils. Every build packs them, so that there is
//! one way to read them.

use std::io::Read as _;

/// The most bytes a table is read to: the largest, the one of the handles' tips, is about 170 KB.
const MAX_TABLE_BYTES: u64 = 4 * 1024 * 1024;

/// The text of `pack`, read to `limit` bytes. A pack that is no deflate stream, a text that is not UTF-8 and one past `limit` give `None`; the packs are the program's own, so that
/// one that was cut is not told from a whole one.
pub(super) fn text(pack: &[u8], limit: u64) -> Option<String> {
    let mut text = String::new();
    let read = flate2::read::DeflateDecoder::new(pack).take(limit.saturating_add(1)).read_to_string(&mut text).ok()?;
    (u64::try_from(read).ok()? <= limit).then_some(text)
}

/// The table of `pack`, one of the packs that `build.rs` makes of the tables: empty for a pack that [`text`] cannot read, which the test of each table rules out.
pub(super) fn table(pack: &[u8]) -> String {
    text(pack, MAX_TABLE_BYTES).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/packed/tests.rs"]
mod tests;

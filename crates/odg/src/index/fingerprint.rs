//! What tells the file that an index goes with from another: the checksum and the size of each part that the index was made from.

use diacraft_container::zip::Entry;

/// What a read or a save knew of the file its index goes with, for a later save to find out that the bytes it is given are that file: the checksum and the size that the package's directory states for
/// each part the index and the pages it holds come from. A part the package lacks is zeros. A flat document is one part, whole, in the place of the content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fingerprint {
    pub content: (u32, u64),
    pub styles: (u32, u64),
    pub meta: (u32, u64),
    /// DiaCraft's document file.
    pub docfile: (u32, u64),
}

impl Fingerprint {
    /// The fingerprint of a package whose directory has the row that `row` gives for the name of a part.
    pub(crate) fn of_rows<'e>(row: impl Fn(&str) -> Option<&'e Entry>) -> Fingerprint {
        let of = |name: &str| row(name).map_or((0, 0), |entry| (entry.crc, entry.size));
        Fingerprint { content: of("content.xml"), styles: of("styles.xml"), meta: of("meta.xml"), docfile: of(crate::ext::docfile::PATH) }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/index/fingerprint/tests.rs"]
mod tests;

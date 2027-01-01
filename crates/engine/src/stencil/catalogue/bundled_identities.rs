//! The identities of the masters of the six bundled stencils, the crops and the electrical clipart: they are DiaCraft's own as the masters of the tables are, and their `BaseID`s are of no series
//! ([`known_master`](crate::stencil::known_master) does not know them). They are in `bundled_identities.tsv`, with those that a release wrote and the files no longer hold; a test holds it against the files.

use std::collections::HashSet;
use std::sync::LazyLock;

use diacraft_doc::Master;

use crate::stencil::packed;

/// The table: an identity to a line; a line that begins with `#` says what follows.
static TABLE: LazyLock<String> = LazyLock::new(|| packed::table(PACK));

/// `bundled_identities.tsv`, deflated by `build.rs`.
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bundled-identities.bin"));

/// Whether `master` is a copy of a master of a bundled stencil, by its `BaseID`, compared whole, in any case, with white space round it.
pub(crate) fn is_bundled(master: &Master) -> bool {
    static IDENTITIES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| rows().collect());
    // An identity is 38 characters: a longer text is none of them and is not copied.
    master.raw.get("BaseID").is_some_and(|guid| guid.len() <= 64 && IDENTITIES.contains(guid.trim().to_ascii_uppercase().as_str()))
}

/// The identities of the table, in its order.
fn rows() -> impl Iterator<Item = &'static str> {
    TABLE.lines().filter(|line| !line.starts_with('#'))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/bundled_identities/tests.rs"]
mod tests;

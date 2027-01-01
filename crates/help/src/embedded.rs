//! The help tree this crate was built with.
//!
//! `build.rs` reads the help tree of the repository (`host::HELP_TREE`, and the catalogs in `host::CATALOG_TREE`) and writes constants that hold its files: the desktop
//! programs embed everything, the browser build only the three tables (the topics are fetched there, one file for a language). The tables are deflated in every build,
//! so that there is one way to read them.

use std::io::Read as _;
use std::sync::OnceLock;

use crate::bundle::from_static;
use crate::{Bundle, MAX_TABLE_BYTES, Parts, tally};

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// The topics embedded at build time, as their files have them: the file's name and its text (none in the browser build). What a host packs into one file
/// (`catalog::pack`) from what it was built with.
pub fn embedded_topics() -> &'static [(&'static str, &'static str)] {
    TOPICS
}

/// The help tree embedded at build time, read once.
pub fn embedded() -> &'static Bundle {
    static BUNDLE: OnceLock<Bundle> = OnceLock::new();
    BUNDLE.get_or_init(|| {
        tally::tree_read();
        let [tips, map, sections] = [TIPS, MAP, SECTIONS].map(unpacked);
        from_static(&Parts { topics: TOPICS, tips: &tips, map: &map, sections: &sections, catalogs: &[] }, CATALOGS)
    })
}

/// The text of a table as `build.rs` packed it. A pack that is cut or is no deflate stream, a text that is not UTF-8 and one past [`MAX_TABLE_BYTES`] give an empty table.
fn unpacked(pack: &[u8]) -> String {
    let mut text = String::new();
    let limit = MAX_TABLE_BYTES as u64;
    let read = flate2::read::DeflateDecoder::new(pack).take(limit.saturating_add(1)).read_to_string(&mut text);
    if read.is_ok() && text.len() <= MAX_TABLE_BYTES { text } else { String::new() }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/help/src/embedded/tests.rs"]
mod tests;

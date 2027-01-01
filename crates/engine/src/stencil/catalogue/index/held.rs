//! Which records the program holds. Every program but the browser's carries the whole index. The browser's carries the first line of every stencil and the whole of the two
//! built-in ones, and takes the whole index from the page once ([`take`]). Records are never let go, so a reference to one stays good after the others have come.

use std::sync::{LazyLock, OnceLock};

use super::{Stencil, decode, format, packing};
use crate::tally::stencil as tally;
use crate::test_support::first_rows;

/// The whole index, checked and deflated by `build.rs`: the browser's program is built without it.
#[cfg(not(target_arch = "wasm32"))]
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/stencil-index.bin"));
#[cfg(target_arch = "wasm32")]
static PACK: &[u8] = &[];

/// The mark of the whole index as text ([`packing::mark`]).
const MARK: u64 = include!(concat!(env!("OUT_DIR"), "/stencil-index-mark.rs"));

/// The ids of the built-in stencils a new session has open, in the order of the catalogue: the shipped ones that are open by default.
pub(in crate::stencil) const OPEN_BY_DEFAULT: &[&str] = include!(concat!(env!("OUT_DIR"), "/open-by-default.rs"));

/// The whole index the page handed over.
static TAKEN: OnceLock<Vec<Stencil>> = OnceLock::new();

/// A table made of the records, once of those the program came with and, in a program that takes the whole index from its page, once more of all of them. What was read of the
/// first table stays good.
pub(in crate::stencil) struct Made<T: 'static> {
    of_first: OnceLock<T>,
    of_all: OnceLock<T>,
}

impl<T> Made<T> {
    pub(in crate::stencil) const fn new() -> Made<T> {
        Made { of_first: OnceLock::new(), of_all: OnceLock::new() }
    }

    /// The table of the records there are now, which `make` makes when it is first asked for.
    pub(in crate::stencil) fn get(&'static self, make: impl FnOnce() -> T) -> &'static T {
        if is_whole() { &self.of_all } else { &self.of_first }.get_or_init(make)
    }
}

/// The records of the index, read once; `None` for a pack that holds none.
pub(in crate::stencil) fn records() -> Option<&'static [Stencil]> {
    static CARRIED: LazyLock<Option<Vec<Stencil>>> = LazyLock::new(|| {
        tally::index_decoded();
        decode(PACK)
    });
    static FIRST: LazyLock<Option<Vec<Stencil>>> = LazyLock::new(|| {
        tally::index_decoded();
        first_rows::pack().and_then(decode)
    });
    if let Some(taken) = TAKEN.get() {
        return Some(taken);
    }
    if first_rows::pack().is_some() { FIRST.as_deref() } else { CARRIED.as_deref() }
}

/// Whether the rows of every stencil's masters are here.
pub(in crate::stencil) fn is_whole() -> bool {
    TAKEN.get().is_some() || first_rows::pack().is_none()
}

/// Takes the whole index from `text`, the pack as `packing.rs` writes it → whether it is the one this program was built with. Once taken, it stays.
pub(in crate::stencil) fn take(text: &[u8]) -> bool {
    if packing::mark(text) != MARK {
        return false;
    }
    let read = std::str::from_utf8(text).ok().and_then(|text| format::unpack(text).ok());
    read.is_some_and(|all| TAKEN.set(all).is_ok())
}

//! What the tests read of the classes of a part's units: the sections that were looked at for them.

use super::SECTIONS_LOOKED_AT;

/// How many sections the calling thread has looked at to find the equal units of the parts it wrote: the tests hold the work of a save to the sections that a drawing holds, and not to the
/// places that share them.
#[must_use]
pub fn sections_looked_at() -> u64 {
    SECTIONS_LOOKED_AT.with(std::cell::Cell::get)
}

//! One stencil's scales: the table's row.

use super::master_scale::MasterScale;
use super::unit_scale::UnitScale;

/// One stencil's scales: the table's row.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StencilScale {
    /// The stencil's id.
    pub stencil: &'static str,
    /// Other stencils whose masters the row holds for (an older set of the same masters, by its own id).
    pub also: &'static [&'static str],
    pub metric: UnitScale,
    pub us: UnitScale,
    /// The masters that differ.
    pub masters: &'static [MasterScale],
}

impl StencilScale {
    /// The row's entry for the master `local` (its id within the stencil), not counting an entry of one stencil of the row.
    pub(crate) fn master(&self, local: &str) -> Option<&'static MasterScale> {
        let masters: &'static [MasterScale] = self.masters;
        masters.iter().find(|m| m.only.is_none() && same_key(m.master, local))
    }

    /// The row's entry for `local` of `stencil`: one made for that stencil, else the row's own.
    pub(crate) fn master_in(&self, stencil: &str, local: &str) -> Option<&'static MasterScale> {
        let masters: &'static [MasterScale] = self.masters;
        masters.iter().find(|m| m.only.is_some_and(|only| only == stencil) && same_key(m.master, local)).or_else(|| self.master(local))
    }
}

/// Whether two keys compare as a lookup compares them: ASCII letter case aside, a hyphen and a space as an underscore. Allocates nothing.
pub(crate) fn same_key(a: &str, b: &str) -> bool {
    let fold = |c: u8| match c {
        b'-' | b' ' => b'_',
        other => other.to_ascii_lowercase(),
    };
    a.len() == b.len() && a.bytes().map(fold).eq(b.bytes().map(fold))
}

//! What became of the rows of a master shape, for the shapes that take theirs from it.

use std::collections::BTreeSet;

use super::each_kind::{EachKind, RunRows};

/// The rows of a master shape whose words were given numbers.
#[derive(Clone, Debug, Default)]
pub(super) struct OfMaster {
    /// The row that each run of its words stood on, by the number that the run has now. `None` for a kind whose rows stand where they stood.
    pub(super) runs: RunRows,
    /// The numbers under which there is another row than there was, or none.
    pub(super) others: EachKind<BTreeSet<u32>>,
}

impl OfMaster {
    /// The master shape whose runs are `runs` now, or `None` where each row stands where it stood.
    pub(super) fn of(runs: &RunRows) -> Option<OfMaster> {
        let others = EachKind::of(|kind| runs.get(kind).as_deref().map(moved).unwrap_or_default());
        if !others.any(|moved| !moved.is_empty()) {
            return None;
        }
        let runs = EachKind::of(|kind| runs.get(kind).clone().filter(|_| !others.get(kind).is_empty()));
        Some(OfMaster { runs, others })
    }
}

/// The numbers of rows that say something else once the runs that stood on `runs` have the numbers of their places: each of a run that stood on another row, and each old one past the last.
pub(super) fn moved(runs: &[u32]) -> BTreeSet<u32> {
    let places = || (0u32..).zip(runs.iter().copied());
    let last = u32::try_from(runs.len()).unwrap_or(u32::MAX);
    let taken = places().filter(|(new, old)| new != old).map(|(new, _)| new);
    taken.chain(runs.iter().copied().filter(|old| *old >= last)).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/pages/text_runs/of_master/tests.rs"]
mod tests;

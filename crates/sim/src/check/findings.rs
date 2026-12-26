//! The list of findings while it grows, and how it is put in order.

use super::{Finding, FindingKind, Place, Weight};
use crate::limits::MAX_FINDINGS;

/// Findings in the order they were made.
#[derive(Default)]
pub(super) struct Findings(Vec<Finding>);

impl Findings {
    pub(super) fn stops(&mut self, at: Place, kind: FindingKind, words: impl Into<String>) {
        self.0.push(Finding { weight: Weight::Stops, at, kind, words: words.into() });
    }

    pub(super) fn missing(&mut self, at: Place, kind: FindingKind, words: impl Into<String>) {
        self.0.push(Finding { weight: Weight::Missing, at, kind, words: words.into() });
    }

    pub(super) fn warns(&mut self, at: Place, kind: FindingKind, words: impl Into<String>) {
        self.0.push(Finding { weight: Weight::Warns, at, kind, words: words.into() });
    }

    /// The findings in the order of their places, those of one place as they were made. When there are more than [`MAX_FINDINGS`], those that weigh
    /// least go first, from the end.
    pub(super) fn in_order(self) -> Vec<Finding> {
        let mut list = self.0;
        list.sort_by_key(|finding| finding.at);
        if list.len() <= MAX_FINDINGS {
            return list;
        }
        let mut room = MAX_FINDINGS;
        let [stops, missing, warns] = [Weight::Stops, Weight::Missing, Weight::Warns].map(|weight| {
            let kept = list.iter().filter(|finding| finding.weight == weight).count().min(room);
            room -= kept;
            kept
        });
        let mut left = [(Weight::Stops, stops), (Weight::Missing, missing), (Weight::Warns, warns)];
        list.retain(|finding| {
            left.iter_mut().find(|(weight, _)| *weight == finding.weight).is_some_and(|(_, left)| {
                let keeps = *left > 0;
                *left = left.saturating_sub(1);
                keeps
            })
        });
        list
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/check/findings/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/sim/src/check/findings/kani_proofs.rs"]
mod kani_proofs;

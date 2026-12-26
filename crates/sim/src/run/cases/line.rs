//! Who came first.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::ids::NodeId;
use crate::run::slots::Place;

/// Tokens in the order of their coming, for each case and element. A token leaves from any place in the line.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::run) struct Line(BTreeSet<Entry>);

/// The case, the element, the number of the event in which the token came there, and the token.
type Entry = (u32, NodeId, u32, Place);

impl Line {
    pub(in crate::run) fn add(&mut self, entry: Entry) {
        self.0.insert(entry);
    }

    pub(in crate::run) fn remove(&mut self, entry: Entry) {
        self.0.remove(&entry);
    }

    /// The tokens of `case` that stand at `node`, each behind its number, who came first before the others.
    pub(in crate::run) fn at(&self, case: u32, node: NodeId) -> impl Iterator<Item = (u32, Place)> {
        let (first, last) = (Place(NonZeroU32::MIN), Place(NonZeroU32::MAX));
        self.0.range((case, node, 0, first)..=(case, node, u32::MAX, last)).map(|(.., number, place)| (*number, *place))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sim/src/run/cases/line/tests.rs"]
mod tests;

//! Which master of one drawing is which of the other, for a comparison of the two.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::sync::Arc;

use diacraft_doc::{Master, SharedVec};

use crate::stencil::Lasting;

/// The masters of two drawings, paired by their places in the two lists.
pub(super) struct MasterPairs {
    /// For each master of the older drawing the one of the newer drawing that it is.
    pub(super) old_to_new: Vec<Option<usize>>,
    /// Whether each master of the newer drawing is in a pair.
    pub(super) taken: Vec<bool>,
}

impl MasterPairs {
    /// By the `ID` where both have the same `BaseID`, for a master a person changed is the one it was; then by the `UniqueID`, then by the universal name. One with no
    /// `BaseID` that was renamed has only its `ID` and its shapes left. Of several that are alike the first goes with the first.
    pub(super) fn of(old: &SharedVec<Arc<Master>>, new: &SharedVec<Arc<Master>>) -> MasterPairs {
        let mut pairs = MasterPairs { old_to_new: vec![None; old.len()], taken: vec![false; new.len()] };
        pairs.pair(old, new, |m| m.raw.get("BaseID").filter(|base| !base.trim().is_empty()).map(|base| (m.id, base.trim().to_ascii_uppercase())));
        // A copy that a drop brought back beside the changed master has the `UniqueID` the changed one had, and one that is paired already is no other's.
        pairs.pair(old, new, unique_id);
        pairs.pair(old, new, |m| Some(master_name(m)));
        pairs.pair_renamed(old, new);
        pairs
    }

    /// Pairs the masters that have no partner yet and of which the newer is the older one with another name ([`Lasting::is_renamed`]).
    fn pair_renamed(&mut self, old: &SharedVec<Arc<Master>>, new: &SharedVec<Arc<Master>>) {
        let left = new.iter().enumerate().zip(&self.taken).filter(|(_, taken)| !**taken);
        // Of several with one `ID`, as a hostile file has them, the first.
        let mut by_id: HashMap<u32, usize> = HashMap::new();
        for ((at, master), _) in left {
            by_id.entry(master.id).or_insert(at);
        }
        for (slot, was) in self.old_to_new.iter_mut().zip(old.iter()).filter(|(slot, _)| slot.is_none()) {
            let Some((at, now)) = by_id.get(&was.id).and_then(|at| Some((*at, new.get(*at)?))) else { continue };
            if Lasting::is_renamed(now, was) {
                by_id.remove(&was.id);
                *slot = Some(at);
                if let Some(taken) = self.taken.get_mut(at) {
                    *taken = true;
                }
            }
        }
    }

    /// Pairs the masters that have no partner yet and one key.
    fn pair<'a, K: Eq + Hash>(&mut self, old: &'a SharedVec<Arc<Master>>, new: &'a SharedVec<Arc<Master>>, key: impl Fn(&'a Master) -> Option<K>) {
        let mut found: HashMap<K, VecDeque<usize>> = HashMap::new();
        for (at, _) in self.taken.iter().enumerate().filter(|(_, taken)| !**taken) {
            if let Some(key) = new.get(at).and_then(|m| key(m)) {
                found.entry(key).or_default().push_back(at);
            }
        }
        for (slot, master) in self.old_to_new.iter_mut().zip(old.iter()).filter(|(slot, _)| slot.is_none()) {
            let Some(at) = key(master).and_then(|key| found.get_mut(&key)).and_then(VecDeque::pop_front) else { continue };
            *slot = Some(at);
            if let Some(taken) = self.taken.get_mut(at) {
                *taken = true;
            }
        }
    }
}

/// The `UniqueID` a master carries, if it has one.
fn unique_id(master: &Master) -> Option<&str> {
    master.unique_id.as_deref().filter(|u| !u.is_empty())
}

/// The name a master is told by.
pub(super) fn master_name(master: &Master) -> String {
    master.name_u.as_deref().or(master.name.as_deref()).unwrap_or("").to_owned()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/diff/master_pairs/tests.rs"]
mod tests;

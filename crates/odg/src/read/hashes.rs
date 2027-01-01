//! The hashes a name of the file and a shared list of tab stops are found by.

use crate::read::styling::styles::Tab;

pub(super) fn name_hash(name: &str) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(name, &mut hasher);
    std::hash::Hasher::finish(&hasher)
}

/// The hash a list of tab stops is found by (`Reader::shared_tabs`): its length, and each stop's position, unit and alignment. Every field
/// of a stop takes part, so that two lists that differ in one are, but for a collision, found apart; a collision is then settled by comparing
/// the lists, which is what makes the list shared by identity the list that was asked for.
pub(super) fn tab_hash(tabs: &[Tab]) -> u64 {
    use std::hash::{Hash, Hasher};
    if crate::fault::collide() {
        return 0;
    }
    let mut hasher = std::hash::DefaultHasher::new();
    tabs.len().hash(&mut hasher);
    for tab in tabs {
        // `-0` and `0` are equal positions: one bit pattern for both.
        (tab.position.inches + 0.0).to_bits().hash(&mut hasher);
        (tab.position.unit as u8).hash(&mut hasher);
        tab.alignment.hash(&mut hasher);
    }
    hasher.finish()
}

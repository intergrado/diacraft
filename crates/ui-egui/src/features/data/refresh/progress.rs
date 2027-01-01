//! What the Progress column of the Refresh Data box says of each data set, and how many times it has said something.

use std::collections::BTreeMap;

/// What the Progress column says of each data set refreshed in this window.
#[derive(Default)]
pub(super) struct Progress {
    words: BTreeMap<u32, &'static str>,
    /// How many words have been said: it moves with every one, so that the box knows to read its rows again.
    said: u64,
}

impl Progress {
    /// Says `word` of the data set `set`.
    pub(super) fn say(&mut self, set: u32, word: &'static str) {
        self.words.insert(set, word);
        self.said = self.said.wrapping_add(1);
    }

    /// Says `word` of each of the data sets `sets`.
    pub(super) fn say_of(&mut self, sets: impl IntoIterator<Item = u32>, word: &'static str) {
        for set in sets {
            self.say(set, word);
        }
    }

    /// What was last said of the data set `set`: empty when nothing was.
    pub(super) fn word(&self, set: u32) -> &'static str {
        self.words.get(&set).copied().unwrap_or_default()
    }

    /// How many words have been said.
    pub(super) fn said(&self) -> u64 {
        self.said
    }
}

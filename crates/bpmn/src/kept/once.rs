//! A list that holds a word once.

use std::collections::HashSet;

/// Words in the order they are met, each once.
#[derive(Debug, Default)]
pub(crate) struct Once<'a> {
    words: Vec<&'a str>,
    seen: HashSet<&'a str>,
}

impl<'a> Once<'a> {
    pub(crate) fn add(&mut self, word: &'a str) {
        if self.seen.insert(word) {
            self.words.push(word);
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &'a str> {
        self.words.iter().copied()
    }
}

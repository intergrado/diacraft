//! What the markup says of the words of the shapes of a page, as the reader found it.

use std::collections::HashSet;

use super::PageShapes;
use crate::read::styling::words::MarkupWords;

impl PageShapes {
    /// The bytes that one note takes, in a map that is half empty after it grew.
    pub(crate) const MARKUP_WORDS: usize = 2 * (size_of::<(u32, MarkupWords)>() + 1);

    /// Notes what the markup says of the words of the shape `id`. The first note of an `ID` stands.
    pub(crate) fn note_markup_words(&mut self, id: u32, words: MarkupWords) {
        self.words.entry(id).or_insert(words);
    }

    /// What the markup says of the words of the shape `id`; `None` where they break at the shape's width and nothing places them.
    pub(crate) fn markup_words(&self, id: u32) -> Option<&MarkupWords> {
        self.words.get(&id)
    }

    /// Notes that the words of the shape `id` stand at the top by the reader's default.
    pub(crate) fn note_top_words(&mut self, id: u32) {
        self.top_words.insert(id);
    }

    /// Whether the words of the shape `id` stand at the top by the reader's default.
    pub(crate) fn has_top_words(&self, id: u32) -> bool {
        self.top_words.contains(&id)
    }

    /// Notes that the margins of `sides` of the words of the shape `id` are the reader's own.
    pub(crate) fn note_default_margins(&mut self, id: u32, sides: u8) {
        self.default_margins.entry(id).or_insert(sides);
    }

    /// The sides of the words of the shape `id` whose margins are the reader's own, as bits in the order of the margin cells.
    pub(crate) fn default_margins(&self, id: u32) -> u8 {
        self.default_margins.get(&id).copied().unwrap_or(0)
    }

    /// Takes what `held` says of the shapes `skipped` where this entry says nothing.
    pub(super) fn keep_markup_words(&mut self, held: &PageShapes, skipped: &HashSet<u32>) {
        for (id, words) in held.words.iter().filter(|(id, _)| skipped.contains(*id)) {
            self.words.entry(*id).or_insert_with(|| words.clone());
        }
        self.top_words.extend(held.top_words.intersection(skipped));
        for (id, sides) in held.default_margins.iter().filter(|(id, _)| skipped.contains(*id)) {
            self.default_margins.entry(*id).or_insert(*sides);
        }
    }
}

//! Many short lists in one allocation.

use crate::tally;

/// A list of items for each key from 0 on: the items of all keys one after the other, and where those of each key start.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lists<T> {
    /// One more than there are keys: the items of the key `k` are those from `starts[k]` to `starts[k + 1]`.
    starts: Vec<usize>,
    items: Vec<T>,
}

impl<T: Copy> Lists<T> {
    /// The lists of `keys` keys. `pairs` gives each item with its key and is walked twice. Items of one key keep their order, and one whose key is
    /// too large is left out.
    pub(super) fn new(keys: usize, pairs: impl Iterator<Item = (usize, T)> + Clone) -> Self {
        // First the length of each list, two places on, then the sums: `starts[k + 1]` is where the list of `k` starts, and moves to its end as it
        // fills.
        let mut starts = vec![0; keys + 2];
        let mut some = None;
        for (key, item) in pairs.clone().filter(|(key, _)| *key < keys) {
            tally::step();
            some = Some(item);
            if let Some(length) = starts.get_mut(key + 2) {
                *length += 1;
            }
        }
        let mut sum = 0;
        for start in &mut starts {
            tally::step();
            sum += *start;
            *start = sum;
        }
        let mut items = some.map_or_else(Vec::new, |some| vec![some; sum]);
        for (key, item) in pairs.filter(|(key, _)| *key < keys) {
            tally::step();
            if let Some(next) = starts.get_mut(key + 1) {
                if let Some(place) = items.get_mut(*next) {
                    *place = item;
                }
                *next += 1;
            }
        }
        starts.pop();
        Self { starts, items }
    }

    /// The items of `key`, none for a key that is too large.
    pub(crate) fn of(&self, key: usize) -> &[T] {
        tally::step();
        match (self.starts.get(key), self.starts.get(key + 1)) {
            (Some(start), Some(end)) => self.items.get(*start..*end).unwrap_or_default(),
            _ => &[],
        }
    }

    /// The items of all keys, one list after the other.
    pub(super) fn all(&self) -> &[T] {
        &self.items
    }

    /// Where the items of `key` stand in [`all`](Self::all).
    pub(super) fn span(&self, key: usize) -> (usize, usize) {
        match (self.starts.get(key), self.starts.get(key + 1)) {
            (Some(start), Some(end)) => (*start, *end),
            _ => (0, 0),
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/graph/lists/tests.rs"]
mod tests;

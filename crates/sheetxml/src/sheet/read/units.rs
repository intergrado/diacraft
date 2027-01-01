//! The units of one kind a sharing reader has met: the head of the list of the units under a key, and the units themselves in one array, each with the place of the next unit under its key.

use std::collections::HashMap;

use crate::model::BUCKET_MAX;

/// The end of a list of units.
const NO_UNIT: u32 = u32::MAX;

/// The units of one kind a sharing reader has met: the head of the list of the units under a key, and the units themselves in one array, each with the place of the next
/// unit under its key. A list is at most [`BUCKET_MAX`] long (a longer one is never made).
pub(super) struct Units<T> {
    heads: HashMap<u64, u32>,
    entries: Vec<(u32, T)>,
}

impl<T> Units<T> {
    /// The units under `key`, each with its place, the latest entered first.
    pub(super) fn under(&self, key: u64) -> impl Iterator<Item = (usize, &T)> {
        let mut at = self.heads.get(&key).copied().unwrap_or(NO_UNIT);
        std::iter::from_fn(move || {
            let place = usize::try_from(at).ok()?;
            let (next, unit) = self.entries.get(place)?;
            at = *next;
            Some((place, unit))
        })
    }

    /// Whether `key` has room for one more unit.
    pub(super) fn has_room(&self, key: u64) -> bool {
        self.under(key).take(BUCKET_MAX).count() < BUCKET_MAX && u32::try_from(self.entries.len()).is_ok_and(|n| n < NO_UNIT)
    }

    /// How many units there are: the place of the next one.
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    /// The units entered since there were `since`, to be put in the place of.
    pub(super) fn since(&mut self, since: usize) -> impl Iterator<Item = &mut T> {
        self.entries.iter_mut().skip(since).map(|(_, unit)| unit)
    }

    /// Enters `unit` under `key`, in front of the units that are there, and gives its place. A unit keeps its place, and its key, for as long as the table is.
    pub(super) fn enter(&mut self, key: u64, unit: T) -> Option<usize> {
        let place = self.entries.len();
        let at = u32::try_from(place).ok().filter(|at| *at != NO_UNIT)?;
        let next = self.heads.insert(key, at).unwrap_or(NO_UNIT);
        self.entries.push((next, unit));
        Some(place)
    }
}

impl<T> Default for Units<T> {
    fn default() -> Units<T> {
        Units { heads: HashMap::new(), entries: Vec::new() }
    }
}

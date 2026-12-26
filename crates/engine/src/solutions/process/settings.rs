//! What a drawing keeps for BPMN files: the settings of other programs and the technical details that no shape shows.
//!
//! DiaCraft's data has one entry for each content (`entry`), called by a key that is made of it (`key`). The shape, the page, the resource or the document that has the settings or the details
//! names the entry in a `User` row (`holder`), so whatever carries a shape and its rows carries them. A save leaves out what nothing names any more (`named`). `inspect` tells what the drawing
//! holds, and `removal` takes it out.
//!
//! **A setting may hold a password.** Nothing here puts a value, a text or the name of an element of one into a note, an answer or an error.

pub(crate) mod carry;
mod conditions;
mod entry;
mod holder;
mod holds;
mod inspect;
mod key;
mod less;
mod named;
mod removal;
mod said_name;
mod sheets;

pub use said_name::said_name;

pub(crate) use conditions::{CONDITION, CONDITION_LANGUAGE, holds_any as holds_conditions};
#[cfg_attr(not(test), expect(unused_imports, reason = "the writer of a BPMN file asks for the key of each element"))]
pub(crate) use holder::key_of;
pub(crate) use holder::{Holder, holders, key_in, name_entries};
pub(crate) use inspect::{answer as inspected, details_answer as inspected_details, details_holders, settings_holders};
pub(crate) use named::{to_save, to_save_shared, with_entries_of};
pub(crate) use removal::{holds_any, remove_details, remove_everything, remove_settings};
pub(crate) use said_name::without_user;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_bpmn::model::Settings;
use diacraft_doc::{Document, RawElement, RawNode};
use diacraft_native::fragment::SETTINGS_CHILD;

use entry::{ENTRY, KEY, ours};

/// The entries of a drawing by their keys, read once. Of two with one key the first counts.
#[derive(Clone, Debug, Default)]
pub(crate) struct Store<'a> {
    /// The data and the element of the entries, which their declarations may stand on.
    around: Vec<&'a RawElement>,
    entries: HashMap<&'a str, &'a RawElement>,
}

impl<'a> Store<'a> {
    /// The entries of `doc`. Data of another version holds none that this build reads.
    pub(crate) fn of(doc: &'a Document) -> Store<'a> {
        let (Some(data), Some(list)) = (doc.diacraft.as_deref(), doc.diacraft_child_as_given(SETTINGS_CHILD)) else { return Store::default() };
        let around = vec![data, list];
        let mut entries = HashMap::new();
        for entry in ours(list, ENTRY, &around) {
            if let Some(key) = entry.attrs.get(KEY) {
                entries.entry(key).or_insert(entry);
            }
        }
        Store { around, entries }
    }

    /// The entries with their keys, in the order of the data, one for each key.
    pub(super) fn in_order(&self) -> impl Iterator<Item = (&'a str, &'a RawElement)> + '_ {
        let list = self.around.get(1).copied();
        let all = list.into_iter().flat_map(|list| ours(list, ENTRY, &self.around));
        let keyed = all.filter_map(|entry| Some((entry.attrs.get(KEY)?, entry)));
        keyed.filter(|(key, entry)| self.entries.get(key).is_some_and(|first| std::ptr::eq(*first, *entry)))
    }

    /// Whether the drawing has an entry `key`.
    pub(crate) fn has(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// The settings of the entry `key`, `None` when the drawing has no such entry.
    pub(crate) fn get(&self, key: &str) -> Option<Settings> {
        self.entries.get(key).map(|entry| entry::read(entry, &self.around))
    }

    /// Makes sure that `doc` has an entry for each of `given`, with one write for all of them. Content that the drawing has under its key gets no second entry, and other content that has the same
    /// key gets one of its own. What is there stays as it is. → the key of each, in the order given; none at all when the data is of another version, which is not changed.
    pub(crate) fn add(doc: &mut Document, given: &[Settings]) -> Vec<Arc<str>> {
        if given.is_empty() || doc.diacraft_is_of_another_version() {
            return Vec::new();
        }
        let mut keys = Vec::with_capacity(given.len());
        let mut made: Vec<RawElement> = Vec::new();
        let there = Store::of(doc);
        let mut places: HashMap<Arc<str>, usize> = HashMap::new();
        for settings in given {
            let entry = entry::made_of(settings);
            let stamp = key::stamp(&entry).text();
            let (key, is_new) = free_or_same(&stamp, |key| {
                let new = places.get(key).and_then(|place| made.get(*place));
                there.entries.get(key).copied().or(new).map(|held| has_content_of(held, &entry))
            });
            if is_new {
                places.insert(Arc::clone(&key), made.len());
                made.push(entry::keyed(entry, &key));
            }
            keys.push(key);
        }
        if !made.is_empty() {
            let held = doc.diacraft_child_as_given(SETTINGS_CHILD).map(|list| list.children.clone()).unwrap_or_default();
            let children = held.into_iter().chain(made.into_iter().map(RawNode::Element)).collect();
            doc.set_diacraft_child_as_given(SETTINGS_CHILD, Some(children));
        }
        keys
    }
}

/// The key for content with the stamp `stamp`, and whether it is new: the first of that stamp's keys that no entry has, or whose entry has this very content. `same` says of a key whether its entry
/// has, `None` when there is no such entry.
fn free_or_same(stamp: &str, same: impl Fn(&str) -> Option<bool>) -> (Arc<str>, bool) {
    let (place, is_new) = first_place(|place| same(&key::nth(stamp, place)));
    (Arc::from(key::nth(stamp, place)), is_new)
}

/// The first place, from 1, that is free or has this very content, and whether it is free. `same` says it of a place, as [`free_or_same`] asks it of a key.
fn first_place(same: impl Fn(usize) -> Option<bool>) -> (usize, bool) {
    let mut place = 1_usize;
    loop {
        // Each turn but the last meets an entry of its own, so there are no more turns than entries.
        match same(place) {
            Some(false) => place = place.saturating_add(1),
            found => return (place, found.is_none()),
        }
    }
}

/// Whether the entry `held` has the content of `entry`, which has no key: all that is in them, and every attribute but the key.
fn has_content_of(held: &RawElement, entry: &RawElement) -> bool {
    held.name == entry.name && held.children == entry.children && held.attrs.iter().filter(|(name, _)| *name != KEY).eq(entry.attrs.iter())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/settings/fixtures.rs"]
mod fixtures;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/settings/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/solutions/process/settings/kani_proofs.rs"]
mod kani_proofs;

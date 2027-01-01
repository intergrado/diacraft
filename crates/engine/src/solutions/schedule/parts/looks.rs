//! The looks of the parts that a build replaces, kept from one build to the next.

use std::collections::HashMap;
use std::hash::Hash;

use diacraft_doc::{Document, Shape};

use super::look::Look;
use crate::draw::Problem;

/// The looks of the parts a build replaces, each under the key that names the part from one build to the next.
#[derive(Debug)]
pub(crate) struct Looks<K>(HashMap<K, Look>);

impl<K: Eq + Hash> Looks<K> {
    /// The looks of `parts`, each its key, its shape and the part as the build made it (see [`Look::of`]).
    pub(crate) fn of<'a>(doc: &Document, parts: impl IntoIterator<Item = (K, &'a Shape, Option<&'a Shape>)>) -> Looks<K> {
        Looks(parts.into_iter().map(|(key, shape, built)| (key, Look::of(doc, shape, built))).collect())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn get(&self, key: &K) -> Option<&Look> {
        self.0.get(key)
    }

    /// Puts the look kept under `key` on shape `id` of `page`, made in place of the one it was read from; nothing for a part that is new.
    pub(crate) fn give(&self, doc: &mut Document, page: u32, key: &K, id: u32) -> Result<(), Problem> {
        self.0.get(key).map_or(Ok(()), |look| look.put(doc, page, id))
    }
}

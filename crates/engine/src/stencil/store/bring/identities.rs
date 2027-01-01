//! How many masters of one document have each id.

use std::collections::HashMap;

use diacraft_doc::Master;

use super::Identity;
use super::same_master::{guid_key, ids_of};
use crate::stencil::unique::prefix_key;

/// How many masters of one document have each id, counted in one pass over them, so that each of them can be asked for its [`Identity`].
#[derive(Debug, Default)]
pub(crate) struct Identities {
    /// By the first three groups of the `UniqueID`.
    unique: HashMap<String, u32>,
    /// By those and the `BaseID`, or none.
    versions: HashMap<(String, Option<String>), u32>,
    base: HashMap<String, u32>,
}

impl Identities {
    /// Of the masters of one document.
    pub(crate) fn of<'a>(masters: impl IntoIterator<Item = &'a Master>) -> Identities {
        let mut counts = Identities::default();
        for master in masters {
            counts.add(master);
        }
        counts
    }

    pub(crate) fn add(&mut self, master: &Master) {
        let (unique, base) = ids_of(master);
        let base = base.map(guid_key);
        if let Some(unique) = unique.map(prefix_key) {
            *self.unique.entry(unique.clone()).or_insert(0) += 1;
            *self.versions.entry((unique, base.clone())).or_insert(0) += 1;
        }
        if let Some(base) = base {
            *self.base.entry(base).or_insert(0) += 1;
        }
    }

    /// The identity of `master`, one of the document.
    pub(crate) fn of_one(&self, master: &Master) -> Identity {
        let (unique, base) = ids_of(master);
        self.identity(unique, base)
    }

    /// The identity of a master of the document by the ids it has. A `UniqueID` is on another master too where that one's starts alike and their `BaseID`s do not differ.
    pub(crate) fn identity(&self, unique: Option<&str>, base: Option<&str>) -> Identity {
        let base = base.map(guid_key);
        let alike = unique.map(prefix_key).map_or(0, |unique| match &base {
            None => self.unique.get(&unique).copied().unwrap_or(0),
            Some(_) => {
                let count = |base: Option<String>| self.versions.get(&(unique.clone(), base)).copied().unwrap_or(0);
                count(base.clone()).saturating_add(count(None))
            }
        });
        Identity { unique_is_unique: alike == 1, base_is_unique: base.is_some_and(|base| self.base.get(&base) == Some(&1)) }
    }
}

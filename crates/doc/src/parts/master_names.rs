//! The master of a drawing that a `USE` name finds.

use std::collections::HashMap;
use std::sync::Arc;

use crate::{Document, Master};

/// The masters of a drawing listed once by their names, for a caller that asks for many names: it finds what [`Document::master_by_use`] finds, in the time of one name.
#[derive(Default)]
pub struct MasterKeys {
    /// By the `NameU` and by the `UniqueID` as they are written.
    written: HashMap<Arc<str>, Arc<Master>>,
    /// By the key of the `NameU`.
    names: HashMap<String, Arc<Master>>,
    /// By the `Name` as it is written.
    local_written: HashMap<Arc<str>, Arc<Master>>,
    /// By the key of the `Name`.
    locals: HashMap<String, Arc<Master>>,
    /// By the key of the `UniqueID` with the white space round it left out.
    unique_ids: HashMap<String, Arc<Master>>,
}

impl MasterKeys {
    /// The list of `masters`. Of two masters with one name, the first is the one the name finds.
    pub fn of<'a>(masters: impl IntoIterator<Item = &'a Arc<Master>>) -> MasterKeys {
        let mut keys = MasterKeys::default();
        for master in masters {
            for written in [&master.name_u, &master.unique_id].into_iter().flatten() {
                keys.written.entry(Arc::clone(written)).or_insert_with(|| Arc::clone(master));
            }
            if let Some(name) = &master.name_u {
                keys.names.entry(master_name_key(name)).or_insert_with(|| Arc::clone(master));
            }
            if let Some(name) = &master.name {
                keys.local_written.entry(Arc::clone(name)).or_insert_with(|| Arc::clone(master));
                keys.locals.entry(master_name_key(name)).or_insert_with(|| Arc::clone(master));
            }
            if let Some(id) = &master.unique_id {
                keys.unique_ids.entry(master_name_key(id.trim())).or_insert_with(|| Arc::clone(master));
            }
        }
        keys
    }

    /// The `ID` of the master `USE(name)` finds.
    pub fn find(&self, name: &str) -> Option<u32> {
        self.master(name).map(|m| m.id)
    }

    /// The master `USE(name)` finds, in the order of [`Document::master_by_use`].
    pub fn master(&self, name: &str) -> Option<&Arc<Master>> {
        if name.is_empty() {
            return None;
        }
        let wanted = name.trim();
        self.written
            .get(name)
            .or_else(|| self.names.get(&master_name_key(name)))
            .or_else(|| self.local_written.get(name))
            .or_else(|| self.locals.get(&master_name_key(name)))
            .or_else(|| (!wanted.is_empty()).then(|| self.unique_ids.get(&master_name_key(wanted))).flatten())
    }
}

impl Document {
    /// The master `USE(name)` finds (`NameU`, `Name` or `UniqueID`): the first with `NameU` or `UniqueID` `name` letter for letter; else the first whose `NameU` is it in any
    /// letter case; else a master's `Name` letter for letter; else a master's `Name` in any letter case; else the first whose `UniqueID` is it in any letter case, white space round it
    /// left out. An empty name finds none.
    pub fn master_by_use(&self, name: &str) -> Option<&Arc<Master>> {
        if name.is_empty() {
            return None;
        }
        self.masters
            .iter()
            .find(|m| m.name_u.as_deref() == Some(name) || m.unique_id.as_deref() == Some(name))
            .or_else(|| self.masters.iter().find(|m| m.name_u.as_deref().is_some_and(|held| same_letters(held, name))))
            .or_else(|| self.masters.iter().find(|m| m.name.as_deref() == Some(name)))
            .or_else(|| self.masters.iter().find(|m| m.name.as_deref().is_some_and(|held| same_letters(held, name))))
            .or_else(|| {
                let wanted = name.trim();
                let found = || self.masters.iter().find(|m| m.unique_id.as_deref().is_some_and(|held| same_letters(held.trim(), wanted)));
                (!wanted.is_empty()).then(found).flatten()
            })
    }
}

/// The key two names are compared by in any letter case: each letter as `char::to_lowercase` gives it, so that names in every language are compared.
fn master_name_key(name: &str) -> String {
    name.chars().flat_map(char::to_lowercase).collect()
}

/// Whether `a` and `b` have one key, without making it.
fn same_letters(a: &str, b: &str) -> bool {
    a.chars().flat_map(char::to_lowercase).eq(b.chars().flat_map(char::to_lowercase))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/parts/master_names/tests.rs"]
mod tests;

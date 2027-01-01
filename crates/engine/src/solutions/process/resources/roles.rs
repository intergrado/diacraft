//! What an activity says of its resources, in its four rows.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, RowKey, SheetRef};

use super::MAX_NAMES;
use super::names::{joined, key, split};
use super::role::Role;
use crate::draw::Reader;

/// The values of the four rows of a shape, a hidden row's too, in the order of [`Role::ALL`]; `None` for a row that the shape does not have.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Roles([Option<String>; 4]);

impl Roles {
    pub(crate) fn read(reader: &Reader<'_>, sheet: &SheetRef) -> Roles {
        Roles(Role::ALL.map(|role| {
            let addr = CellAddr::in_row("Property", None, RowKey::name(role.row()), "Value");
            // A resolver answers for a row the shape lacks too, with no cell.
            let found = reader.resolver().resolve(sheet, &addr).filter(|found| found.value.cell.is_some() || found.formula.cell.is_some())?;
            Some(reader.worked().text_of(sheet, &addr, &found).unwrap_or_default())
        }))
    }

    /// Whether the shape has one of the rows.
    pub(super) fn has_rows(&self) -> bool {
        self.0.iter().any(Option::is_some)
    }

    /// The names of the role, each once, the first [`MAX_NAMES`] of them.
    pub(crate) fn names(&self, role: Role) -> Vec<&str> {
        let mut known = HashSet::new();
        self.all(role).filter(|name| known.insert(key(name))).take(MAX_NAMES).collect()
    }

    /// Every name of the role as its row holds them, those past the most too.
    pub(super) fn all(&self, role: Role) -> impl Iterator<Item = &str> {
        split(self.value(role).unwrap_or_default())
    }

    /// The value of the role's row; `None` for a shape without the row.
    pub(super) fn value(&self, role: Role) -> Option<&str> {
        Role::ALL.iter().zip(&self.0).find(|(other, _)| **other == role).and_then(|(_, value)| value.as_deref())
    }

    /// What every name of the four rows is known by.
    pub(super) fn keys(&self) -> HashSet<String> {
        Role::ALL.into_iter().flat_map(|role| self.all(role)).map(key).collect()
    }

    /// The same with each role's value as `change` makes it of the one it has.
    pub(super) fn changed(&self, mut change: impl FnMut(Role, Option<&str>) -> Option<String>) -> Roles {
        Roles(Role::ALL.map(|role| change(role, self.value(role))))
    }

    /// The same with the name known by `gone` replaced by `to` in each row that holds it, or taken out for `None`. A row that then holds one name twice keeps the first. A row that does not hold it
    /// is as it was.
    pub(super) fn renamed(&self, gone: &str, to: Option<&str>) -> Roles {
        self.changed(|role, value| {
            if !self.all(role).any(|name| key(name) == gone) {
                return value.map(str::to_owned);
            }
            Some(joined(self.all(role).filter_map(|name| if key(name) == gone { to } else { Some(name) })))
        })
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/roles/tests.rs"]
mod tests;

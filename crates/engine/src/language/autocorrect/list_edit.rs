//! One change of a replacement list, made from what the file holds under its lock.

use diacraft_prefs::{Edit, FileEdit, PrefsError};
use diacraft_proof::autocorrect::{ListError, Replacements};

/// Adds or replaces one row of the list of a language, or removes it.
#[derive(Debug)]
pub(crate) struct ListEdit {
    /// The primary subtag of the list's language, which names the list it starts from when there is no file.
    pub language: String,
    pub typed: String,
    /// What the typed text becomes; none removes the row.
    pub replacement: Option<String>,
}

impl ListEdit {
    /// Makes the change to `list`. Whether it changed the list.
    ///
    /// # Errors
    ///
    /// [`ListError`] when a text is past its limit or cannot stand in a row, or the list is full.
    pub fn apply(&self, list: &mut Replacements) -> Result<bool, ListError> {
        match &self.replacement {
            Some(replacement) if list.get(&self.typed) == Some(replacement.as_str()) => Ok(false),
            Some(replacement) => list.set(&self.typed, replacement).map(|()| true),
            None => Ok(list.remove(&self.typed)),
        }
    }
}

impl FileEdit for ListEdit {
    /// The file with the change in it. With no file the list DiaCraft carries is written whole with the change, so that a row of it that is removed stays removed.
    fn edit(&self, old: Option<Vec<u8>>) -> Result<Edit, PrefsError> {
        let refused = |why: ListError| PrefsError::Refused(why.to_string());
        let mut list = match old {
            Some(bytes) => Replacements::parse(&bytes).map_err(refused)?,
            None => Replacements::default_for(&self.language),
        };
        Ok(if self.apply(&mut list).map_err(refused)? { Edit::Write(list.write()) } else { Edit::Keep })
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/language/autocorrect/list_edit/tests.rs"]
mod tests;

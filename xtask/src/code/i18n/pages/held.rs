//! The rows of the catalogs that a command reads, each file read once.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry as Slot;
use std::path::Path;

use super::entries::{self, Area, COMMON, Entry};
use crate::pages::help::translated::pieces::Row;

/// The catalogs of one language, read as they are asked for.
pub struct Held<'a> {
    root: &'a Path,
    code: &'a str,
    files: BTreeMap<(bool, String), Vec<Row>>,
}

impl<'a> Held<'a> {
    /// The catalogs of the language `code` of the repository at `root`.
    pub fn new(root: &'a Path, code: &'a str) -> Self {
        Held { root, code, files: BTreeMap::new() }
    }

    /// The rows of the catalog `file`.
    pub fn rows(&mut self, area: Area, file: &str) -> Result<&[Row], String> {
        let rows = match self.files.entry((area == Area::Help, file.to_owned())) {
            Slot::Occupied(slot) => slot.into_mut(),
            Slot::Vacant(slot) => slot.insert(entries::held(self.root, self.code, area, file)?),
        };
        Ok(rows)
    }

    /// The translation that the catalog `file` has of the piece of the context and the English.
    pub fn get(&mut self, area: Area, file: &str, context: &str, english: &str) -> Result<Option<String>, String> {
        Ok(self.rows(area, file)?.iter().find(|row| row.context == context && row.english == english).map(|row| row.translation.clone()))
    }

    /// The translation of `entry` as the file `file` reads it: a page takes the shared catalog's where its own has none.
    pub fn translation(&mut self, entry: &Entry, file: &str) -> Result<Option<String>, String> {
        let own = self.get(entry.area, file, &entry.context, &entry.english)?;
        if own.is_some() || entry.area == Area::Help || file == COMMON {
            return Ok(own);
        }
        self.get(Area::Site, COMMON, &entry.context, &entry.english)
    }
}

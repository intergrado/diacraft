//! The tables while the script is read, and how a statement finds one.

mod names;
mod order;
mod table;

pub(crate) use names::Names;
pub(crate) use order::{Order, Position};
pub(crate) use table::Table;

use std::collections::HashMap;

use crate::Action;
use crate::path::{Name, Path};

/// The tables while the script is read. The place of one never changes, and one that was dropped keeps it.
#[derive(Debug, Default)]
pub(crate) struct Draft {
    pub(crate) tables: Vec<Table>,
    /// By schema and name, a NUL between: no script holds one.
    whole: Names,
    by_name: Names,
    /// By each way another definition may write the same name.
    defined: HashMap<String, usize>,
}

/// The columns of a primary key or of a unique constraint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Key {
    /// The byte its element starts at.
    pub(crate) at: usize,
    pub(crate) columns: Vec<String>,
}

/// A foreign key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Foreign {
    /// The byte its element starts at, and the line.
    pub(crate) at: usize,
    pub(crate) line: usize,
    pub(crate) name: Option<String>,
    pub(crate) columns: Vec<String>,
    pub(crate) parent: Path,
    pub(crate) parent_columns: ParentColumns,
    pub(crate) on_delete: Option<Action>,
    pub(crate) on_update: Option<Action>,
    pub(crate) match_full: bool,
}

/// The columns of the parent that a foreign key refers to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ParentColumns {
    /// None are given: those of the parent's primary key.
    PrimaryKey,
    Named(Vec<String>),
    /// What is given cannot be read as columns.
    Unknown,
}

impl Draft {
    /// The table a definition of `path` would make a second time.
    pub(crate) fn defined(&self, path: &Path) -> Option<usize> {
        spellings(path).iter().find_map(|spelling| self.defined.get(spelling)).copied()
    }

    /// Adds `table`, and gives its place.
    pub(crate) fn add(&mut self, table: Table) -> usize {
        let place = self.tables.len();
        self.tables.push(Table::default());
        self.replace(place, table);
        place
    }

    /// Puts `table` in the place of another, which is no longer found.
    pub(crate) fn replace(&mut self, place: usize, table: Table) {
        for spelling in spellings(&table.path) {
            self.defined.insert(spelling, place);
        }
        self.whole.add(&joined(table.path.schema(), table.name()), false, place);
        self.by_name.add(table.name(), false, place);
        if let Some(old) = self.tables.get_mut(place) {
            *old = table;
        }
    }

    /// Makes the table at `place` one that nothing finds.
    pub(crate) fn forget(&mut self, place: usize) {
        let Some(table) = self.tables.get_mut(place) else { return };
        let table = std::mem::replace(table, Table { dropped: true, ..Table::default() });
        for spelling in spellings(&table.path) {
            self.defined.remove(&spelling);
        }
        self.whole.remove(&joined(table.path.schema(), table.name()), place);
        self.by_name.remove(table.name(), place);
    }

    /// The table a statement names: with a schema, in it and then among the tables that have none; without one, among those and then the only one of the name.
    pub(crate) fn find(&self, path: &Path) -> Option<usize> {
        let name = path.name.text.as_str();
        match path.schema() {
            Some(schema) => self.find_in(Some(schema), name).or_else(|| self.find_in(None, name)),
            None => self.find_in(None, name).or_else(|| self.by_name.find(name)),
        }
    }

    /// The table called `name` of `schema`, or of those that have none.
    pub(crate) fn find_in(&self, schema: Option<&str>, name: &str) -> Option<usize> {
        self.whole.find(&joined(schema, name))
    }
}

fn joined(schema: Option<&str>, name: &str) -> String {
    format!("{}\0{name}", schema.unwrap_or_default())
}

/// Each way to write `path` so that two definitions with one in common are of one table: each part as it stands, or in lower case when it is not quoted.
fn spellings(path: &Path) -> Vec<String> {
    let ways = |name: &Name| {
        let folded = (!name.quoted).then(|| format!("u{}", name.text.to_lowercase()));
        [Some(format!("={}", name.text)), folded]
    };
    let schemas = path.schema.as_ref().map_or([Some(String::new()), None], ways);
    let names = ways(&path.name);
    let pairs = schemas.iter().flatten().flat_map(|schema| names.iter().flatten().map(move |name| format!("{schema}\0{name}")));
    pairs.collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sql/src/draft/tests.rs"]
mod tests;

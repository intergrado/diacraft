//! A table while the script is read.

use super::{Foreign, Key, Names, Order};
use crate::Column;
use crate::path::{Name, Path};

/// A table while the script is read. Its keys name their columns, which may be made later.
#[derive(Debug, Default)]
pub(crate) struct Table {
    pub(crate) path: Path,
    /// The line its statement starts on.
    pub(crate) line: usize,
    /// The columns in the order they were made. A column's place here never changes.
    pub(crate) columns: Vec<Column>,
    pub(crate) order: Order,
    /// The places of the columns by their names.
    pub(crate) names: Names,
    pub(crate) primary: Option<Key>,
    pub(crate) uniques: Vec<Key>,
    /// The unique indexes, each with the place of its key among `uniques`.
    pub(crate) indexes: Vec<(Name, usize)>,
    pub(crate) foreign: Vec<Foreign>,
    /// The columns that a constraint of the table makes required, each with the byte it stands at.
    pub(crate) required: Vec<(usize, String)>,
    pub(crate) comment: Option<String>,
    /// Whether it has columns that its statement does not list.
    pub(crate) unlisted: bool,
    /// Whether a `DROP TABLE` took it away.
    pub(crate) dropped: bool,
}

impl Table {
    pub(crate) fn name(&self) -> &str {
        &self.path.name.text
    }

    /// The column that `name` refers to.
    pub(crate) fn column_mut(&mut self, name: &str) -> Option<&mut Column> {
        let place = self.names.find(name)?;
        self.columns.get_mut(place)
    }

    /// The unique index that `name` refers to: the one of the same letters, else the only one in another letter case.
    pub(crate) fn index(&self, name: &str) -> Option<&Key> {
        let exact = self.indexes.iter().find(|(index, _)| index.text == name);
        let lower = name.to_lowercase();
        let mut folded = self.indexes.iter().filter(|(index, _)| index.text.to_lowercase() == lower);
        let (_, place) = exact.or_else(|| folded.next().filter(|_| folded.next().is_none()))?;
        self.uniques.get(*place)
    }
}

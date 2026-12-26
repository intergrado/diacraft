//! What each id of the file names, for the references that lead ahead as well as back.

mod table;

use diacraft_container::xml::El;

use crate::names::Names;
use table::Table;

/// The elements of a file by their ids. The table is made at the first question, so a file without a reference in its details costs no walk.
pub(in crate::read) struct Ids<'a> {
    root: &'a El,
    table: Option<Table<'a>>,
}

impl<'a> Ids<'a> {
    /// The ids of the file under `root`.
    pub(in crate::read) fn new(root: &'a El) -> Ids<'a> {
        Ids { root, table: None }
    }

    /// The local name of the element called `id`.
    pub(super) fn element(&mut self, id: &str) -> Option<&'a str> {
        self.table().element(id)
    }

    /// Whether a shape of a diagram, or a reference that stands for a data object, names the element called `id`.
    pub(super) fn is_shown(&mut self, id: &str) -> bool {
        self.table().is_shown(id)
    }

    fn table(&mut self) -> &Table<'a> {
        let root = self.root;
        self.table.get_or_insert_with(|| {
            let mut table = Table::default();
            table.take(root, &mut Names::default());
            table
        })
    }
}

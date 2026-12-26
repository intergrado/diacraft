//! A section of a sheet.

use super::{Row, RowKey, Rows, put};
use crate::DocError;
use crate::catalogue::keying;
use crate::parts::package::{Ext, Kept};
use crate::sheet::cell::Cell;
use crate::sheet::name::{CellName, SectionName};
use crate::sheet::order::{CellPlace, Cells};
use crate::sheet::raw::{Passthrough, RawAttrs};
use diacraft_sort::SharedSort as _;
use std::sync::Arc;

/// A section of this many rows or fewer is searched by a scan; a larger one has its lookup table.
pub const ROW_SCAN_LIMIT: usize = 32;

/// How many rows from the end a new row's place is looked for one by one ([`Section::place_for`]) before the rows further down are halved.
pub(super) const ORDER_SCAN: usize = 64;

/// A section of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// `N`: one of the 17 predefined names, or any other.
    pub name: SectionName,
    /// `IX`, on `Geometry` sections (and only there): their number among the sheet's `Geometry` sections, which a reader
    /// gives an absent one as the count of earlier ones.
    pub ix: Option<u32>,
    /// `Del`: the section is deleted here.
    pub del: bool,
    /// Cells directly under the section: the five flags of a `Geometry` section.
    pub cells: Cells,
    pub rows: Rows,
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// What the element holds that no field reads, tagged by format; see [`crate::package`].
    pub ext: Ext<Kept>,
}

impl Section {
    /// An empty section.
    pub fn new(name: &str, ix: Option<u32>) -> Section {
        Section {
            name: SectionName::new(name),
            ix,
            del: false,
            cells: Cells::new(),
            rows: Rows::new(),
            raw: RawAttrs::new(),
            passthrough: Passthrough::new(),
            ext: Ext::default(),
        }
    }

    /// The first row with this key (a hostile sheet may hold two). A scan of up to [`ROW_SCAN_LIMIT`] rows; for more, a halving of rows that stand
    /// in the order of their numbers, and a lookup in the section's table of the others.
    pub fn row(&self, key: &RowKey) -> Option<&Arc<Row>> {
        self.row_position(key).and_then(|at| self.rows.get(at))
    }

    pub(super) fn row_position(&self, key: &RowKey) -> Option<usize> {
        let keying = keying(self.name.as_str());
        if self.rows.len() <= ROW_SCAN_LIMIT {
            return self.rows.iter().position(|r| r.has_key(keying, key));
        }
        let table = self.rows.table(self.name.as_str());
        if !table.ordered {
            return table.keys.get(key).copied();
        }
        // Rows in order have no name, and those of one number stand together.
        let RowKey::Ix(ix) = key else { return None };
        let at = self.rows.partition_point(|row| row.ix < Some(*ix));
        self.rows.get(at).filter(|row| row.ix == Some(*ix)).map(|_| at)
    }

    /// Where a row with this key that a write makes goes, so that **the `IX` of the rows rise through the section**: after the last row whose `IX` is not above the
    /// key's, and at the end for a key that is a name and for a row that is above all of them (the way a run of writes in order goes, at the cost of one look). The place is looked for from the
    /// end through [`ORDER_SCAN`] rows and, further down, by halving among the rows before them, so that a write takes few looks however long the section is. In a section whose rows do not
    /// stand in order a row that belongs further down goes at the end, and the rows that are there stay where they are. The order of a `Geometry` section's rows is also the order of its path,
    /// which a program that draws the rows as the file lists them draws (a row of an instance made by a resize after another resize's rows, `IX` 2 after 3 and 4, would be the edge it draws last).
    pub(super) fn place_for(&self, key: &RowKey) -> usize {
        let RowKey::Ix(ix) = key else { return self.rows.len() };
        let higher = |row: &Arc<Row>| {
            crate::work::row_looked();
            row.ix.is_some_and(|held| held > *ix)
        };
        let end = self.rows.len();
        let far = end.saturating_sub(ORDER_SCAN);
        if let Some(at) = self.rows.get(far..).unwrap_or_default().iter().rposition(|row| !higher(row)) {
            return far + at + 1;
        }
        let Some(below) = self.rows.get(..far).filter(|below| !below.is_empty()) else { return 0 };
        if self.rows.table(self.name.as_str()).ordered { below.partition_point(|row| !higher(row)) } else { end }
    }

    /// Puts `row` after the others, keeping the lookup table (if one is held) as it goes, so that a run of writes that each make a row is
    /// not a run of rebuilds. The nodes that stood among the section's children move with it: **a row at the end goes ahead of a node that trailed the last row**.
    pub(super) fn push_row(&mut self, row: Row) {
        let old_len = self.rows.len();
        self.rows.push_keeping_table(row, self.name.as_str());
        self.passthrough.children_inserted(self.cells.len(), old_len, &[old_len], true);
    }

    /// Puts `row` among the section's rows at `at` (at the end when that is past them), and moves the nodes that stood among the section's children: a node that stood after the row
    /// before it now stands after the new row, and one that stood before the first row stands there still (see the module `places`). The lookup table of the rows is dropped.
    pub fn insert_row(&mut self, at: usize, row: Arc<Row>) {
        let old_len = self.rows.len();
        let at = at.min(old_len);
        self.rows.insert(at, row);
        self.passthrough.children_inserted(self.cells.len(), old_len, &[at], true);
    }

    /// Puts `row` at `at` as [`Section::insert_row`] does, and **keeps the lookup table of the rows** ([`Rows::insert_keeping_table`]): what a write that makes a row in the middle of a section
    /// uses, so that a run of them is not a run of rebuilds.
    pub(super) fn insert_row_keeping_table(&mut self, at: usize, row: Row) {
        let old_len = self.rows.len();
        let at = at.min(old_len);
        self.rows.insert_keeping_table(at, row, self.name.as_str());
        self.passthrough.children_inserted(self.cells.len(), old_len, &[at], true);
    }

    /// Puts `row` after the others ([`Section::insert_row`]): it goes ahead of a node that trailed the last row.
    pub fn append_row(&mut self, row: Arc<Row>) {
        self.insert_row(usize::MAX, row);
    }

    /// Puts the rows in the order of `key` when they are not (a stable sort), **keeping each node that stood among them with the row it followed**: the nodes go where the rows they
    /// followed went, in the order of their places ([`Passthrough::children_followed`]). A section whose rows are in order is not touched. The lookup table of the rows is dropped
    /// when they move.
    pub fn sort_rows_by_key<K: Ord>(&mut self, key: impl Fn(&Row) -> K) {
        if self.rows.iter().zip(self.rows.iter().skip(1)).all(|(a, b)| key(a) <= key(b)) {
            return;
        }
        let mut order: Vec<usize> = (0..self.rows.len()).collect();
        order.shared_sort_by_key(|at| self.rows.get(*at).map(|row| key(row)));
        let sorted: Vec<Arc<Row>> = order.iter().filter_map(|at| self.rows.get(*at).cloned()).collect();
        if !self.passthrough.is_empty() {
            let before: Vec<usize> = (0..order.len()).collect();
            self.passthrough.children_followed(self.cells.len(), &before, &order);
        }
        *self.rows = sorted;
    }

    /// Puts `cell` under `name` among the section's own cells (the flags of a `Geometry` section), and moves the nodes that stood among them: a new cell goes ahead of the nodes that
    /// stood after the cell before it. → the cell it replaced. Refused past [`MAX_CELLS_PER_CONTAINER`](crate::sheet::MAX_CELLS_PER_CONTAINER).
    pub fn put_cell(&mut self, name: &CellName, cell: Cell) -> Result<Option<Cell>, DocError> {
        put(&mut self.cells, &mut self.passthrough, name, cell, CellPlace::Section)
    }

    /// Whether the section's cells and the cells of each of its rows were read in the same order ([`Cells::same_read_order`]) as those of `other`, which holds as many rows:
    /// **what a sharing of equal sections asks besides `==`**, which does not look at the order.
    pub fn same_cell_order(&self, other: &Section) -> bool {
        self.cells.same_read_order(&other.cells)
            && self.rows.len() == other.rows.len()
            && self.rows.iter().zip(other.rows.iter()).all(|(a, b)| Arc::ptr_eq(a, b) || a.cells.same_read_order(&b.cells))
    }

    /// Takes out the rows at the places `gone` (in rising order) of the section's rows, and moves the nodes that stood among the section's children: those that stood after a row that
    /// went stand after the row before it. The lookup table of the rows is dropped.
    pub fn remove_rows(&mut self, gone: &[usize]) {
        if gone.is_empty() {
            return;
        }
        let old_len = self.rows.len();
        let (mut next, mut at) = (0usize, 0usize);
        self.rows.retain(|_| {
            let out = gone.get(next) == Some(&at);
            next += usize::from(out);
            at += 1;
            !out
        });
        self.passthrough.children_removed(self.cells.len(), old_len, gone);
    }

    /// Keeps the rows `keep` says and takes out the others, in **one pass** over the rows, moving the nodes as [`Section::remove_rows`] does (a `retain` for each row would make the
    /// lookup table again for each).
    pub fn retain_rows(&mut self, mut keep: impl FnMut(&Row) -> bool) {
        let gone: Vec<usize> = self.rows.iter().enumerate().filter(|(_, row)| !keep(row)).map(|(at, _)| at).collect();
        self.remove_rows(&gone);
    }
}

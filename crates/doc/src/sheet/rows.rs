//! The rows of a section: a list that behaves as a `Vec<Arc<Row>>` (it dereferences to one) and holds the lookup table of a large section's rows, so that a row is found by key and not by a scan.

use super::section::ORDER_SCAN;
use super::{Row, RowKey, RowTable, Table};
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, PoisonError};

/// The rows of a section: a list that behaves as a `Vec<Arc<Row>>` (it dereferences to one) and holds the lookup table of a large section's
/// rows, so that a row is found by key and not by a scan.
///
/// Rows that each have an `IX` and no name, and stand in the order of their numbers, are found by halving, and their table holds no place: a row
/// made among them moves none. For any others the table maps each key to the position of the first row that has it. It is built the first time a lookup asks for a row of a section
/// of more than [`ROW_SCAN_LIMIT`](crate::sheet::ROW_SCAN_LIMIT) rows, is shared by a clone (the rows are the same at that moment), and is **dropped by any mutable
/// access to the rows** (`push`, `insert`, `truncate`, `get_mut`, a store by index), which is the whole of its correctness: no code can
/// change the list and be answered from a table of the old one. The writes of this crate keep the table as they go ([`Sheet::row_mut`](crate::sheet::Sheet::row_mut)
/// and its kin), so a run of writes is not a run of rebuilds. A key changed in place through the `&mut Row` of [`Sheet::row_mut`](crate::sheet::Sheet::row_mut) is the
/// one change the table does not see: put a new row instead.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    list: Vec<Arc<Row>>,
    pub(super) table: RowTable,
}

impl Rows {
    /// An empty list.
    pub fn new() -> Rows {
        Rows::default()
    }

    /// The table for the rows as they are: the one held, or a new one, kept.
    pub(super) fn table(&self, keying_of: &str) -> Arc<Table> {
        let mut held = self.table.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(table) = held.as_ref() {
            return Arc::clone(table);
        }
        crate::work::row_table_built();
        let ordered = self.list.iter().zip(self.list.iter().skip(1)).all(|(a, b)| rises(a, b));
        let mut keys: HashMap<RowKey, usize> = HashMap::new();
        if !ordered {
            keys.reserve(self.list.len());
            for (at, row) in self.list.iter().enumerate() {
                if let Some(key) = row.key(keying_of) {
                    // The first row with a key wins, as in a scan.
                    keys.entry(key).or_insert(at);
                }
            }
        }
        let table = Arc::new(Table { keys, ordered });
        *held = Some(Arc::clone(&table));
        table
    }

    /// Puts `row` after the others, keeping the table (if one is held) as it goes.
    pub(super) fn push_keeping_table(&mut self, row: Row, section: &str) {
        let key = row.key(section);
        let at = self.list.len();
        let follows = self.list.last().is_none_or(|last| rises(last, &row));
        self.list.push(Arc::new(row));
        let held = self.table.0.get_mut().unwrap_or_else(PoisonError::into_inner);
        match held.as_mut() {
            Some(table) if table.ordered && follows => {}
            Some(table) if !table.ordered => {
                if let Some(key) = key {
                    Arc::make_mut(table).keys.entry(key).or_insert(at);
                }
            }
            // A row that breaks the order: the next lookup builds a table with a place for each key.
            _ => *held = None,
        }
    }

    /// Puts `row` at `at` (at the end when that is past the rows), **keeping the table (if one is held) as it goes**. A table of rows in order holds no place, so a row that keeps the order costs it
    /// nothing. In any other the places of the rows behind `at` move up by one, at the cost of those rows and not of the whole table: [`Section::place_for`](crate::sheet::Section) puts a row further
    /// than [`ORDER_SCAN`] rows from the end only among rows in order. What is neither drops the table, to be built again. A key that two rows hold keeps the place of the first of them, as a scan
    /// finds it.
    pub(super) fn insert_keeping_table(&mut self, at: usize, row: Row, section: &str) {
        let at = at.min(self.list.len());
        let before = at.checked_sub(1).and_then(|i| self.list.get(i));
        let follows = before.is_none_or(|before| rises(before, &row)) && self.list.get(at).is_none_or(|after| rises(&row, after));
        let held = self.table.0.get_mut().unwrap_or_else(PoisonError::into_inner);
        match held.as_mut() {
            Some(table) if table.ordered && follows => {}
            Some(table) if !table.ordered && self.list.len().saturating_sub(at) <= ORDER_SCAN => {
                let table = Arc::make_mut(table);
                // From the last row back, so that a key two rows hold, which has the place of the first, is moved once.
                for (place, behind) in self.list.iter().enumerate().skip(at).rev() {
                    crate::work::row_looked();
                    if let Some(of_key) = behind.key(section).and_then(|key| table.keys.get_mut(&key)).filter(|of_key| **of_key == place) {
                        *of_key = place.saturating_add(1);
                    }
                }
                if let Some(key) = row.key(section) {
                    table.keys.entry(key).or_insert(at);
                }
            }
            _ => *held = None,
        }
        self.list.insert(at, Arc::new(row));
    }

    /// The row at `at`, to change its cells, without dropping the table: its key is not to be changed through it.
    pub(super) fn slot_mut(&mut self, at: usize) -> Option<&mut Arc<Row>> {
        self.list.get_mut(at)
    }
}

impl Deref for Rows {
    type Target = Vec<Arc<Row>>;
    fn deref(&self) -> &Vec<Arc<Row>> {
        &self.list
    }
}

impl DerefMut for Rows {
    fn deref_mut(&mut self) -> &mut Vec<Arc<Row>> {
        *self.table.0.get_mut().unwrap_or_else(PoisonError::into_inner) = None;
        &mut self.list
    }
}

impl PartialEq for Rows {
    fn eq(&self, other: &Rows) -> bool {
        self.list == other.list
    }
}

impl From<Vec<Arc<Row>>> for Rows {
    fn from(list: Vec<Arc<Row>>) -> Rows {
        Rows { list, table: RowTable::default() }
    }
}

impl FromIterator<Arc<Row>> for Rows {
    fn from_iter<I: IntoIterator<Item = Arc<Row>>>(rows: I) -> Rows {
        Rows::from(rows.into_iter().collect::<Vec<_>>())
    }
}

impl<'a> IntoIterator for &'a Rows {
    type Item = &'a Arc<Row>;
    type IntoIter = std::slice::Iter<'a, Arc<Row>>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

impl IntoIterator for Rows {
    type Item = Arc<Row>;
    type IntoIter = std::vec::IntoIter<Arc<Row>>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.into_iter()
    }
}

/// Whether both rows have an `IX` and no name, and the number of `later` is not below that of `earlier`: a list whose rows all stand so is searched by halving.
fn rises(earlier: &Row, later: &Row) -> bool {
    earlier.name.is_none() && later.name.is_none() && matches!((earlier.ix, later.ix), (Some(a), Some(b)) if a <= b)
}

//! The cells a change left as they were for a `GUARD`.

use std::collections::BTreeMap;

use diacraft_doc::SheetRef;

use super::keeps;
use crate::draw::read::Reader;

/// The cells of shapes that a change left as they were for a `GUARD`, by the shapes' `ID`s.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Guarded {
    by_shape: BTreeMap<u32, Vec<&'static str>>,
}

impl Guarded {
    /// Whether no cell was kept.
    pub fn is_empty(&self) -> bool {
        self.by_shape.is_empty()
    }

    /// Each shape with a cell kept, in the order of the `ID`s, with its cells in the order they were met.
    pub fn iter(&self) -> impl Iterator<Item = (u32, &[&'static str])> {
        self.by_shape.iter().map(|(id, names)| (*id, names.as_slice()))
    }

    /// Whether a cell of the shape `id` was kept.
    pub(crate) fn holds(&self, id: u32) -> bool {
        self.by_shape.contains_key(&id)
    }

    /// Remembers that the cell of the shape `id` was kept.
    pub(crate) fn add(&mut self, id: u32, cell: &'static str) {
        let names = self.by_shape.entry(id).or_default();
        if !names.contains(&cell) {
            names.push(cell);
        }
    }

    /// Whether a `GUARD` keeps the cell ([`keeps`]), remembering it if so.
    pub(crate) fn keeps(&mut self, reader: &Reader<'_>, sheet: &SheetRef, id: u32, cell: &'static str) -> bool {
        let kept = keeps(reader, sheet, cell);
        if kept {
            self.add(id, cell);
        }
        kept
    }

    /// Adds the cells `other` holds.
    pub(crate) fn merge(&mut self, other: Guarded) {
        for (id, names) in other.by_shape {
            for name in names {
                self.add(id, name);
            }
        }
    }
}

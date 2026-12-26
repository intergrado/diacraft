//! Readers for the tests of a page's patterns.

use diacraft_doc::{ShapeRef, SheetRef};

use super::{Patterns, entry_in, place_bytes};
use crate::propagate::affected::Key;
use crate::propagate::index::Entry;
use crate::rules::KEY_BYTES;

impl Patterns {
    /// Every reader of every instance, with the cell it reads.
    pub(in crate::propagate::index) fn every_reader(&self) -> Vec<(Key, Entry)> {
        let Some(owner) = self.page else { return Vec::new() };
        let mut out = Vec::new();
        for kept in &self.kept {
            for (path, key, reader) in kept.pattern.every_reading() {
                for instance in &kept.instances {
                    let sheet = path.map(|below| SheetRef::Shape(ShapeRef { owner, path: [&**instance, below].concat() })).or(key.0.clone());
                    out.push(((sheet.expect("a sheet"), key.1.clone()), entry_in(owner, instance, reader)));
                }
            }
        }
        out
    }

    /// What the patterns are to be charged, by what they hold: each instance, each shape of a structure and what each pattern holds.
    pub(in crate::propagate::index) fn charge_counted(&self) -> u64 {
        let shapes: usize = self.by_structure.keys().map(super::Structure::len).sum();
        self.of.keys().map(|path| place_bytes(path)).sum::<u64>()
            + KEY_BYTES * shapes as u64
            + self.kept.iter().map(|kept| kept.pattern.charge_counted()).sum::<u64>()
    }

    /// How many instances have a pattern, and how many patterns there are.
    pub(in crate::propagate::index) fn instances_and_patterns(&self) -> (usize, usize) {
        (self.of.len(), self.kept.len())
    }
}

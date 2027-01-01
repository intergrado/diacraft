//! Readers for the tests of a pattern.

use diacraft_doc::SheetRef;

use super::{Pattern, PatternReader};
use crate::propagate::affected::KeyCell;
use crate::rules::{KEY_BYTES, READING_BYTES};

/// A reading of a pattern: the path of the shape read below the instance, or the sheet read outside it; the cell; the reader.
pub(in crate::propagate::index) type Reading<'a> = (Option<&'a [u32]>, (Option<SheetRef>, KeyCell), &'a PatternReader);

impl Pattern {
    /// Every reading the pattern holds.
    pub(in crate::propagate::index) fn every_reading(&self) -> Vec<Reading<'_>> {
        let mut out: Vec<Reading<'_>> = Vec::new();
        for (path, places) in &self.within {
            for (place, readers) in places {
                out.extend(readers.iter().map(|reader| (Some(&**path), (None, place.clone()), reader)));
            }
        }
        for ((sheet, place), readers) in &self.outside {
            out.extend(readers.iter().map(|reader| (None, (Some(sheet.clone()), place.clone()), reader)));
        }
        out
    }

    /// What the pattern is to be charged, by what it holds: each reading, and each formula of the rest as a key.
    pub(in crate::propagate::index) fn charge_counted(&self) -> u64 {
        READING_BYTES * self.every_reading().len() as u64 + KEY_BYTES * self.rest.values().map(|list| list.len() as u64).sum::<u64>()
    }
}

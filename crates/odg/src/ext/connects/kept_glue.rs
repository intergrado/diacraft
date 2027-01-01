//! What DiaCraft's data keeps of the connections of a drawing.

use std::collections::HashMap;

use super::KeptRow;
use crate::figures::Weight;

/// The rows DiaCraft's data keeps, by the `ID` of the page, each page's in the order of its rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct KeptGlue {
    pages: HashMap<u32, Vec<KeptRow>>,
}

impl KeptGlue {
    pub(super) fn put(&mut self, page: u32, rows: Vec<KeptRow>) {
        if !rows.is_empty() {
            self.pages.insert(page, rows);
        }
    }

    /// Has `rows` in place of what it keeps of the page whose `ID` is `page`.
    pub(super) fn replace(&mut self, page: u32, rows: &[KeptRow]) {
        self.pages.remove(&page);
        self.put(page, rows.to_vec());
    }

    /// The rows kept of the page whose `ID` is `page`.
    pub(crate) fn of(&self, page: u32) -> &[KeptRow] {
        self.pages.get(&page).map_or(&[], Vec::as_slice)
    }

    /// The `ID`s that the rows kept of a page name, both shapes of each: the file writes them on the shapes, so that the rows name the same shapes when it is read.
    pub(crate) fn named(&self, page: u32) -> impl Iterator<Item = u32> {
        self.of(page).iter().flat_map(|kept| [kept.row.from_sheet, kept.row.to_sheet])
    }

    /// Weighs the rows and what each holds.
    pub(crate) fn weigh(&self, weight: &mut Weight) {
        weight.map(&self.pages);
        for rows in self.pages.values() {
            weight.places(rows);
            rows.iter().for_each(|kept| weight.connect(&kept.row));
        }
    }
}

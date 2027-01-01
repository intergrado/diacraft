//! **Rows that the entries of a document file say alike are one row** ([`SameRows`]).
//!
//! The groups of a drawing that are copies of one shape hold a section of Shape Data each, whose rows are mostly the same: of the six rows of a Task of a business process two are its own. A row of
//! one cell takes 1.7 KB of memory, most of it the room of ten cells more that the map of its cells makes, so 5,000 such groups would hold 35 MB of rows that say what 7 KB say.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Row, Section, SectionName, Sheet};
use diacraft_sheetxml::model::cost::{ATTR_BYTES, cells_bytes, element_bytes, text_bytes};
use diacraft_sheetxml::model::vocab::el;

/// The most rows held to be found again. The entries of one kind of shape need as many as their sections have rows, and the list is a small part of a read however many kinds a file holds.
const MOST_ROWS: usize = 1_024;

/// The most different rows of one place (a section's name and the row's own) that a row read is compared with: a row with a value of its own in each entry fills its place at once, and costs the entries
/// after that no more than these comparisons, while one that says one of a few kinds is found.
const MOST_OF_A_PLACE: usize = 8;

/// The rows of the entries read so far, by their places, so that an entry that says one of them again holds that one. An edit of a shape makes a row of the shape's own, as it does of any it shares.
#[derive(Default)]
pub(crate) struct SameRows {
    rows: HashMap<Place, Vec<Arc<Row>>>,
    held: usize,
}

/// Where a row stands: the name of its section, and the row's name and number.
type Place = (SectionName, Option<Arc<str>>, Option<u32>);

impl SameRows {
    /// Gives `sheet`, just read by the codec, the rows held for those that say the same, and holds the others for the sheets after it. What is given back is what the codec charged for the rows that were
    /// let go of, at the least ([`price`]).
    pub(super) fn share(&mut self, sheet: &mut Sheet) -> u64 {
        self.share_sections(&mut sheet.sections, price)
    }

    /// [`SameRows::share`] of `sections`, just read by a reader that has prices of its own: `price` says what that reader charged for a row, at the least, and what is given back is the sum of it. A price
    /// above the charge would let a file hold more than it pays for.
    pub(crate) fn share_sections(&mut self, sections: &mut [Arc<Section>], price: impl Fn(&Row) -> u64) -> u64 {
        let mut let_go = 0u64;
        for section in sections {
            // A section that the sheet holds twice is left as it is.
            let Some(section) = Arc::get_mut(section) else { continue };
            for row in section.rows.iter_mut() {
                let_go = let_go.saturating_add(self.share_row(&section.name, row, &price));
            }
        }
        let_go
    }

    /// How many rows are held for the sheets to come.
    pub(crate) fn held(&self) -> usize {
        self.held
    }

    /// Puts the row held in the place of `row` where one says the same, for the `price` of `row`, or holds `row`.
    fn share_row(&mut self, section: &SectionName, row: &mut Arc<Row>, price: &impl Fn(&Row) -> u64) -> u64 {
        let place = (section.clone(), row.name.clone(), row.ix);
        if let Some(same) = self.rows.get(&place).and_then(|held| held.iter().find(|held| says_the_same(held, row))) {
            let let_go = price(row);
            *row = Arc::clone(same);
            return let_go;
        }
        if self.held < MOST_ROWS {
            let of_the_place = self.rows.entry(place).or_default();
            if of_the_place.len() < MOST_OF_A_PLACE {
                of_the_place.push(Arc::clone(row));
                self.held += 1;
            }
        }
        0
    }
}

/// Whether two rows are equal, the order their cells were read in among it: the row is written back in that order.
fn says_the_same(a: &Row, b: &Row) -> bool {
    a.cells.same_read_order(&b.cells) && a == b
}

/// What the codec charged for `row`, at the least: the row and its cells with the room of their map, and the names and the values they hold. What a cell holds beside them (a formula, kept data), which
/// few rows of a group's own data do, is left out.
fn price(row: &Row) -> u64 {
    let attribute = |text: &str| ATTR_BYTES.saturating_add(text_bytes(text.len()));
    let cells = row.cells.iter().map(|(name, cell)| {
        let value = cell.value.as_ref().map_or(0, |value| attribute(value.text()));
        element_bytes(el::CELL).saturating_add(attribute(name.as_str())).saturating_add(value)
    });
    element_bytes(el::ROW)
        .saturating_add(row.name.as_deref().map_or(0, attribute))
        .saturating_add(cells_bytes(row.cells.len()))
        .saturating_add(cells.fold(0, u64::saturating_add))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/body/same_rows/tests.rs"]
mod tests;

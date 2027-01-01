//! The Shape Data rows of one shape, read as a BPMN shape holds them.

use std::cell::Cell;

use diacraft_doc::{CellAddr, RowKey, SheetRef};

use crate::draw::Reader;
use crate::draw::container::sheet_categories;
use crate::draw::shapedata::truth;
use crate::solutions::process::words::Word;

/// The rows of one shape, its own and its master's. A cell that holds a formula and no saved value is what the formula works out to.
pub(super) struct Rows<'r, 'a> {
    reader: &'r Reader<'a>,
    sheet: &'r SheetRef,
    /// Whether a row read so far holds a word that is none of its items.
    odd: Cell<bool>,
}

impl<'r, 'a> Rows<'r, 'a> {
    pub(super) fn new(reader: &'r Reader<'a>, sheet: &'r SheetRef) -> Rows<'r, 'a> {
        Rows { reader, sheet, odd: Cell::new(false) }
    }

    /// The text of the Shape Data row `row`, its blanks trimmed; `None` for a row the shape does not have.
    pub(super) fn text(&self, row: &str) -> Option<String> {
        let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
        // A resolver answers for a row the shape lacks too, with no cell.
        let found = self.reader.resolver().resolve(self.sheet, &addr).filter(|found| found.value.cell.is_some() || found.formula.cell.is_some())?;
        Some(self.reader.worked().text_of(self.sheet, &addr, &found).unwrap_or_default().trim().to_owned())
    }

    /// The item the list row `row` says. A row that is not there or is empty says its first item, and so does a word that is no item, which is odd.
    pub(super) fn item<T: Word>(&self, row: &str) -> T {
        let text = self.text(row).unwrap_or_default();
        T::read(&text).unwrap_or_else(|| {
            self.odd_if(!text.is_empty());
            T::FIRST
        })
    }

    /// Whether the list row `row` holds a word that is none of the items of `T`. A row that is not there or is empty does not.
    pub(super) fn is_odd<T: Word>(&self, row: &str) -> bool {
        self.text(row).is_some_and(|text| !text.is_empty() && T::read(&text).is_none())
    }

    /// Whether the row `row`, which offers `first` and `second`, says the second; `None` for a row that is not there or is empty. Another word is odd, and the first.
    pub(super) fn says_second(&self, row: &str, first: &str, second: &str) -> Option<bool> {
        let text = self.text(row).filter(|text| !text.is_empty())?;
        let is_second = text.eq_ignore_ascii_case(second);
        self.odd_if(!is_second && !text.eq_ignore_ascii_case(first));
        Some(is_second)
    }

    /// Whether the yes-or-no row `row` says yes. A row that is not there or is empty says no, and so does a word that is neither, which is odd.
    pub(super) fn is_true(&self, row: &str) -> bool {
        let text = self.text(row).unwrap_or_default();
        truth(&text).unwrap_or_else(|| {
            self.odd_if(!text.is_empty());
            false
        })
    }

    /// The words of `User.msvShapeCategories`, as the containers read them.
    pub(super) fn categories(&self) -> Vec<String> {
        sheet_categories(self.reader, self.sheet)
    }

    /// Notes a word that is none of its row's items, when `is_odd`.
    pub(super) fn odd_if(&self, is_odd: bool) {
        self.odd.set(self.odd.get() || is_odd);
    }

    pub(super) fn are_odd(&self) -> bool {
        self.odd.get()
    }
}

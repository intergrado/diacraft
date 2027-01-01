//! The row that keeps the words of a label whole (of): one row, and one section that holds it alone, for all the
//! shapes of a read, so that a page of thousands of labels holds it once.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Sheet, text_wrap};

use super::{cost, kit};

/// The row and its section, and what of them the shapes made so far were charged for.
pub(in crate::model) struct WholeWords {
    row: Arc<Row>,
    /// The `User` section of a shape that has no other row in it.
    section: Arc<Section>,
    row_paid: bool,
    section_paid: bool,
}

impl WholeWords {
    pub(in crate::model) fn new() -> Self {
        let row = kit::named_row(text_wrap::ROW, vec![("Value", Cell::number(1.0))]);
        let mut section = Section::new("User", None);
        section.rows.push(row.clone());
        Self { row, section: Arc::new(section), row_paid: false, section_paid: false }
    }

    /// Puts the row in the section `User` of `sheet`, which gets the shared section when it has none. → the bytes that [`cost::sheet`] counts for the sheet and an earlier shape was charged for.
    pub(in crate::model) fn put(&mut self, sheet: &mut Sheet) -> usize {
        let row = cost::row(&self.row).0;
        let row_paid = std::mem::replace(&mut self.row_paid, true);
        if let Some(own) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "User" && s.ix.is_none()) {
            Arc::make_mut(own).rows.push(self.row.clone());
            return if row_paid { row } else { 0 };
        }
        sheet.sections.push(self.section.clone());
        let section_paid = std::mem::replace(&mut self.section_paid, true);
        let section = if section_paid { cost::section(self.section.rows.capacity()) } else { 0 };
        section.saturating_add(if row_paid { row } else { 0 })
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/passes/whole_words/tests.rs"]
mod tests;

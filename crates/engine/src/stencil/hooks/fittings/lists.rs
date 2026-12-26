//! The lists of sizes that a drain part's Shape Data holds, by the places of the sizes in the whole list.

use diacraft_doc::{CellAddr, RowKey, SheetRef};

use super::choose::SizeRow;
use super::parts::{place_in_list, text};
use crate::draw::Reader;
use crate::schedule::parts::{prop, user};

/// The most sizes of a list that are read: the whole list has seven.
const MAX_ITEMS: usize = 16;

/// The lists of one part: that of its run and its branch, which begins at the place `User.SizeFrom` holds, and that of a reducer's small end, which begins with the first size there is.
pub(super) struct SizeLists {
    first: usize,
    run: Vec<String>,
    branch: Vec<String>,
    small: Vec<String>,
}

impl SizeLists {
    /// The lists of the part at `sheet`; an empty one for a row the part does not have.
    pub(super) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> SizeLists {
        let items = |row: &str| -> Vec<String> {
            let held = text(reader, sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Format")).unwrap_or_default();
            held.split(';').take(MAX_ITEMS).map(|item| item.trim().to_owned()).filter(|item| !item.is_empty()).collect()
        };
        let first = place_in_list(reader.addr_number(sheet, &user("SizeFrom")));
        SizeLists { first, run: items("Size"), branch: items("Branch"), small: items("Small") }
    }

    /// The text of the size of the place `at` in the list of `row`; `None` for a size the list does not have.
    pub(super) fn text(&self, row: SizeRow, at: usize) -> Option<&str> {
        let (list, first) = match row {
            SizeRow::Size => (&self.run, self.first),
            SizeRow::Branch => (&self.branch, self.first),
            SizeRow::Small => (&self.small, 0),
        };
        list.get(at.checked_sub(first)?).map(String::as_str)
    }
}

/// The name of the Shape Data row `row`.
pub(super) fn row_name(row: SizeRow) -> &'static str {
    match row {
        SizeRow::Size => "Size",
        SizeRow::Branch => "Branch",
        SizeRow::Small => "Small",
    }
}

/// The size of the place `at` in words: the text of the part's own list, else what its row says.
pub(super) fn size_words(reader: &Reader<'_>, sheet: &SheetRef, lists: &SizeLists, (row, at): (SizeRow, usize)) -> String {
    lists.text(row, at).map(str::to_owned).or_else(|| text(reader, sheet, &prop(row_name(row)))).unwrap_or_default()
}

//! The words that say why a cell of a sheet cannot be set: what to add first, or that the sheet holds none such.

use diacraft_doc::{CellAddr, Resolver, SheetKind, SheetRef, display_section};

use super::sheet_rows::rows_refusal;
use super::{kind_word, row_there, section_there};

/// Why the cell at `addr` of `sheet`, a sheet of `kind`, is not there to set.
pub(super) fn missing_cell(res: &Resolver<'_>, kind: SheetKind, sheet: &SheetRef, addr: &CellAddr) -> String {
    match (&addr.section, &addr.row) {
        (Some(section), Some(row)) if !row_there(res, sheet, section, row) => {
            if let Some(entry) =
                display_section(section.name.as_str()).filter(|entry| matches!(entry.element, Some("Character" | "Paragraph" | "Tabs")))
            {
                rows_refusal(entry)
            } else if section_there(res, sheet, section) {
                crate::said!("add the row first (sheet.add_row)").to_owned()
            } else {
                crate::said!("add the row first (sheet.add_row), after its section (the section is not there either: sheet.add_section)").to_owned()
            }
        }
        (Some(_), Some(_)) => crate::said!("the catalog lists no such cell for the section").to_owned(),
        (Some(section), None) if !section_there(res, sheet, section) => crate::said!("add the section first (sheet.add_section)").to_owned(),
        (Some(_), None) => crate::said!("the catalog lists no such cell for the section").to_owned(),
        (None, _) => format!(
            // i18n: kind = shape | page | document | style
            crate::said!("a {kind} sheet does not hold it"),
            kind = kind_word(kind)
        ),
    }
}

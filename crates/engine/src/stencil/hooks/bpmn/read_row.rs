//! A row of a shape as the BPMN rules read it.

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, SheetRef};

use crate::draw::shapedata::guards;
use crate::draw::worked::Worked;

/// What a row holds.
pub(super) struct Held {
    /// The word of its value.
    pub(super) word: String,
    /// The formula of its value, where it has one.
    pub(super) formula: Option<String>,
    /// Whether a `GUARD` holds the value.
    pub(super) guarded: bool,
}

/// The row `row` of the sheet's Shape Data: `None` for a row it lacks.
pub(super) fn held(doc: &Document, sheet: &SheetRef, row: &str) -> Option<Held> {
    held_in(doc, sheet, "Property", row)
}

/// The row `row` of the section `section` of the sheet: `None` for a row it lacks.
pub(super) fn held_in(doc: &Document, sheet: &SheetRef, section: &str, row: &str) -> Option<Held> {
    let addr = CellAddr::in_row(section, None, RowKey::name(row), "Value");
    let res = Resolver::new(doc);
    let found = res.resolve(sheet, &addr)?;
    if found.formula.cell.is_none() && found.value.cell.is_none() {
        return None;
    }
    let word = Worked::new(doc).text_of(sheet, &addr, &found).unwrap_or_default();
    let formula = found.formula.cell.and_then(|cell| cell.formula.text().map(str::to_owned));
    let guarded = formula.as_deref().is_some_and(guards);
    Some(Held { word, formula, guarded })
}

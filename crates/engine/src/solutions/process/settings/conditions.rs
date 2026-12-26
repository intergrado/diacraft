//! The rows that hold the expression of a sequence flow's condition and its language. They are technical details of a BPMN file.

use std::sync::Arc;

use diacraft_doc::{Document, Row, SectionKey, Sheet};

use super::holder::SECTION;
use super::sheets;

/// The `User` rows of a sequence flow.
pub(crate) const CONDITION: &str = "bpmn_condition";
pub(crate) const CONDITION_LANGUAGE: &str = "bpmn_condition_language";

/// Whether the drawing has one of the rows.
pub(crate) fn holds_any(doc: &Document) -> bool {
    let mut shapes = doc.pages.iter().flat_map(|page| page.shapes.walk()).chain(doc.masters.iter().flat_map(|master| master.shapes.walk()));
    shapes.any(|(shape, _)| is_on(&shape.sheet))
}

/// Takes the rows out of the sheets of the pages, the masters and their shapes. → whether there was one.
pub(super) fn remove(doc: &mut Document) -> bool {
    let found = sheets::with(doc, |sheet, _| is_on(sheet));
    for at in &found {
        sheets::remove_rows(doc, at, is_condition);
    }
    !found.is_empty()
}

/// The length of the texts of the rows of `sheet`, `None` when it has none. A deleted row is none.
pub(super) fn bytes(sheet: &Sheet) -> Option<usize> {
    let texts = rows(sheet).map(|row| row.cells.get("Value").and_then(|cell| cell.constant_text()).map_or(0, str::len));
    texts.reduce(usize::saturating_add)
}

/// Whether `sheet` has one of the rows of its own, deleted or not.
fn is_on(sheet: &Sheet) -> bool {
    let section = sheet.section(&SectionKey::new(SECTION, None));
    section.is_some_and(|section| section.rows.iter().any(|row| row.name.as_deref().is_some_and(is_condition)))
}

/// The rows of `sheet` that are in the drawing.
fn rows(sheet: &Sheet) -> impl Iterator<Item = &Arc<Row>> {
    let section = sheet.section(&SectionKey::new(SECTION, None)).filter(|section| !section.del);
    let rows = section.into_iter().flat_map(|section| section.rows.iter());
    rows.filter(|row| !row.del && row.name.as_deref().is_some_and(is_condition))
}

fn is_condition(name: &str) -> bool {
    name == CONDITION || name == CONDITION_LANGUAGE
}

//! Taking the settings of other programs, the technical details of BPMN files, or both out of a drawing: the entries, and every row that names one, on
//! every sheet that may have one.

mod rewrite;

use diacraft_doc::{Document, RawNode, Sheet, SheetRef};
use diacraft_native::fragment::SETTINGS_CHILD;

use super::holder::{is_row, naming_rows};
use super::{conditions, less, sheets};

/// Whether the drawing has an entry. Data of another version is kept as it is, and holds none that this build reads.
pub(crate) fn holds_any(doc: &Document) -> bool {
    doc.diacraft_child_as_given(SETTINGS_CHILD).is_some_and(|list| list.children.iter().any(|node| matches!(node, RawNode::Element(_))))
}

/// Takes the settings of other programs out, those inside the technical details too, and leaves the details. → whether anything changed.
pub(crate) fn remove_settings(doc: &mut Document) -> bool {
    rewrite::entries(doc, less::without_settings)
}

/// Takes the technical details out, with the rows of the conditions, and leaves the settings that stand beside them. → whether anything changed.
pub(crate) fn remove_details(doc: &mut Document) -> bool {
    let entries = rewrite::entries(doc, less::without_details);
    conditions::remove(doc) || entries
}

/// Takes both out: every row that names an entry, every entry, and the rows of the conditions. → whether anything changed.
pub(crate) fn remove_everything(doc: &mut Document) -> bool {
    let held = holds_any(doc);
    if held {
        remove_all(doc);
    }
    conditions::remove(doc) || held
}

/// Takes every row that names an entry out of the sheets of the document, the pages, the masters and their shapes, and then every entry.
pub(crate) fn remove_all(doc: &mut Document) {
    for at in sheets::with(doc, has_row) {
        let is_document = matches!(at, SheetRef::Document);
        sheets::remove_rows(doc, &at, |name| is_row(name, is_document));
    }
    doc.set_diacraft_child_as_given(SETTINGS_CHILD, None);
}

fn has_row(sheet: &Sheet, is_document: bool) -> bool {
    naming_rows(sheet, is_document).next().is_some()
}

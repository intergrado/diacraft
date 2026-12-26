//! The sheets of a drawing that the rows of BPMN data stand on: the document's, and those of the pages, the masters and their shapes at any depth.

use diacraft_doc::{Document, Owner, SectionKey, ShapeList, ShapeRef, Sheet, SheetRef};

use super::holder::SECTION;

/// The sheets of `doc` of which `is_wanted` says so. It is told whether the sheet is the document's.
pub(super) fn with(doc: &Document, is_wanted: impl Fn(&Sheet, bool) -> bool) -> Vec<SheetRef> {
    let mut found = Vec::new();
    if is_wanted(&doc.sheet, true) {
        found.push(SheetRef::Document);
    }
    for page in doc.pages.iter() {
        if is_wanted(&page.sheet, false) {
            found.push(SheetRef::Page(page.id));
        }
        shapes_with(&page.shapes, Owner::Page(page.id), &is_wanted, &mut found);
    }
    for master in doc.masters.iter() {
        if is_wanted(&master.sheet, false) {
            found.push(SheetRef::Master(master.id));
        }
        shapes_with(&master.shapes, Owner::Master(master.id), &is_wanted, &mut found);
    }
    found
}

/// Takes the `User` rows of which `is_wanted` says so out of the sheet `at`.
pub(super) fn remove_rows(doc: &mut Document, at: &SheetRef, is_wanted: impl Fn(&str) -> bool) {
    let Some(mut counted) = doc.counted_mut(at) else { return };
    // The section is there: it held the row.
    if let Ok(section) = counted.section_mut(&SectionKey::new(SECTION, None)) {
        section.retain_rows(|row| !row.name.as_deref().is_some_and(&is_wanted));
    }
}

/// Adds the shapes of `list`, which `owner` holds, of which `is_wanted` says so, at any depth.
fn shapes_with(list: &ShapeList, owner: Owner, is_wanted: &impl Fn(&Sheet, bool) -> bool, found: &mut Vec<SheetRef>) {
    let mut path: Vec<u32> = Vec::new();
    for (shape, depth) in list.walk() {
        path.truncate(depth.saturating_add(1));
        match path.get_mut(depth) {
            Some(place) => *place = place.saturating_add(1),
            None => path.push(0),
        }
        if is_wanted(&shape.sheet, false) {
            found.push(SheetRef::Shape(ShapeRef { owner, path: path.clone() }));
        }
    }
}

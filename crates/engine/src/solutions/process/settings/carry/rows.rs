//! The rows by which the shapes that a paste made name their entries, read from them and written.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Owner, SectionKey, ShapeRef, Sheet};
use diacraft_native::fragment::SETTINGS_ROW;

use super::arrive::Arrived;
use crate::draw::shape_mut;
use crate::solutions::process::settings::holder::{Named, naming, paths};
use crate::solutions::process::settings::{Holder, name_entries};

/// A shape that a paste made and whose row is empty or names a key.
pub(super) struct Row {
    path: Vec<u32>,
    id: u32,
    /// The key that it names, `None` for an empty row.
    pub(super) key: Option<String>,
}

/// The rows of the shapes `pasted` of page `page` that are empty or name a key.
pub(super) fn naming_of(doc: &Document, page: u32, pasted: &HashSet<u32>) -> Vec<Row> {
    let found = paths(doc, page, |id| pasted.contains(&id));
    let rows = found.into_iter().filter_map(|(path, id)| {
        let shape = doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.clone() })?;
        let key = match naming(&shape.sheet)? {
            Named::Empty => None,
            Named::Key(key) => Some(key.to_owned()),
        };
        Some(Row { path, id, key })
    });
    rows.collect()
}

/// Writes on the shape of each of `rows` what its row says now: the key of its entry, or nothing, so that the row goes. → the `ID`s of the shapes that lost settings.
pub(super) fn settle(doc: &mut Document, page: u32, rows: &[Row], arrived: &Arrived) -> BTreeSet<u32> {
    let mut lost = BTreeSet::new();
    let mut renamed = Vec::new();
    for row in rows {
        match row.key.as_deref().and_then(|old| Some((old, arrived.keys.get(old)?))) {
            Some((old, new)) => {
                if **new != *old {
                    renamed.push((Holder::Shape { page, id: row.id }, Arc::clone(new)));
                }
                if arrived.lacking.contains(old) {
                    lost.insert(row.id);
                }
            }
            None => {
                if let Some(shape) = shape_mut(doc, page, &row.path) {
                    remove(Arc::make_mut(&mut shape.sheet));
                }
                lost.insert(row.id);
            }
        }
    }
    name_entries(doc, &renamed);
    lost
}

/// Takes the row out, and the section with it when the row was all it held.
fn remove(sheet: &mut Sheet) {
    let Ok(section) = sheet.section_mut(&SectionKey::new("User", None)) else { return };
    section.retain_rows(|row| row.name.as_deref() != Some(SETTINGS_ROW));
    sheet.remove_sections(|section| section.name.as_str() == "User" && section.rows.is_empty() && section.cells.is_empty());
}

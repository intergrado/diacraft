//! The rows of a shape's section by name: the names a new row may not take, and the rows the shape has marked deleted, which take no write.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, RowKey, SectionKey, ShapeRef, SheetRef};

use crate::draw::Problem;
use crate::draw::shapedata::{self, MAX_FIELDS, MAX_ROWS};

/// The names a new row of the section `section` of the shape at `at` may not take, lower case: those of `shown`, the rows it reads, and those of the rows it has marked deleted.
pub(crate) fn taken<'a>(doc: &Document, at: &ShapeRef, section: &str, shown: impl IntoIterator<Item = &'a str>) -> HashSet<String> {
    taken_on(doc, &SheetRef::Shape(at.clone()), section, shown)
}

/// [`taken`] for any sheet, a page's own among them.
pub(crate) fn taken_on<'a>(doc: &Document, sheet: &SheetRef, section: &str, shown: impl IntoIterator<Item = &'a str>) -> HashSet<String> {
    shown.into_iter().map(str::to_lowercase).chain(deleted_on(doc, sheet, section).iter().map(|n| n.to_lowercase())).collect()
}

/// The names of the rows the shape has marked deleted in its section `section` (rows of its master it took away).
pub(crate) fn deleted(doc: &Document, at: &ShapeRef, section: &str) -> Vec<Arc<str>> {
    deleted_on(doc, &SheetRef::Shape(at.clone()), section)
}

fn deleted_on(doc: &Document, sheet: &SheetRef, section: &str) -> Vec<Arc<str>> {
    let key = SectionKey::new(section, None);
    doc.sheet_of(sheet)
        .and_then(|held| held.section(&key))
        .map(|s| s.rows.iter().filter(|r| r.del).filter_map(|r| r.name.clone()).take(MAX_ROWS).collect())
        .unwrap_or_default()
}

/// Brings back the rows of the section `section` that the shape has marked deleted and whose names `wanted` takes. → whether there was one.
pub(crate) fn revive(doc: &mut Document, at: &ShapeRef, section: &str, wanted: impl Fn(&str) -> bool) -> Result<bool, Problem> {
    let key = SectionKey::new(section, None);
    let back: Vec<Arc<str>> = deleted(doc, at, section).into_iter().filter(|n| wanted(n)).take(MAX_FIELDS).collect();
    for name in &back {
        let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let mut counted = shape.counted_sheet();
        counted.row_mut(&key, &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?.del = false;
    }
    Ok(!back.is_empty())
}

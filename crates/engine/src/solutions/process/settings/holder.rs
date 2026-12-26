//! What has settings of other programs in a drawing, and the row that names their entry.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Row, RowKey, Section, SectionKey, Sheet, Value};
use diacraft_native::fragment::{SETTINGS_ROW as ROW, is_settings_key};

use crate::draw::{page_mut, shape_mut};
use crate::solutions::process::resources::MAX_NUMBER;

/// The section of the rows: the User-defined Cells.
pub(super) const SECTION: &str = "User";

/// What the row of a resource of the drawing starts with, before its number, and what the name of the one that names its entry ends with.
const RESOURCE: &str = "BpmnResource_";
const RESOURCE_END: &str = "_Settings";

/// What the prompt of the row says to a person who meets it in the ShapeSheet.
const PROMPT: &str = "Settings of another program, kept for BPMN files";

/// What of a drawing may have settings of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Holder {
    /// The document, for the root of a BPMN file.
    Document,
    /// The resource of this number.
    Resource(u32),
    /// The page with this `ID`.
    Page(u32),
    Shape {
        page: u32,
        id: u32,
    },
}

/// What the row of a shape says, as a paste reads it.
pub(super) enum Named<'a> {
    /// Its text is empty, as the copy that a web page reads has it.
    Empty,
    Key(&'a str),
}

/// The key that `holder` names its entry with, whether the drawing has that entry or not. It is a text of 1 to 40 characters in a row of the holder's own: a row that a master gives, a formula and
/// any other text name nothing.
#[cfg_attr(not(test), expect(dead_code, reason = "the writer of a BPMN file asks it for each element"))]
pub(crate) fn key_of(doc: &Document, holder: Holder) -> Option<&str> {
    match holder {
        Holder::Document => key_in(&doc.sheet),
        Holder::Resource(number) => {
            let section = rows(&doc.sheet)?;
            section.row(&RowKey::name(&format!("{RESOURCE}{number}"))).filter(|row| !row.del)?;
            text_in(section.row(&RowKey::name(&resource_row(number)))?)
        }
        Holder::Page(page) => key_in(&doc.page(page)?.sheet),
        Holder::Shape { page, id } => {
            let shapes = &doc.page(page)?.shapes;
            shapes.walk().find(|(shape, _)| shape.id == id && !shape.del).and_then(|(shape, _)| key_in(&shape.sheet))
        }
    }
}

/// Every holder of `doc` that names an entry, with its key, in one walk over the document's sheet, the pages and their shapes. What a master holds names nothing.
pub(crate) fn holders(doc: &Document) -> impl Iterator<Item = (Holder, &str)> {
    let resources = rows(&doc.sheet).into_iter().flat_map(|section| {
        section.rows.iter().filter_map(move |row| {
            let number = resource_of(row.name.as_deref()?)?;
            // A resource is in the drawing while its own row is.
            section.row(&RowKey::name(&format!("{RESOURCE}{number}"))).filter(|row| !row.del)?;
            Some((Holder::Resource(number), text_in(row)?))
        })
    });
    let pages = doc.pages.iter().flat_map(|page| {
        let shapes = page.shapes.walk().filter(|(shape, _)| !shape.del);
        let shapes = shapes.filter_map(move |(shape, _)| Some((Holder::Shape { page: page.id, id: shape.id }, key_in(&shape.sheet)?)));
        key_in(&page.sheet).map(|key| (Holder::Page(page.id), key)).into_iter().chain(shapes)
    });
    key_in(&doc.sheet).map(|key| (Holder::Document, key)).into_iter().chain(resources).chain(pages)
}

/// Writes the row that makes each of `named` name the entry of its key, the shapes of a page in one walk over it. A holder that the drawing lacks is passed over.
pub(crate) fn name_entries(doc: &mut Document, named: &[(Holder, Arc<str>)]) {
    let mut shapes: BTreeMap<u32, HashMap<u32, &Arc<str>>> = BTreeMap::new();
    for (holder, key) in named {
        match *holder {
            Holder::Document => write(Arc::make_mut(&mut doc.sheet), ROW, key),
            Holder::Resource(number) => write(Arc::make_mut(&mut doc.sheet), &resource_row(number), key),
            Holder::Page(page) => {
                if let Some(page) = page_mut(doc, page) {
                    write(Arc::make_mut(&mut page.sheet), ROW, key);
                }
            }
            Holder::Shape { page, id } => {
                shapes.entry(page).or_default().insert(id, key);
            }
        }
    }
    for (page, keys) in shapes {
        for (path, id) in paths(doc, page, |id| keys.contains_key(&id)) {
            if let (Some(shape), Some(key)) = (shape_mut(doc, page, &path), keys.get(&id)) {
                write(Arc::make_mut(&mut shape.sheet), ROW, key);
            }
        }
    }
}

/// The rows of `sheet` that name an entry, by their names, each with the text of its value. A deleted row is among them.
pub(super) fn naming_rows(sheet: &Sheet, is_document: bool) -> impl Iterator<Item = (&str, Option<&str>)> {
    let section = sheet.section(&SectionKey::new(SECTION, None));
    section.into_iter().flat_map(|section| section.rows.iter()).filter_map(move |row| {
        let name = row.name.as_deref().filter(|name| is_row(name, is_document))?;
        Some((name, row.cells.get("Value").and_then(|cell| cell.constant_text())))
    })
}

/// Where the shapes that `is_wanted` says are on `page`, each with its `ID`.
pub(super) fn paths(doc: &Document, page: u32, is_wanted: impl Fn(u32) -> bool) -> Vec<(Vec<u32>, u32)> {
    let mut found = Vec::new();
    let mut path: Vec<u32> = Vec::new();
    for (shape, depth) in doc.page(page).into_iter().flat_map(|page| page.shapes.walk()) {
        path.truncate(depth.saturating_add(1));
        match path.get_mut(depth) {
            Some(place) => *place = place.saturating_add(1),
            None => path.push(0),
        }
        if is_wanted(shape.id) {
            found.push((path.clone(), shape.id));
        }
    }
    found
}

/// Puts the row called `row` on `sheet`. One that is past the limits of a sheet is not there, and its holder names nothing.
fn write(sheet: &mut Sheet, row: &str, key: &Arc<str>) {
    for (cell, text) in [("Value", Value::from_shared(Arc::clone(key))), ("Prompt", Value::from_text(PROMPT))] {
        let _ = sheet.set_cell(&CellAddr::in_row(SECTION, None, RowKey::name(row), cell), Cell::constant(text).with_unit("STR"));
    }
}

fn resource_row(number: u32) -> String {
    format!("{RESOURCE}{number}{RESOURCE_END}")
}

/// Whether the row called `name` names an entry: that of the sheet's own holder, or on the document's sheet that of a resource.
pub(super) fn is_row(name: &str, is_document: bool) -> bool {
    name == ROW || is_document && resource_of(name).is_some()
}

/// The number of the resource whose entry the row called `row` names. A number is spelled in one way only.
fn resource_of(row: &str) -> Option<u32> {
    let digits = row.strip_prefix(RESOURCE)?.strip_suffix(RESOURCE_END)?;
    let number = digits.parse().ok().filter(|number| (1..=MAX_NUMBER).contains(number))?;
    (resource_row(number) == row).then_some(number)
}

/// The User-defined Cells that `sheet` holds of its own.
fn rows(sheet: &Sheet) -> Option<&Section> {
    sheet.section(&SectionKey::new(SECTION, None)).map(Arc::as_ref).filter(|section| !section.del)
}

/// The key that `sheet`, that of a page, of a shape or of the document, names its entry with. What a master gives a shape is not on the shape's sheet, and names nothing.
pub(crate) fn key_in(sheet: &Sheet) -> Option<&str> {
    text_in(rows(sheet)?.row(&RowKey::name(ROW))?)
}

/// What the row of `sheet` says of an entry. `None` for no row of the sheet's own, for a formula and for a text that can be no key: of those nothing is said.
pub(super) fn naming(sheet: &Sheet) -> Option<Named<'_>> {
    let text = constant_in(rows(sheet)?.row(&RowKey::name(ROW))?)?;
    if text.is_empty() {
        return Some(Named::Empty);
    }
    is_settings_key(text).then_some(Named::Key(text))
}

/// The constant text of `row` when it can be a key: the value of a cell without a formula, or a formula that is a text alone, as a person may type it.
fn text_in(row: &Row) -> Option<&str> {
    constant_in(row).filter(|text| is_settings_key(text))
}

/// The constant text of the row's value, whatever it says. A deleted row has none.
fn constant_in(row: &Row) -> Option<&str> {
    row.cells.get("Value").filter(|_| !row.del)?.constant_text()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/settings/holder/tests.rs"]
mod tests;

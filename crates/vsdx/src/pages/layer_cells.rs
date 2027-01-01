//! **Every `Layer` row holds `Color`, `Snap`, `Glue`, `Active`, `Status`, `Visible` and `Print`.**
//!
//! The program that opens a VSDX file reads a row with no `Color` as colour 0: black lines, black words and white fills on the whole layer. With no `Snap` and `Glue` the shapes of the layer take no
//! part in either. With no `Visible` and `Print` it takes the layer as hidden and not printed. The `.odg` and `.drawio` readers make rows of a name and of what is shown, printed and locked. A cell that a row has stays as it is.
//!
//! **A save into the file** gives a row what the file's row has, so that a save with no edit writes the same bytes, and gives the cells to a row that is new to the file or was edited. A row
//! that the file holds without them and that has no edit is left so.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Resolver, Row, Section, Sheet, SheetRef};

use crate::pages::AddedCells;

const LAYER: &str = "Layer";
/// The cells, each with the number that changes nothing: no colour of its own, shapes that snap and take glue, a layer that is not the active one, a row that counts, and a layer that is shown
/// and printed.
const WHOLE: [(&str, f64); 7] = [("Color", 255.0), ("Snap", 1.0), ("Glue", 1.0), ("Active", 0.0), ("Status", 0.0), ("Visible", 1.0), ("Print", 1.0)];

/// The most XML items that this pass gives one row: each of the cells with its two attributes.
pub(crate) const MOST_ITEMS_A_ROW: u64 = WHOLE.len() as u64 * 3;
/// The cell to give one row.
type Work = (SheetRef, CellAddr, Cell);

/// The drawing `doc` with the cells of its layer rows made whole, or `None` when no row needs one. `held` is the drawing the file reads as, for a save into it.
pub(super) fn layer_cells(doc: &Document, held: Option<&Document>, added: &mut AddedCells) -> Option<Document> {
    let now = Resolver::new(doc);
    let held = held.map(Resolver::new);
    let mut found = Vec::new();
    for page in doc.pages.iter() {
        if !now.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page)) {
            continue;
        }
        let old = held.as_ref().and_then(|held| held.page(page.id)).map(|old| old.sheet.as_ref());
        of_sheet(&SheetRef::Page(page.id), &page.sheet, old, &mut found);
    }
    for master in doc.masters.iter() {
        if !now.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
            continue;
        }
        let old = held.as_ref().and_then(|held| held.master(master.id)).map(|old| old.sheet.as_ref());
        of_sheet(&SheetRef::Master(master.id), &master.sheet, old, &mut found);
    }
    added.set_all(doc, found)
}

fn layer_section(sheet: &Sheet) -> Option<&Section> {
    sheet.sections.iter().find(|section| !section.del && section.name.as_str() == LAYER).map(AsRef::as_ref)
}

/// What the rows of the layers of `sheet` lack, against the file's sheet `old`.
fn of_sheet(at: &SheetRef, sheet: &Sheet, old: Option<&Sheet>, found: &mut Vec<Work>) {
    let Some(section) = layer_section(sheet) else { return };
    let old = old.and_then(layer_section);
    for row in section.rows.iter().filter(|row| !row.del) {
        let Some(key) = row.key(LAYER) else { continue };
        let filed = old.and_then(|old| old.row(&key)).filter(|row| !row.del).map(AsRef::as_ref);
        let edited = filed.is_none_or(|filed| is_edited(row, filed));
        for (name, number) in WHOLE {
            if let Some(cell) = wanted(row, filed, edited, name, number) {
                found.push((at.clone(), CellAddr::in_row(LAYER, section.ix, key.clone(), name), cell));
            }
        }
    }
}

/// Whether `row` says something else than `filed`, the file's row of its number, in a cell that it holds.
fn is_edited(row: &Row, filed: &Row) -> bool {
    let says = |cell: &Cell| (cell.value.clone(), cell.formula.clone());
    row.cells.iter().any(|(name, cell)| filed.cells.get(name.as_str()).map(says) != Some(says(cell)))
}

/// The cell `name` to give `row`, which the file holds as `filed`; `None` when the row has it, or has no edit and the file's row has none.
fn wanted(row: &Row, filed: Option<&Row>, edited: bool, name: &str, number: f64) -> Option<Cell> {
    if row.cells.get(name).is_some() {
        return None;
    }
    filed.and_then(|filed| filed.cells.get(name).cloned()).or_else(|| edited.then(|| Cell::number(number)))
}

//! **The group of a table of an `.odg` is written with `SelectMode` 1**, so that in the program that opens the file a second click takes a cell and typing goes into it.
//!
//! The `.odg` reader gives the group `SelectMode` 0, a number with no formula, which is the group alone. That value and no other is changed: a group whose `SelectMode` a person or another
//! program chose keeps it. **A save into the file** follows the file: a group that is new to it gets 1, one that the file holds with 1 keeps it, and one that the file holds with 0 stays so.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, Resolver, Shape, ShapeList, ShapeRef, SheetRef, TableMark};

use crate::pages::AddedCells;
use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;

const SELECT_MODE: &str = "SelectMode";
/// The most XML items that this pass gives one shape: one cell with its two attributes.
pub(crate) const MOST_ITEMS_A_SHAPE: u64 = 3;

/// The cell to give one group.
type Work = (SheetRef, CellAddr, Cell);

/// The drawing `doc` with `SelectMode` 1 on the group of each table, or `None` when none needs it. `held` is the drawing the file reads as, for a save into it.
pub(super) fn table_select(doc: &Document, held: Option<&Document>, added: &mut AddedCells) -> Option<Document> {
    let now = Resolver::new(doc);
    let held = held.map(Resolver::new);
    let mut found = Vec::new();
    for page in doc.pages.iter() {
        if !now.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page)) {
            continue;
        }
        let old = held.as_ref().map(|held| held.page(page.id).map(|old| &old.shapes));
        of_list(Owner::Page(page.id), &page.shapes, old, &mut found);
    }
    for master in doc.masters.iter() {
        if !now.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
            continue;
        }
        let old = held.as_ref().map(|held| held.master(master.id).map(|old| &old.shapes));
        of_list(Owner::Master(master.id), &master.shapes, old, &mut found);
    }
    added.set_all(doc, found)
}

/// The groups of tables in `shapes`. `held` is `None` for a file written new, and the file's list of the page or master, if it has one, for a save into it.
fn of_list(owner: Owner, shapes: &ShapeList, held: Option<Option<&ShapeList>>, found: &mut Vec<Work>) {
    let filed = held.map(Filed::of);
    each_shape(shapes, |path, shape| {
        if shape.del || !is_table(shape) || !is_as_read(shape) {
            return;
        }
        let old = filed.as_ref().and_then(|filed| filed.shape(shape.id));
        let cell = match old {
            None => Some(Cell::number(1.0)),
            Some(old) => old.sheet.cell(SELECT_MODE).filter(|cell| number_of(cell) == Some(1.0)).cloned(),
        };
        if let Some(cell) = cell {
            found.push((SheetRef::Shape(ShapeRef { owner, path: path.to_vec() }), CellAddr::direct(SELECT_MODE), cell));
        }
    });
}

fn is_table(shape: &Shape) -> bool {
    shape.ext.get().is_some_and(|data| TableMark::of(&data.odf).is_some())
}

fn number_of(cell: &Cell) -> Option<f64> {
    cell.value.as_ref().and_then(diacraft_doc::Value::number)
}

/// Whether the group holds the `SelectMode` that the reader gives it: 0, with no formula.
fn is_as_read(shape: &Shape) -> bool {
    shape.sheet.cell(SELECT_MODE).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Absent) && number_of(cell) == Some(0.0))
}

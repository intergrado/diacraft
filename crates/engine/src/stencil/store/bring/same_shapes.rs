//! Whether the shapes of two masters are the same (`docs/commands/stencils.md`): a picture is compared by its bytes.
//!
//! The relationship and the part a picture is named by are the file's that holds it, so they tell nothing: a drawing saved and opened again names a part for a picture that had none. Nor does the
//! saved result of a formula: the drawing works it out again when a master it names comes ([`same_sheet`]).

use std::sync::Arc;

use diacraft_doc::{Cell, Cells, ForeignData, FormulaSlot, MAX_SHAPE_DEPTH, Shape, ShapeList, Sheet};

use crate::draw::Pictures;

/// Whether `a` and `b` hold the same shapes, in the same order. `pictures` reads the bytes of each picture once, however many masters show it.
pub(super) fn same_shapes(a: &ShapeList, b: &ShapeList, pictures: &mut Option<Pictures>) -> bool {
    same_at(a, b, pictures, 1)
}

fn same_at(a: &ShapeList, b: &ShapeList, pictures: &mut Option<Pictures>, depth: usize) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| Arc::ptr_eq(a, b) || same_shape(a, b, pictures, depth))
}

fn same_shape(a: &Shape, b: &Shape, pictures: &mut Option<Pictures>, depth: usize) -> bool {
    let shows_the_same = match (&a.foreign, &b.foreign) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b) || same_foreign(a, b, pictures),
        _ => return false,
    };
    // A document holds no shape deeper than the bound.
    shows_the_same
        && bare(a) == bare(b)
        && same_sheet(&a.sheet, &b.sheet)
        && (depth >= MAX_SHAPE_DEPTH || same_at(&a.children, &b.children, pictures, depth + 1))
}

/// The shape without what is compared apart. Its texts are shared, not copied.
fn bare(shape: &Shape) -> Shape {
    Shape { foreign: None, children: ShapeList::new(), sheet: Arc::default(), ..shape.clone() }
}

/// Whether two sheets hold the same cells: a cell with a formula is the same as one with that formula, whatever result each was saved with.
pub(super) fn same_sheet(a: &Sheet, b: &Sheet) -> bool {
    a == b || without_results(a) == without_results(b)
}

/// The sheet without the saved results of its formulas.
fn without_results(sheet: &Sheet) -> Sheet {
    let mut sheet = sheet.clone();
    forget_results(&mut sheet.cells);
    for section in &mut sheet.sections {
        let section = Arc::make_mut(section);
        forget_results(&mut section.cells);
        for row in section.rows.iter_mut() {
            forget_results(&mut Arc::make_mut(row).cells);
        }
    }
    sheet
}

fn forget_results(cells: &mut Cells) {
    for cell in cells.values_mut().filter(|cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)) {
        *cell = Cell { value: None, unit: None, error: None, ..cell.clone() };
    }
}

fn same_foreign(a: &ForeignData, b: &ForeignData, pictures: &mut Option<Pictures>) -> bool {
    if a.text != b.text || a.passthrough != b.passthrough {
        return false;
    }
    match (&a.picture, &b.picture) {
        (Some(one), Some(other)) => {
            same_attributes(a, b) && pictures.as_mut().map_or_else(|| one.bytes == other.bytes, |pictures| pictures.are_one(one, other))
        }
        (None, None) => a.attrs == b.attrs && a.rel_id == b.rel_id && a.ext == b.ext,
        _ => false,
    }
}

/// Whether two pictures have the same attributes, but for a `CompressionType` that one of them lacks: a save gives a bitmap the one its bytes say.
fn same_attributes(a: &ForeignData, b: &ForeignData) -> bool {
    const GIVEN: &str = "CompressionType";
    if a.attrs == b.attrs {
        return true;
    }
    let one_lacks_it = a.attr(GIVEN).is_none() != b.attr(GIVEN).is_none();
    let rest =
        |data: &ForeignData| data.attrs.iter().filter(|(name, _)| *name != GIVEN).map(|(k, v)| (k.to_owned(), v.to_owned())).collect::<Vec<_>>();
    one_lacks_it && rest(a) == rest(b)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/same_shapes/tests.rs"]
mod tests;

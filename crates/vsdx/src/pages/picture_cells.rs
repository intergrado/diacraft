//! **A shape with a picture states `ImgOffsetX`, `ImgOffsetY`, `ImgWidth` and `ImgHeight`.**
//!
//! The program that opens a VSDX file shows no picture of a shape that states none of them. A reader of another format may leave them out, and DiaCraft then draws the picture over the whole
//! shape: each cell that neither the shape nor its master holds is written with what that is, `Width*1`, `Height*1`, 0 and 0.
//!
//! **A save into the file** keeps the bytes of the shapes that were not edited: a shape that lacks the cells there gets them only when it is new to the file or was edited. A cell that the file
//! holds is taken back, and a length that DiaCraft wrote is reckoned from the size the shape has now.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, Resolver, Shape, ShapeList, ShapeRef, SheetRef, Value};

use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;
use crate::pages::{AddedCells, Sides, is_edited};

/// A cell, and the size of the shape that its length is, if it is one.
const CELLS: [(&str, Option<(&str, &str)>); 4] =
    [("ImgOffsetX", None), ("ImgOffsetY", None), ("ImgWidth", Some(("Width", "Width*1"))), ("ImgHeight", Some(("Height", "Height*1")))];

/// The most XML items that this pass gives one shape with a picture: the four cells, each with four attributes at the most.
pub(crate) const MOST_ITEMS_A_PICTURE: u64 = 4 * 5;
/// The cell to give one shape.
type Work = (SheetRef, CellAddr, Cell);

/// The drawing `doc` with the four cells on each shape that has a picture, or `None` when none needs one. `held` is the drawing the file reads as, for a save into it. The masters come
/// first: an instance whose master gets the cells has them from there.
pub(super) fn picture_cells(doc: &Document, held: Option<&Document>, added: &mut AddedCells) -> Option<Document> {
    let masters = added.set_all(doc, of_masters(&Sides::of(doc, held)));
    let so_far = masters.as_ref().unwrap_or(doc);
    let pages = added.set_all(so_far, of_pages(&Sides::of(so_far, held)));
    pages.or(masters)
}

/// The most XML items that a save into a file gives `shape`, which stands at `at`, for having been edited: those of its four cells when it has a picture and a cell of them is missing.
pub(crate) fn items_of_an_edited_shape(resolver: &Resolver<'_>, at: &SheetRef, shape: &Shape) -> u64 {
    let lacks = has_picture(resolver, at, shape) && CELLS.iter().any(|(name, _)| !holds(resolver, at, name));
    if lacks { MOST_ITEMS_A_PICTURE } else { 0 }
}

fn of_masters(sides: &Sides<'_, '_>) -> Vec<Work> {
    let mut found = Vec::new();
    for master in sides.now.document().masters.iter() {
        if !sides.now.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
            continue;
        }
        let held = sides.held.as_ref().and_then(|held| held.master(master.id)).map(|old| &old.shapes);
        of_list(sides, Owner::Master(master.id), &master.shapes, held, &mut found);
    }
    found
}

fn of_pages(sides: &Sides<'_, '_>) -> Vec<Work> {
    let mut found = Vec::new();
    for page in sides.now.document().pages.iter() {
        if !sides.now.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page)) {
            continue;
        }
        let held = sides.held.as_ref().and_then(|held| held.page(page.id)).map(|old| &old.shapes);
        of_list(sides, Owner::Page(page.id), &page.shapes, held, &mut found);
    }
    found
}

fn of_list(sides: &Sides<'_, '_>, owner: Owner, shapes: &ShapeList, held: Option<&ShapeList>, found: &mut Vec<Work>) {
    let filed = Filed::of(held);
    each_shape(shapes, |path, shape| {
        if shape.del {
            return;
        }
        let at = SheetRef::Shape(ShapeRef { owner, path: path.to_vec() });
        if !has_picture(&sides.now, &at, shape) {
            return;
        }
        let old = filed.placed(shape.id);
        if old.is_some_and(|(_, old)| std::ptr::eq(old, shape)) {
            return;
        }
        let old = old.map(|(path, old)| (SheetRef::Shape(ShapeRef { owner, path: path.to_vec() }), old));
        for (name, length) in CELLS {
            if holds(&sides.now, &at, name) {
                continue;
            }
            if let Some(cell) = wanted(sides, &at, shape, old.as_ref(), name, length) {
                found.push((at.clone(), CellAddr::direct(name), cell));
            }
        }
    });
}

/// Whether the shape has a picture, its own or its master's.
fn has_picture(resolver: &Resolver<'_>, at: &SheetRef, shape: &Shape) -> bool {
    let SheetRef::Shape(place) = at else { return false };
    let master = || resolver.master_step(place).ok().flatten().and_then(|step| resolver.shape(&step.shape));
    shape.foreign.is_some() || master().is_some_and(|master| master.foreign.is_some())
}

/// Whether a sheet on the way holds the cell.
fn holds(resolver: &Resolver<'_>, at: &SheetRef, name: &str) -> bool {
    resolver.resolve(at, &CellAddr::direct(name)).is_some_and(|held| held.value.cell.is_some() || held.formula.cell.is_some())
}

/// The cell `name` of the shape at `at`, which the file holds as `old`; `None` when the shape stays as the file has it.
fn wanted(
    sides: &Sides<'_, '_>,
    at: &SheetRef,
    shape: &Shape,
    old: Option<&(SheetRef, &Shape)>,
    name: &str,
    length: Option<(&str, &str)>,
) -> Option<Cell> {
    let made = || match length {
        None => Cell::number(0.0),
        Some((size, formula)) => Cell::with_formula(formula, Some(Value::number9(number(&sides.now, at, size)))),
    };
    let (Some(held), Some((old_at, old))) = (sides.held.as_ref(), old) else { return Some(made()) };
    if !holds(held, old_at, name) {
        return is_edited(shape, old).then(made);
    }
    let said = held.resolve(old_at, &CellAddr::direct(name)).and_then(|said| said.value.cell)?;
    let ours = length.is_some_and(|(_, formula)| matches!(&said.formula, FormulaSlot::Local(held) if &*held.source == formula));
    Some(if ours { made() } else { said.clone() })
}

/// The number of the cell `name`, 0 when the shape has none.
fn number(resolver: &Resolver<'_>, at: &SheetRef, name: &str) -> f64 {
    let cell = resolver.resolve(at, &CellAddr::direct(name)).and_then(|held| held.value.cell);
    cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or(0.0)
}

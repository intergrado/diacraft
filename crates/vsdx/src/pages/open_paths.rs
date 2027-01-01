//! **`NoFill` 1 on every open path that has nothing to fill**, as a connector has it.
//!
//! The program that opens a VSDX file draws the arrowheads of a line only when its path, a `Geometry` section, says `NoFill` 1. A plain line of an `.odg` or a `.drawio` drawing says nothing
//! of it, and neither does an open path that is filled with nothing: each is written with the cell. A path that DiaCraft draws filled (it closes an open one by its chord), a closed one, and
//! one whose own cell or whose master already says `NoFill` keep what they have.
//!
//! **A shape takes the cell from its master, so one that is filled says `NoFill` 0 itself**: a line of a master may have become more than a line in the shape, or have a fill there.
//!
//! **A save into the file** keeps the bytes of the shapes that were not edited: a shape that lacks the cell there gets it only when it is new to the file or was edited, or when its path is now
//! one that gets it and was not. A cell that the file holds is given back to it, so that a save with no edit writes the same bytes.

mod path;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, SectionKey, Shape, ShapeList, ShapeRef, SheetRef};

use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;
use crate::pages::{AddedCells, Sides, is_edited};

/// The most XML items that this pass gives for one path: a cell with its two attributes, and the section with its two where the path is the master's alone.
pub(crate) const MOST_ITEMS_A_PATH: u64 = 6;
const GEOMETRY: &str = "Geometry";
const NO_FILL: &str = "NoFill";
/// How far apart two points of a path may be, in inches, and be one point.
const NEAR: f64 = 1e-6;

/// The cell to give one section of one shape.
type Work = (SheetRef, CellAddr, Cell);

/// The drawing `doc` with `NoFill` 1 on each open path with nothing to fill, or `None` when none needs it. `held` is the drawing the file reads as, for a save into it. The masters come
/// first: an instance whose master gets the cell has it from there.
pub(super) fn open_paths(doc: &Document, held: Option<&Document>, added: &mut AddedCells) -> Option<Document> {
    let masters = added.set_all(doc, of_masters(&Sides::of(doc, held)));
    let so_far = masters.as_ref().unwrap_or(doc);
    let given = masters.is_some().then(|| Resolver::new(doc));
    let pages = added.set_all(so_far, of_pages(&Sides::of(so_far, held), given.as_ref()));
    pages.or(masters)
}

/// The most XML items that a save into a file gives the shape at `at` for having been edited: a cell for each path that is left open.
pub(crate) fn items_of_an_edited_shape(resolver: &Resolver<'_>, at: &SheetRef) -> u64 {
    let paths = resolver.effective_sections(at, GEOMETRY).unwrap_or_default().into_iter().filter(|key| is_left_open(resolver, at, key)).count();
    u64::try_from(paths).unwrap_or(u64::MAX).saturating_mul(MOST_ITEMS_A_PATH)
}

/// Whether the section `ix` of the shape says `NoFill`, itself or by a sheet above it.
fn says(resolver: &Resolver<'_>, at: &SheetRef, ix: Option<u32>) -> bool {
    let said = resolver.resolve(at, &CellAddr::in_section(GEOMETRY, ix, NO_FILL));
    said.is_some_and(|said| said.value.cell.is_some() || said.formula.cell.is_some())
}

fn of_masters(sides: &Sides<'_, '_>) -> Vec<Work> {
    let mut found = Vec::new();
    for master in sides.now.document().masters.iter() {
        // Of two masters of one number the first counts.
        if !sides.now.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
            continue;
        }
        let held = sides.held.as_ref().and_then(|held| held.master(master.id)).map(|old| &old.shapes);
        of_list(sides, None, Owner::Master(master.id), &master.shapes, held, &mut found);
    }
    found
}

/// The cells for the shapes on the pages. `given` is the drawing before its masters got theirs, where one did.
fn of_pages(sides: &Sides<'_, '_>, given: Option<&Resolver<'_>>) -> Vec<Work> {
    let mut found = Vec::new();
    for page in sides.now.document().pages.iter() {
        if !sides.now.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page)) {
            continue;
        }
        let held = sides.held.as_ref().and_then(|held| held.page(page.id)).map(|old| &old.shapes);
        of_list(sides, given, Owner::Page(page.id), &page.shapes, held, &mut found);
    }
    found
}

fn of_list(sides: &Sides<'_, '_>, given: Option<&Resolver<'_>>, owner: Owner, shapes: &ShapeList, held: Option<&ShapeList>, found: &mut Vec<Work>) {
    let filed = Filed::of(held);
    each_shape(shapes, |path, shape| {
        if shape.del {
            return;
        }
        let at = SheetRef::Shape(ShapeRef { owner, path: path.to_vec() });
        if let Some(given) = given {
            let filled =
                sides.now.effective_sections(&at, GEOMETRY).unwrap_or_default().into_iter().filter(|key| loses_its_fill(sides, given, &at, key));
            found.extend(filled.map(|key| (at.clone(), CellAddr::in_section(GEOMETRY, key.ix, NO_FILL), Cell::number(0.0))));
        }
        let old = filed.placed(shape.id);
        // A shape that the file holds as it is gets nothing else that the file does not say.
        if old.is_some_and(|(_, old)| std::ptr::eq(old, shape)) {
            return;
        }
        for key in sides.now.effective_sections(&at, GEOMETRY).unwrap_or_default() {
            if !is_left_open(&sides.now, &at, &key) {
                continue;
            }
            let old = old.map(|(path, old)| (SheetRef::Shape(ShapeRef { owner, path: path.to_vec() }), old));
            if let Some(cell) = wanted(sides, shape, old, &key) {
                found.push((at.clone(), CellAddr::in_section(GEOMETRY, key.ix, NO_FILL), cell));
            }
        }
    });
}

/// Whether the section `key` of the shape said nothing of `NoFill` in the drawing `given`, has it from its master now, and is a path with something to fill.
fn loses_its_fill(sides: &Sides<'_, '_>, given: &Resolver<'_>, at: &SheetRef, key: &SectionKey) -> bool {
    says(&sides.now, at, key.ix) && !says(given, at, key.ix) && !is_left_open(given, at, key)
}

/// The `NoFill` of the open section `key` of `shape`, which the file holds as `old`; `None` when the shape stays as the file has it.
fn wanted(sides: &Sides<'_, '_>, shape: &Shape, old: Option<(SheetRef, &Shape)>, key: &SectionKey) -> Option<Cell> {
    let (Some(held), Some((old_at, old))) = (sides.held.as_ref(), old) else { return Some(Cell::number(1.0)) };
    let said = held.resolve(&old_at, &CellAddr::in_section(GEOMETRY, key.ix, NO_FILL)).and_then(|said| said.value.cell);
    if let Some(said) = said
        && said.value.as_ref().is_some_and(|value| value.number() == Some(1.0))
    {
        return Some(said.clone());
    }
    (is_edited(shape, old) || !is_left_open(held, &old_at, key)).then(|| Cell::number(1.0))
}

/// The number of the cell `name` of the shape as it is drawn, 0 for one that no sheet holds.
fn number(resolver: &Resolver<'_>, at: &SheetRef, name: &str) -> Option<f64> {
    let cell = resolver.resolve_or_root(at, &CellAddr::direct(name)).and_then(|held| held.value.cell);
    cell.map_or(Some(0.0), |cell| cell.value.as_ref().and_then(diacraft_doc::Value::number))
}

/// Whether the section `key` of the shape says nothing of `NoFill` and is an open path with nothing to fill. A path that cannot be told is not one.
pub(crate) fn is_left_open(resolver: &Resolver<'_>, at: &SheetRef, key: &SectionKey) -> bool {
    if says(resolver, at, key.ix) {
        return false;
    }
    let Some(path) = path::Path::of(resolver, at, key) else { return false };
    path.is_open() && (number(resolver, at, "FillPattern") == Some(0.0) || path.has_no_area())
}

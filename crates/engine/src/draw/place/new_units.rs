//! What DiaCraft makes by itself has the unit of its page (`docs/commands/shapes.md`). The builders of shapes write `IN` on every page, and another program shows such a
//! cell in inches: this puts the shapes that an edit made right, in one place for them all.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Page, Shape, ShapeList, ShapeRef, SheetRef};
use diacraft_units::{Measure, Unit};

use super::cell_units::in_unit;
use crate::draw::Problem;
use crate::lengths::page_unit;

/// The cells that say where a shape is.
pub(super) const PLACE: [&str; 6] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"];

/// The cells that say how big a shape is.
pub(super) const SIZE: [&str; 2] = ["Width", "Height"];

/// The walk that finds the shapes of a page that were not on it before, members of groups too. It reads what the edit changed, however many shapes the page has: a shape that went elsewhere has
/// left the place where it was.
struct NewShapes<'a> {
    owner: Owner,
    path: Vec<u32>,
    /// The shapes that stand where another or none stood.
    arrived: Vec<(ShapeRef, &'a Shape)>,
    /// The `ID`s of those that stand no more where they stood.
    left: HashSet<u32>,
}

impl<'a> NewShapes<'a> {
    /// The new shapes of `page`, which was `was`.
    fn of(was: Option<&'a Page>, page: &'a Page) -> Vec<(ShapeRef, &'a Shape)> {
        let mut walk = NewShapes { owner: Owner::Page(page.id), path: Vec::new(), arrived: Vec::new(), left: HashSet::new() };
        walk.list(was.map(|was| &was.shapes), &page.shapes);
        let NewShapes { mut arrived, left, .. } = walk;
        arrived.retain(|(_, shape)| !left.contains(&shape.id));
        arrived
    }

    /// Walks the list `now`, which was `was`, chunk by chunk: one that is the same chunk is passed over.
    fn list(&mut self, was: Option<&'a ShapeList>, now: &'a ShapeList) {
        if self.path.len() >= MAX_SHAPE_DEPTH || was.is_some_and(|was| was.is_same_list_as(now)) {
            return;
        }
        let (before, after) = (was.map(|was| was.chunk_arcs()).unwrap_or_default(), now.chunk_arcs());
        let mut place = 0_usize;
        for k in 0..before.len().max(after.len()) {
            let (earlier, chunk) = (before.get(k), after.get(k));
            let length = chunk.map_or(0, |chunk| chunk.len());
            if !matches!((earlier, chunk), (Some(earlier), Some(chunk)) if Arc::ptr_eq(earlier, chunk)) {
                for offset in 0..length.max(earlier.map_or(0, |earlier| earlier.len())) {
                    let Ok(step) = u32::try_from(place.saturating_add(offset)) else { return };
                    self.place(earlier.and_then(|earlier| earlier.get(offset)), chunk.and_then(|chunk| chunk.get(offset)), step);
                }
            }
            place = place.saturating_add(length);
        }
    }

    /// The place `step` of a list, where `earlier` stood and `now` stands.
    fn place(&mut self, earlier: Option<&'a Arc<Shape>>, now: Option<&'a Arc<Shape>>, step: u32) {
        match (earlier, now) {
            (Some(earlier), Some(now)) if Arc::ptr_eq(earlier, now) => {}
            (Some(earlier), Some(now)) if earlier.id == now.id => {
                self.path.push(step);
                self.list(Some(&earlier.children), &now.children);
                self.path.pop();
            }
            (earlier, now) => {
                self.leave(earlier);
                if let Some(now) = now {
                    self.path.push(step);
                    self.arrived.push((ShapeRef { owner: self.owner, path: self.path.clone() }, &**now));
                    self.list(None, &now.children);
                    self.path.pop();
                }
            }
        }
    }

    /// Notes that `shape` and its members stand no more where they stood.
    fn leave(&mut self, shape: Option<&Arc<Shape>>) {
        let mut stack: Vec<&Arc<Shape>> = shape.into_iter().collect();
        while let Some(shape) = stack.pop() {
            self.left.insert(shape.id);
            stack.extend(shape.children.iter());
        }
    }
}

/// Puts the places of the shapes that an edit made of `before` into the unit of their page, and the size of those with no master too. A shape with a master shows its size in the unit of the
/// master. What a formula gives stays, and so does any other unit: a copy keeps what was typed in the shape it is of. A page in inches or in a unit of time is passed over.
pub(crate) fn give_page_units(doc: &mut Document, before: &Document) -> Result<(), Problem> {
    let mut writes = Vec::new();
    for (n, page) in doc.pages.iter().enumerate() {
        let was = before.pages.get(n);
        if was.is_some_and(|was| Arc::ptr_eq(was, page)) {
            continue;
        }
        let unit = page_unit(page.sheet.cell("DrawingScale").and_then(|cell| cell.unit.as_deref()).unwrap_or_default());
        if unit.measure() != Measure::Length || matches!(unit, Unit::Inch | Unit::InchFine) {
            continue;
        }
        let was = was.map(|was| &**was).filter(|was| was.id == page.id).or_else(|| before.page(page.id));
        for (at, shape) in NewShapes::of(was, page) {
            let has_a_master = shape.master.is_some() || shape.master_shape.is_some();
            for name in PLACE.iter().chain(SIZE.iter().filter(|_| !has_a_master)) {
                let Some(cell) = shape.sheet.cell(name) else { continue };
                let is_ours = matches!(cell.formula, FormulaSlot::Absent) && cell.unit.as_deref() == Some("IN");
                if let Some(write) = in_unit(CellAddr::direct(name), cell, unit.code()).filter(|_| is_ours) {
                    writes.push((SheetRef::Shape(at.clone()), write));
                }
            }
        }
    }
    if !writes.is_empty() {
        doc.write_batch(writes)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/new_units/tests.rs"]
mod tests;

//! **The cells that a save gave the file for another program, or kept from it**, as a list: a drawing that takes over what the file reads as gives exactly these back, and keeps everything else that the writer was given.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, Row, Section, ShapeRef, SheetRef};
use diacraft_sheetxml::note_as_written;

use crate::pages::filed::Filed;
use crate::pages::place::shape_mut;

/// Each cell that a save added or changed for another program, with what the drawing that the writer was given held in its place. A shape is named by its `ID` too: the drawing that takes
/// the cells back may hold shapes that the written one did not, so that the place of a shape among the others is another there.
#[derive(Debug, Default)]
pub struct AddedCells {
    cells: Vec<(SheetRef, Option<u32>, CellAddr, Option<Cell>)>,
}

impl AddedCells {
    /// `doc` with each cell of `found` in its place, each noted here; `None` when there is none.
    pub fn set_all(&mut self, doc: &Document, found: Vec<(SheetRef, CellAddr, Cell)>) -> Option<Document> {
        if found.is_empty() {
            return None;
        }
        let now = Resolver::new(doc);
        let mut out = doc.clone();
        for (at, addr, cell) in found {
            let id = match &at {
                SheetRef::Shape(place) => now.shape(place).map(|shape| shape.id),
                _ => None,
            };
            // Refused only where the sheet holds as much as it may: it then goes without.
            let Some(mut counted) = out.counted_mut(&at) else { continue };
            if let Ok(before) = counted.set_cell(&addr, cell) {
                self.cells.push((at, id, addr, before));
            }
        }
        Some(out)
    }

    /// `doc` without the cells at `found`, each noted here, and without a section of which nothing is left but its first row. `None` when there is none.
    pub fn take_all(&mut self, doc: &Document, found: &[(SheetRef, CellAddr)]) -> Option<Document> {
        let now = Resolver::new(doc);
        let mut out: Option<Document> = None;
        for (at, addr) in found {
            let Some(mut counted) = out.get_or_insert_with(|| doc.clone()).counted_mut(at) else { continue };
            let Some(before) = counted.remove_cell(addr) else { continue };
            if let Some(key) = &addr.section {
                counted.remove_sections(|section| section.name == key.name && section.ix == key.ix && holds_nothing(section));
            }
            let id = if let SheetRef::Shape(place) = at { now.shape(place).map(|shape| shape.id) } else { None };
            self.cells.push((at.clone(), id, addr.clone(), Some(before)));
        }
        out
    }

    /// `read`, what the written file reads as, with each of these cells as the drawing that the writer was given had it: a drawing that takes over the file's reading after a Save As keeps
    /// looking and answering as it did, and the next save into the file gives the file the cells again. `None` when the writer added none.
    pub fn taken_back(&self, read: &Document) -> Option<Document> {
        if self.cells.is_empty() {
            return None;
        }
        let mut out = read.clone();
        let mut lists: HashMap<Owner, Filed<'_>> = HashMap::new();
        // The shapes that a cell of their own was taken from.
        let mut fewer: Vec<ShapeRef> = Vec::new();
        for (at, id, addr, before) in &self.cells {
            let at = match (at, id) {
                (SheetRef::Shape(place), Some(id)) => {
                    let shapes = lists.entry(place.owner).or_insert_with(|| {
                        Filed::of(match place.owner {
                            Owner::Page(page) => read.page(page).map(|page| &page.shapes),
                            Owner::Master(master) => read.master(master).map(|master| &master.shapes),
                        })
                    });
                    let Some((path, _)) = shapes.placed(*id) else { continue };
                    SheetRef::Shape(ShapeRef { owner: place.owner, path: path.to_vec() })
                }
                _ => at.clone(),
            };
            let Some(mut counted) = out.counted_mut(&at) else { continue };
            match before {
                Some(cell) => {
                    // (The cell is there to be changed, so this is not refused for room.)
                    let _ = counted.set_cell(addr, cell.clone());
                }
                None => {
                    counted.remove_cell(addr);
                    if let (None, SheetRef::Shape(place)) = (&addr.section, &at)
                        && fewer.last() != Some(place)
                    {
                        fewer.push(place.clone());
                    }
                }
            }
        }
        for place in fewer {
            note_anew(&mut out, &place);
        }
        Some(out)
    }
}

/// Whether `section` is its first row alone and says nothing.
fn holds_nothing(section: &Section) -> bool {
    let is_bare = section.cells.iter().next().is_none() && section.raw.iter().next().is_none() && section.passthrough.iter().next().is_none();
    let mut rows = section.rows.iter();
    let says_nothing = |row: &Arc<Row>| row.ix == Some(0) && !row.del && row.cells.iter().next().is_none() && row.passthrough.iter().next().is_none();
    is_bare && !section.del && rows.next().is_none_or(says_nothing) && rows.next().is_none()
}

/// A reader notes each cell that stands after a section: the shape at `place` keeps no note of a cell that it no longer has.
fn note_anew(doc: &mut Document, place: &ShapeRef) {
    let shapes = match place.owner {
        Owner::Page(id) => {
            let at = doc.pages.iter().position(|page| page.id == id);
            at.and_then(|at| doc.pages.get_mut(at)).map(|page| &mut Arc::make_mut(page).shapes)
        }
        Owner::Master(id) => {
            let at = doc.masters.iter().position(|master| master.id == id);
            at.and_then(|at| doc.masters.get_mut(at)).map(|master| &mut Arc::make_mut(master).shapes)
        }
    };
    if let Some(shape) = shapes.and_then(|shapes| shape_mut(shapes, &place.path)) {
        note_as_written(Arc::make_mut(&mut shape.sheet));
    }
}

//! The cells a save writes itself, put in the form its files hold: a walk of the sheets of a drawing beside those of the file it is saved into.
//!
//! A save into a file leaves what the file holds as it is and gives only the cells it writes another form (a language as its tag alone, `plain_languages.rs`; a formula as
//! every program reads it, `common_form.rs`). What a form is, and which cells of a sheet need it, is the caller's to say; [`rewritten`] finds the sheets, each beside the file's own of the same
//! item, and writes the cells.

mod filed;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPE_DEPTH, Master, Page, Shape, ShapeList, Sheet, Style};

use crate::pages::place::{Place, sheet_mut};
use filed::Filed;

/// The cells of one sheet that are to be written, and where the sheet is.
struct Work {
    place: Place,
    cells: Vec<(CellAddr, Cell)>,
}

/// What a walk of a drawing finds: the sheets that have a cell to write.
struct Walk<'f> {
    forms: &'f Forms<'f>,
    found: Vec<Work>,
}

/// The cells of a sheet that are to be written, with their addresses, given the sheet and the file's sheet of the same item, if the file has one.
type Forms<'f> = dyn Fn(&Sheet, Option<&Sheet>) -> Vec<(CellAddr, Cell)> + 'f;

impl Walk<'_> {
    /// Looks at one sheet. `held` is the baseline's sheet of the same item, if the baseline has one.
    fn sheet(&mut self, place: &dyn Fn() -> Place, sheet: &Sheet, held: Option<&Sheet>) {
        let cells = (self.forms)(sheet, held);
        if !cells.is_empty() {
            self.found.push(Work { place: place(), cells });
        }
    }

    /// The shapes of one master or page that differ from the baseline's, and their members, depth first and no deeper than the model allows. A shape is held beside the shape of its `ID` in the
    /// baseline's list, wherever an edit has moved it in that list.
    fn shapes(&mut self, list: &ShapeList, held: Option<&ShapeList>, place: &dyn Fn(Vec<u32>) -> Place) {
        let shapes_of = |held| Filed::of(held, |shape: &Shape| shape.id);
        let mut stack = vec![(list, 0_usize, shapes_of(held))];
        let mut path: Vec<u32> = Vec::new();
        while let Some((items, next, filed)) = stack.last_mut() {
            let (items, at) = (*items, *next);
            let Some(shape) = items.get(at) else {
                stack.pop();
                continue;
            };
            *next = at.saturating_add(1);
            let filed = filed.find(at, shape.id);
            // A shape that is the very allocation the baseline holds has nothing to write, and neither have its members.
            if filed.is_some_and(|filed| Arc::ptr_eq(filed, shape)) {
                continue;
            }
            path.truncate(stack.len().saturating_sub(1));
            path.push(u32::try_from(at).unwrap_or(u32::MAX));
            self.sheet(&|| place(path.clone()), &shape.sheet, filed.map(|filed| &*filed.sheet));
            if stack.len() < MAX_SHAPE_DEPTH {
                stack.push((&shape.children, 0, shapes_of(filed.map(|filed| &filed.children))));
            }
        }
    }
}

/// The drawing `doc` with the cells `forms` gives for each of its sheets written, or `None` when it gives none (which copies nothing).
///
/// `baseline` is the drawing a file was read as, for a save into that file: `forms` is given the file's sheet of the same item beside each sheet, and leaves out what the file holds as it is.
/// With `None` (a drawing never saved, a model written from the model alone) there is no sheet beside any.
///
/// **The cost is a walk of the sheets and a write for each cell that needs one**, never a recalculation or a lookup that grows with the drawing: a sheet that is the very allocation the baseline
/// holds for its item is not looked at (the model shares what an edit did not copy), and a cell is written in place.
pub(crate) fn rewritten(doc: &Document, baseline: Option<&Document>, forms: &Forms<'_>) -> Option<Document> {
    let mut walk = Walk { forms, found: Vec::new() };
    let file = baseline;
    if !file.is_some_and(|held| Arc::ptr_eq(&held.sheet, &doc.sheet)) {
        walk.sheet(&|| Place::Document, &doc.sheet, file.map(|held| &*held.sheet));
    }
    let mut filed = Filed::of(file.map(|held| &held.styles), |style: &Style| style.id);
    for (at, style) in doc.styles.iter().enumerate() {
        let held = filed.find(at, style.id);
        if held.is_some_and(|held| Arc::ptr_eq(held, style)) {
            continue;
        }
        walk.sheet(&|| Place::Style(at), &style.sheet, held.map(|held| &*held.sheet));
    }
    let mut filed = Filed::of(file.map(|held| &held.masters), |master: &Master| master.id);
    for (at, master) in doc.masters.iter().enumerate() {
        let held = filed.find(at, master.id);
        if held.is_some_and(|held| Arc::ptr_eq(held, master)) {
            continue;
        }
        walk.sheet(&|| Place::Master(at), &master.sheet, held.map(|held| &*held.sheet));
        walk.shapes(&master.shapes, held.map(|held| &held.shapes), &|path| Place::MasterShape(at, path));
    }
    let mut filed = Filed::of(file.map(|held| &held.pages), |page: &Page| page.id);
    for (at, page) in doc.pages.iter().enumerate() {
        let held = filed.find(at, page.id);
        if held.is_some_and(|held| Arc::ptr_eq(held, page)) {
            continue;
        }
        walk.sheet(&|| Place::Page(at), &page.sheet, held.map(|held| &*held.sheet));
        walk.shapes(&page.shapes, held.map(|held| &held.shapes), &|path| Place::PageShape(at, path));
    }
    if walk.found.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    for Work { place, cells } in walk.found {
        let Some(sheet) = sheet_mut(&mut out, &place) else { continue };
        for (addr, cell) in cells {
            // A cell the sheet holds is replaced in place (a form is of a cell of a row and a section that are not deleted), so nothing is added and no limit is reached.
            let _ = sheet.set_cell(&addr, cell);
        }
    }
    Some(out)
}

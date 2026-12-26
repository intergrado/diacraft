//! **The frame of a part after an `.odg` was opened again**: a drawing from a format that keeps a size as a number has lost the master's formulas of it. A change of the
//! part's sizes or of its view clears those numbers, so that its size follows its data again, for a bed.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::changed::Changed;
use crate::draw::garden::frames::{clear, hides_formula};
use crate::draw::{Problem, Reader, page_index};
use crate::schedule::parts::user;

/// The cells of the frame that a master works out.
const FRAME: [&str; 4] = ["Width", "Height", "LocPinX", "LocPinY"];

/// The rows that the frame follows: the places of the two sizes, and the view.
const FOLLOWED: [&str; 3] = ["N", "M", "View"];

/// Clears the numbers of the frame of each part of `page` whose sizes or view the edit changed and whose master works the frame out.
pub(super) fn give_back(after: &mut Document, before: &Document, page: u32, changed: &Changed) -> Result<(), Problem> {
    if changed.written.values().all(Option::is_none) {
        return Ok(());
    }
    let cells: Vec<(ShapeRef, &'static str)> = {
        let (reader, reader_before) = (Reader::new(after), Reader::new(before));
        let mut cells = Vec::new();
        for (id, was) in &changed.written {
            let Some(was) = was else { continue };
            let Some(at) = page_index::find_shape(after, page, *id) else { continue };
            let Some(shape) = after.shape(&at) else { continue };
            if !hides_formula(reader.resolver(), &at, shape, "Width") {
                continue;
            }
            let (now, then) = (SheetRef::Shape(at.clone()), SheetRef::Shape(was.at.clone()));
            if FOLLOWED.iter().any(|row| reader.addr_number(&now, &user(row)) != reader_before.addr_number(&then, &user(row))) {
                cells.extend(FRAME.into_iter().filter(|name| hides_formula(reader.resolver(), &at, shape, name)).map(|name| (at.clone(), name)));
            }
        }
        cells
    };
    clear(after, page, cells)
}

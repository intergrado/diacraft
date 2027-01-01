//! What is left of a hold where two guides cross when one of the two goes (`docs/commands/page.md`): the other guide holds the shape, or the end of the line, alone, as if it had
//! been let go on that guide where it is.
//!
//! The holds are worked out before the guides are let go of, from the rows that say what holds what, and written after it. What has no row, as a shape that was turned after it was held, what
//! holds by a formula of its own, and what the guide that is left would move are let go whole (ours).

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, CellEdit, Connect, Connects, Document, ShapeRef, SheetRef};

use super::line_end::{End, left_alone};
use super::stand::{Stand, boxes_of};
use super::{AS_READ, Form, ON_LINE, RowCells, axis_of, compose, guarded, guides_of, line_at, names_one_of, place_of, plan_writes, rows_of};
use crate::draw::{Problem, Reader, page_mut, units_per_inch, write_cells};

/// The cells and the rows of the holds that are left.
#[derive(Default)]
pub(super) struct Left {
    pub(super) cells: Vec<(SheetRef, CellAddr, CellEdit)>,
    pub(super) rows: Vec<Connect>,
}

impl Left {
    /// What the guides of the page that stay go on holding of the shapes `targets` and of the ends `ends`, which one of the guides `going` holds.
    pub(super) fn of(doc: &Document, page: u32, going: &HashSet<u32>, targets: &[(ShapeRef, u32)], ends: &[End]) -> Left {
        let mut left = Left::default();
        if going.is_empty() || (targets.is_empty() && ends.is_empty()) {
            return left;
        }
        let guides = guides_of(doc, page);
        left.hold_shapes(doc, page, going, &guides, targets);
        left_alone(doc, page, going, &guides, ends, &mut left);
        left
    }

    /// The shapes on the page itself whose two rows go to two guides, one of which stays: held by the cell that is glued to that one.
    fn hold_shapes(&mut self, doc: &Document, page: u32, going: &HashSet<u32>, guides: &HashMap<u32, ShapeRef>, targets: &[(ShapeRef, u32)]) {
        let staying: HashSet<u32> = guides.keys().copied().filter(|id| !going.contains(id)).collect();
        let crossing: Vec<&(ShapeRef, u32)> =
            targets.iter().filter(|(at, _)| at.path.len() == 1 && doc.shape(at).is_some_and(|shape| names_one_of(shape, &staying))).collect();
        if crossing.is_empty() {
            return;
        }
        let rows = rows_of(doc, page, &crossing.iter().map(|(_, id)| *id).collect());
        let boxes = boxes_of(doc, page, crossing.iter().map(|(at, id)| (*id, SheetRef::Shape(at.clone()))));
        let (k, reader) = (units_per_inch(doc, page), Reader::new(doc));
        for (at, id) in crossing {
            let sheet = SheetRef::Shape(at.clone());
            let Some((glued, guide)) = rows.get(id).and_then(|rows| glued_to_one(rows, going, &staying)) else { continue };
            if reader.is_one_d(&sheet) || guarded(&reader, &sheet) {
                continue;
            }
            let Some(stand) = Stand::of(&reader, &sheet, *id, k, &boxes) else { continue };
            // The held part is where its cell says, and on the line of the guide that is left: a guide that was turned since would take the shape elsewhere.
            let value = reader.number(&sheet, glued);
            let on = |place: Option<f64>, near: f64| place.is_some_and(|place| (place - value).abs() <= near * k);
            let part = place_of(glued).and_then(|(axis, anchor)| stand.part(axis, anchor));
            if on(line_at(&reader, guides, glued, guide), ON_LINE) && on(part, AS_READ) {
                self.rows.extend(plan_writes(compose(*id, sheet, &Form::One { glued, guide, value }, &stand), &mut self.cells));
            }
        }
    }

    /// Writes the holds, when the shapes and the ends have been let go of. The caller settles.
    pub(super) fn write(self, doc: &mut Document, page: u32) -> Result<(), Problem> {
        if self.rows.is_empty() {
            return Ok(());
        }
        crate::tally::snap::cells_written(self.cells.len());
        write_cells(doc, self.cells)?;
        let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
        p.connects = Connects::from_vec(p.connects.iter().cloned().chain(self.rows).collect());
        Ok(())
    }
}

/// The cell and the guide of the one row that is left of a crossing's two, one for each axis, when the guide of the other is among `going`. `None` for any other hold, that to a guide point too,
/// whose two rows go to one guide.
fn glued_to_one(rows: &RowCells, going: &HashSet<u32>, staying: &HashSet<u32>) -> Option<(&'static str, u32)> {
    let mut each = rows.iter().map(|(cell, guide)| (*cell, *guide));
    let (Some(one), Some(other), None) = (each.next(), each.next(), each.next()) else { return None };
    let left = [(one, other), (other, one)].into_iter().find(|(left, gone)| staying.contains(&left.1) && going.contains(&gone.1));
    left.map(|(left, _)| left).filter(|_| axis_of(one.0) != axis_of(other.0))
}

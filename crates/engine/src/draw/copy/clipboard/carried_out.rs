//! The cells of the place of copies that are carried by their maps, and what a `GUARD` keeps of them: a guarded cell stays as it is, and the copy moves by the others.

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, Document, ShapeRef, SheetRef};

use crate::draw::Problem;
use crate::draw::lift::{Kept, Lift, POSE_CELLS, frame_cells, lift_keeping};
use crate::draw::read::Reader;
use crate::draw::settle::settle_carried;

/// The cells that say where a shape is in its frame, which a copy leaves as they are where a `GUARD` protects them.
const PLACE_CELLS: [&str; 9] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY", "Angle", "FlipX", "FlipY"];

/// Whether the cell `name` of `sheet` is protected by `GUARD`, on the shape or its master.
pub(super) fn is_guarded(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader.resolver().resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell).is_some_and(Cell::is_guarded)
}

/// Whether any cell of the place of the shape at `at` is protected by `GUARD`.
pub(super) fn has_guarded_place(doc: &Document, at: &ShapeRef) -> bool {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    PLACE_CELLS.iter().any(|name| is_guarded(&reader, &sheet, name))
}

/// Moves the shapes of `items` by their maps, keeping the ends in `glued`, and settles the cells that moved; `from_a_group` says which
/// came out of a group, whose pose and frame cells are then worked out whatever was written. A guarded cell of the place stays as it is.
pub(super) fn carry_out(doc: &mut Document, page: u32, items: &[Lift], from_a_group: &[bool], glued: &HashSet<(u32, bool)>) -> Result<(), Problem> {
    let mut kept = Kept::new();
    {
        let reader = Reader::new(doc);
        for item in items {
            let sheet = SheetRef::Shape(item.at.clone());
            for name in PLACE_CELLS {
                if is_guarded(&reader, &sheet, name) {
                    kept.insert((item.id, name));
                }
            }
        }
    }
    let written = lift_keeping(doc, items, glued, &kept)?;
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    for (place, item) in items.iter().enumerate() {
        let sheet = SheetRef::Shape(item.at.clone());
        for name in written.get(place).into_iter().flatten().copied() {
            if !kept.contains(&(item.id, name)) {
                changed.push((sheet.clone(), CellAddr::direct(name)));
            }
        }
        for name in PLACE_CELLS {
            if kept.contains(&(item.id, name)) {
                changed.push((sheet.clone(), CellAddr::direct(name)));
            }
        }
        if from_a_group.get(place).copied().unwrap_or(false) {
            changed.extend(POSE_CELLS.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
            if let Some(shape) = doc.shape(&item.at) {
                changed.extend(frame_cells(&shape.sheet).into_iter().map(|addr| (sheet.clone(), addr)));
            }
        }
    }
    settle_carried(doc, None, page, &diacraft_calc::Changes { cells: changed, ..diacraft_calc::Changes::default() })
}

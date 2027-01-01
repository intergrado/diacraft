//! Whether a cell that a recalculation works out calls `SETF`: only then can a write of an item set off another write before the next call reads anything.

use diacraft_doc::{Document, FormulaSlot, ShapeList, Sheet};

/// The sections and cells whose formulas no recalculation runs: the items of a menu and the events of a shape.
const RUN_BY_A_GESTURE: [&str; 2] = ["Actions", "ActionTag"];

/// Whether any formula of the drawing that a recalculation works out calls `SETF`: of the document's sheet, a style, a page, a master or a shape of either.
pub(super) fn sets_on_recalculation(doc: &Document) -> bool {
    calls(&doc.sheet)
        || doc.styles.iter().any(|style| calls(&style.sheet))
        || doc.pages.iter().any(|page| calls(&page.sheet) || any_shape(&page.shapes))
        || doc.masters.iter().any(|master| calls(&master.sheet) || any_shape(&master.shapes))
}

/// Whether a shape of `list` or a shape under one of them calls `SETF`: walked with a stack of its own.
fn any_shape(list: &ShapeList) -> bool {
    let mut stack: Vec<&ShapeList> = vec![list];
    while let Some(list) = stack.pop() {
        for shape in list.iter() {
            if calls(&shape.sheet) {
                return true;
            }
            stack.push(&shape.children);
        }
    }
    false
}

/// Whether a formula of the sheet's own cells calls `SETF`, those of a menu and an event left out.
fn calls(sheet: &Sheet) -> bool {
    let named = |formula: &FormulaSlot| match formula {
        FormulaSlot::Local(f) => f.source.as_bytes().windows(4).any(|w| w.eq_ignore_ascii_case(b"SETF")),
        _ => false,
    };
    sheet.cells.iter().any(|(name, cell)| !name.as_str().starts_with("Event") && named(&cell.formula))
        || sheet.sections.iter().filter(|s| !RUN_BY_A_GESTURE.iter().any(|skip| s.name.as_str() == *skip)).any(|section| {
            section.cells.values().any(|cell| named(&cell.formula))
                || section.rows.iter().any(|row| row.cells.values().any(|cell| named(&cell.formula)))
        })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/behavior/actions/set_cells/ordinary/tests.rs"]
mod tests;

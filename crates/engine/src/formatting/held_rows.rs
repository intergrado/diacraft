//! The rows and cells a shape holds itself: what a command reads there, writes into them and takes out of them.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Lookup, RowKey, SectionKey, SheetRef};

use super::{RowSet, RowState};
use crate::draw::{Problem, shape_mut};

/// Takes the cell at `addr` out of the sheet of a shape, which then reads what its master or a style gives. A sheet that is not a shape's, or holds no such cell, is left as it is.
pub(super) fn take_out(doc: &mut Document, page: u32, sheet: &SheetRef, addr: &CellAddr) -> Result<(), Problem> {
    let SheetRef::Shape(at) = sheet else { return Ok(()) };
    if local_cell(doc, sheet, addr).is_none() {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    shape.counted_sheet().remove_cell(addr);
    Ok(())
}

/// Takes the cell at `addr` out of the sheet of a shape again when all it holds is `F="Inh"` and a cached result: what a recalculation adds for a cell that was taken out.
pub(super) fn drop_inherit_cache(doc: &mut Document, page: u32, sheet: &SheetRef, addr: &CellAddr) -> Result<(), Problem> {
    if local_cell(doc, sheet, addr).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Inherit)) {
        take_out(doc, page, sheet, addr)?;
    }
    Ok(())
}

/// The row of a section a shape holds itself, if it holds one that is in force: not deleted, in a section that is not deleted.
fn local_row<'a>(doc: &'a Document, sheet: &SheetRef, section: &str, ix: u32) -> Result<Option<&'a Arc<diacraft_doc::Row>>, Problem> {
    let Some(section) = doc.sheet_of(sheet).and_then(|s| s.section(&SectionKey::new(section, None))) else { return Ok(None) };
    if section.del {
        // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
        return Err(Problem::failed("the rows of the text are deleted here (Del), so a write into them would be lost"));
    }
    match section.row(&RowKey::Ix(ix)) {
        // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
        Some(row) if row.del => Err(Problem::failed("a row of the text is deleted here (Del), so a write into it would be lost")),
        found => Ok(found),
    }
}

/// Whether the shape holds the row `ix` of a section itself, with cells in it.
pub(crate) fn holds_row(doc: &Document, sheet: &SheetRef, section: &str, ix: u32) -> bool {
    local_row(doc, sheet, section, ix).ok().flatten().is_some_and(|row| !row.cells.is_empty())
}

/// Whether the shape holds the row `ix` of a section itself, in force, with exactly `cells`.
pub(crate) fn holds_exactly(doc: &Document, sheet: &SheetRef, section: &str, ix: u32, cells: &BTreeMap<CellName, Cell>) -> bool {
    local_row(doc, sheet, section, ix).ok().flatten().is_some_and(|row| row.cells == *cells)
}

/// Makes a row of a shape hold the cells of `set`. A `GUARD` cell the row holds must be one the new cells hold the same (it is moved, not changed).
pub(super) fn replace_row(doc: &mut Document, page: u32, set: RowSet) -> Result<(), Problem> {
    // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
    let SheetRef::Shape(at) = &set.sheet else { return Err(Problem::failed("only a shape holds the rows of a text")) };
    let held = match set.state {
        RowState::Text => local_row(doc, &set.sheet, set.section, set.ix)?,
        // A row that is deleted here is read as the row it is, to be made again or left deleted.
        RowState::Revived | RowState::Deleted => {
            doc.sheet_of(&set.sheet).and_then(|s| s.section(&SectionKey::new(set.section, None))).and_then(|section| section.row(&RowKey::Ix(set.ix)))
        }
    };
    if let Some(row) = held
        && row.cells.iter().any(|(name, cell)| cell.is_guarded() && set.cells.get(name) != Some(cell))
    {
        return Err(Problem::failed(if set.state == RowState::Text {
            "a cell of the text is protected by GUARD and cannot be changed by formatting"
        } else {
            // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
            "a cell of a row of the shape is protected by GUARD and cannot be changed by formatting"
        }));
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    let key = SectionKey::new(set.section, None);
    if set.state == RowState::Revived {
        // The section brought back too, if the shape had it deleted: a row of a deleted section would still read as gone.
        counted.section_mut(&key)?.del = false;
    }
    let row = counted.row_mut(&key, &RowKey::Ix(set.ix))?;
    row.replace_cells(set.cells.into());
    row.del = set.state == RowState::Deleted;
    Ok(())
}

/// Takes the rows `ixs` out of a shape's section, the ones it holds, in **one pass** over the section: the rows are looked at once, for a deleted
/// section or row and for a `GUARD` cell in a row that is to go (a refusal, before any row is taken out), and then dropped by one `retain`, which
/// also drops the lookup table of the section's rows, so a `retain` for each row would build the table again for each (`k` rows to take out of `n` would
/// cost `k` times `n`).
pub(super) fn remove_rows(doc: &mut Document, page: u32, sheet: &SheetRef, section: &'static str, ixs: &HashSet<u32>) -> Result<(), Problem> {
    let SheetRef::Shape(at) = sheet else { return Ok(()) };
    let key = SectionKey::new(section, None);
    let goes = |row: &diacraft_doc::Row| matches!(row.key(section), Some(RowKey::Ix(ix)) if ixs.contains(&ix));
    let Some(held) = doc.sheet_of(sheet).and_then(|s| s.section(&key)) else { return Ok(()) };
    if held.del {
        // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
        return Err(Problem::failed("the rows of the text are deleted here (Del), so a write into them would be lost"));
    }
    let mut any = false;
    for row in held.rows.iter().filter(|row| goes(row)) {
        any = true;
        if row.del {
            // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
            return Err(Problem::failed("a row of the text is deleted here (Del), so a write into it would be lost"));
        }
        if row.cells.values().any(Cell::is_guarded) {
            return Err(Problem::failed("a cell of the text is protected by GUARD and cannot be changed by formatting"));
        }
    }
    if !any {
        return Ok(());
    }
    crate::tally::core::section_pass();
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    counted.section_mut(&key)?.retain_rows(|row| !goes(row));
    Ok(())
}

/// The cell a sheet holds itself at `addr`, not what it inherits.
pub(crate) fn local_cell<'a>(doc: &'a Document, sheet: &SheetRef, addr: &CellAddr) -> Option<&'a Cell> {
    match doc.sheet_of(sheet)?.lookup(addr) {
        Lookup::Found(cell) => Some(cell),
        _ => None,
    }
}

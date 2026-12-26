//! The mark of a handwritten page: the row `User.DiaCraftHandwriting` of the document's sheet and of the pages'.
//!
//! The drawing has one answer, and a page holds a row only where it differs from it. So a page that is added later follows the drawing, and nothing is written for it.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::alt_text::STRING_UNIT;
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, FormulaSlot, Page, Row, RowKey, Section, SectionKey, Sheet, SheetRef, Value, WriteOrigin};
use diacraft_render::{HANDWRITING_ROW, is_handwritten};

use crate::draw::{Problem, settle_cells_on_pages, unpaged};

const SECTION: &str = "User";
const VALUE: &str = "Value";

/// What the switch of handwritten labels turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// The drawing: every page it has and every page it gets.
    Drawing,
    /// The page with this `ID`, a background page as any other.
    Page(u32),
}

/// Turns the handwritten labels of `reach` on or off, and works out what reads a mark that was written. No lock and no `GUARD` stands against it, since no shape is changed. → whether
/// a mark was written or taken out.
pub(crate) fn set_handwritten(doc: &mut Document, reach: Reach, on: bool) -> Result<bool, Problem> {
    let was = doc.clone();
    let marks: Vec<(SheetRef, Option<bool>)> = match reach {
        Reach::Drawing => {
            let pages = doc.pages.iter().map(|page| (SheetRef::Page(page.id), None));
            std::iter::once((SheetRef::Document, on.then_some(true))).chain(pages).collect()
        }
        Reach::Page(id) => vec![(SheetRef::Page(id), (follows(doc, id) != on).then_some(on))],
    };
    let mut written = HashSet::new();
    for (sheet, mark) in marks {
        if put_mark(doc, &sheet, mark)? {
            written.insert(sheet);
        }
    }
    work_out_readers(doc, &was, &written)?;
    Ok(!written.is_empty())
}

/// Takes the mark of `sheet` out, and the `User` section it leaves empty. → whether there was one.
pub(crate) fn drop_mark(doc: &mut Document, sheet: &SheetRef) -> bool {
    let holds = |section: &Section| is_user(section) && section.rows.iter().any(|row| is_mark(row));
    if !doc.sheet_of(sheet).is_some_and(|sheet| sheet.sections.iter().any(|section| holds(section))) {
        return false;
    }
    let Some(mut counted) = doc.counted_mut(sheet) else { return false };
    for section in counted.sheet.sections.iter_mut().filter(|section| holds(section)) {
        Arc::make_mut(section).retain_rows(|row| !is_mark(row));
    }
    counted.remove_sections(|section| is_user(section) && section.rows.is_empty() && section.cells.is_empty());
    true
}

/// Works out what reads the marks of the sheets `written`. A commit on a page does not list what other pages read of the document's sheet, so each page is given the cells of that sheet
/// that changed: the mark, and those that `was` holds with another value because they read it. A page is not worked out whole, since a file's saved values stay as they are.
fn work_out_readers(doc: &mut Document, was: &Document, written: &HashSet<SheetRef>) -> Result<(), Problem> {
    let mut shared = Vec::new();
    if written.contains(&SheetRef::Document) {
        unpaged::work_out(doc, was)?;
        shared = unpaged::changes(was, doc);
        let mark = (SheetRef::Document, mark_cell());
        if !shared.contains(&mark) {
            shared.push(mark);
        }
    }
    let give = |page: &Arc<Page>| {
        let own = Some(SheetRef::Page(page.id)).filter(|own| written.contains(own)).map(|own| (own, mark_cell()));
        let cells: Vec<_> = shared.iter().cloned().chain(own).collect();
        (!cells.is_empty()).then_some((page.id, cells))
    };
    let changed = doc.pages.iter().filter_map(give).collect();
    settle_cells_on_pages(doc, was, changed)
}

/// What the page would be without a mark of its own.
fn follows(doc: &Document, page: u32) -> bool {
    let mut plain = doc.clone();
    drop_mark(&mut plain, &SheetRef::Page(page));
    is_handwritten(&plain, page)
}

/// Leaves `sheet` with the mark `mark`, or with none. → whether it was written.
fn put_mark(doc: &mut Document, sheet: &SheetRef, mark: Option<bool>) -> Result<bool, Problem> {
    let Some(on) = mark else { return Ok(drop_mark(doc, sheet)) };
    if doc.sheet_of(sheet).is_some_and(|sheet| holds_plainly(sheet, on)) {
        return Ok(false);
    }
    // A row, or a section, that is marked as deleted says nothing, whatever is written in it.
    if doc.sheet_of(sheet).is_some_and(|sheet| is_deleted(sheet)) {
        drop_mark(doc, sheet);
        if let Some(mut counted) = doc.counted_mut(sheet) {
            counted.remove_sections(|section| is_user(section) && section.del);
        }
    }
    let cell = Cell::constant(Value::from_text(if on { "1" } else { "0" }));
    doc.write_cell(sheet, &mark_cell(), CellEdit::Cell(cell), WriteOrigin::AutomationForce)
        .map_err(|e| Problem::failed(format!("the mark of the handwritten labels could not be written: {e}")))?;
    Ok(true)
}

/// Whether the sheet's mark is the number for `on`, with no formula that could change it.
fn holds_plainly(sheet: &Sheet, on: bool) -> bool {
    let section = sheet.section(&SectionKey::new(SECTION, None)).filter(|section| !section.del);
    let row = section.and_then(|section| section.row(&RowKey::name(HANDWRITING_ROW))).filter(|row| !row.del);
    row.and_then(|row| row.cells.get(VALUE)).is_some_and(|cell| {
        let is_text = cell.value_is_text(VALUE) || cell.unit.as_deref() == Some(STRING_UNIT);
        let number = cell.value.as_ref().and_then(Value::number).filter(|_| !is_text && cell.error.is_none());
        matches!(cell.formula, FormulaSlot::Absent) && number == Some(f64::from(u8::from(on)))
    })
}

fn is_deleted(sheet: &Sheet) -> bool {
    sheet.sections.iter().filter(|section| is_user(section)).any(|section| section.del || section.rows.iter().any(|row| is_mark(row) && row.del))
}

fn is_user(section: &Section) -> bool {
    section.name.as_str() == SECTION
}

fn is_mark(row: &Row) -> bool {
    row.name.as_deref() == Some(HANDWRITING_ROW)
}

fn mark_cell() -> CellAddr {
    CellAddr::in_row(SECTION, None, RowKey::name(HANDWRITING_ROW), VALUE)
}

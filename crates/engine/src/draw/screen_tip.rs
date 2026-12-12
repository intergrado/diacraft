//! A shape's ScreenTip is its own or inherited Comment cell, not a threaded comment or a label.

use std::{borrow::Cow, sync::Arc};

use diacraft_doc::{CellAddr, CellEdit, Document, FormulaSlot, Resolver, SheetRef, Value, WriteOrigin, WriteOutcome};

use super::worked::Worked;
use super::{Problem, require_shape_indexed, settle::settle_cells};

/// The most bytes accepted in a ScreenTip edit and read back for a tooltip.
pub const MAX_BYTES: usize = 4_096;

/// The effective text shown to a person, with a marker for larger historical values.
pub(crate) struct Tip {
    pub text: String,
    pub truncated: bool,
}

const COMMENT: &str = "Comment";

fn value<'a>(doc: &'a Document, sheet: &SheetRef, addr: &CellAddr) -> Option<Cow<'a, str>> {
    let worked = Worked::new(doc);
    let found = worked.resolver().resolve(sheet, addr)?;
    if found.holds_unsaved_formula() {
        return worked.text_of(sheet, addr, &found).map(Cow::Owned);
    }
    found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| Cow::Borrowed(value.text()))
}

pub(crate) fn read(doc: &Document, page: u32, id: u32) -> Result<Tip, Problem> {
    let sheet = SheetRef::Shape(require_shape_indexed(doc, page, id)?);
    let addr = CellAddr::direct(COMMENT);
    let held = value(doc, &sheet, &addr).unwrap_or_default();
    let end = held.floor_char_boundary(held.len().min(MAX_BYTES));
    Ok(Tip { text: held.get(..end).unwrap_or_default().to_owned(), truncated: end < held.len() })
}

pub(crate) fn set(doc: &mut Document, page: u32, id: u32, text: &str) -> Result<bool, Problem> {
    if text.len() > MAX_BYTES {
        return Err(Problem::bad(format!("a ScreenTip is at most {MAX_BYTES} bytes")));
    }
    if text.chars().any(|ch| (ch.is_control() && !matches!(ch, '\n' | '\t')) || matches!(ch, '\u{fffe}' | '\u{ffff}')) {
        return Err(Problem::bad("a ScreenTip cannot contain control characters other than a line feed or a tab"));
    }
    let at = require_shape_indexed(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::direct(COMMENT);
    if value(doc, &sheet, &addr).as_deref().unwrap_or_default() == text {
        return Ok(false);
    }
    let res = Resolver::new(doc);
    let mut cell = res.shape(&at).and_then(|shape| shape.sheet.cell(COMMENT)).cloned().unwrap_or_default();
    // In particular, keep an empty local value when clearing a master's tip.
    cell.formula = FormulaSlot::Absent;
    cell.value = Some(Value::from_text(text));
    cell.unit = Some(Arc::from("STR"));
    cell.error = None;
    match doc.write_cell(&sheet, &addr, CellEdit::Cell(cell), WriteOrigin::Automation)? {
        WriteOutcome::Written => settle_cells(doc, page, vec![(sheet, addr)])?,
        WriteOutcome::KeptGuarded | WriteOutcome::Skipped => return Err(Problem::failed("the Comment cell is protected by GUARD")),
    }
    Ok(true)
}

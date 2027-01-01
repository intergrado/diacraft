//! The settings of linking that a drawing holds in its document sheet.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, RowKey, SectionKey, SheetRef, Value, WriteOrigin};

use crate::draw::Problem;

/// The row of the document sheet's User section that holds Autolink After Refresh.
const AUTOLINK_AFTER_REFRESH_ROW: &str = "msvDontApplyLinkAfterRefresh";
/// The cell of the document sheet that holds "Apply after Linking Data to Shapes" (`features/data-graphics.md`).
const AFTER_LINK_CELL: &str = "DataGraphicAfterLink";

/// Whether a refresh links the rows it adds (Autolink After Refresh): the drawing's row says 1 for cleared, and no row or 0 for ticked.
pub fn autolink_after_refresh(doc: &Document) -> bool {
    doc.sheet
        .section(&SectionKey::new("User", None))
        .filter(|section| !section.del)
        .and_then(|section| section.row(&RowKey::name(AUTOLINK_AFTER_REFRESH_ROW)))
        .filter(|row| !row.del)
        .and_then(|row| row.cells.get("Value"))
        .and_then(|cell| cell.value.as_ref())
        .and_then(Value::number)
        .is_none_or(|n| n == 0.0)
}

/// Turns Autolink After Refresh on or off in the drawing: 1 is cleared and 0 is ticked, clearing adds the row with an empty prompt where it is missing, and ticking adds none. → whether
/// the drawing changed.
pub(crate) fn set_autolink_after_refresh(doc: &mut Document, on: bool) -> Result<bool, Problem> {
    if autolink_after_refresh(doc) == on {
        return Ok(false);
    }
    let section = SectionKey::new("User", None);
    let row_exists = doc
        .sheet
        .section(&section)
        .filter(|section| !section.del)
        .and_then(|section| section.row(&RowKey::name(AUTOLINK_AFTER_REFRESH_ROW)))
        .is_some_and(|row| !row.del);
    let value = Cell::constant(Value::from_text(if on { "0" } else { "1" })).with_unit("BOOL");
    let mut writes = vec![(
        SheetRef::Document,
        CellWrite {
            addr: CellAddr::in_row("User", None, RowKey::name(AUTOLINK_AFTER_REFRESH_ROW), "Value"),
            edit: CellEdit::Cell(value),
            origin: WriteOrigin::Drawing,
        },
    )];
    let adds_prompt = !on && !row_exists;
    if adds_prompt {
        let prompt = Cell { formula: FormulaSlot::NoFormula, value: Some(Value::from_text("")), ..Cell::default() };
        writes.push((
            SheetRef::Document,
            CellWrite {
                addr: CellAddr::in_row("User", None, RowKey::name(AUTOLINK_AFTER_REFRESH_ROW), "Prompt"),
                edit: CellEdit::Cell(prompt),
                origin: WriteOrigin::Drawing,
            },
        ));
    }
    doc.write_batch(writes).map_err(|e| Problem::failed(format!("the drawing's Autolink After Refresh setting could not be written: {e}")))?;
    if adds_prompt {
        let sheet = Arc::make_mut(&mut doc.sheet);
        if let Ok(row) = sheet.row_mut(&section, &RowKey::name(AUTOLINK_AFTER_REFRESH_ROW))
            && let Some(cell) = row.cells.get_mut("Prompt")
        {
            cell.unit = None;
        }
    }
    Ok(true)
}

/// Whether the drawing gives a shape a data graphic when it is linked: the document sheet's `DataGraphicAfterLink`, on when it has none. The window's check mark of
/// Apply after Linking Data to Shapes reads it.
pub fn graphic_after_link(doc: &Document) -> bool {
    doc.sheet.cell(AFTER_LINK_CELL).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_none_or(|n| n != 0.0)
}

/// Turns Apply after Linking Data to Shapes on or off in the drawing: writes the document sheet's `DataGraphicAfterLink` as 1 or 0. → whether the drawing changed.
pub(crate) fn set_graphic_after_link(doc: &mut Document, on: bool) -> Result<bool, Problem> {
    if graphic_after_link(doc) == on {
        return Ok(false);
    }
    let value = Value::from_text(if on { "1" } else { "0" });
    doc.write_cell(&SheetRef::Document, &CellAddr::direct(AFTER_LINK_CELL), CellEdit::Value(value), WriteOrigin::Drawing)
        .map_err(|e| Problem::failed(format!("the drawing's Apply after Linking Data setting could not be written: {e}")))?;
    Ok(true)
}

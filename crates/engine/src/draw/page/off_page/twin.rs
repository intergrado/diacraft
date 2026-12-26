//! The rows that make two references a pair, whose text stays the same: each holds a row `User.DiaCraftTwin` that names the other.

use diacraft_doc::{CellAddr, CellEdit, Document, FormulaSlot, Row, RowKey, Shape, SheetRef, Value};

use super::reference_rows::OTHER_SHAPE_ROW;
use crate::draw::{Problem, require_shape, write_cells};

/// The name of the row.
const ROW: &str = "DiaCraftTwin";

/// What the row's `Prompt` says.
const PROMPT: &str = "Keeps its text the same as this shape's";

/// Writes on each of the shapes `a` and `b`, each a page and a shape, the row that names the other: the constant text `<page ID>/<shape ID>`.
pub(crate) fn write(doc: &mut Document, a: (u32, u32), b: (u32, u32)) -> Result<(), Problem> {
    for (own, other) in [(a, b), (b, a)] {
        let sheet = SheetRef::Shape(require_shape(doc, own.0, own.1)?);
        let address = |cell: &str| CellAddr::in_row("User", None, RowKey::name(ROW), cell);
        let value = Value::from_text(&format!("{}/{}", other.0, other.1));
        write_cells(
            doc,
            vec![(sheet.clone(), address("Value"), CellEdit::Value(value)), (sheet, address("Prompt"), CellEdit::Value(Value::from_text(PROMPT)))],
        )?;
    }
    Ok(())
}

/// Whether the shape holds a row that can make it one of a pair, of either form. It reads the names of the shape's own `User` rows and no value, so a shape with none costs no more.
pub(super) fn may_be_paired(shape: &Shape) -> bool {
    user_row(shape, ROW).is_some() || user_row(shape, OTHER_SHAPE_ROW).is_some()
}

/// The page and the shape that the shape's own row names. `None` with no such row, or with one that holds a formula or anything but two whole numbers either side of a slash.
pub(super) fn named_by(shape: &Shape) -> Option<(u32, u32)> {
    let cell = user_row(shape, ROW)?.cells.get("Value")?;
    if matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) {
        return None;
    }
    let (page, id) = cell.value.as_ref()?.text().split_once('/')?;
    Some((whole(page)?, whole(id)?))
}

/// The row `name` of the shape's own `User` section, unless it is deleted there.
pub(super) fn user_row<'a>(shape: &'a Shape, name: &str) -> Option<&'a Row> {
    let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "User" && section.ix.is_none() && !section.del)?;
    section.rows.iter().find(|row| row.name.as_deref() == Some(name) && !row.del).map(AsRef::as_ref)
}

/// The number `text` writes with digits alone.
fn whole(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/off_page/twin/tests.rs"]
mod tests;

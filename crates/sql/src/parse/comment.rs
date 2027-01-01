//! `COMMENT ON TABLE` and `COMMENT ON COLUMN`, and what a comment of any statement does.

use super::{Cursor, Reading, column, naming};
use crate::notes::class;
use crate::path::Path;
use crate::{Error, ProblemCode};

/// Reads the comment that a statement gives a table or a column. One on something the script did not make is passed over.
pub(super) fn comment(reading: &mut Reading<'_>, cursor: Cursor<'_>) -> Result<(), Error> {
    let of_column = cursor.is(2, "COLUMN");
    let mut cursor = cursor.after(3);
    let Ok(path) = naming::path(&mut cursor, ProblemCode::NoTableName, 0) else { return Ok(()) };
    if !cursor.take(&["IS"]) {
        return Ok(());
    }
    let text = if cursor.is(0, "NULL") { Some((String::new(), false)) } else { column::comment_text(&mut cursor) };
    let Some((text, cut)) = text else { return Ok(()) };
    if !of_column {
        return set(reading, path, None, text, cut);
    }
    let Path { database, schema: Some(table), name } = path else { return Ok(()) };
    set(reading, Path { database: None, schema: database, name: table }, Some(&name.text), text, cut)
}

/// Gives the table that `path` names, or its column called `column`, the comment `text`. An empty one takes away the one it has.
pub(super) fn set(reading: &mut Reading<'_>, path: Path, column: Option<&str>, text: String, cut: bool) -> Result<(), Error> {
    let path = reading.located(path);
    let Some(table) = reading.find(&path) else { return Ok(()) };
    let Some(column) = column else { return reading.set_table_comment(table, text, cut) };
    reading.ledger.work.looked(2);
    let Some(table) = reading.draft.tables.get_mut(table) else { return Ok(()) };
    let name = table.name().to_owned();
    let Some(column) = table.column_mut(column) else { return Ok(()) };
    if cut {
        reading.ledger.notes.add(class::TEXT_CUT, &format!("{name}.{}", column.name));
    }
    reading.ledger.take(0, &[&text])?;
    column.comment = Some(text).filter(|text| !text.is_empty());
    Ok(())
}

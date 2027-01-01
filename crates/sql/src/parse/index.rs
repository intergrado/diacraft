//! `CREATE UNIQUE INDEX`.

use super::define;
use super::keys::{self, KeyOf};
use super::{Cursor, Reading, naming};
use crate::draft::Key;
use crate::lex::Kind;
use crate::split::Statement;
use crate::{Error, ProblemCode};

/// Reads the key set that a unique index makes of the columns of its table. One of an expression, or of a part of the rows, makes none.
pub(super) fn index(reading: &mut Reading<'_>, statement: &Statement, mut cursor: Cursor<'_>) -> Result<(), Error> {
    let start = statement.first.start;
    skip_past(&mut cursor, "INDEX");
    cursor.take(&["CONCURRENTLY"]);
    cursor.take(&["IF", "NOT", "EXISTS"]);
    let name = if cursor.is(0, "ON") { None } else { naming::path(&mut cursor, ProblemCode::ElementNotRead, start).ok().map(|path| path.name) };
    skip_past(&mut cursor, "ON");
    cursor.take(&["ONLY"]);
    let path = match naming::path(&mut cursor, ProblemCode::NoTableName, start) {
        Ok(path) => reading.located(path),
        Err(fault) => {
            reading.ledger.tell(fault.start, fault.code, None, reading.source.between(fault.start, fault.end));
            return Ok(());
        }
    };
    while cursor.kind(0).is_some_and(|kind| kind != Kind::Open) {
        cursor.skip(1);
    }
    if cursor.is_empty() {
        return Ok(());
    }
    let key = keys::columns(&mut cursor, start);
    if matches!(key, Ok(KeyOf::Expression)) || has_condition(cursor) {
        return Ok(());
    }
    let Some(table) = reading.find(&path) else {
        reading.tell_unknown(statement, &path);
        return Ok(());
    };
    match key {
        Ok(KeyOf::Columns(columns)) => {
            reading.ledger.take_names(&columns)?;
            reading.ledger.take(define::KEY_BYTES, &[name.as_ref().map_or("", |name| &name.text)])?;
            define::add_key(reading, table, Key { at: start, columns }, name);
        }
        Ok(_) => {}
        Err(fault) => reading.tell(table, &fault),
    }
    Ok(())
}

/// Goes past the next `word`, or to the end.
fn skip_past(cursor: &mut Cursor<'_>, word: &str) {
    while !cursor.is_empty() && !cursor.take(&[word]) {
        cursor.skip(1);
    }
}

/// Whether the index has only the rows that a `WHERE` picks.
fn has_condition(mut cursor: Cursor<'_>) -> bool {
    while let Some(kind) = cursor.kind(0) {
        if cursor.is(0, "WHERE") {
            return true;
        }
        if kind == Kind::Open {
            cursor.skip_group();
        } else {
            cursor.skip(1);
        }
    }
    false
}

//! `CREATE TABLE`.

use super::define::{self, Place};
use super::{Cursor, Reading, column, naming};
use crate::draft::Table;
use crate::lex::Kind;
use crate::notes::class;
use crate::path::{Name, Path};
use crate::split::{Ending, Statement};
use crate::{Dialect, Error, ProblemCode};

/// Memory of a table beside its texts and its columns: its record, and its names in the draft.
const TABLE_BYTES: usize = 2_048;

/// What the words between `CREATE` and `TABLE` say.
#[derive(Clone, Copy, Debug, Default)]
struct Words {
    replace: bool,
    temporary: bool,
    global: bool,
    /// `VIRTUAL`: the columns are those of a module.
    module: bool,
}

/// Reads the table that `statement` makes.
pub(super) fn create(reading: &mut Reading<'_>, statement: &Statement, mut cursor: Cursor<'_>) -> Result<(), Error> {
    let start = statement.first.start;
    let broken = statement.ending == Ending::Broken;
    let words = words(&mut cursor);
    cursor.take(&["IF", "NOT", "EXISTS"]);
    let path = match naming::path(&mut cursor, ProblemCode::NoTableName, start) {
        Ok(path) => reading.located(path),
        Err(fault) => {
            if !(broken && fault.start == fault.end) {
                reading.ledger.tell(fault.start, fault.code, None, reading.source.between(fault.start, fault.end));
            }
            reading.tell_ending(statement, None);
            return Ok(());
        }
    };
    let name = path.name.text.clone();
    if let Some(class) = passed_over(&words, &path.name, &cursor) {
        reading.ledger.notes.add(class, &name);
        reading.tell_ending(statement, Some(&name));
        return reading.pass_name(&name);
    }
    reading.ledger.work.looked(4);
    let old = reading.draft.defined(&path);
    if old.is_some() && !words.replace {
        reading.ledger.notes.add(class::TABLE_REPEATED, &format!("{}: {name}", statement.first.line));
        reading.tell_ending(statement, Some(&name));
        return Ok(());
    }
    let listed = cursor.kind(0) == Some(Kind::Open) && !cursor.is(1, "SELECT");
    if !listed && !takes_columns(cursor, true) {
        if !broken {
            reading.ledger.tell(start, ProblemCode::NoColumnList, Some(&name), "");
        }
        reading.tell_ending(statement, Some(&name));
        return Ok(());
    }
    let table = make(reading, path, statement.first.line, old)?;
    let mut options = cursor;
    if listed {
        let mut parts = cursor.list();
        for part in parts.by_ref() {
            match part.end {
                Some(end) if part.cursor.is_empty() => {
                    reading.ledger.tell(end.start, ProblemCode::EmptyElement, Some(&name), reading.source.raw(end));
                }
                end => define::add(reading, part.cursor, Place { table, unfinished: end.is_none(), ..Place::default() })?,
            }
        }
        if !parts.closed {
            match statement.ending {
                Ending::Whole | Ending::Interrupted => reading.ledger.tell(start, ProblemCode::ListNotClosed, Some(&name), ""),
                Ending::TooLong | Ending::Broken => reading.tell_ending(statement, Some(&name)),
            }
            return Ok(());
        }
        options = parts.rest;
    }
    if takes_columns(options, !listed) {
        reading.tell_unlisted(table);
    }
    table_comment(reading, table, options)?;
    reading.tell_ending(statement, Some(&name));
    Ok(())
}

/// Goes past `CREATE`, the words of the kind of table, and `TABLE`.
fn words(cursor: &mut Cursor<'_>) -> Words {
    let mut words = Words::default();
    while !cursor.is_empty() && !cursor.take(&["TABLE"]) {
        words.replace |= cursor.are(&["OR", "REPLACE"]);
        words.temporary |= cursor.is_any(0, &["TEMP", "TEMPORARY"]);
        words.global |= cursor.is(0, "GLOBAL");
        words.module |= cursor.is(0, "VIRTUAL");
        cursor.skip(1);
    }
    words
}

/// The class a table is counted under when it makes no entity. `cursor` is after its name.
fn passed_over(words: &Words, name: &Name, cursor: &Cursor<'_>) -> Option<&'static str> {
    // SQL Server names a table of one session so. In another product a quoted name may start with any character.
    let of_session = name.text.starts_with('#') && (!name.quoted || cursor.source.dialect == Dialect::SqlServer);
    if (words.temporary && !words.global) || of_session {
        Some(class::TEMPORARY_PASSED)
    } else if words.module {
        Some(class::COLUMNS_UNKNOWN)
    } else if cursor.are(&["PARTITION", "OF"]) {
        Some(class::PARTITIONS_PASSED)
    } else {
        None
    }
}

/// Makes the table called `path`, in the place of `old` when there is one.
fn make(reading: &mut Reading<'_>, path: Path, line: usize, old: Option<usize>) -> Result<usize, Error> {
    if reading.made >= reading.limits.tables {
        return Err(Error::TooManyTables { limit: reading.limits.tables });
    }
    reading.made = reading.made.saturating_add(1);
    reading.ledger.take(TABLE_BYTES.saturating_add(path.len().saturating_mul(8)), &[])?;
    let cut = [Some(&path.name), path.schema.as_ref(), path.database.as_ref()].into_iter().flatten().filter(|name| name.cut).count();
    (0..cut).for_each(|_| reading.ledger.notes.add(class::TEXT_CUT, &path.name.text));
    let table = Table { path, line, ..Table::default() };
    let Some(place) = old else { return Ok(reading.draft.add(table)) };
    reading.draft.forget(place);
    reading.draft.replace(place, table);
    Ok(place)
}

/// Whether the options at `cursor` give the table columns that the script does not list. `alone` when no list stands before them.
fn takes_columns(mut cursor: Cursor<'_>, alone: bool) -> bool {
    if alone && cursor.is_any(0, &["LIKE", "OF", "INHERITS"]) {
        return true;
    }
    while let Some(kind) = cursor.kind(0) {
        let query = cursor.is_any(1, &["SELECT", "WITH", "TABLE", "VALUES", "EXECUTE"]) || cursor.kind(1) == Some(Kind::Open);
        let from_query = cursor.is(0, "SELECT") || (cursor.is(0, "AS") && query) || (kind == Kind::Open && cursor.is(1, "SELECT"));
        if from_query || (cursor.is(0, "INHERITS") && cursor.kind(1) == Some(Kind::Open)) {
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

/// Reads the comment among the options at `cursor`.
fn table_comment(reading: &mut Reading<'_>, table: usize, mut cursor: Cursor<'_>) -> Result<(), Error> {
    while let Some(kind) = cursor.kind(0) {
        if kind == Kind::Open {
            cursor.skip_group();
        } else if cursor.is(0, "SELECT") {
            return Ok(());
        } else if cursor.take(&["COMMENT"]) {
            if let Some((text, cut)) = column::comment_text(&mut cursor) {
                reading.set_table_comment(table, text, cut)?;
            }
        } else {
            cursor.skip(1);
        }
    }
    Ok(())
}

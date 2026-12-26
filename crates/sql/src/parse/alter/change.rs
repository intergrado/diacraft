//! The clauses that change a column: `ALTER COLUMN` and `MODIFY`.

use super::super::column::{self, Definition};
use super::super::{Cursor, Fault, Reading, define, naming};
use super::{tell_not_followed, without_place};
use crate::lex::Kind;
use crate::phrase::{Phrase, Style};
use crate::{Column, Dialect, Error, ProblemCode};

/// Reads what stands after `ALTER`: the column and what changes of it.
pub(super) fn alter_column(reading: &mut Reading<'_>, mut clause: Cursor<'_>, table: usize) -> Result<(), Error> {
    let start = clause.start().unwrap_or_default();
    let whole = clause.take(&["COLUMN"]);
    clause.take(&["IF", "EXISTS"]);
    let definition = clause;
    let name = match naming::name(&mut clause, ProblemCode::ElementNotRead, start) {
        Ok(name) => name.text,
        Err(fault) => {
            reading.tell(table, &fault);
            return Ok(());
        }
    };
    let column = (start, name.as_str());
    if clause.are(&["SET", "NOT", "NULL"]) || clause.are(&["DROP", "NOT", "NULL"]) {
        let required = clause.is(0, "SET");
        return change(reading, table, column, 0, |column| column.required = required);
    }
    if clause.are(&["DROP", "DEFAULT"]) {
        return change(reading, table, column, 0, |column| column.default = None);
    }
    if clause.take(&["SET", "DEFAULT"]) {
        return set_default(reading, clause, table, column);
    }
    if clause.take(&["TYPE"]) || clause.take(&["SET", "DATA", "TYPE"]) {
        // The expression after `USING` says how the rows are changed.
        clause.looked(clause.tokens.len());
        let length = clause.tokens.iter().position(|token| clause.source.is(token, "USING")).unwrap_or(clause.tokens.len());
        let mut data_type = clause.of(clause.tokens.get(..length).unwrap_or_default());
        let (text, cut) = column::data_type(&mut data_type);
        define::tell_cuts(reading, table, column.1, usize::from(cut));
        return change(reading, table, column, text.len(), |column| column.data_type = text);
    }
    if !whole
        || clause.is_empty()
        || clause
            .is_any(0, &["SET", "DROP", "ADD", "RESET", "RESTART", "NOT", "NULL", "ENCRYPT", "DECRYPT", "REMOVE", "SYNC", "VISIBLE", "INVISIBLE"])
    {
        return Ok(());
    }
    match column::column(definition, false) {
        Ok(found) => {
            define::tell_cuts(reading, table, column.1, found.cuts.saturating_sub(usize::from(found.name.cut)));
            let data_type = found.data_type.unwrap_or_default();
            // With neither word the column may hold NULL, as SQL Server has it.
            let required = found.required.unwrap_or_default();
            change(reading, table, column, data_type.len(), |column| {
                column.data_type = data_type;
                column.required = required;
            })
        }
        Err(fault) => {
            reading.tell(table, &fault);
            Ok(())
        }
    }
}

/// Reads what stands after `MODIFY`: a definition, or a list of them in parentheses.
pub(super) fn modify(reading: &mut Reading<'_>, mut clause: Cursor<'_>, table: usize) -> Result<(), Error> {
    if clause.kind(1).is_some_and(Kind::is_name) {
        clause.take(&["COLUMN"]);
    }
    if clause.kind(0) != Some(Kind::Open) {
        return modify_one(reading, clause, table);
    }
    for part in clause.list() {
        match part.end {
            Some(end) if part.cursor.is_empty() => reading.tell(table, &Fault::at(end, ProblemCode::EmptyElement)),
            _ => modify_one(reading, part.cursor, table)?,
        }
    }
    Ok(())
}

/// Reads one definition. What it leaves out goes in MySQL and stays in the others.
fn modify_one(reading: &mut Reading<'_>, clause: Cursor<'_>, table: usize) -> Result<(), Error> {
    let start = clause.start().unwrap_or_default();
    let (definition, place) = without_place(clause);
    let mut found = match column::column(definition, false) {
        Ok(found) => found,
        Err(fault) => {
            reading.tell(table, &fault);
            return Ok(());
        }
    };
    if place.is_some() {
        tell_not_followed(reading, &clause);
    }
    let known = reading.draft.tables.get(table).is_some_and(|table| table.names.find(&found.name.text).is_some());
    let name = found.name.text.clone();
    let whole = reading.source.dialect == Dialect::MySql;
    let texts = [&found.data_type, &found.default, &found.comment].into_iter().flatten().fold(0_usize, |sum, text| sum.saturating_add(text.len()));
    let parts = (found.data_type.take(), found.required.take(), found.default.take(), found.comment.take());
    change(reading, table, (start, &name), texts, |column| {
        let (data_type, required, default, comment) = parts;
        if whole || data_type.is_some() {
            column.data_type = data_type.unwrap_or_default();
        }
        if whole || required.is_some() {
            column.required = required.unwrap_or_default();
        }
        if whole || default.is_some() {
            column.default = default;
        }
        if whole || comment.is_some() {
            column.comment = comment;
        }
    })?;
    if known {
        define::add_rest(reading, Definition { cuts: found.cuts.saturating_sub(usize::from(found.name.cut)), ..found }, table)
    } else {
        Ok(())
    }
}

/// Gives a column the default at `value`. `column` is where the clause starts, and the name.
pub(super) fn set_default(reading: &mut Reading<'_>, value: Cursor<'_>, table: usize, column: (usize, &str)) -> Result<(), Error> {
    value.looked(value.tokens.len());
    let (text, cut) = Phrase::of(Style::Value, value.limits.text_chars, &value.source, value.tokens);
    define::tell_cuts(reading, table, column.1, usize::from(cut));
    change(reading, table, column, text.len(), |column| column.default = Some(text).filter(|text| !text.is_empty()))
}

/// Changes the column called `name`, which gains `bytes` of text. One the table does not have is told at byte `at`.
fn change(reading: &mut Reading<'_>, table: usize, (at, name): (usize, &str), bytes: usize, change: impl FnOnce(&mut Column)) -> Result<(), Error> {
    reading.ledger.work.looked(2);
    reading.ledger.budget.take(bytes)?;
    let Some(table) = reading.draft.tables.get_mut(table) else { return Ok(()) };
    match table.names.find(name).and_then(|place| table.columns.get_mut(place)) {
        Some(column) => change(column),
        None => reading.ledger.tell(at, ProblemCode::ColumnUnknown, Some(&table.path.name.text), name),
    }
    Ok(())
}

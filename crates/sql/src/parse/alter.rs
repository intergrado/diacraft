//! `ALTER TABLE`: which clause does what.

mod change;
mod verb;

use super::column;
use super::define::{self, Place};
use super::{Cursor, Fault, Reading, naming};
use crate::draft::Position;
use crate::lex::Kind;
use crate::notes::class;
use crate::split::{Ending, Statement};
use crate::{Error, ProblemCode, clean};
use verb::{Verb, verb};

/// Most characters of a clause that a note quotes.
const NOTED_CHARS: usize = 60;

/// Reads the clauses of `statement`, each for itself.
pub(super) fn alter(reading: &mut Reading<'_>, statement: &Statement, mut cursor: Cursor<'_>) -> Result<(), Error> {
    let start = statement.first.start;
    while !cursor.is_empty() && !cursor.take(&["TABLE"]) {
        cursor.skip(1);
    }
    cursor.take(&["IF", "EXISTS"]);
    cursor.take(&["ONLY"]);
    let path = match naming::path(&mut cursor, ProblemCode::NoTableName, start) {
        Ok(path) => reading.located(path),
        Err(fault) => {
            if fault.start < fault.end {
                reading.ledger.tell(fault.start, fault.code, None, reading.source.between(fault.start, fault.end));
            }
            return Ok(());
        }
    };
    let table = reading.find(&path);
    let mut adding = false;
    for part in cursor.parts() {
        let mut clause = part.cursor;
        // `ONLY t *` names the table and those made from it.
        if clause.token(0).is_some_and(|token| reading.source.raw(token) == "*") {
            clause.skip(1);
        }
        if clause.is(0, "WITH") && clause.is_any(1, &["CHECK", "NOCHECK"]) {
            clause.skip(2);
        }
        let verb = verb(&clause, adding);
        adding = matches!(verb, Verb::Add | Verb::Element);
        if verb == Verb::Other {
            continue;
        }
        let Some(table) = table else {
            reading.tell_unknown(statement, &path);
            return Ok(());
        };
        let place = Place { table, unfinished: part.end.is_none() && statement.ending != Ending::Whole, ..Place::default() };
        match verb {
            Verb::Add => add(reading, clause.after(1), place)?,
            Verb::Element => add(reading, clause, place)?,
            Verb::Alter => change::alter_column(reading, clause.after(1), table)?,
            Verb::Modify => change::modify(reading, clause.after(1), table)?,
            Verb::NotFollowed => tell_not_followed(reading, &clause),
            Verb::Other => {}
        }
    }
    Ok(())
}

/// Tells a clause that would change the drawing and is not read.
fn tell_not_followed(reading: &mut Reading<'_>, clause: &Cursor<'_>) {
    let line = clause.tokens.first().map_or(0, |token| token.line);
    reading.ledger.notes.add(class::CHANGE_NOT_FOLLOWED, &format!("{line}: {}", clean::words(clause.text(), NOTED_CHARS)));
}

/// Reads what stands after `ADD`: a column, a constraint, a default, or a list of them in parentheses.
fn add(reading: &mut Reading<'_>, mut clause: Cursor<'_>, place: Place) -> Result<(), Error> {
    let column = clause.is(0, "COLUMN") && clause.kind(1).is_some_and(|kind| kind.is_name() || kind.is_string() || kind == Kind::Open);
    if column {
        clause.skip(1);
    }
    let if_new = clause.take(&["IF", "NOT", "EXISTS"]);
    if clause.kind(0) == Some(Kind::Open) {
        for part in clause.list() {
            match part.end {
                Some(end) if part.cursor.is_empty() => reading.tell(place.table, &Fault::at(end, ProblemCode::EmptyElement)),
                end => define::add(reading, part.cursor, Place { unfinished: end.is_none(), ..place })?,
            }
        }
        return Ok(());
    }
    if default_for(reading, &clause, place.table)? {
        return Ok(());
    }
    let (clause, position) = positioned(reading, clause, place.table);
    let place = Place { position, ..place };
    if !column {
        return define::add(reading, clause, place);
    }
    match column::column(clause, false) {
        // The column that is there is what `IF NOT EXISTS` asks for.
        Ok(definition) if if_new && reading.draft.tables.get(place.table).is_some_and(|table| table.names.defined(&definition.name).is_some()) => {}
        Ok(definition) => define::add_column(reading, definition, place)?,
        Err(_) if place.unfinished => {}
        Err(fault) => reading.tell(place.table, &fault),
    }
    Ok(())
}

/// Reads SQL Server's default `FOR` a column. False when `clause` is none.
fn default_for(reading: &mut Reading<'_>, clause: &Cursor<'_>, table: usize) -> Result<bool, Error> {
    let value = if clause.is(0, "CONSTRAINT") { clause.after(2) } else { *clause };
    if !value.is(0, "DEFAULT") {
        return Ok(false);
    }
    let value = value.after(1);
    value.looked(value.tokens.len());
    let Some(at) = value.tokens.iter().rposition(|token| value.source.is(token, "FOR")).filter(|at| *at > 0) else { return Ok(false) };
    let mut column = value.after(at.saturating_add(1));
    let start = clause.start().unwrap_or_default();
    match naming::name(&mut column, ProblemCode::ElementNotRead, start) {
        Ok(name) => change::set_default(reading, value.of(value.tokens.get(..at).unwrap_or_default()), table, (start, &name.text))?,
        Err(fault) => reading.tell(table, &fault),
    }
    Ok(true)
}

/// `clause` without the `FIRST` or `AFTER name` at its end, and where that puts its column. After one the table does not have, a column is the last.
fn positioned<'t>(reading: &mut Reading<'_>, clause: Cursor<'t>, table: usize) -> (Cursor<'t>, Position) {
    let (clause, place) = without_place(clause);
    let position = match place {
        None => Position::Last,
        Some(place) if place.is(0, "FIRST") => Position::First,
        Some(place) => {
            let after = place.token(1).map(|token| clause.name_of(token).text).unwrap_or_default();
            let found = reading.draft.tables.get(table).and_then(|table| table.names.find(&after));
            if found.is_none() {
                reading.tell(table, &Fault::over(&place.after(1), ProblemCode::ColumnUnknown, 0));
            }
            found.map_or(Position::Last, Position::After)
        }
    };
    (clause, position)
}

/// `clause` without the `FIRST` or `AFTER name` at its end, and those words.
fn without_place(clause: Cursor<'_>) -> (Cursor<'_>, Option<Cursor<'_>>) {
    let words = [1_usize, 2].into_iter().find(|words| {
        let place = clause.after(clause.tokens.len().saturating_sub(*words));
        // A column has its name before them.
        clause.tokens.len() > *words && if *words == 1 { place.is(0, "FIRST") } else { place.is(0, "AFTER") && naming::is_name(&place, 1) }
    });
    match words.map(|words| clause.tokens.len().saturating_sub(words)).and_then(|at| clause.tokens.split_at_checked(at)) {
        Some((before, place)) => (clause.of(before), Some(clause.of(place))),
        None => (clause, None),
    }
}

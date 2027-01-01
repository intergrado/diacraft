//! An element of a table's list: a column, a constraint or an index.

use super::column::{self, Definition};
use super::keys::{self, KeyOf};
use super::{Cursor, Fault, naming, references};
use crate::ProblemCode;
use crate::draft::Foreign;
use crate::lex::Kind;
use crate::path::Name;

/// What an element of a table's list is.
#[derive(Debug)]
pub(crate) enum Element {
    Column(Box<Definition>),
    Primary(KeyOf),
    Unique(KeyOf),
    Foreign(Box<Foreign>),
    /// `NOT NULL` and the name of a column.
    Required(Name),
    /// `LIKE` and another table, whose columns are not known here.
    Like,
    /// A check, an index that is not unique, or another clause that says nothing that is drawn.
    Passed,
}

/// Reads the element at `cursor`. When it is `broken`, the list ends in it with a parenthesis open.
///
/// # Errors
/// It is neither a column nor a constraint that can be read.
pub(crate) fn element(cursor: Cursor<'_>, broken: bool) -> Result<Element, Fault> {
    if cursor.is(0, "CONSTRAINT") {
        let named = if naming::is_name(&cursor, 1) { constraint(cursor.after(2), cursor) } else { None };
        let found = named.or_else(|| constraint(cursor.after(1), cursor).filter(|_| !cursor.are(&["CONSTRAINT", "NOT"])));
        if let Some(found) = found {
            return found;
        }
    }
    if let Some(found) = constraint(cursor, cursor).or_else(|| index(cursor, cursor.start().unwrap_or_default())) {
        return found;
    }
    if (cursor.is(0, "LIKE") && naming::is_name(&cursor, 1)) || cursor.are(&["PERIOD", "FOR"]) || cursor.are(&["SUPPLEMENTAL", "LOG"]) {
        return Ok(if cursor.is(0, "LIKE") { Element::Like } else { Element::Passed });
    }
    column::column(cursor, broken).map(|definition| Element::Column(Box::new(definition)))
}

/// Reads the constraint that starts at `cursor`, if one does. `whole` is its element, which may start with its name.
fn constraint(cursor: Cursor<'_>, whole: Cursor<'_>) -> Option<Result<Element, Fault>> {
    let start = whole.start().unwrap_or_default();
    let open = |ahead: usize| cursor.kind(ahead) == Some(Kind::Open);
    if cursor.are(&["PRIMARY", "KEY"]) {
        return Some(keys::key_of(&mut cursor.after(2), start).map(Element::Primary));
    }
    if cursor.is(0, "UNIQUE") && is_unique_constraint(&cursor) {
        return Some(keys::key_of(&mut cursor.after(1), start).map(Element::Unique));
    }
    if cursor.are(&["FOREIGN", "KEY"]) {
        return Some(foreign(cursor.after(2), whole).map(|foreign| Element::Foreign(Box::new(foreign))));
    }
    let check = cursor.is(0, "CHECK") && (open(1) || cursor.are(&["CHECK", "NOT", "FOR", "REPLICATION"]));
    if check || (cursor.is(0, "EXCLUDE") && (open(1) || cursor.is(1, "USING"))) {
        return Some(Ok(Element::Passed));
    }
    if cursor.are(&["NOT", "NULL"]) && naming::is_name(&cursor, 2) {
        return cursor.token(2).map(|token| Ok(Element::Required(cursor.name_of(token))));
    }
    None
}

/// Whether `UNIQUE` at `cursor` is a constraint, and no column of that name.
fn is_unique_constraint(cursor: &Cursor<'_>) -> bool {
    cursor.kind(1) == Some(Kind::Open)
        || cursor.is_any(1, &["KEY", "INDEX", "CLUSTERED", "NONCLUSTERED", "NULLS", "USING"])
        || (naming::is_name(cursor, 1) && opens_columns(cursor, 2))
}

/// Whether the group `ahead` can be a list of columns, and not the length or the values of a type.
fn opens_columns(cursor: &Cursor<'_>, ahead: usize) -> bool {
    cursor.kind(ahead) == Some(Kind::Open) && !matches!(cursor.kind(ahead.saturating_add(1)), Some(Kind::Number | Kind::String))
}

/// Reads the index that starts at `cursor`, if one does. Only a unique one says something that is drawn.
fn index(cursor: Cursor<'_>, start: usize) -> Option<Result<Element, Fault>> {
    if cursor.is_any(0, &["FULLTEXT", "SPATIAL", "VECTOR"]) {
        let index =
            cursor.is_any(1, &["INDEX", "KEY"]) || cursor.kind(1) == Some(Kind::Open) || (naming::is_name(&cursor, 1) && opens_columns(&cursor, 2));
        return index.then_some(Ok(Element::Passed));
    }
    if !cursor.is_any(0, &["INDEX", "KEY"]) {
        return None;
    }
    if cursor.kind(1) == Some(Kind::Open) {
        return Some(Ok(Element::Passed));
    }
    if !naming::is_name(&cursor, 1) {
        return None;
    }
    let mut ahead = 2_usize;
    let mut unique = false;
    // No index has more words than these before its list.
    while ahead < 8 && cursor.kind(ahead).is_some_and(|kind| kind != Kind::Open) {
        let step = match () {
            () if cursor.is(ahead, "USING") => 2,
            () if cursor.is_any(ahead, &["UNIQUE", "CLUSTERED", "NONCLUSTERED", "HASH", "COLUMNSTORE"]) => 1,
            () => return None,
        };
        unique |= cursor.is(ahead, "UNIQUE");
        ahead = ahead.saturating_add(step);
    }
    if !opens_columns(&cursor, ahead) {
        return None;
    }
    if !unique {
        return Some(Ok(Element::Passed));
    }
    Some(keys::columns(&mut cursor.after(ahead), start).map(Element::Unique))
}

/// Reads the foreign key whose words end at `cursor`. `whole` is its element.
fn foreign(cursor: Cursor<'_>, whole: Cursor<'_>) -> Result<Foreign, Fault> {
    let start = whole.start().unwrap_or_default();
    let not_read = Fault::over(&whole, ProblemCode::ElementNotRead, start);
    let mut cursor = cursor;
    while cursor.kind(0).is_some_and(|kind| kind != Kind::Open) {
        cursor.skip(1);
    }
    if cursor.is_empty() {
        return Err(not_read);
    }
    let KeyOf::Columns(columns) = keys::columns(&mut cursor, start)? else { return Err(not_read) };
    if !cursor.take(&["REFERENCES"]) {
        return Err(not_read);
    }
    let mut foreign = references::references(&mut cursor, start)?;
    // A word that is no clause of a key hides none that follows it.
    while !cursor.is_empty() {
        if cursor.are(&["ON", "DELETE"]) || cursor.are(&["ON", "UPDATE"]) || cursor.is(0, "MATCH") {
            references::clauses(&mut cursor, &mut foreign);
        } else {
            cursor.skip(1);
        }
    }
    let name = if whole.is(0, "CONSTRAINT") && !whole.are(&["CONSTRAINT", "FOREIGN", "KEY"]) {
        whole.token(1).map(|token| whole.name_of(token).text)
    } else {
        None
    };
    Ok(Foreign { line: whole.tokens.first().map_or(0, |token| token.line), name, columns, ..foreign })
}

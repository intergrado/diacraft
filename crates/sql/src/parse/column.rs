//! A column of a list: its name, its type and its clauses.

use super::{Cursor, Fault, naming, references};
use crate::draft::Foreign;
use crate::lex::{Kind, Token};
use crate::path::Name;
use crate::phrase::{Phrase, Style};
use crate::{Dialect, ProblemCode, clean};

/// The words that end a column's type, and its default.
const CLAUSES: [&str; 40] = [
    "NOT",
    "NULL",
    "DEFAULT",
    "PRIMARY",
    "UNIQUE",
    "KEY",
    "REFERENCES",
    "CHECK",
    "CONSTRAINT",
    "COLLATE",
    "GENERATED",
    "AS",
    "IDENTITY",
    "AUTO_INCREMENT",
    "AUTOINCREMENT",
    "COMMENT",
    "ON",
    "FOREIGN",
    "CHARSET",
    "INVISIBLE",
    "VISIBLE",
    "VIRTUAL",
    "STORED",
    "PERSISTENT",
    "SPARSE",
    "MASKED",
    "ENCRYPTED",
    "ENCRYPT",
    "ROWGUIDCOL",
    "FILESTREAM",
    "HIDDEN",
    "INDEX",
    "STORAGE",
    "COMPRESSION",
    "DEFERRABLE",
    "INITIALLY",
    "ENABLE",
    "DISABLE",
    "SORT",
    "REF_SYSTEM_ID",
];

/// What the script says of a column. What it leaves out is `None`.
#[derive(Debug)]
pub(crate) struct Definition {
    /// The byte its name starts at.
    pub(crate) at: usize,
    pub(crate) name: Name,
    pub(crate) data_type: Option<String>,
    pub(crate) required: Option<bool>,
    pub(crate) default: Option<String>,
    pub(crate) comment: Option<String>,
    /// Where it says that it is the primary key, in bytes of the script.
    pub(crate) primary: Option<(usize, usize)>,
    /// Where it says that it is unique.
    pub(crate) unique: Option<usize>,
    pub(crate) foreign: Vec<Foreign>,
    /// How many of its texts were cut.
    pub(crate) cuts: usize,
    /// The clauses that cannot be read.
    pub(crate) faults: Vec<Fault>,
}

/// Reads the column at `cursor`. When it is `broken`, the list ends in it with a parenthesis open, and the clause that runs to the end is left out.
///
/// # Errors
/// It has no name, or no type or clause can start where its name ends.
pub(crate) fn column(cursor: Cursor<'_>, broken: bool) -> Result<Definition, Fault> {
    let whole = cursor;
    let mut cursor = cursor;
    let at = cursor.start().unwrap_or_default();
    let not_read = Fault::over(&whole, ProblemCode::ElementNotRead, at);
    let name = naming::name(&mut cursor, ProblemCode::ElementNotRead, at)
        .map_err(|fault| if fault.code == ProblemCode::ElementNotRead { not_read } else { fault })?;
    if matches!(cursor.kind(0), Some(Kind::Period | Kind::Equals | Kind::Mark | Kind::Close)) {
        return Err(not_read);
    }
    let (data_type, cut) = data_type(&mut cursor);
    let mut definition = Definition {
        at,
        cuts: usize::from(name.cut).saturating_add(usize::from(cut)),
        name,
        data_type: Some(data_type).filter(|text| !text.is_empty()),
        required: None,
        default: None,
        comment: None,
        primary: None,
        unique: None,
        foreign: Vec::new(),
        faults: Vec::new(),
    };
    clauses(&mut cursor, &mut definition, broken);
    Ok(definition)
}

/// Reads the type at `cursor`, which may be blank, and goes past it. Also whether it was cut.
pub(crate) fn data_type(cursor: &mut Cursor<'_>) -> (String, bool) {
    let tokens = before_clause(cursor, 0);
    Phrase::of(Style::Type, cursor.limits.text_chars, &cursor.source, tokens)
}

/// Reads the value of a default at `cursor`, and goes past it: up to the next clause, its first word always being its own.
fn default(cursor: &mut Cursor<'_>, definition: &mut Definition) {
    let tokens = before_clause(cursor, 1);
    let (text, cut) = Phrase::of(Style::Value, cursor.limits.text_chars, &cursor.source, tokens);
    definition.cuts = definition.cuts.saturating_add(usize::from(cut));
    definition.default = Some(text).filter(|text| !text.is_empty());
}

/// Goes past the tokens before the next word that starts a clause, outside parentheses, and gives them. The first `own` tokens start none.
fn before_clause<'t>(cursor: &mut Cursor<'t>, own: usize) -> &'t [Token] {
    let whole = cursor.tokens;
    let mut length = 0_usize;
    let mut after_period = false;
    while let Some(kind) = cursor.kind(0) {
        if length >= own && !after_period && starts_clause(cursor) {
            break;
        }
        after_period = kind == Kind::Period;
        let before = cursor.tokens.len();
        if kind == Kind::Open {
            cursor.skip_group();
        } else {
            cursor.skip(1);
        }
        length = length.saturating_add(before.saturating_sub(cursor.tokens.len()));
    }
    whole.get(..length).unwrap_or_default()
}

fn starts_clause(cursor: &Cursor<'_>) -> bool {
    if cursor.kind(0) != Some(Kind::Word) {
        return false;
    }
    cursor.is_any(0, &CLAUSES)
        || cursor.are(&["CHARACTER", "SET"])
        || (cursor.is_any(0, &["WITH", "WITHOUT"]) && cursor.is(1, "SYSTEM") && cursor.is(2, "VERSIONING"))
}

/// Reads the clauses of a column, in any order. A word that starts none is passed over.
fn clauses(cursor: &mut Cursor<'_>, definition: &mut Definition, broken: bool) {
    let mut constraint = None;
    while let Some(token) = cursor.token(0).copied() {
        let rest = cursor.tokens.len();
        if cursor.take(&["CONSTRAINT"]) {
            constraint = constraint_name(cursor);
            continue;
        }
        if cursor.take(&["DEFAULT"]) {
            cursor.take(&["ON", "NULL"]);
            let before = (definition.default.take(), definition.cuts);
            default(cursor, definition);
            if broken && cursor.is_empty() {
                (definition.default, definition.cuts) = before;
            }
        } else if cursor.take(&["COMMENT"]) {
            comment(cursor, definition);
        } else if cursor.take(&["REFERENCES"]) || cursor.take(&["FOREIGN", "KEY", "REFERENCES"]) {
            match references::references(cursor, token.start) {
                Ok(_) if broken && cursor.is_empty() => {}
                // One more than a table may have is enough to tell that there are too many.
                Ok(_) if definition.foreign.len() > cursor.limits.table_foreign_keys => {}
                Ok(foreign) => {
                    let name = constraint.take().map(|name: Name| name.text);
                    definition.foreign.push(Foreign { line: token.line, name, columns: vec![definition.name.text.clone()], ..foreign });
                }
                Err(_) if broken && cursor.is_empty() => {}
                Err(fault) => definition.faults.push(fault),
            }
        } else {
            key_or_word(cursor, definition);
        }
        // A clause that takes nothing would be read again.
        if cursor.tokens.len() == rest {
            cursor.skip(1);
        }
        constraint = None;
    }
}

/// Reads a clause that is a word or two, or passes over the word or the group at `cursor`.
fn key_or_word(cursor: &mut Cursor<'_>, definition: &mut Definition) {
    let Some(token) = cursor.token(0).copied() else { return };
    let mysql = cursor.source.dialect == Dialect::MySql;
    if cursor.take(&["NOT", "NULL"]) {
        definition.required = Some(true);
    } else if cursor.take(&["NULL"]) {
        definition.required = Some(false);
    } else if cursor.are(&["PRIMARY", "KEY"]) || (mysql && cursor.is(0, "KEY")) {
        definition.primary = definition.primary.or(Some((token.start, cursor.tokens.last().map_or(token.end, |last| last.end))));
        cursor.take(&["PRIMARY"]);
        cursor.skip(1);
    } else if cursor.take(&["UNIQUE"]) {
        cursor.take(&["KEY"]);
        definition.unique = definition.unique.or(Some(token.start));
    } else if cursor.take(&["GENERATED"]) {
        // `BY DEFAULT ON NULL` is no default.
        if cursor.take(&["BY", "DEFAULT"]) {
            cursor.take(&["ON", "NULL"]);
        }
    } else if cursor.take(&["CHARACTER", "SET"]) || cursor.take(&["COLLATE"]) || cursor.take(&["CHARSET"]) || cursor.take(&["INDEX"]) {
        named(cursor);
    } else if cursor.take(&["ON"]) {
        // What happens to the column at an update is neither its default nor its key.
        if cursor.is_any(0, &["UPDATE", "DELETE"]) && cursor.is(1, "SET") {
            cursor.skip(3);
        }
    } else if token.kind == Kind::Open {
        cursor.skip_group();
    } else {
        // The word after a period is part of a name.
        cursor.skip(if token.kind == Kind::Period { 2 } else { 1 });
    }
}

/// Goes past the name after a word such as `COLLATE`.
fn named(cursor: &mut Cursor<'_>) {
    if cursor.kind(0) == Some(Kind::Equals) {
        cursor.skip(1);
    }
    cursor.skip(1);
    while cursor.kind(0) == Some(Kind::Period) {
        cursor.skip(2);
    }
}

/// Goes past the name of the constraint that follows. A word that starts a constraint is none.
fn constraint_name(cursor: &mut Cursor<'_>) -> Option<Name> {
    let unnamed = cursor.are(&["PRIMARY", "KEY"])
        || cursor.are(&["NOT", "NULL"])
        || cursor.are(&["FOREIGN", "KEY"])
        || (cursor.is(0, "CHECK") && cursor.kind(1) == Some(Kind::Open));
    if unnamed || !naming::is_name(cursor, 0) {
        return None;
    }
    let name = cursor.token(0).map(|token| cursor.name_of(token));
    cursor.skip(1);
    name
}

/// Reads the text of a comment at `cursor`, with or without `=` before it, and goes past it.
fn comment(cursor: &mut Cursor<'_>, definition: &mut Definition) {
    if let Some((text, cut)) = comment_text(cursor) {
        definition.comment = Some(text).filter(|text| !text.is_empty());
        definition.cuts = definition.cuts.saturating_add(usize::from(cut));
    }
}

/// The text of a comment at `cursor`, with or without `=` before it, and whether it was cut.
pub(crate) fn comment_text(cursor: &mut Cursor<'_>) -> Option<(String, bool)> {
    let equals = usize::from(cursor.kind(0) == Some(Kind::Equals));
    let text = cursor.token(equals).filter(|token| token.kind.is_string())?;
    cursor.skip(equals.saturating_add(1));
    Some(clean::comment(cursor.source.characters(text), cursor.limits.comment_bytes))
}

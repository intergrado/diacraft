//! Names where the script gives them: one alone, or a table's with its schema and its database.

use super::{Cursor, Fault};
use crate::lex::Kind;
use crate::path::{Name, Path};
use crate::{Dialect, ProblemCode};

/// Whether the token `ahead` can be a name. A string is one in SQLite.
pub(crate) fn is_name(cursor: &Cursor<'_>, ahead: usize) -> bool {
    cursor.kind(ahead).is_some_and(|kind| kind.is_name() || (kind.is_string() && cursor.source.dialect == Dialect::Sqlite))
}

/// Goes past the name at this place.
///
/// # Errors
/// There is no name: the token that stands there is at fault, or the byte `otherwise` when there is none. A string is told as one, and another fault gets `code`.
pub(crate) fn name(cursor: &mut Cursor<'_>, code: ProblemCode, otherwise: usize) -> Result<Name, Fault> {
    let Some(token) = cursor.token(0).copied() else { return Err(Fault { code, start: otherwise, end: otherwise }) };
    if !is_name(cursor, 0) {
        return Err(Fault::at(&token, if token.kind.is_string() { ProblemCode::StringForName } else { code }));
    }
    let name = cursor.name_of(&token);
    if name.text.is_empty() {
        return Err(Fault::at(&token, code));
    }
    cursor.skip(1);
    Ok(name)
}

/// Goes past the name of a table at this place, with the parts before it. A part between two periods may be missing, and of more than three the last three count.
///
/// # Errors
/// As [`name`].
pub(crate) fn path(cursor: &mut Cursor<'_>, code: ProblemCode, otherwise: usize) -> Result<Path, Fault> {
    let mut path = Path { name: name(cursor, code, otherwise)?, ..Path::default() };
    while cursor.kind(0) == Some(Kind::Period) {
        cursor.skip(1);
        path.database = path.schema.take();
        if cursor.kind(0) != Some(Kind::Period) {
            let next = name(cursor, code, otherwise)?;
            path.schema = Some(std::mem::replace(&mut path.name, next));
        } else {
            // `db..t`: the part between is the one left out.
            cursor.skip(1);
            let next = name(cursor, code, otherwise)?;
            path.database = Some(std::mem::replace(&mut path.name, next));
        }
    }
    Ok(path)
}
